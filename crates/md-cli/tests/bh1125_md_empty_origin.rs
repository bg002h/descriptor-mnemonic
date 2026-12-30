//! Bug hunt 2026-11-25 md#1, per Brian's ruling of 2026-11-25: a KEYED card
//! carries every key's origin explicitly, and a reader without the seed never
//! guesses a missing one. Keyless templates keep eliding a canonical origin,
//! and the wallet-policy id of an elided origin is unchanged.

#![allow(missing_docs)]

use std::process::Command;
use std::str::FromStr as _;

/// m/84'/0'/0' account key (depth 3, child 0'), mainnet.
const K3: &str = "xpub6BosfCnifzxcFwrSzQiqu2DBVTshkCXacvNsWGYJVVhhawA7d4R5WSWGFNbi8Aw6ZRc1brxMyWMzG3DSSSSoekkudhUd9yLb6qx39T9nMdj";
/// m/48'/0'/0'/2' key (depth 4, child 2'), mainnet.
const K4: &str = "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";
/// m/84'/1'/0' account key (depth 3, child 0'), testnet.
const TPUB: &str = "tpubDC9Go1KDateW3gS8VXZ6DD1Xu7PgoTdPcf1MX9Z6qVLiHbaeDJ78swPyuQ8YQY19QjtrzkfkZSXwqCcb7XArtid1iLq8Vy55Ydfm4giZh6X";
/// `wpkh(@0/<0;1>/*)`, keyless, origin elided.
const KEYLESS_WPKH: &str = "md1pqqgqpsqw3qj3kpgceney";

const MISSING: &str =
    "warning: the origin path of @0 is NOT on this card, and md does not guess it";

fn run(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(assert_cmd::cargo::cargo_bin("md"))
        .args(args)
        .output()
        .expect("invoke md");
    (
        o.status.code().expect("normal exit"),
        String::from_utf8(o.stdout).unwrap(),
        String::from_utf8(o.stderr).unwrap(),
    )
}

fn cards(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .filter(|l| l.starts_with("md1"))
        .map(str::to_string)
        .collect()
}

/// A keyed `wpkh` card with an EMPTY origin, the shape `md encode` minted
/// before this fix: the keyless elided card plus K3 and a fingerprint, encoded
/// through the codec directly.
fn legacy_keyed_elided_card() -> Vec<String> {
    let mut d = md_codec::decode::decode_md1_string(KEYLESS_WPKH).expect("decodes");
    let x = bitcoin::bip32::Xpub::from_str(K3).unwrap();
    let mut payload = [0u8; 65];
    payload[..32].copy_from_slice(x.chain_code.as_bytes());
    payload[32..].copy_from_slice(&x.public_key.serialize());
    d.tlv.pubkeys = Some(vec![(
        0,
        md_codec::AccountKey::with_unknown_parent(payload),
    )]);
    d.tlv.fingerprints = Some(vec![(0, [0xaa, 0xbb, 0xcc, 0xdd])]);
    md_codec::chunk::split(&d).expect("mints")
}

// ─── minting ────────────────────────────────────────────────────────────────

#[test]
fn keyed_mint_writes_the_canonical_origin() {
    let k = format!("@0={K3}");
    let (code, elided, err) = run(&["encode", "wpkh(@0/<0;1>/*)", "--key", &k]);
    assert_eq!(code, 0, "{err}");
    let (_, explicit, _) = run(&["encode", "wpkh(@0/<0;1>/*)", "--key", &k, "--path", "bip84"]);
    // The same card as writing the origin out, so the same wallet-policy id.
    assert_eq!(elided, explicit);
    let mut args = vec!["inspect"];
    let c = cards(&elided);
    args.extend(c.iter().map(String::as_str));
    let (code, out, err) = run(&args);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("  @0: m/84'/0'/0'\n"), "{out}");
    assert!(!err.contains("NOT on this card"), "{err}");
}

#[test]
fn keyed_mint_writes_the_canonical_origin_for_the_network() {
    let k = format!("@0={TPUB}");
    let (code, elided, err) = run(&[
        "encode",
        "wpkh(@0/<0;1>/*)",
        "--key",
        &k,
        "--network",
        "testnet",
    ]);
    assert_eq!(code, 0, "{err}");
    let (_, explicit, _) = run(&[
        "encode",
        "wpkh(@0/<0;1>/*)",
        "--key",
        &k,
        "--network",
        "testnet",
        "--path",
        "m/84'/1'/0'",
    ]);
    assert_eq!(elided, explicit);
}

#[test]
fn keyed_mint_fills_only_the_slots_with_no_origin() {
    // X1: K4's chain code and point under a depth-4, child-2' header.
    const X1: &str = "xpub6E6MpT6SMBy1WFsHq7TjScR2sKMSXB3HPPxQ26t3F8WCTbr1mSW1xUGLrT2VZXvV4hj1quWxm15Bkfr1GF47JBnT7WEBMHGSFrQv1Gr6hq2";
    let (k0, k1) = (format!("@0={K4}"), format!("@1={X1}"));
    let (code, out, err) = run(&[
        "encode",
        "wsh(sortedmulti(2,@0/<0;1>/*,@1/48'/0'/1'/2'/<0;1>/*))",
        "--key",
        &k0,
        "--key",
        &k1,
    ]);
    assert_eq!(code, 0, "{err}");
    let mut args = vec!["inspect"];
    let c = cards(&out);
    args.extend(c.iter().map(String::as_str));
    let (_, out, _) = run(&args);
    assert!(
        out.contains("  @0: m/48'/0'/0'/2'\n  @1: m/48'/0'/1'/2'\n"),
        "{out}"
    );
}

#[test]
fn keyed_mint_refuses_a_key_the_canonical_origin_contradicts() {
    let k = format!("@0={K4}");
    let (code, out, err) = run(&["encode", "wpkh(@0/<0;1>/*)", "--key", &k]);
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    assert!(
        err.starts_with(
            "md: --key @0: no origin was given for @0, so md would write this shape's standard \
             origin `m/84'/0'/0'` on the card"
        ),
        "{err}"
    );
    assert!(
        err.contains("Write the path this key was derived at"),
        "{err}"
    );
}

#[test]
fn keyed_mint_refuses_an_empty_path() {
    let k = format!("@0={K3}");
    let (code, out, err) = run(&["encode", "wpkh(@0/<0;1>/*)", "--key", &k, "--path", "m"]);
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    assert!(
        err.starts_with("md: unsupported: @0 would have no origin path on this keyed card"),
        "{err}"
    );
}

#[test]
fn keyed_mint_refuses_a_non_canonical_wrapper_with_no_origin() {
    let k = format!("@0={K3}");
    let (code, out, err) = run(&["encode", "wsh(pk(@0/<0;1>/*))", "--key", &k]);
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    assert!(
        err.starts_with("md: unsupported: @0 would have no origin path on this keyed card"),
        "{err}"
    );
}

#[test]
fn keyless_mint_still_elides() {
    let (code, out, err) = run(&["encode", "wpkh(@0/<0;1>/*)"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(out, format!("{KEYLESS_WPKH}\n"));
}

// ─── reading a keyed card that has no origin ───────────────────────────────

#[test]
fn decode_shows_no_master_path_and_does_not_advise_path_m() {
    let c = legacy_keyed_elided_card();
    let mut args = vec!["decode"];
    args.extend(c.iter().map(String::as_str));
    let (code, _, err) = run(&args);
    assert_eq!(code, 0, "{err}");
    assert!(err.contains(MISSING), "{err}");
    // `aabbccdd` is not this key's own fingerprint, so no bare bracket.
    assert!(
        err.contains("  @0: (origin path not on the card)\n"),
        "{err}"
    );
    assert!(!err.contains("[aabbccdd]"), "{err}");
    assert!(!err.contains("--path m"), "{err}");
    assert!(!err.contains("@0: m\n"), "{err}");
}

#[test]
fn inspect_shows_no_master_path() {
    let c = legacy_keyed_elided_card();
    let mut args = vec!["inspect"];
    args.extend(c.iter().map(String::as_str));
    let (code, out, err) = run(&args);
    assert_eq!(code, 0, "{err}");
    assert!(
        out.contains("  @0: (origin path not on the card)\n"),
        "{out}"
    );
    assert!(!out.contains("[aabbccdd]"), "{out}");
    assert!(!out.contains("aabbccdd/m"), "{out}");
    assert!(err.contains(MISSING), "{err}");
}

#[test]
fn descriptor_and_address_warn() {
    let c = legacy_keyed_elided_card();
    for verb in ["descriptor", "address"] {
        let mut args = vec![verb];
        args.extend(c.iter().map(String::as_str));
        let (code, _, err) = run(&args);
        assert_eq!(code, 0, "{verb}: {err}");
        assert!(err.contains(MISSING), "{verb}: {err}");
    }
}

#[test]
fn keyless_elided_card_draws_no_warning_and_no_path_m_advice() {
    let (code, _, err) = run(&["decode", KEYLESS_WPKH]);
    assert_eq!(code, 0, "{err}");
    assert!(!err.contains("NOT on this card"), "{err}");
    assert!(!err.contains("--path m"), "{err}");
}

#[test]
fn verify_names_a_legacy_implied_range_without_changing_stdout() {
    let (code, encoded, err) = run(&["encode", "wpkh(@0/*)"]);
    assert_eq!(code, 0, "{err}");
    let card = cards(&encoded);
    assert_eq!(card.len(), 1);
    for (template, implied) in [("wpkh(@0)", true), ("wpkh(@0/*)", false)] {
        let (code, out, err) = run(&["verify", &card[0], "--template", template]);
        assert_eq!((code, out.as_str()), (0, "OK\n"), "{err}");
        assert_eq!(err.contains("implied trailing /*"), implied, "{err}");
    }
}

#[test]
fn verify_explains_an_elided_keyed_origin_and_keeps_legacy_comparison() {
    let c = legacy_keyed_elided_card();
    let key = format!("@0={K3}");
    let mut args = vec![
        "verify",
        "--template",
        "wpkh(@0/<0;1>/*)",
        "--key",
        &key,
        "--fingerprint",
        "@0=aabbccdd",
    ];
    args.extend(c.iter().map(String::as_str));
    let (code, out, err) = run(&args);
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    assert!(err.contains(MISSING) && err.contains("--path m"), "{err}");
    assert!(err.contains("does not recover the signing path"), "{err}");
    args.extend(["--path", "m"]);
    let (code, out, err) = run(&args);
    assert_eq!((code, out.as_str()), (0, "OK\n"), "{err}");
    assert!(err.contains(MISSING), "{err}");
}

/// The template states a path: the note says to take it out first, and both
/// steps followed compare the stored representation.
#[test]
fn verify_note_on_an_elided_keyed_origin_beside_a_stated_path() {
    let c = legacy_keyed_elided_card();
    let key = format!("@0={K3}");
    let verify = |template: &str, path: &[&str]| {
        let mut args = vec!["verify", "--template", template, "--key", &key];
        args.extend(["--fingerprint", "@0=aabbccdd"]);
        args.extend(path);
        args.extend(c.iter().map(String::as_str));
        run(&args)
    };
    let (code, out, err) = verify("wpkh(@0/84'/0'/0'/<0;1>/*)", &[]);
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    let note = "note: this keyed card records no origin paths. To compare the stored \
                representation, take every path out of the template and pass --path m to verify. \
                A match does not recover the signing path.\n";
    assert!(err.contains(note), "{err}");
    let (code, out, err) = verify("wpkh(@0/<0;1>/*)", &["--path", "m"]);
    assert_eq!((code, out.as_str()), (0, "OK\n"), "{err}");
    assert!(!err.contains("--path put"), "{err}");
}

#[test]
fn bip84_agrees_across_mint_verify_render_and_address_on_each_network() {
    let template = "wpkh(@0/<0;1>/*)";
    for (network, account, coin) in [
        ("mainnet", K3, 0),
        ("testnet", TPUB, 1),
        ("signet", TPUB, 1),
        ("regtest", TPUB, 1),
    ] {
        let key = format!("@0={account}");
        let path = format!("m/84'/{coin}'/0'");
        let mut mint = vec!["encode", template, "--network", network, "--key", &key];
        let (code, canonical, err) = run(&mint);
        assert_eq!(code, 0, "{network}: {err}");
        for origin in ["bip84", path.as_str()] {
            mint.extend(["--path", origin]);
            let (code, out, err) = run(&mint);
            mint.truncate(6);
            assert_eq!(code, 0, "{network}: {err}");
            assert_eq!(out, canonical, "{network} {origin}");
        }
        let chunks = cards(&canonical);
        let mut verify = vec![
            "verify",
            "--template",
            template,
            "--network",
            network,
            "--key",
            &key,
            "--path",
            "bip84",
        ];
        verify.extend(chunks.iter().map(String::as_str));
        let (code, out, err) = run(&verify);
        assert_eq!((code, out.as_str()), (0, "OK\n"), "{network}: {err}");
        let mut render = vec!["descriptor", "--network", network];
        render.extend(chunks.iter().map(String::as_str));
        let (code, out, err) = run(&render);
        assert_eq!(code, 0, "{network}: {err}");
        assert!(err.contains(&format!("note: network {network} ")), "{err}");
        assert!(!out.contains("note:") && out.lines().count() == 1);
        #[cfg(feature = "json")]
        {
            render.push("--json");
            let (code, out, err) = run(&render);
            assert_eq!(code, 0, "{err}");
            assert!(!err.contains("note: network "), "{err}");
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&out).unwrap()["network"],
                network
            );
        }
        // The key bracket must agree with the same path on both rendering verbs.
        let bracket = format!("@0=[aabbccdd/84'/{coin}'/0']{account}");
        for verb in ["descriptor", "address"] {
            let run_path = |p: &str| {
                run(&[
                    verb,
                    "--template",
                    template,
                    "--key",
                    &bracket,
                    "--network",
                    network,
                    "--path",
                    p,
                ])
            };
            let (code, named, err) = run_path("bip84");
            assert_eq!(code, 0, "{network} {verb}: {err}");
            let (code, literal, err) = run_path(&path);
            assert_eq!(code, 0, "{network} {verb}: {err}");
            assert_eq!(named, literal, "{network} {verb}");
            if verb == "descriptor" {
                assert!(
                    named.contains(&format!("aabbccdd/84'/{coin}'/0'")),
                    "{named}"
                );
            }
        }
    }
}

/// MD-07 / N1: a card minted by md at 0d5380c4 (before the named-path coin change) with
/// `--network signet --key @0=<TPUB> --path bip84` records `m/84'/0'/0'`. Fixture bytes below
/// were produced by that binary.
const OLD_SIGNET_BIP84: [&str; 2] = [
    "md1p5u53qgqyq802gggqpsq652qqqqqqpfd95kj6tfd95kj6tfd95kj6tfd95kj6tfd95kj6tfvy27pt7zqn8nd3",
    "md1p5u53qg995kj6tfd9qgd85457j8dlvpvp2zw8lj2x6yqrkcx8mm599x2n3kmr2dfc6k2hgw6fd60pk9wz0l",
];

#[test]
fn verify_names_the_coin_zero_path_for_an_old_card_made_with_a_named_path_off_mainnet() {
    let key = format!("@0={TPUB}");
    let mut args = vec![
        "verify",
        "--template",
        "wpkh(@0/<0;1>/*)",
        "--network",
        "signet",
        "--key",
        &key,
        "--path",
        "bip84",
    ];
    args.extend(OLD_SIGNET_BIP84);
    let (code, out, err) = run(&args);
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    let note = "note: --path bip84 is m/84'/1'/0' on signet (coin type 1' off mainnet since md-cli 0.24.0). A card made by an earlier md with --path bip84 records m/84'/0'/0': if this card is that old, run the same command with --path \"m/84'/0'/0'\".\n";
    assert!(err.contains("MISMATCH"), "{err}");
    assert!(err.ends_with(note), "{err}");
    let i = err.find("MISMATCH").unwrap();
    assert!(err.find("note: --path bip84 is").unwrap() > i, "{err}");
    // The same command with the literal coin-0 path is OK, with no note.
    let at = args.iter().position(|a| *a == "bip84").unwrap();
    args[at] = "m/84'/0'/0'";
    let (code, out, err) = run(&args);
    assert_eq!((code, out.as_str()), (0, "OK\n"), "{err}");
    assert!(!err.contains("note: --path"), "{err}");
}

#[test]
fn bytecode_warns_once_for_unrecorded_keyed_origin_and_fingerprint() {
    let card = legacy_keyed_elided_card();
    for json in [false, true] {
        if json && !cfg!(feature = "json") {
            continue;
        }
        let mut args = vec!["bytecode"];
        if json {
            args.push("--json");
        }
        args.extend(card.iter().map(String::as_str));
        let (status, out, err) = run(&args);
        assert_eq!(status, 0, "{err}");
        assert_eq!(err.matches(MISSING).count(), 1, "{err}");
        assert_eq!(
            err.matches("the fingerprints shown are privacy-sensitive")
                .count(),
            1,
            "{err}"
        );
        assert!(!out.contains("privacy-sensitive") && !out.contains(MISSING));
    }
    let (status, _, err) = run(&["bytecode", KEYLESS_WPKH]);
    assert_eq!(status, 0, "{err}");
    assert!(!err.contains("privacy-sensitive") && !err.contains(MISSING));
}
