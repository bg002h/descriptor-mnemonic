use crate::error::CliError;
use bitcoin::base58;
use bitcoin::bip32::DerivationPath;
use std::str::FromStr;

const XPUB_LEN: usize = 78;
pub(crate) const MAINNET_XPUB_VERSION: [u8; 4] = [0x04, 0x88, 0xB2, 0x1E];
pub(crate) const TESTNET_XPUB_VERSION: [u8; 4] = [0x04, 0x35, 0x87, 0xCF];

/// Script context of the key being parsed.
///
/// Since 2026-08-19 this no longer *gates* depth — `parse_key` admits depth 3
/// or 4 in either context (see the admission comment there). It records which
/// convention the context follows, so a rejection can name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptCtx {
    /// Single-sig (e.g. wpkh, pkh). Conventionally depth 3 — BIP-44/49/84/86.
    SingleSig,
    /// Multisig / taproot (e.g. wsh, sh-wsh, tr). Conventionally depth 4 —
    /// BIP-48. But BIP-87 multisig accounts are depth 3 and are also valid.
    MultiSig,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedKey {
    pub i: u8,
    /// BIP-32 depth of the seated xpub — byte 4 of the 78-byte
    /// serialization, the same field `bitcoin::bip32::Xpub::depth` exposes,
    /// read out of the buffer this function has already decoded rather than
    /// parsing the key a second time.
    ///
    /// NOT part of the encoded payload (`payload` starts at byte 13), so
    /// carrying it here can move no wire byte, no address and no wallet id.
    /// It exists for ADVISORIES that must compare a template's DECLARED origin
    /// against the key actually seated in that slot — see
    /// `refuse_typed_steps_below_a_key` (F-411), which cannot ask the question
    /// without it.
    ///
    /// The admitted set is `{3, 4}` (see the depth-admission comment in
    /// `parse_key`), so a `0` here is unreachable through the CLI. That is why
    /// the `depth >= 1` guard downstream is exercised by a unit test rather
    /// than an end-to-end one.
    pub depth: u8,
    /// BIP-32 child number of the seated xpub — bytes 9..13 of the 78-byte
    /// serialization, big-endian, hardened bit included. Like `depth`, NOT
    /// part of the encoded payload: it exists so `md encode` can refuse a key
    /// whose header contradicts the origin the card declares for its slot
    /// (bug hunt 2026-11-25 md#2). `0` where no real xpub is at hand.
    pub child_number: u32,
    /// The first 4 bytes of the HASH160 of the parent public key, bytes 5..9 of
    /// the serialization. `00000000`: not known.
    pub parent_fingerprint: [u8; 4],
    /// chain code (32) ‖ compressed pubkey (33).
    pub payload: [u8; 65],
}

/// `network` as `--network` spells it (`mainnet`, not `bitcoin::Network`'s
/// Display `bitcoin`). Messages name the network the user PASSED with this:
/// testnet, signet and regtest share one xpub version and one `NetworkKind`,
/// so naming either of those says "testnet" to a regtest user (F-674 item 4).
pub(crate) fn network_name(network: bitcoin::Network) -> &'static str {
    match network {
        bitcoin::Network::Bitcoin => "mainnet",
        bitcoin::Network::Testnet => "testnet",
        bitcoin::Network::Testnet4 => "testnet4",
        bitcoin::Network::Signet => "signet",
        bitcoin::Network::Regtest => "regtest",
    }
}

pub fn parse_key(
    arg: &str,
    ctx: ScriptCtx,
    network: bitcoin::Network,
) -> Result<ParsedKey, CliError> {
    let (i_str, xpub_str) = arg.split_once('=').ok_or_else(|| {
        CliError::Input("--key expects @i=XPUB (argument not shown: it may be secret)".to_string())
    })?;
    let i = parse_index(i_str)?;
    if holds_private_key(xpub_str) {
        return Err(CliError::BadXpub {
            i,
            why: PRIVATE_KEY.into(),
        });
    }
    if xpub_str.starts_with('[') {
        return Err(CliError::BadXpub {
            i,
            why: format!(
                "this verb takes the key alone, without the [fingerprint/path] before it: give \
                 --key '@{i}=<xpub>' and --fingerprint '@{i}=<8 hex>', and write the path after \
                 @{i} in the template (@{i}/PATH/<0;1>/*, with ' and not h)."
            ),
        });
    }
    if xpub_str.contains('/') {
        return Err(CliError::BadXpub {
            i,
            why: "there are steps behind the key (a `/` stands in it). Give the key alone: the \
                  template says what is derived from it (/<0;1>/* or /*)."
                .into(),
        });
    }
    let bytes = base58::decode_check(xpub_str).map_err(|e| CliError::BadXpub {
        i,
        why: format!("base58check decode: {e}"),
    })?;
    if bytes.len() != XPUB_LEN {
        return Err(CliError::BadXpub {
            i,
            why: format!("expected 78 bytes, got {}", bytes.len()),
        });
    }
    let expected_version = match network {
        bitcoin::Network::Bitcoin => MAINNET_XPUB_VERSION,
        // BIP 32 testnet bytes (0x043587CF) cover all testnet flavors.
        bitcoin::Network::Testnet
        | bitcoin::Network::Testnet4
        | bitcoin::Network::Signet
        | bitcoin::Network::Regtest => TESTNET_XPUB_VERSION,
    };
    // The network the user passed, not the version family (F-674 item 4).
    let network_label = network_name(network);
    if bytes[0..4] != expected_version {
        // An xpub of the OTHER network is a network mismatch (exit 8, the
        // network rule); any other version (an xprv, garbage) is an invalid
        // key (exit 2). The message is the same either way.
        let other_network = [MAINNET_XPUB_VERSION, TESTNET_XPUB_VERSION]
            .iter()
            .any(|v| bytes[0..4] == *v);
        let why = format!(
            "expected {network_label} xpub version {:02X}{:02X}{:02X}{:02X}, got {:02X}{:02X}{:02X}{:02X}",
            expected_version[0],
            expected_version[1],
            expected_version[2],
            expected_version[3],
            bytes[0],
            bytes[1],
            bytes[2],
            bytes[3]
        );
        return Err(if other_network {
            // SPEC_network_rule_rest_v0_1, Amendment 8, H2: a key exported
            // for the other network also needs another `--network`.
            let rerun = if network == bitcoin::Network::Bitcoin {
                "This key is for a test network: if the wallet is too, rerun with --network \
                 testnet, --network signet or --network regtest."
            } else {
                "This key is for mainnet: if the wallet is too, rerun with --network mainnet."
            };
            CliError::Network(format!(
                "--key @{i}: {why}. {rerun} Otherwise, export the key again from the signer with the wallet's network chosen."
            ))
        } else {
            CliError::BadXpub { i, why }
        });
    }
    // DEPTH ADMISSION — both account-level depths, either context.
    //
    // OPERATOR STOPGAP 2026-08-19, widening a previous exact match (SingleSig
    // == 3, MultiSig == 4) that was wrong in BOTH directions:
    //
    //   TOO STRICT — BIP-87 (Complete, *Hierarchy for Deterministic Multisig
    //   Wallets*) publishes `wsh(sortedmulti(2,[xfpForA/87'/0'/0']XpubA/0/*,…))`,
    //   a DEPTH-3 xpub in multisig, which the old rule rejected outright.
    //   BIP-388's own vector uses a depth-5 xpub inside `sortedmulti_a`.
    //
    //   TOO LOOSE — depth 4 is not evidence of BIP-48. `44'/0'/0'/100'` passed,
    //   and so did `m/1/2/3/4`, so the rule failed at the very thing it existed
    //   to do while rejecting valid keys.
    //
    // The old rule's stated rationale was "Depth tracks BIP 388 expectation".
    // BIP-388 does not contain the word "depth"; neither does BIP-87. Full
    // working, with source quotations, in the constellation recon report
    // `mnemonic-engrave/design/agent-reports/recon-protocol-multisig-xpub-depth.md`.
    //
    // WHAT THIS STILL CATCHES: a master key (depth 0), and any leaf or
    // address-level key (depth ≥ 5) — the gross paste-the-wrong-xpub errors.
    // WHAT IT NO LONGER CATCHES, deliberately: an account key at the *other*
    // standard's depth, e.g. a BIP-84 depth-3 key handed to a multisig slot.
    // The invariant that would catch that without rejecting BIP-87 is
    // `depth == origin_path.len()`, which is NOT reachable here — `parse_key`
    // receives only `@i=XPUB` and never sees an origin. Reaching it means
    // plumbing origin through the CLI, which is a cycle, not a stopgap.
    //
    // Widening admission cannot move a wallet id or change an encoded md1
    // string: the payload below is `bytes[13..78]`, so depth never reaches it.
    // `depth_does_not_affect_the_encoded_payload` pins that.
    let depth = bytes[4];
    // Used for the error message only — the admitted set is the same either
    // way. Kept per-context so a rejection still names the convention the
    // operator was probably reaching for.
    let conventional = match ctx {
        ScriptCtx::SingleSig => 3, // BIP-44/49/84/86: m/purpose'/coin'/account'
        ScriptCtx::MultiSig => 4,  // BIP-48: m/48'/coin'/account'/script'
    };
    if !matches!(depth, 3 | 4) {
        return Err(CliError::BadXpub {
            i,
            why: format!(
                "expected an account-level xpub at depth 3 or 4 \
                 (this script context conventionally uses {conventional}), got {depth}"
            ),
        });
    }
    // M11 (cycle-9): reject an off-curve compressed pubkey at parse. The xpub
    // layout is version(4) ‖ depth(1) ‖ parent_fp(4) ‖ child(4) ‖ chaincode(32)
    // ‖ pubkey(33), so the compressed point is `bytes[45..78]`. A valid BIP-32
    // serialized xpub carries an on-curve point; a corrupt / all-zero point
    // previously slipped through intake and only failed later at derivation.
    bitcoin::secp256k1::PublicKey::from_slice(&bytes[45..78]).map_err(|e| CliError::BadXpub {
        i,
        why: format!("xpub public key is not a valid secp256k1 point: {e}"),
    })?;
    let child_number = u32::from_be_bytes([bytes[9], bytes[10], bytes[11], bytes[12]]);
    let mut payload = [0u8; 65];
    payload.copy_from_slice(&bytes[13..78]);
    Ok(ParsedKey {
        i,
        depth,
        child_number,
        parent_fingerprint: [bytes[5], bytes[6], bytes[7], bytes[8]],
        payload,
    })
}

/// One word that is a private key, whole or damaged: an extended private key
/// (`xprv`, `tprv` and the SLIP-132 kinds), or a WIF key.
fn private_key_word(w: &str) -> bool {
    const EXTENDED: [&str; 10] = [
        "xprv", "tprv", "yprv", "zprv", "uprv", "vprv", "Yprv", "Zprv", "Uprv", "Vprv",
    ];
    // A typing slip does not make the key public.
    if w.len() >= 100 && EXTENDED.iter().any(|p| w.starts_with(p)) {
        return true;
    }
    if !(50..=52).contains(&w.len()) && !(100..=113).contains(&w.len()) {
        return false;
    }
    match base58::decode_check(w) {
        // A private key stands behind one zero byte, a public one behind 02 or 03.
        Ok(b) if b.len() == XPUB_LEN => b[45] == 0 && b[46..].iter().any(|x| *x != 0),
        Ok(b) => {
            matches!(b.first(), Some(0x80 | 0xEF))
                && (b.len() == 33 || (b.len() == 34 && b[33] == 1))
        }
        Err(_) => false,
    }
}

/// Whether a private key stands anywhere in `text` (an argument, a descriptor).
pub(crate) fn holds_private_key(text: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .any(private_key_word)
}

/// What md says of it: never a word of the key itself. A command line gets the
/// history purge steps too (`argv_warn`).
pub(crate) const PRIVATE_KEY: &str = "this is a PRIVATE key (not shown), and md takes public keys \
     only. Whoever has seen it can spend with it. Give the public key that belongs to it, the \
     xpub or tpub that your wallet shows.";

/// Read the slot number: digits alone, as md prints it.
fn parse_index(s: &str) -> Result<u8, CliError> {
    let digits = s.strip_prefix('@').unwrap_or(s);
    let plain = digits.bytes().all(|b| b.is_ascii_digit())
        && (digits.len() == 1 || !digits.starts_with('0'));
    digits.parse::<u8>().ok().filter(|_| plain).ok_or_else(|| {
        CliError::Input(
            "--key index must be 0..255 (argument not shown: it may be secret)".to_string(),
        )
    })
}

/// One `--key` value as the slot-binding check compares it (FIX bh1119 md-slot-bindings R2): the
/// bracket fingerprint (`None` when bare), the bracket path (empty when bare) and the 65 payload bytes
/// md reads. Typed, never Debug text; `ParsedKey::depth` is not compared.
pub(crate) type SlotKeyValue = (u8, Option<[u8; 4]>, DerivationPath, [u8; 65]);

/// The slot-binding check (FIX bh1119 md-slot-bindings R1-R6): one `--key` and one `--fingerprint` per
/// slot. Walks the `--key` values in argument order, then the `--fingerprint` values; the first repeat
/// found refuses as an input refusal (`Input`, exit 2), whether the values differ or are equal. `{a}`/`{b}` are 1-based positions among the `--key` arguments.
pub(crate) fn refuse_repeated_slot_bindings(
    keys: &[SlotKeyValue],
    fps: &[ParsedFingerprint],
) -> Result<(), CliError> {
    let mut first_key: std::collections::BTreeMap<u8, usize> = std::collections::BTreeMap::new();
    for (pos, k) in keys.iter().enumerate() {
        match first_key.get(&k.0) {
            None => {
                first_key.insert(k.0, pos);
            }
            Some(&first) => {
                let (a, b) = (first + 1, pos + 1);
                return if keys[first] == *k {
                    Err(CliError::Input(format!(
                        "@{}: --key arguments {a} and {b} bind this slot to the same value; give each slot's --key once.",
                        k.0
                    )))
                } else {
                    Err(CliError::Input(format!(
                        "@{}: --key arguments {a} and {b} both bind this slot, with different values; a slot takes exactly one key, and md never picks one for you. Keep the --key @{}=... you mean and remove the other.",
                        k.0, k.0
                    )))
                };
            }
        }
    }
    let hex = |fp: [u8; 4]| crate::format::text::hex(&fp);
    let mut first_fp: std::collections::BTreeMap<u8, [u8; 4]> = std::collections::BTreeMap::new();
    for f in fps {
        match first_fp.get(&f.i) {
            None => {
                first_fp.insert(f.i, f.fp);
            }
            Some(&x) if x == f.fp => {
                return Err(CliError::Input(format!(
                    "@{}: --fingerprint {} is given more than once for this slot; give each slot's --fingerprint once.",
                    f.i,
                    hex(x)
                )));
            }
            Some(&x) => {
                return Err(CliError::Input(format!(
                    "@{}: --fingerprint {} and --fingerprint {} both bind this slot; a slot takes exactly one master fingerprint, and md never picks one for you. Keep the one you mean and remove the other.",
                    f.i,
                    hex(x),
                    hex(f.fp)
                )));
            }
        }
    }
    Ok(())
}

/// [`refuse_repeated_slot_bindings`] for the bare-`parse_key` commands (`encode`, `verify`).
pub(crate) fn refuse_repeated_bare_slot_bindings(
    keys: &[ParsedKey],
    fps: &[ParsedFingerprint],
) -> Result<(), CliError> {
    let v: Vec<SlotKeyValue> = keys
        .iter()
        .map(|k| (k.i, None, DerivationPath::default(), k.payload))
        .collect();
    refuse_repeated_slot_bindings(&v, fps)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Real xpub at depth 4 (m/48'/0'/0'/2') from the abandon-mnemonic, mainnet.
    const XPUB_DEPTH4: &str = "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";

    #[test]
    fn rejects_no_equals() {
        let err =
            parse_key("@0xpub6...", ScriptCtx::MultiSig, bitcoin::Network::Bitcoin).unwrap_err();
        assert!(matches!(err, CliError::Input(_)));
    }

    #[test]
    fn rejects_bad_index() {
        let err = parse_key(
            format!("@notnum={XPUB_DEPTH4}").as_str(),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap_err();
        assert!(matches!(err, CliError::Input(_)));
    }

    #[test]
    fn rejects_bad_checksum() {
        let err = parse_key("@0=xpubBADCHECKSUMxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx", ScriptCtx::MultiSig, bitcoin::Network::Bitcoin).unwrap_err();
        assert!(
            matches!(err, CliError::BadXpub { i: 0, .. }),
            "got: {err:?}"
        );
    }

    #[test]
    fn accepts_valid_depth4_xpub() {
        let parsed = parse_key(
            format!("@2={XPUB_DEPTH4}").as_str(),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap();
        assert_eq!(parsed.i, 2);
        assert_eq!(parsed.payload.len(), 65);
    }

    /// Re-stamp an xpub's depth byte, keeping base58check valid.
    ///
    /// Depth is byte 4 of the 78-byte payload; chaincode and the on-curve
    /// pubkey are untouched, so this isolates the depth check from every other
    /// gate in `parse_key` and lets a test reach depths no fixture provides.
    fn with_depth(xpub: &str, depth: u8) -> String {
        let mut bytes = base58::decode_check(xpub).expect("fixture must decode");
        bytes[4] = depth;
        base58::encode_check(&bytes)
    }

    /// WAS `rejects_depth4_xpub_in_singlesig_context`, inverted deliberately by
    /// the 2026-08-19 stopgap. A depth-4 key in a single-sig context is no
    /// longer an error — see the admission comment in `parse_key`.
    #[test]
    fn accepts_depth4_xpub_in_singlesig_context() {
        let p = parse_key(
            format!("@0={XPUB_DEPTH4}").as_str(),
            ScriptCtx::SingleSig,
            bitcoin::Network::Bitcoin,
        )
        .expect("depth 4 is admitted in either context since the stopgap");
        assert_eq!(p.i, 0);
    }

    /// The BIP-87 case the old rule rejected: a depth-3 account key used for
    /// multisig. This is the whole reason the rule was widened.
    #[test]
    fn accepts_depth3_xpub_in_multisig_context() {
        let p = parse_key(
            format!("@0={ABANDON_TPUB_DEPTH3_BIP84}").as_str(),
            ScriptCtx::MultiSig,
            bitcoin::Network::Testnet,
        )
        .expect("BIP-87 multisig accounts are depth 3 and must be admitted");
        assert_eq!(p.i, 0);
    }

    /// Both admitted depths, both contexts — the full 2×2, so a regression that
    /// re-narrows either arm fails here rather than in a journey.
    #[test]
    fn accepts_both_account_depths_in_both_contexts() {
        for ctx in [ScriptCtx::SingleSig, ScriptCtx::MultiSig] {
            for d in [3u8, 4] {
                parse_key(
                    format!("@0={}", with_depth(XPUB_DEPTH4, d)).as_str(),
                    ctx,
                    bitcoin::Network::Bitcoin,
                )
                .unwrap_or_else(|e| panic!("ctx {ctx:?} depth {d} must be admitted: {e:?}"));
            }
        }
    }

    /// The stopgap is a WIDENING, not a removal. A master key and any
    /// leaf/address-level key are still refused — those are the gross
    /// paste-the-wrong-xpub errors the check exists for.
    #[test]
    fn still_rejects_depths_outside_3_and_4() {
        for d in [0u8, 1, 2, 5, 6, 255] {
            let err = parse_key(
                format!("@0={}", with_depth(XPUB_DEPTH4, d)).as_str(),
                ScriptCtx::MultiSig,
                bitcoin::Network::Bitcoin,
            )
            .unwrap_err();
            let msg = format!("{err:?}");
            assert!(msg.contains("depth 3 or 4"), "depth {d} gave: {msg}");
            assert!(msg.contains(&format!("got {d}")), "depth {d} gave: {msg}");
        }
    }

    /// THE SAFETY PROPERTY that makes this a stopgap rather than a wire change.
    ///
    /// `payload` is `bytes[13..78]` — chaincode ‖ pubkey — so depth, parent
    /// fingerprint and child number never reach it. Admitting more keys
    /// therefore cannot move a wallet id, change an encoded md1 string, or
    /// alter a wallet tie: the same xpub yields the same 65 bytes whatever
    /// its depth byte says.
    #[test]
    fn depth_does_not_affect_the_encoded_payload() {
        let d3 = parse_key(
            format!("@0={}", with_depth(XPUB_DEPTH4, 3)).as_str(),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap();
        let d4 = parse_key(
            format!("@0={}", with_depth(XPUB_DEPTH4, 4)).as_str(),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap();
        assert_eq!(
            d3.payload, d4.payload,
            "depth must not reach the payload; if this fails the stopgap is a wire change"
        );
    }

    /// Abandon-mnemonic tpub at m/84'/1'/0' (BIP 84 testnet account, depth 3).
    pub(crate) const ABANDON_TPUB_DEPTH3_BIP84: &str = "tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M";
    /// Abandon-mnemonic tpub at m/48'/1'/0'/2' (BIP 48 testnet account, depth 4).
    ///
    /// Was `#[allow(dead_code)]`, "reserved for a future wsh-multi testnet test
    /// fixture (currently unused)". The 2026-08-19 depth stopgap is that test:
    /// `accepts_real_bip48_depth4_tpub_in_multisig` below reads it, so the lint
    /// suppression is no longer needed and has been removed rather than left to
    /// hide a genuinely unused fixture later.
    pub(crate) const ABANDON_TPUB_DEPTH4_BIP48: &str = "tpubDFH9dgzveyD8zTbPUFuLrGmCydNvxehyNdUXKJAQN8x4aZ4j6UZqGfnqFrD4NqyaTVGKbvEW54tsvPTK2UoSbCC1PJY8iCNiwTL3RWZEheQ";

    /// A REAL BIP-48 depth-4 testnet account key, not a depth-restamped one —
    /// so the 2×2 above is backed by at least one genuine fixture per depth.
    #[test]
    fn accepts_real_bip48_depth4_tpub_in_multisig() {
        let p = parse_key(
            format!("@0={ABANDON_TPUB_DEPTH4_BIP48}").as_str(),
            ScriptCtx::MultiSig,
            bitcoin::Network::Testnet,
        )
        .expect("a real BIP-48 depth-4 account key must be admitted");
        assert_eq!(p.i, 0);
        assert_eq!(p.payload.len(), 65);
    }

    #[test]
    fn strips_optional_at_prefix() {
        // Both forms accepted.
        let a = parse_key(
            format!("@1={XPUB_DEPTH4}").as_str(),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap();
        let b = parse_key(
            format!("1={XPUB_DEPTH4}").as_str(),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap();
        assert_eq!(a.i, b.i);
        assert_eq!(a.payload, b.payload);
    }

    // ─── Network-routing tests (Phase 1) ──────────────────────────────────

    #[test]
    fn accepts_tpub_under_testnet() {
        let p = parse_key(
            format!("@0={ABANDON_TPUB_DEPTH3_BIP84}").as_str(),
            ScriptCtx::SingleSig,
            bitcoin::Network::Testnet,
        )
        .unwrap();
        assert_eq!(p.i, 0);
        assert_eq!(p.payload.len(), 65);
    }

    #[test]
    fn accepts_tpub_under_signet() {
        // Signet uses the same testnet version bytes per BIP 32.
        let p = parse_key(
            format!("@0={ABANDON_TPUB_DEPTH3_BIP84}").as_str(),
            ScriptCtx::SingleSig,
            bitcoin::Network::Signet,
        )
        .unwrap();
        assert_eq!(p.i, 0);
    }

    #[test]
    fn accepts_tpub_under_regtest() {
        let p = parse_key(
            format!("@0={ABANDON_TPUB_DEPTH3_BIP84}").as_str(),
            ScriptCtx::SingleSig,
            bitcoin::Network::Regtest,
        )
        .unwrap();
        assert_eq!(p.i, 0);
    }

    #[test]
    fn rejects_xpub_under_testnet() {
        let err = parse_key(
            format!("@0={XPUB_DEPTH4}").as_str(),
            ScriptCtx::MultiSig,
            bitcoin::Network::Testnet,
        )
        .unwrap_err();
        let msg = format!("{err:?}");
        assert!(msg.contains("expected testnet"), "got: {msg}");
    }

    /// F-674 item 4: the version error names the network the user passed.
    /// Under regtest and signet it said "expected testnet xpub version".
    /// Mutation: label every test network "testnet" again -> red.
    #[test]
    fn rejects_xpub_naming_the_network_passed() {
        for (network, name) in [
            (bitcoin::Network::Signet, "signet"),
            (bitcoin::Network::Regtest, "regtest"),
        ] {
            let err = parse_key(
                format!("@0={XPUB_DEPTH4}").as_str(),
                ScriptCtx::MultiSig,
                network,
            )
            .unwrap_err();
            assert_eq!(
                err.to_string(),
                format!(
                    "--key @0: expected {name} xpub version 043587CF, got 0488B21E. This key is for \
                     mainnet: if the wallet is too, rerun with --network mainnet. Otherwise, export the key again from the signer with the wallet's network chosen."
                )
            );
        }
    }

    /// A version of neither network (here BIP-49's `ypub`) is an invalid key:
    /// no sentence about the network follows.
    #[test]
    fn other_version_names_no_network() {
        let mut bytes = base58::decode_check(XPUB_DEPTH4).unwrap();
        bytes[0..4].copy_from_slice(&[0x04, 0x9D, 0x7C, 0xB2]);
        let ypub = base58::encode_check(&bytes);
        let err = parse_key(
            &format!("@0={ypub}"),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap_err();
        assert!(matches!(err, CliError::BadXpub { .. }), "got: {err:?}");
        assert!(!err.to_string().contains("--network"), "got: {err}");
    }

    #[test]
    fn rejects_tpub_under_mainnet() {
        let err = parse_key(
            format!("@0={ABANDON_TPUB_DEPTH3_BIP84}").as_str(),
            ScriptCtx::SingleSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap_err();
        let msg = format!("{err:?}");
        assert!(msg.contains("expected mainnet"), "got: {msg}");
    }

    // ─── M11 (cycle-9): off-curve xpub point check at parse ───────────────
    // `parse_key` validates base58check / length / version / depth but never
    // checked that the embedded compressed pubkey (`bytes[45..78]`) is a valid
    // secp256k1 point. An off-curve / all-zero pubkey passed intake and only
    // failed later at derive_address. Fix: reject at parse with `BadXpub`.

    /// Re-encode a real xpub with its compressed-pubkey bytes (`bytes[45..78]`)
    /// replaced by `new_key`, preserving version / depth / chaincode so ONLY
    /// the point check can reject it.
    fn xpub_with_pubkey(xpub_str: &str, new_key: [u8; 33]) -> String {
        let mut bytes = base58::decode_check(xpub_str).unwrap();
        assert_eq!(bytes.len(), XPUB_LEN);
        bytes[45..78].copy_from_slice(&new_key);
        base58::encode_check(&bytes)
    }

    #[test]
    fn rejects_off_curve_all_zero_pubkey() {
        // 0x02 || 32 zero bytes — well-formed compressed encoding, but the
        // x-coordinate 0 is NOT on secp256k1, so it must reject at parse.
        let mut bad = [0u8; 33];
        bad[0] = 0x02;
        let bad_xpub = xpub_with_pubkey(XPUB_DEPTH4, bad);
        let err = parse_key(
            format!("@2={bad_xpub}").as_str(),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap_err();
        assert!(
            matches!(err, CliError::BadXpub { i: 2, .. }),
            "got: {err:?}"
        );
        let msg = format!("{err}");
        assert!(
            msg.contains("secp256k1 point"),
            "error must name the point check; got: {msg}"
        );
    }

    #[test]
    fn accepts_real_depth4_xpub_point_check_positive_control() {
        // The real fixture's pubkey IS on-curve → still parses after the check.
        let p = parse_key(
            format!("@2={XPUB_DEPTH4}").as_str(),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap();
        assert_eq!(p.i, 2);
    }

    #[test]
    fn accepts_real_depth3_tpub_point_check_positive_control() {
        // A real depth-3 BIP-84 tpub (on-curve) still parses.
        let p = parse_key(
            format!("@0={ABANDON_TPUB_DEPTH3_BIP84}").as_str(),
            ScriptCtx::SingleSig,
            bitcoin::Network::Testnet,
        )
        .unwrap();
        assert_eq!(p.i, 0);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedFingerprint {
    pub i: u8,
    pub fp: [u8; 4],
}

pub fn parse_fingerprint(arg: &str) -> Result<ParsedFingerprint, CliError> {
    let (i_str, hex_str) = arg.split_once('=').ok_or_else(|| {
        CliError::Input(
            "--fingerprint expects @i=HEX (argument not shown: it may be secret)".to_string(),
        )
    })?;
    let i = parse_index(i_str).map_err(|_| {
        CliError::Input(
            "--fingerprint index must be 0..255 (argument not shown: it may be secret)".to_string(),
        )
    })?;
    let hex = hex_str.strip_prefix("0x").unwrap_or(hex_str);
    if hex.len() != 8 {
        return Err(CliError::BadFingerprint {
            i,
            why: format!("expected 8 hex chars (4 bytes), got {}", hex.len()),
        });
    }
    let mut fp = [0u8; 4];
    for (n, chunk) in hex.as_bytes().chunks(2).enumerate() {
        let s = std::str::from_utf8(chunk).map_err(|_| CliError::BadFingerprint {
            i,
            why: "non-utf8 hex".into(),
        })?;
        if !chunk.iter().all(u8::is_ascii_hexdigit) {
            return Err(CliError::BadFingerprint {
                i,
                why: format!("invalid hex byte: {s}"),
            });
        }
        fp[n] = u8::from_str_radix(s, 16).map_err(|_| CliError::BadFingerprint {
            i,
            why: format!("invalid hex byte: {s}"),
        })?;
    }
    Ok(ParsedFingerprint { i, fp })
}

#[cfg(test)]
mod fp_tests {
    use super::*;

    #[test]
    fn accepts_8_hex_chars() {
        let p = parse_fingerprint("@0=deadbeef").unwrap();
        assert_eq!(p.i, 0);
        assert_eq!(p.fp, [0xDE, 0xAD, 0xBE, 0xEF]);
    }

    #[test]
    fn accepts_0x_prefix() {
        let p = parse_fingerprint("@1=0xCAFEBABE").unwrap();
        assert_eq!(p.fp, [0xCA, 0xFE, 0xBA, 0xBE]);
    }

    #[test]
    fn rejects_wrong_length() {
        let err = parse_fingerprint("@0=dead").unwrap_err();
        assert!(matches!(err, CliError::BadFingerprint { i: 0, .. }));
    }

    #[test]
    fn rejects_non_hex() {
        let err = parse_fingerprint("@0=zzzzzzzz").unwrap_err();
        assert!(matches!(err, CliError::BadFingerprint { i: 0, .. }));
    }
}

// ─── Origin-notated `--key` value: `@i=[fp/path]xpub` (C0, P1) ────────────
//
// BIP-380 origin notation, mk's own file format. C0 lands the PARSER only —
// this type and function exist standalone; wiring them into `--key` flag
// handling on `descriptor`/`address`, with the P1 precedence rules
// (paths: inline template origin, else shared `--path`, else refuse;
// fingerprints: `--fingerprint` or this form, agreement required), is C1.
// Today's CLI behaviour is unchanged — nothing outside this module calls
// `parse_key_with_origin` yet.

/// Parsed representation of an origin-notated `--key` value.
///
/// C1 wires this into `descriptor`/`--key` and `address`/`--key` handling
/// (`crates/md-cli/src/cmd/build.rs::build_descriptor`) — no longer
/// `#[allow(dead_code)]` once C1 reaches it from `main`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginNotatedKey {
    pub i: u8,
    /// `None` when the value carries no bracketed origin at all — a bare
    /// `@i=XPUB`, the same syntax [`parse_key`] accepts.
    pub fingerprint: Option<[u8; 4]>,
    /// Empty (master) when the bracket carries a fingerprint but no path
    /// steps (`[deadbeef]xpub…`), or when there is no bracket at all.
    pub path: DerivationPath,
    pub key: ParsedKey,
}

/// Parse a `--key` value in EITHER form: the bare `@i=XPUB` [`parse_key`]
/// already accepts, or the origin-notated `@i=[fp/path]xpub` (BIP-380,
/// mk's own file format — SPEC P1).
///
/// A malformed origin bracket draws a NAMED [`CliError::BadOrigin`]
/// refusal — never the bare "base58check decode" error `parse_key` would
/// give if the whole `[fp/path]xpub` string were fed to it as a bare xpub
/// (the measured motivation refusal 3,
/// `design/SPEC_wallet_form_converter.md` "Motivation, measured").
///
/// Path hardening accepts BOTH `'` and `h` spellings — inherited from
/// `bitcoin::bip32::ChildNumber::from_str`, the same mechanism `--path`'s
/// literal-path fallback (`parse::path::parse_path`) already relies on, so
/// this parser follows the file's existing precedent rather than adding a
/// second, narrower path grammar.
pub fn parse_key_with_origin(
    arg: &str,
    ctx: ScriptCtx,
    network: bitcoin::Network,
) -> Result<OriginNotatedKey, CliError> {
    let (i_str, value) = arg.split_once('=').ok_or_else(|| {
        CliError::Input(
            "--key expects @i=XPUB or @i=[fp/path]XPUB (argument not shown: it may be secret)"
                .to_string(),
        )
    })?;
    let i = parse_index(i_str)?;

    let Some(rest) = value.strip_prefix('[') else {
        // No bracket: delegate to parse_key for the exact same
        // decode/version/depth/point checks, rather than duplicating them.
        let key = parse_key(arg, ctx, network)?;
        return Ok(OriginNotatedKey {
            i,
            fingerprint: None,
            path: DerivationPath::default(),
            key,
        });
    };

    let Some(close) = rest.find(']') else {
        return Err(CliError::BadOrigin {
            i,
            why: "the `[` origin is missing its closing `]`".to_string(),
        });
    };
    let origin = &rest[..close];
    let xpub_str = &rest[close + 1..];

    let (fp_str, path_str) = origin.split_once('/').unwrap_or((origin, ""));

    if fp_str.len() != 8 || !fp_str.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(CliError::BadOrigin {
            i,
            why: "fingerprint must be 8 hex chars".to_string(),
        });
    }
    let mut fp = [0u8; 4];
    for (n, chunk) in fp_str.as_bytes().chunks(2).enumerate() {
        // UTF-8 and hex-digit-ness are guaranteed by the check just above.
        let s = std::str::from_utf8(chunk).expect("hexdigit-checked ASCII");
        fp[n] = u8::from_str_radix(s, 16).expect("hexdigit-checked byte");
    }

    let path = if path_str.is_empty() {
        // A bare trailing slash right after the fingerprint (`[deadbeef/]`)
        // is a malformed EMPTY path, distinct from no slash at all
        // (`[deadbeef]`, a valid fingerprint-only origin) — `DerivationPath
        // ::from_str("")` would silently accept both, so this refuses the
        // former by name before reaching it.
        if origin.contains('/') {
            return Err(CliError::BadOrigin {
                i,
                why: format!("path is empty after `/`: [{origin}]"),
            });
        }
        DerivationPath::default()
    } else {
        DerivationPath::from_str(path_str).map_err(|e| CliError::BadOrigin {
            i,
            why: match e {
                bitcoin::bip32::Error::InvalidChildNumber(_) => {
                    "path could not be parsed: child number must be below 2147483648".into()
                }
                _ => format!("path could not be parsed: {e}"),
            },
        })?
    };

    if xpub_str.is_empty() {
        return Err(CliError::BadOrigin {
            i,
            why: format!("`[{origin}]` has no xpub after it"),
        });
    }

    let key = parse_key(&format!("@{i}={xpub_str}"), ctx, network)?;

    Ok(OriginNotatedKey {
        i,
        fingerprint: Some(fp),
        path,
        key,
    })
}

#[cfg(test)]
mod origin_tests {
    use super::*;

    // Real xpub at depth 4 (m/48'/0'/0'/2') from the abandon-mnemonic,
    // mainnet — same fixture `tests` (above) uses.
    const XPUB_DEPTH4: &str = "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";

    #[test]
    fn invalid_origin_child_stays_private() {
        let e = parse_key_with_origin(
            "@0=[deadbeef/2147483649]invalid",
            ScriptCtx::MultiSig,
            bitcoin::Network::Signet,
        )
        .unwrap_err();
        assert!(matches!(e, CliError::BadOrigin { .. }));
        assert!(!e.to_string().contains("2147483649"));
    }

    // ─── Accepted forms ─────────────────────────────────────────────────

    #[test]
    fn accepts_fingerprint_and_path() {
        let p = parse_key_with_origin(
            &format!("@0=[deadbeef/48'/0'/0'/2']{XPUB_DEPTH4}"),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap();
        assert_eq!(p.i, 0);
        assert_eq!(p.fingerprint, Some([0xDE, 0xAD, 0xBE, 0xEF]));
        assert_eq!(p.path.to_string(), "48'/0'/0'/2'");
        assert_eq!(p.key.payload.len(), 65);
    }

    #[test]
    fn accepts_hardened_apostrophe_form() {
        let p = parse_key_with_origin(
            &format!("@0=[deadbeef/48'/0'/0'/2']{XPUB_DEPTH4}"),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap();
        assert_eq!(p.path.to_string(), "48'/0'/0'/2'");
    }

    #[test]
    fn accepts_hardened_h_form() {
        let p = parse_key_with_origin(
            &format!("@0=[deadbeef/48h/0h/0h/2h]{XPUB_DEPTH4}"),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap();
        // DerivationPath's Display always renders `'`, regardless of the
        // input spelling — both spellings parse to the SAME path.
        assert_eq!(p.path.to_string(), "48'/0'/0'/2'");
    }

    #[test]
    fn accepts_fingerprint_only_no_path() {
        let p = parse_key_with_origin(
            &format!("@0=[deadbeef]{XPUB_DEPTH4}"),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap();
        assert_eq!(p.fingerprint, Some([0xDE, 0xAD, 0xBE, 0xEF]));
        assert!(p.path.as_ref().is_empty());
    }

    #[test]
    fn accepts_bare_xpub_no_origin() {
        // Same syntax parse_key accepts — fingerprint/path both absent.
        let p = parse_key_with_origin(
            &format!("@0={XPUB_DEPTH4}"),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap();
        assert_eq!(p.fingerprint, None);
        assert!(p.path.as_ref().is_empty());
    }

    // ─── V-KEYORIG-BAD: malformed origin notation (C0's named row) ────────
    //
    // Test names carry `v_keyorig_bad` so the phase gate's row-scoped run
    // (`cargo nextest run --locked -E 'test(v_keyorig_bad)'`) finds them.
    // Every one asserts a NAMED CliError::BadOrigin, and that the message
    // does NOT contain "base58check decode" — today's bare error the
    // motivation refusal 3 measured against this exact class of input.

    #[test]
    fn v_keyorig_bad_fingerprint_hex() {
        let err = parse_key_with_origin(
            &format!("@0=[zzzzzzzz/48'/0'/0'/2']{XPUB_DEPTH4}"),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap_err();
        assert!(
            matches!(err, CliError::BadOrigin { i: 0, .. }),
            "got: {err:?}"
        );
        let msg = format!("{err}");
        assert!(msg.contains("origin notation"), "got: {msg}");
        assert!(!msg.contains("base58check decode"), "got: {msg}");
    }

    #[test]
    fn v_keyorig_bad_unclosed_bracket() {
        let err = parse_key_with_origin(
            &format!("@0=[deadbeef/48'/0'/0'/2'{XPUB_DEPTH4}"),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap_err();
        assert!(
            matches!(err, CliError::BadOrigin { i: 0, .. }),
            "got: {err:?}"
        );
        let msg = format!("{err}");
        assert!(msg.contains("origin notation"), "got: {msg}");
        assert!(msg.contains("closing"), "got: {msg}");
        assert!(!msg.contains("base58check decode"), "got: {msg}");
    }

    #[test]
    fn v_keyorig_bad_empty_path() {
        let err = parse_key_with_origin(
            &format!("@0=[deadbeef/]{XPUB_DEPTH4}"),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap_err();
        assert!(
            matches!(err, CliError::BadOrigin { i: 0, .. }),
            "got: {err:?}"
        );
        let msg = format!("{err}");
        assert!(msg.contains("origin notation"), "got: {msg}");
        assert!(msg.contains("empty"), "got: {msg}");
        assert!(!msg.contains("base58check decode"), "got: {msg}");
    }

    // ─── Other error paths (defensive coverage, not V-KEYORIG-BAD rows) ───

    #[test]
    fn rejects_no_xpub_after_bracket() {
        let err = parse_key_with_origin(
            "@0=[deadbeef/48'/0'/0'/2']",
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap_err();
        assert!(
            matches!(err, CliError::BadOrigin { i: 0, .. }),
            "got: {err:?}"
        );
    }

    #[test]
    fn rejects_malformed_path_steps() {
        let err = parse_key_with_origin(
            &format!("@0=[deadbeef/not-a-path]{XPUB_DEPTH4}"),
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap_err();
        assert!(
            matches!(err, CliError::BadOrigin { i: 0, .. }),
            "got: {err:?}"
        );
    }

    #[test]
    fn bad_xpub_inside_origin_still_reaches_parse_key() {
        // The origin bracket is well-formed; the xpub half is garbage. This
        // should fall through to parse_key's own BadXpub, NOT BadOrigin --
        // the origin-notation refusal is scoped to the bracket, not the key.
        let err = parse_key_with_origin(
            "@0=[deadbeef/48'/0'/0'/2']not-an-xpub",
            ScriptCtx::MultiSig,
            bitcoin::Network::Bitcoin,
        )
        .unwrap_err();
        assert!(
            matches!(err, CliError::BadXpub { i: 0, .. }),
            "got: {err:?}"
        );
    }
}
