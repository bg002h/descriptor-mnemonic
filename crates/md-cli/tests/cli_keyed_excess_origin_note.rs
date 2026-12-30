//! F-411, changed on 2026-12-25 — `md encode` REFUSES a declared origin that
//! runs DEEPER than the xpub given for that slot, when the steps below the key
//! are unhardened. It was a note until then.
//!
//! In an md template the path written after `@i` **is** that key's origin
//! declaration — the same grammatical slot that carries `@0/48'/0'/0'/2'` — and
//! md derives nothing through it. A reader arriving from descriptors reads the
//! last steps as derivation ("give me `/0/i` from the key I supply").
//!
//! **Keyless (F-410, `cli_unhardened_origin_note.rs`)** — with no key given, a
//! trailing-unhardened origin is indistinguishable from every ordinary
//! single-chain template, so nothing is said unless the origin has NO hardened
//! component at all.
//!
//! **Keyed (this file)** — an xpub carries its own BIP-32 depth, which decides
//! the question: a key of depth 3 does not stand at a path of 4 steps. A card
//! would record it there for ever, and a signer deriving at that path gets
//! another key. With the depth-3 key below, `wpkh(@0/84'/0'/0'/0/*)` would give
//! `bc1qr932kkqd95r3chv9sh36wkjez4jvsmlf46xuc9`; the reader meant
//! `bc1qmxrw6qdh5g3ztfcwm0et5l8mvws4eva24kmp8m`.
//!
//! `md address` and `md descriptor` refuse the same input:
//! `prerelease_1225.rs`.

#![allow(missing_docs)]

use std::process::Command as StdCommand;

/// Abandon-mnemonic account xpub at DEPTH 3 (parent fp `155bca59`).
const K3: &str = "xpub6BosfCnifzxcFwrSzQiqu2DBVTshkCXacvNsWGYJVVhhawA7d4R5WSWGFNbi8Aw6ZRc1brxMyWMzG3DSSSSoekkudhUd9yLb6qx39T9nMdj";
/// Abandon-mnemonic account xpub at DEPTH 4 (m/48'/0'/0'/2').
const K4: &str = "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";
/// BIP-32 master (depth 0), for the case the CLI refuses outright.
const MASTER: &str = "xpub661MyMwAqRbcFkPHucMnrGNzDwb6teAX1RbKQmqtEF8kK3Z7LZ59qafCjB9eCRLiTVG3uxBxgKvRgbubRhqSKXnGGb1aoaqLrpMBDrVxga8";

/// The refusal's distinguishing phrase, in one place.
const KEYED: &str = "path runs DEEPER than the key given for it";
/// The F-410 keyless note's phrase — asserted ABSENT/PRESENT independently, so
/// the two cannot be confused for one another.
const NARROW: &str = "key ORIGIN, not a derivation step";

fn encode(args: &[&str]) -> (String, String, i32) {
    let out = StdCommand::new(assert_cmd::cargo::cargo_bin("md"))
        .args(args)
        .output()
        .expect("invoke md encode");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().expect("md exited normally"),
    )
}

fn encode_keyed(template: &str, keys: &[&str]) -> (String, String, i32) {
    let mut args = vec!["encode", "--group-size", "0", template];
    for k in keys {
        args.push("--key");
        args.push(k);
    }
    encode(&args)
}

fn refused(args: &[&str]) -> String {
    let (stdout, stderr, code) = encode(args);
    assert_eq!((code, stdout.as_str()), (2, ""), "{args:?}: {stderr}");
    assert!(stderr.contains(KEYED), "{args:?}: {stderr}");
    stderr
}

// ------------------------------------------------------------- it is REFUSED

#[test]
fn excess_unhardened_suffix_under_a_depth3_key_is_refused() {
    let key = format!("@0={K3}");
    let e = refused(&["encode", "wpkh(@0/84'/0'/0'/0/*)", "--key", &key]);
    // It must name the slot, the origin AND the step, or nobody can act on it.
    for part in [
        "--key @0: @0's path",
        "`/84'/0'/0'/0` is 4 steps",
        "stands 3 steps below its master",
        "nothing through `/0`",
    ] {
        assert!(e.contains(part), "{part}: {e}");
    }
    // The way out runs, and the card is of the wallet that was meant.
    assert!(e.contains("write `@0/84'/0'/0'/<0;1>/*` instead"), "{e}");
    let (card, stderr, code) = encode_keyed("wpkh(@0/84'/0'/0'/<0;1>/*)", &[&key]);
    assert_eq!(code, 0, "{stderr}");
    let mut args = vec!["address"];
    args.extend(card.lines());
    let (address, stderr, code) = encode(&args);
    assert_eq!(code, 0, "{stderr}");
    assert_eq!(address.trim(), "bc1qmxrw6qdh5g3ztfcwm0et5l8mvws4eva24kmp8m");
}

#[test]
fn the_rule_is_not_hardcoded_to_depth_three() {
    let key = format!("@0={K4}");
    let e = refused(&[
        "encode",
        "wsh(multi(1,@0/48'/0'/0'/2'/0/<0;1>/*))",
        "--key",
        &key,
    ]);
    assert!(e.contains("stands 4 steps below its master"), "{e}");
}

#[test]
fn only_the_deeper_slot_is_named() {
    let (k3, k4) = (format!("@0={K3}"), format!("@1={K4}"));
    let e = refused(&[
        "encode",
        "wsh(multi(2,@0/84'/0'/0'/0/<0;1>/*,@1/48'/0'/0'/2'/<0;1>/*))",
        "--key",
        &k3,
        "--key",
        &k4,
    ]);
    assert!(e.contains("@0's path") && !e.contains("@1"), "{e}");
}

/// `--path` and `--json` do not take the refusal away: `--path` would drop the
/// typed step without deriving it.
#[test]
fn json_and_path_are_refused_too() {
    let key = format!("@0={K3}");
    let t = "wpkh(@0/84'/0'/0'/0/*)";
    refused(&["encode", t, "--key", &key, "--path", "m/84h/0h/0h"]);
    #[cfg(feature = "json")]
    refused(&["encode", t, "--key", &key, "--json"]);
    // The step can also stand in `--path` itself.
    let e = refused(&[
        "encode",
        "wpkh(@0/<0;1>/*)",
        "--key",
        &key,
        "--path",
        "m/84h/0h/0h/0",
    ]);
    assert!(
        e.contains("Give the path at which this key stands, which has 3 steps, or give the key that stands at `m/84'/0'/0'/0`."),
        "{e}"
    );
}

/// A step typed after the key with the key's path in `--path`: `--path` would
/// drop the step without deriving it, and the card would be of another wallet.
#[test]
fn a_typed_step_that_path_would_drop_is_refused() {
    let key = format!("@0={K3}");
    let with = |verb: &str, t: &str, card: &[&str]| {
        let mut args = vec![verb];
        args.extend(card);
        if verb == "verify" {
            args.push("--template");
        }
        args.extend([t, "--key", &key, "--path", "bip84"]);
        encode(&args)
    };
    let right = "wpkh(@0/<0;1>/*)";
    let (card, stderr, code) = with("encode", right, &["--group-size", "0"]);
    assert_eq!(code, 0, "{stderr}");
    let card: Vec<&str> = card.lines().collect();
    let way =
        "If `/0` is meant as a derivation step, write `@0/<0;1>/*` instead (receive 0, change 1).";
    let none = "If the wallet derives through it, md cannot write a wallet with such a step after the key: keep its descriptor, and open it in the program that made it.";
    for (t, steps, way) in [
        ("wpkh(@0/0/*)", "/0", way),
        ("wpkh(@0/0/<0;1>/*)", "/0", none),
        ("wpkh(@0/0/0/*)", "/0/0", none),
        ("wpkh(@0/2/*)", "/2", none),
        ("wpkh(@0/0/0/0/*)", "/0/0/0", none),
        ("wpkh(@0/84'/0'/0'/0'/0/*)", "/84'/0'/0'/0'/0", none),
    ] {
        for (verb, card) in [("encode", &[][..]), ("verify", &card)] {
            let (stdout, stderr, code) = with(verb, t, card);
            assert_eq!((code, stdout.as_str()), (2, ""), "{verb} {t}: {stderr}");
            let what = format!("--path would drop `{steps}`, which the template has after @0");
            assert!(stderr.contains(&what), "{verb} {t}: {stderr}");
            assert!(stderr.contains(way), "{verb} {t}: {stderr}");
        }
    }
    // Printed ways out of other lines, and a path that `--path` corrects.
    for t in [
        right,
        "wpkh(@0/84/0/0/<0;1>/*)",
        "wpkh(@0/48'/0'/0'/<0;1>/*)",
    ] {
        let (stdout, stderr, code) = with("verify", t, &card);
        assert_eq!(code, 0, "{t}: {stderr}");
        assert!(stdout.contains("OK"), "{t}: {stdout}");
    }
}

/// The rest of the path is not the key's either: no way out is made up from it.
#[test]
fn no_way_out_is_built_on_a_path_the_key_contradicts() {
    let e = refused(&[
        "encode",
        "wpkh(@0/84'/0'/7'/0/*)",
        "--key",
        &format!("@0={K3}"),
    ]);
    assert!(!e.contains("instead (receive 0"), "{e}");
    assert!(
        e.contains("Write the path at which your wallet shows this key."),
        "{e}"
    );
}

// --------------------------------------------------------------- it is SILENT

#[test]
fn matching_depth_origin_is_silent() {
    // CLEAN NEGATIVE, and the one that matters most: a depth-3 account xpub
    // under its own 3-level origin, the ordinary single-sig workflow. There is
    // no excess, so there is nothing to misread.
    let (stdout, stderr, code) = encode_keyed("wpkh(@0/84'/0'/0'/<0;1>/*)", &[&format!("@0={K3}")]);
    assert_eq!(code, 0, "{stderr}");
    assert!(
        !stderr.contains(KEYED),
        "the standard account-xpub workflow must be SILENT: {stderr}"
    );
    assert_eq!(
        stdout,
        "md1p64w0sgqyq802gggqpsq652qqqqqqq0dyhsvs5f5qzywnr7klmjg972nldnnhcmcsnyv3zmcd7zacckucyn2p\n\
         md1p64w0sg9984p5g5seqdm5eyg0eurl495gd6nefux4etke4l3sk39c8alzzwae9ycw0h6t6mgm834a6r5vtv\n"
    );
}

#[test]
fn excess_hardened_suffix_is_refused_not_noted() {
    // `84'/0'/0'/0'` is 4 levels over a depth-3 key, and the excess step is
    // HARDENED: an xpub cannot derive a hardened child, so the key provably
    // is not the key that origin names. This used to mint silently; since bug
    // hunt 2026-11-25 md#2 it is refused (the keyed note still never fires).
    let (stdout, stderr, code) = encode_keyed("wpkh(@0/84'/0'/0'/0'/*)", &[&format!("@0={K3}")]);
    assert_eq!((code, stdout.as_str()), (2, ""), "{stderr}");
    assert!(!stderr.contains(KEYED), "{stderr}");
    assert!(
        stderr.contains("continues past depth 3 with a hardened step that no xpub can derive"),
        "{stderr}"
    );
}

#[test]
fn the_same_template_with_no_key_is_silent() {
    // THE TIER BOUNDARY, in one pair with the first test in this file: the
    // identical template, minus the key. Without a seated xpub there is no
    // depth to compare against, and `84'/0'/0'/0` is indistinguishable from
    // every ordinary single-chain template — undecidable, so silence wins.
    let (stdout, stderr, code) = encode_keyed("wpkh(@0/84'/0'/0'/0/*)", &[]);
    assert_eq!(code, 0, "{stderr}");
    assert!(!stderr.contains(KEYED), "no key means no clause: {stderr}");
    assert!(
        !stderr.contains(NARROW),
        "the keyless note is narrow — a hardened component silences it: {stderr}"
    );
    assert_eq!(stdout, "md1pqzt6jzqqqqtvyv4la7nsaue\n");
}

#[test]
fn the_keyless_narrow_note_is_unchanged_by_a_seated_key() {
    // REGRESSION GUARD on the F-410 tier: an all-unhardened origin draws the
    // narrow note whether or not a key is seated, and it must keep firing with
    // its own wording. The keyed clause does not apply here (the origin is not
    // deeper than the seated key), so exactly one note is said.
    //
    // The seated key is MASTER/0/0/0 (depth 3, child 0), declared at its own
    // origin `m/0/0/0`. Before bug hunt 2026-11-25 md#2 this test seated K3
    // (depth 3, child 0') under `m/0`, a header the origin contradicts, which
    // md now refuses (see `a_shallower_origin_than_the_seated_key_is_refused`).
    use std::str::FromStr as _;
    let secp = bitcoin::secp256k1::Secp256k1::verification_only();
    let master = bitcoin::bip32::Xpub::from_str(MASTER).unwrap();
    let k = master
        .derive_pub(
            &secp,
            &bitcoin::bip32::DerivationPath::from_str("m/0/0/0").unwrap(),
        )
        .unwrap();
    let (stdout, stderr, code) = encode_keyed("wpkh(@0/0/0/0/*)", &[&format!("@0={k}")]);
    assert_eq!(code, 0, "{stderr}");
    assert!(
        stderr.contains(NARROW),
        "the F-410 note must still fire with a key seated: {stderr}"
    );
    assert!(
        !stderr.contains(KEYED),
        "an origin no deeper than the seated key is not this clause's business: {stderr}"
    );
    assert!(stdout.starts_with("md1"), "{stdout}");
}

#[test]
fn a_shallower_origin_than_the_seated_key_is_refused() {
    // Bug hunt 2026-11-25 md#2: a depth-3 key declared at the 1-level origin
    // `m/0` would restore with a header rebuilt to depth 1.
    let (stdout, stderr, code) = encode_keyed("wpkh(@0/0/*)", &[&format!("@0={K3}")]);
    assert_eq!((code, stdout.as_str()), (2, ""), "{stderr}");
    assert!(
        stderr.contains(
            "the extended key states depth 3, but the origin this card declares for @0 is `m/0`"
        ),
        "{stderr}"
    );
}

#[test]
fn a_master_xpub_cannot_be_seated_at_all() {
    // Condition 1 of the clause (`depth >= 1`) excludes master, because the two
    // readings PROVABLY agree there — unhardened steps commute. Through the CLI
    // the case is unreachable for a stronger reason: `parse_key` admits only
    // depth 3 or 4, so a master xpub is refused before any advisory runs. This
    // pins WHY the CLI cannot exercise the guard; `emit_unhardened_origin_note`'s
    // own unit test reaches depth 0 directly.
    let (stdout, stderr, code) = encode_keyed("wpkh(@0/0/*)", &[&format!("@0={MASTER}")]);
    assert_eq!(code, 2, "a master xpub must be refused: {stderr}");
    assert!(
        stderr.contains("account-level xpub at depth 3 or 4") && stderr.contains("got 0"),
        "the refusal must name the depth: {stderr}"
    );
    assert_eq!(stdout, "", "nothing on stdout for a refused key");
}
