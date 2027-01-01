//! `md decompose` — the D row: a concrete descriptor becomes an ENTRANCE.
//!
//! SPEC `design/SPEC_wallet_form_converter.md`, "P3 — the concrete descriptor
//! becomes an entrance"; plan §3 C3. Parsing is UNGATED: only `compile` needs
//! `miniscript/compiler`, and `miniscript` itself is an unconditional
//! dependency (SPEC P3, r1 I4).
//!
//! What comes out:
//!
//! * the KEYLESS BIP-388 template, in md's admitted surface and `'` spelling;
//! * one origin-notated key line per slot — a valid `mk encode --keys` file;
//! * the per-slot `--fingerprint` flags;
//! * the canonicalised concrete descriptor, checksum recomputed;
//! * `--emit commands`, the two mint routes as runnable command lines.
//!
//! Every refusal below is named in SPEC P3 and pinned by a roster row
//! (`tests/cmd_decompose.rs`, `tests/cmd_decompose_roundtrip.rs`). The
//! diagnostics say "forbidden by BIP 388" and "UNSUPPORTED", NEVER "invalid":
//! a repeated-key descriptor is well-formed script and this is a POLICY
//! refusal of a BIP-forbidden shape (operator ruling 2026-08-30).

pub mod prove;
pub mod walk;

use crate::error::CliError;
use bitcoin::Network;
use bitcoin::bip32::ChildNumber;
use miniscript::descriptor::{Descriptor, DescriptorPublicKey};
use std::collections::BTreeMap;
use std::str::FromStr;
use walk::Occurrence;

/// Everything a decomposition can emit, computed once.
#[derive(Debug)]
pub struct Decomposition {
    /// The keyless BIP-388 template. No checksum — see `walk::build_template`.
    pub template: String,
    /// The canonicalised concrete descriptor with a RECOMPUTED checksum
    /// (SPEC "Canonicalisation").
    pub descriptor: String,
    /// Slots in template order; `occurrences[i]` is `@i`.
    pub occurrences: Vec<Occurrence>,
    /// Advisories for stderr. stdout stays the machine contract.
    pub notes: Vec<String>,
    /// `Some(message)` when the 2.0 template check failed: the template read
    /// back with md's own lexer does not say what the input says (a use-site
    /// an md1 card cannot hold), so no emission may print it. The message is
    /// the `CliError::Decompose` text of the refusal.
    pub template_refusal: Option<String>,
}

impl Decomposition {
    /// The slots with no origin in the input — excluded from the mk-mintable
    /// set (SPEC P3 "Origin-less keys").
    pub fn origin_less(&self) -> Vec<usize> {
        self.occurrences
            .iter()
            .enumerate()
            .filter(|(_, o)| o.origin.is_none())
            .map(|(i, _)| i)
            .collect()
    }

    /// `--fingerprint @i=hex` for every slot that states one.
    pub fn fingerprint_flags(&self) -> Vec<String> {
        self.occurrences
            .iter()
            .enumerate()
            .filter_map(|(i, o)| o.fingerprint().map(|f| format!("--fingerprint @{i}={f}")))
            .collect()
    }
}

// ─── input boundary (SPEC P3 "Input boundary", r1 I6) ───────────────────────

/// Does this input look like JSON rather than a descriptor?
///
/// A descriptor's first character is always a fragment or wrapper name — never
/// `{` or `[`. (A KEY expression may begin with `[`, but a whole descriptor
/// never is one: `Descriptor::Bare` still wraps a miniscript.) So the test is
/// exact rather than heuristic, which is what keeps this refusal off the
/// checksum path.
fn looks_like_json(s: &str) -> bool {
    matches!(s.trim().chars().next(), Some('{') | Some('['))
}

fn json_refusal() -> CliError {
    CliError::Decompose(
        "this input is JSON, not a descriptor. If it came from Bitcoin Core, \
         `listdescriptors` wraps each descriptor in an object — extract the string in \
         the \"desc\" field of the entry you want and pass THAT:\n    \
         md decompose 'wsh(sortedmulti(2,[…]xpub…/<0;1>/*,…))'\n\
         Core also emits receive and change as separate entries; combine them into one \
         multipath descriptor (`/<0;1>/*` in place of `/0/*` and `/1/*`) first. \
         Extraction is deliberately left to you or a front-end — md does not parse \
         wallet-manager JSON."
            .into(),
    )
}

fn pair_refusal(n: usize) -> CliError {
    CliError::Decompose(format!(
        "decompose takes ONE descriptor and {n} were supplied. Bitcoin Core and several \
         coordinators export a wallet as SEPARATE receive and change descriptors; if that \
         is what these are, combine them into ONE multipath descriptor before decomposing \
         — write `/<0;1>/*` where the receive descriptor has `/0/*` and the change \
         descriptor has `/1/*` — and pass that single string. md will not guess which two \
         descriptors belong to one wallet, because guessing wrong seats a change key on a \
         receive slot."
    ))
}

/// Resolve the raw input channel to exactly one descriptor string.
///
/// The JSON test runs FIRST so a multi-line JSON blob is not reported as a
/// descriptor PAIR, and neither is reported as a checksum problem — the
/// F-420 class SPEC P3 names.
pub fn resolve_input(raw: &[String]) -> Result<String, CliError> {
    // Bound work before JSON detection, checksum and descriptor parsing.
    if raw.iter().any(|s| s.len() > 65536) {
        return Err(CliError::Input(
            "decompose: descriptor exceeds 65536 bytes".into(),
        ));
    }
    if raw.iter().any(|s| looks_like_json(s)) {
        return Err(json_refusal());
    }
    match raw.len() {
        0 => Err(CliError::Usage(
            "decompose: DESCRIPTOR required (on argv or via --in FILE)".into(),
        )),
        1 => Ok(raw[0].trim().to_string()),
        n => Err(pair_refusal(n)),
    }
}

/// Shared line-processing for decompose's descriptor input: blank lines and
/// `#` comments are skipped; every remaining line is a descriptor. Used by
/// BOTH `--in FILE` and `-` (R7 — stdin), so a file holding a receive/change
/// PAIR and a PIPED receive/change PAIR draw the SAME pair guidance.
fn parse_descriptor_lines(buf: &str) -> Vec<String> {
    buf.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(String::from)
        .collect()
}

/// Read `--in FILE`: decompose's OWN input material is a descriptor (P3 §6b).
/// Blank lines and `#` comments are skipped; every remaining line is a
/// descriptor, so a file holding a receive/change PAIR reaches `resolve_input`
/// as two entries and draws the pair guidance.
pub fn read_descriptor_file(path: &std::path::Path) -> Result<Vec<String>, CliError> {
    if path == std::path::Path::new("-") {
        return read_descriptor_stdin();
    }
    let buf = crate::no_echo::read_path(path)
        .map_err(|e| CliError::read_failure(format_args!("the --in file"), &e))?;
    if looks_like_json(&buf) {
        return Err(json_refusal());
    }
    let out = parse_descriptor_lines(&buf);
    if out.is_empty() {
        return Err(CliError::Input(
            "the --in file holds no descriptor (it is empty, blank, or all comments). \
             An EMPTY file is what a FAILED upstream command leaves behind — check the \
             command that wrote it."
                .to_string(),
        ));
    }
    Ok(out)
}

/// **R7 — `-` on the positional or `--in -`, `≡ --in /dev/stdin`.** Same per-line
/// convention as `--in FILE` (blank/`#` skipped, receive/change PAIR draws
/// the same guidance) — sourced from stdin DIRECTLY rather than by opening a
/// literal `/dev/stdin` path, which the windows-latest CI leg (`ci.yml`'s
/// three-OS test matrix) does not have. Closes
/// `md-decompose-does-not-read-stdin`.
pub fn read_descriptor_stdin() -> Result<Vec<String>, CliError> {
    let buf = crate::no_echo::read_stdin("the descriptor", "--in")
        .map_err(|e| CliError::read_failure(format_args!("stdin read"), &e))?;
    if looks_like_json(&buf) {
        return Err(json_refusal());
    }
    let out = parse_descriptor_lines(&buf);
    if out.is_empty() {
        return Err(CliError::Input(
            "-: no descriptor on stdin (it is empty, blank, or all comments). An EMPTY \
             stream is what a FAILED upstream command leaves behind — check the command \
             that wrote it."
                .into(),
        ));
    }
    Ok(out)
}

// ─── parsing (SPEC P3: rust-miniscript, UNGATED) ────────────────────────────

/// Parse the descriptor, turning a checksum mismatch into a NAMED refusal.
///
/// SPEC P3 requires "a bare descriptor accepts with or without checksum" and
/// that a wrong one draws something better than the bare parser error. The
/// expected value is COMPUTED here with `miniscript`'s public checksum engine
/// rather than scraped out of the error text, so the message cannot drift with
/// upstream's wording.
///
/// **R6 — the checksum is verified against `s` AS WRITTEN, before anything
/// touches the text.** The `/**` desugar below changes the byte content a
/// BIP-380 checksum covers (`/**` and `/<0;1>/*` checksum differently — the
/// pathological wallet's two metadata forms already measure this), so
/// desugaring must run strictly AFTER the check above and the checksum-free
/// `body` is what gets desugared and parsed — never handing rust-miniscript
/// a checksum that was verified against text it will not see.
fn parse_descriptor(s: &str) -> Result<Descriptor<DescriptorPublicKey>, CliError> {
    if crate::parse::keys::holds_private_key(s) {
        return Err(CliError::Decompose(format!(
            "in this descriptor {}",
            crate::parse::keys::PRIVATE_KEY
        )));
    }
    let body: &str = if let Some((body, supplied)) = s.rsplit_once('#') {
        let mut eng = miniscript::descriptor::checksum::Engine::new();
        let expected = match eng.input(body) {
            Ok(()) => eng.checksum(),
            // A character outside BIP-380's INPUT_CHARSET: let the parser
            // below name it, since it is not a checksum problem.
            Err(_) => String::new(),
        };
        if !expected.is_empty() && supplied != expected {
            // The checksum that the altered text would have is not printed: with
            // it, the altered text passes.
            return Err(CliError::Decompose(
                "the descriptor's BIP-380 checksum does not match its text: something altered one \
                 or the other on the way. Copy the descriptor again from the wallet that made it. \
                 Do not take the `#…` off to get past this: a changed threshold, waiting time or \
                 path can be seen nowhere else, and it makes another wallet."
                    .into(),
            ));
        }
        body
    } else {
        s
    };
    // R6 — BIP-388's `/**` shorthand, desugared to `/<0;1>/*` so decompose
    // reads it identically to the explicit spelling
    // (`design/SPEC_mdcli_mini.md` R6; closes
    // `md-decompose-rejects-double-wildcard-input`).
    let desugared = crate::parse::template::desugar_double_wildcard_descriptor(body);
    Descriptor::<DescriptorPublicKey>::from_str(&desugared).map_err(|e| {
        CliError::Decompose(format!(
            "this is not a descriptor md can parse: {e}. decompose takes ONE concrete output \
             descriptor — real xpubs, with or without a `#checksum`, multipath (`<0;1>`) or \
             fixed-path — on the positional, via --in FILE, or piped in with `-`. A BIP-388 \
             TEMPLATE (with `@0`, `@1`, …) goes to `md encode`, not here."
        ))
    })
}

// ─── refusals over the collected keys ───────────────────────────────────────

/// **Key reuse — SPEC A3's two BIP-388 shapes, on the DECOMPOSE side.**
///
/// BIP 388's "Additional rules": the pairwise-distinctness rule (the public
/// keys obtained by deserializing elements of the key information vector
/// must be pairwise distinct) and the disjointness rule (two KEY expressions
/// on the SAME placeholder must have DISJOINT multipath sets). BIP 388 does
/// not number these paragraphs itself, so neither does this comment (review
/// r1 N1).
///
/// In a CONCRETE descriptor those separate cleanly. Two occurrences of one
/// extended key under DIFFERENT key expressions would become two entries of
/// the key information vector deserializing to the same key — the
/// pairwise-distinctness rule. Two occurrences of the SAME key expression
/// are one placeholder used twice — the disjointness rule, which is
/// satisfied only when the multipath sets are disjoint.
///
/// The third case is real and has no BIP violation in it: the same expression
/// twice with DISJOINT sets, which BIP 388 permits and md's own template
/// surface does not — `md descriptor`/`md encode` refuse `@0` at two use
/// sites outright, R-N1c
/// (`crate::parse::reuse::Finding::MultipathDisjoint`, review r1 I5
/// corrected the citation here after the classifier moved upstream of
/// `resolve_placeholders`, where the message this comment used to quote
/// lived). Emitting that template would hand the operator something md
/// itself refuses to ingest, so decompose refuses it too — naming md as the
/// limit, NOT the BIP, because there is no BIP violation to name.
///
/// Grouping is by the whole extended key serialisation. `sanity_check` does
/// NOT cover the pairwise-distinctness rule here: measured 2026-08-30, the same xpub under two
/// different origins returns `Ok(())` because the two `DescriptorPublicKey`
/// values differ. The check is md's own.
///
/// **F-636: the recognised Liana internal key, repeated.** When the repeated
/// key is the one `walk::liana_internal_key_match` just recognised
/// (`liana_internal_key`, compared by rendered text exactly as the caller's
/// `retain` does), the generic messages name the wrong thing -- the disjoint
/// one blames md's own template limit, which invites reproducing the wallet
/// in another tool. The real problem is that a provably-unspendable key sits
/// at a SPENDING leaf, which no implementation can ever satisfy. That group
/// gets its own message; every other repeated-key shape keeps its message.
/// The refusal SET is unchanged: every such group was already refused by one
/// of the branches below.
fn check_no_repeated_key(
    occ: &[Occurrence],
    liana_internal_key: Option<&str>,
) -> Result<(), CliError> {
    // One key is one key, whatever parent fingerprint its xpubs state.
    let mut groups: BTreeMap<_, Vec<usize>> = BTreeMap::new();
    for (n, o) in occ.iter().enumerate() {
        let key = (o.xpub.chain_code, o.xpub.public_key);
        groups.entry(key).or_default().push(n);
    }
    for idxs in groups.values() {
        if idxs.len() < 2 {
            continue;
        }
        let xpub = occ[idxs[0]].xpub.to_string();
        let short = format!("{}…{}", &xpub[..12], &xpub[xpub.len() - 8..]);

        if let Some(ik) = liana_internal_key {
            if idxs.iter().any(|i| occ[*i].display == ik) {
                let leaves: Vec<&str> = idxs
                    .iter()
                    .filter(|i| occ[**i].display != ik)
                    .map(|i| occ[*i].use_site.as_str())
                    .collect();
                let overlaps = idxs.iter().enumerate().any(|(a, i)| {
                    idxs.iter()
                        .skip(a + 1)
                        .any(|j| !occ[*i].paths.is_disjoint(&occ[*j].paths))
                });
                let bip = if overlaps {
                    " It also repeats one key expression at the same derivation paths, which BIP \
                     388 forbids outright."
                } else {
                    ""
                };
                return Err(CliError::Decompose(format!(
                    "this descriptor's taproot internal key {short} is Liana's provably \
                     unspendable internal key for this wallet (SPEC §2: the BIP-341 NUMS point, \
                     with a chain code derived from the leaf keys), and it is ALSO used as a key \
                     in a spending leaf (at {}). Nobody holds its private key, so that leaf can \
                     never be satisfied -- by md or by any other wallet.{bip} Refused: remove \
                     that leaf, or put a real cosigner's key in it.",
                    leaves.join(", ")
                )));
            }
        }
        let origin = &occ[idxs[0]].origin;

        if idxs.iter().any(|i| occ[*i].origin != *origin) {
            // The pairwise-distinctness rule — the key information vector's
            // elements must be pairwise distinct.
            let where_ = idxs
                .iter()
                .map(|i| format!("  {} at {}", occ[*i].label(), occ[*i].use_site))
                .collect::<Vec<_>>()
                .join("\n");
            return Err(CliError::Decompose(format!(
                "the same extended key is used at {} positions — {short}:\n{where_}\n\
                 BIP 388 requires that \"the public keys obtained by deserializing elements of \
                 the key information vector must be pairwise distinct\", and adds: \"Reusing \
                 pubkeys could be insecure in the context of wallet policies containing \
                 miniscript. Avoiding repeated public keys altogether avoids the problem at \
                 the source.\" This wallet is well-formed script and it is forbidden by BIP \
                 388 — UNSUPPORTED here, never invalid. Re-derive one distinct key per \
                 position and rebuild the descriptor.",
                idxs.len()
            )));
        }

        // One key expression, several occurrences: the disjointness rule.
        for (a, i) in idxs.iter().enumerate() {
            for j in idxs.iter().skip(a + 1) {
                let overlap: Vec<String> = occ[*i]
                    .paths
                    .intersection(&occ[*j].paths)
                    .cloned()
                    .collect();
                if !overlap.is_empty() {
                    return Err(CliError::Decompose(format!(
                        "the key expression `{}` appears at {} positions whose multipath sets are \
                         NOT DISJOINT — `{}` and `{}` share the derivation path(s) {}. BIP 388 \
                         requires two KEY expressions on the same placeholder to have disjoint \
                         multipath sets, and lists `sh(multi(1,@0/**,@0/**))` (\"Repeated keys \
                         with the same path expression\") among its invalid examples. Forbidden \
                         by BIP 388 — UNSUPPORTED here, never invalid.",
                        occ[*i].record,
                        idxs.len(),
                        occ[*i].use_site,
                        occ[*j].use_site,
                        overlap.join(", ")
                    )));
                }
            }
        }

        // Disjoint — BIP-legal, md-unsupported.
        let sets = idxs
            .iter()
            .map(|i| occ[*i].use_site.clone())
            .collect::<Vec<_>>()
            .join(" and ");
        return Err(CliError::Decompose(format!(
            "the key expression `{}` appears at {} positions with DISJOINT multipath sets \
             ({sets}). BIP 388 permits that shape — this is not a BIP violation — but md's \
             template surface is narrower: it refuses one placeholder at two use sites \
             outright (R-N1c), so decompose would be handing you a template md itself \
             cannot ingest. UNSUPPORTED here. {escape}",
            occ[idxs[0]].record,
            idxs.len(),
            escape = crate::parse::reuse::ESCAPE,
        )));
    }
    Ok(())
}

/// Two extended keys that give one public key at the same address: one was made
/// from the other, and their steps meet (`md_codec::same_key`). `md encode`
/// refuses that wallet, so no part of it is handed on for a new card.
fn check_no_key_made_from_another(occ: &[Occurrence]) -> Result<(), CliError> {
    for (n, a) in occ.iter().enumerate() {
        if let Some(b) = occ[n + 1..].iter().find(|b| a.seat.same_key_as(&b.seat)) {
            return Err(CliError::Decompose(format!(
                "two keys of this descriptor give the same public key at the same address:\n  \
                 {} at {}\n  {} at {}\none of them was made from the other, so whoever holds it \
                 holds two of the seats. UNSUPPORTED here, not a malformed input: use one key \
                 per position, none of them made from the key of another position.",
                a.label(),
                a.use_site_text(),
                b.label(),
                b.use_site_text(),
            )));
        }
    }
    Ok(())
}

/// **Depth consistency IN THE INPUT — SPEC P3 "Key emission is
/// round-trip-grade" (r1 C3).**
///
/// `mk`'s compact-73 key encoding drops `depth` and `child_number` from the
/// wire and RECONSTRUCTS both from the origin path, so an inconsistent record
/// would decode to a different-metadata xpub. `mk encode` therefore refuses it
/// at mint — measured 2026-08-30:
///
/// ```text
/// error: --keys record 1 ([73c5da0a/48'/0'/0']): xpub origin-path mismatch:
///   xpub depth 4 / child 2' vs origin_path depth 3 / last Some(Hardened { index: 0 })
/// ```
///
/// decompose refuses first, with mk's constraint named, rather than emitting a
/// key file that cannot be minted.
fn check_depth_consistency(occ: &[Occurrence]) -> Result<(), CliError> {
    for (i, o) in occ.iter().enumerate() {
        let Some((fp, path)) = &o.origin else {
            // No origin stated: nothing to be inconsistent WITH. Such a key is
            // excluded from the mintable set instead (SPEC P3 "Origin-less
            // keys"), which `--emit commands` refuses over.
            continue;
        };
        let comps: &[ChildNumber] = path.as_ref();
        let path_depth = comps.len();
        let xpub_depth = usize::from(o.xpub.depth);
        if xpub_depth != path_depth {
            return Err(CliError::Decompose(format!(
                "key @{i} is depth-inconsistent IN THE INPUT: the extended key states depth \
                 {xpub_depth}, but its origin path `[{fp}/{path}]` has {path_depth} component(s) \
                 — depth {path_depth}. An mk1 key card drops depth and child number from the \
                 wire and reconstructs BOTH from the origin path, so `mk encode --keys` refuses \
                 such a record outright (\"xpub origin-path mismatch: xpub depth {xpub_depth} \
                 … vs origin_path depth {path_depth} …\"). decompose will not emit a key line \
                 that could not be minted: correct the origin in the descriptor so it states \
                 the path this key was actually derived at."
            )));
        }
        if let Some(last) = comps.last() {
            if o.xpub.child_number != *last {
                return Err(CliError::Decompose(format!(
                    "key @{i} is depth-inconsistent IN THE INPUT: the extended key's child \
                     number is {}, but its origin path `[{fp}/{path}]` ends at {last}. An mk1 \
                     key card reconstructs the child number from the origin path, so \
                     `mk encode --keys` refuses such a record (\"xpub origin-path mismatch: \
                     xpub depth {} / child {} vs origin_path depth {path_depth} / last {last}\"). \
                     decompose will not emit a key line that could not be minted: correct the \
                     origin in the descriptor so it states the path this key was actually \
                     derived at.",
                    o.xpub.child_number, o.xpub.depth, o.xpub.child_number
                )));
            }
        }
    }
    Ok(())
}

/// Every key must belong to the network the caller declared. Without this,
/// decompose would happily print `md encode --key` commands md then refuses
/// ("expected mainnet xpub version …"), with nothing naming the reason.
fn check_network(occ: &[Occurrence], network: Network) -> Result<(), CliError> {
    let want = bitcoin::NetworkKind::from(network);
    for (i, o) in occ.iter().enumerate() {
        if o.xpub.network != want {
            // A tpub's version bytes are shared by testnet, signet and
            // regtest, so the key cannot say which one: offer all three.
            let (have, flag) = match o.xpub.network {
                bitcoin::NetworkKind::Main => ("mainnet", "`--network mainnet`"),
                bitcoin::NetworkKind::Test => (
                    "testnet",
                    "`--network testnet`, `--network signet` or `--network regtest`, \
                     whichever the key is for",
                ),
            };
            // Name the network the user PASSED, not `want`: NetworkKind::Test
            // is testnet, signet and regtest alike (F-674 item 4).
            return Err(CliError::Network(format!(
                "decompose: key @{i} is a {have} extended key, but --network says {}. The emitted \
                 `md encode --key` commands would be refused by md's own version-byte check, \
                 so decompose stops here instead. Re-run with {flag}.",
                crate::parse::keys::network_name(network)
            )));
        }
    }
    Ok(())
}

// ─── the entry point ────────────────────────────────────────────────────────

/// Decompose one concrete descriptor. `raw` is the input channel's contents:
/// one entry per descriptor supplied, so a receive/change PAIR arrives as two.
pub fn decompose(raw: &[String], network: Network) -> Result<Decomposition, CliError> {
    let input = resolve_input(raw)?;
    let desc = parse_descriptor(&input)?;

    // SPEC §4a: decompose is the one surface that still holds the real leaf
    // keys, so it alone can recompute §2's recipe and recognise a REAL Liana
    // unspendable internal key. On a byte match, that ONE occurrence gets no
    // slot at all — dropped from `occurrences` before it is ever collected,
    // so it is never counted, never numbered and never flagged origin-less.
    let liana_internal_key = walk::liana_internal_key_match(&desc, network);

    let mut occurrences = walk::collect_occurrences(&desc)?;
    // I-2 fix (review r1, Important): `check_no_repeated_key` MUST run on the
    // FULL occurrence set — including the recognised internal key's own
    // occurrence — before the retain below ever removes anything.
    // `retain(|o| &o.display != marker_key)` matches by RENDERED TEXT, not by
    // tree position, so if that same key ALSO appears as a tapleaf key (a
    // constructible shape — SPEC §2's recipe always uses the fixed BIP-341
    // NUMS point as its own public key, so placing that same xpub as a leaf
    // contributes a known, position-independent value to the hash), running
    // the retain first would drop BOTH occurrences before BIP-388's
    // pairwise-distinctness/disjointness check ever saw either of them — the
    // repeat refusal silently stops firing for exactly the shape it exists
    // to catch. Refuse repeats BEFORE numbering too: `order_by_appearance`
    // locates each key expression by its rendering, which is unambiguous
    // only once every expression is unique.
    check_no_repeated_key(&occurrences, liana_internal_key.as_deref())?;
    check_no_key_made_from_another(&occurrences)?;
    if let Some(marker_key) = &liana_internal_key {
        occurrences.retain(|o| &o.display != marker_key);
    }

    let descriptor = desc.to_string();
    walk::order_by_appearance(&mut occurrences, &format!("{desc:#}"));

    check_network(&occurrences, network)?;
    check_depth_consistency(&occurrences)?;

    let template = walk::build_template(&desc, &occurrences, liana_internal_key.as_deref())?;

    let template_refusal = prove::template_refusal(&template, &occurrences);

    let mut notes = Vec::new();
    let origin_less = occurrences
        .iter()
        .enumerate()
        .filter(|(_, o)| o.origin.is_none())
        .map(|(i, o)| format!("@{i} ({}…)", &o.record[..16.min(o.record.len())]))
        .collect::<Vec<_>>();
    if !origin_less.is_empty() {
        notes.push(format!(
            "{} key(s) state NO origin in this descriptor — {}. They are emitted as bare key \
             lines and are EXCLUDED from the mk-mintable set: an mk1 card binds a key to the \
             origin it was derived at by design, and `mk encode --keys` refuses a record that \
             is not `[fingerprint/path]xpub`. {}",
            origin_less.len(),
            origin_less.join(", "),
            if template_refusal.is_some() {
                "The descriptor emission is unaffected; `--emit template` and `--emit commands` refuse."
            } else {
                "The template and descriptor emissions are unaffected; `--emit commands` refuses."
            }
        ));
    }
    // md's template surface is narrower than BIP 388's. Say so HERE, where the
    // operator can still act, rather than letting them discover it when
    // `md encode` refuses the template decompose just printed.
    if let Err(e) = crate::parse::template::parse_template(&template, &[], &[]) {
        let reason = e.to_string();
        let reason = reason.trim_end_matches('.');
        notes.push(format!(
            "`md encode` may not accept this template as printed: {reason}. The decomposition itself \
             is sound — md's own template surface is narrower than BIP 388's."
        ));
    }

    Ok(Decomposition {
        template,
        descriptor,
        occurrences,
        notes,
        template_refusal,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const K0: &str = "[73c5da0a/48'/0'/0'/2']xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";
    const K1: &str = "[73c5da0a/48'/0'/1'/2']xpub6DzhyrnFFYQ1HimDiM388xHnDiRPNdZJFBmmxge3Y1WWcHLtMJLfRuhRHqnQCPbTj3fGKTuKFLHzzwpJkp5Dtc3UtLKZKaVZe1yqMBXd6Vk";
    /// Abandon-mnemonic tpub at m/84'/1'/0' — depth 3, child 0', so the origin
    /// below is depth-CONSISTENT and the network check is the only thing under
    /// test. Same constant as `parse::keys`'s `ABANDON_TPUB_DEPTH3_BIP84`.
    const TPUB: &str = "tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M";

    fn d2() -> String {
        format!("wsh(sortedmulti(2,{K0}/<0;1>/*,{K1}/<0;1>/*))")
    }

    #[test]
    fn json_beats_pair_and_checksum() {
        // A multi-line JSON blob reaches `resolve_input` as several entries;
        // without the JSON test running first it would draw the PAIR message.
        let raw = vec!["{".to_string(), "\"desc\": \"wsh(...)\"".to_string()];
        let msg = resolve_input(&raw).unwrap_err().to_string();
        assert!(msg.contains("listdescriptors"), "{msg}");
        assert!(!msg.contains("checksum"), "{msg}");
    }

    #[test]
    fn a_key_expression_alone_is_not_mistaken_for_json() {
        // A KEY expression starts with `[`, but a DESCRIPTOR never is one.
        // This pins the reasoning in `looks_like_json`'s doc comment.
        assert!(looks_like_json("[{\"desc\":\"x\"}]"));
        assert!(!looks_like_json(&d2()));
        assert!(!looks_like_json("tr(xpub.../<0;1>/*)"));
    }

    #[test]
    fn network_mismatch_refuses_naming_the_flag() {
        let d = format!("wpkh([73c5da0a/84'/1'/0']{TPUB}/<0;1>/*)");
        let err = decompose(&[d], Network::Bitcoin).unwrap_err().to_string();
        assert!(err.contains("testnet"), "{err}");
        assert!(err.contains("--network testnet"), "{err}");
    }

    /// F-674 item 4: the refusal names the network the user PASSED. It said
    /// "--network says testnet" under regtest and signet, because it printed
    /// the key's `NetworkKind`, which has one value for all three.
    /// Mutation: name `NetworkKind::from(network)` again -> regtest and
    /// signet red.
    #[test]
    fn network_mismatch_names_the_network_the_user_passed() {
        for (network, name) in [
            (Network::Testnet, "testnet"),
            (Network::Signet, "signet"),
            (Network::Regtest, "regtest"),
        ] {
            let err = decompose(&[d2()], network).unwrap_err().to_string();
            assert!(err.contains(&format!("--network says {name}.")), "{err}");
            assert!(err.contains("Re-run with `--network mainnet`"), "{err}");
        }
    }

    /// The other direction: a tpub cannot say which test network it is for
    /// (testnet, signet and regtest share its version bytes), so the recipe
    /// offers all three rather than guessing testnet.
    /// Mutation: restore the single `--network testnet` recipe -> red.
    #[test]
    fn a_tpub_under_mainnet_offers_every_test_network() {
        let d = format!("wpkh([73c5da0a/84'/1'/0']{TPUB}/<0;1>/*)");
        let err = decompose(&[d], Network::Bitcoin).unwrap_err().to_string();
        assert!(err.contains("--network says mainnet."), "{err}");
        for flag in ["--network testnet", "--network signet", "--network regtest"] {
            assert!(err.contains(flag), "{flag}: {err}");
        }
    }

    #[test]
    fn sigless_decomposition_note_has_one_period() {
        let hash = "a8".repeat(32);
        let d = format!(
            "wsh(or_d(pk([73c5da0a/84'/1'/0']{TPUB}/<0;1>/*),and_v(v:sha256({hash}),after(1383520))))"
        );
        let out = decompose(&[d], Network::Signet).unwrap();
        assert!(
            out.notes
                .iter()
                .any(|n| n.contains("resource limit violations. The decomposition")),
            "{:?}",
            out.notes
        );
    }

    #[test]
    fn testnet_descriptor_decomposes_under_the_matching_network() {
        // The negative half of the check above.
        let d = format!("wpkh([73c5da0a/84'/1'/0']{TPUB}/<0;1>/*)");
        let out = decompose(&[d], Network::Testnet).unwrap();
        assert_eq!(out.template, "wpkh(@0/84'/1'/0'/<0;1>/*)");
    }

    #[test]
    fn fingerprint_flags_are_emitted_per_slot_that_states_one() {
        let out = decompose(&[d2()], Network::Bitcoin).unwrap();
        assert_eq!(
            out.fingerprint_flags(),
            vec![
                "--fingerprint @0=73c5da0a".to_string(),
                "--fingerprint @1=73c5da0a".to_string()
            ]
        );
        assert!(out.origin_less().is_empty());
    }

    #[test]
    fn origin_less_slots_are_listed_and_noted() {
        let bare = K0.split(']').nth(1).unwrap().to_string();
        let d = format!("wsh(sortedmulti(2,{bare}/<0;1>/*,{K1}/<0;1>/*))");
        let out = decompose(&[d], Network::Bitcoin).unwrap();
        assert_eq!(out.origin_less(), vec![0]);
        assert_eq!(out.fingerprint_flags(), vec!["--fingerprint @1=73c5da0a"]);
        assert!(
            out.notes.iter().any(|n| n.contains("EXCLUDED")),
            "{:?}",
            out.notes
        );
    }

    #[test]
    fn descriptor_emission_recomputes_the_checksum_from_an_h_spelled_input() {
        // SPEC "Canonicalisation": the spelling changes the checksum, so an
        // `h`-spelled input must NOT keep its own suffix.
        let h = d2().replace('\'', "h");
        let out = decompose(&[h], Network::Bitcoin).unwrap();
        assert_eq!(out.descriptor, format!("{}#{}", d2(), "tpdwkkds"));
    }
}
