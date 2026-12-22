//! F-411 — `md encode` notes a declared origin that runs DEEPER than the xpub
//! seated in that slot, when the excess steps are unhardened.
//!
//! ## The two tiers, and why only one of them is keyed
//!
//! In an md template the path written after `@i` **is** that key's origin
//! declaration — the same grammatical slot that carries `@0/48'/0'/0'/2'`.
//! Nothing is relocated and nothing is dropped, so `wpkh(@0/0/*)` and
//! `wpkh(@0/*)` derive the identical address. The risk is a reader's INTENT: a
//! reader arriving from descriptors reads the trailing steps as derivation
//! ("give me `/0/i` from the key I supply"), and the two readings diverge the
//! moment a non-master xpub is seated.
//!
//! **Keyless (F-410, `cli_unhardened_origin_note.rs`)** — with no key seated,
//! a trailing-unhardened origin is indistinguishable from every ordinary
//! single-chain template, so the note is deliberately narrow: it fires only
//! when the origin has NO hardened component at all. It is not that the risk is
//! smaller there, it is **undecidable**, and silence beats note fatigue.
//!
//! **Keyed (this file)** — a seated xpub carries its own BIP-32 depth, which
//! makes the question decidable. If the declared origin is longer than the
//! seated key's depth and every step past that depth is unhardened, the excess
//! is exactly what a descriptor-thinker meant as derivation and exactly what
//! that xpub COULD have derived. Standard workflows stay silent: an account
//! xpub with a matching-depth origin has no excess at all.
//!
//! ## Measured, not asserted
//!
//! With the depth-3 key below seated, the excess `/0` changes no address —
//! `md address` gives `bc1qr932kkqd95r3chv9sh36wkjez4jvsmlf46xuc9` for BOTH
//! `wpkh(@0/84'/0'/0'/0/*)` and `wpkh(@0/84'/0'/0'/*)`, because md derives
//! nothing through an origin. What the descriptor-style reading meant, `X/0/i`,
//! is `bc1qmxrw6qdh5g3ztfcwm0et5l8mvws4eva24kmp8m`. That gap is the finding.
//!
//! ## Note, never a refusal
//!
//! Both spellings are legitimate origin declarations, so refusing would reject
//! correct templates to catch a misreading. Every golden `stdout` below was
//! captured from the binary BEFORE this note existed, so a note that ever leaks
//! onto stdout — or moves the exit code — fails here.

#![allow(missing_docs)]

use std::process::Command as StdCommand;

/// Abandon-mnemonic account xpub at DEPTH 3 (parent fp `155bca59`).
const K3: &str = "xpub6BosfCnifzxcFwrSzQiqu2DBVTshkCXacvNsWGYJVVhhawA7d4R5WSWGFNbi8Aw6ZRc1brxMyWMzG3DSSSSoekkudhUd9yLb6qx39T9nMdj";
/// Abandon-mnemonic account xpub at DEPTH 4 (m/48'/0'/0'/2').
const K4: &str = "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";
/// BIP-32 master (depth 0), for the case the CLI refuses outright.
const MASTER: &str = "xpub661MyMwAqRbcFkPHucMnrGNzDwb6teAX1RbKQmqtEF8kK3Z7LZ59qafCjB9eCRLiTVG3uxBxgKvRgbubRhqSKXnGGb1aoaqLrpMBDrVxga8";

/// This note's distinguishing phrase, in one place.
const KEYED: &str = "declared origin runs DEEPER than the xpub seated there";
/// The F-410 keyless note's phrase — asserted ABSENT/PRESENT independently, so
/// the two tiers cannot be confused for one another.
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

// ---------------------------------------------------------------- it FIRES

#[test]
fn excess_unhardened_suffix_under_a_depth3_key_fires() {
    // origin `84'/0'/0'/0` is 4 levels; the seated key is depth 3; the excess
    // `/0` is unhardened. All three conditions hold.
    let (stdout, stderr, code) = encode_keyed("wpkh(@0/84'/0'/0'/0/*)", &[&format!("@0={K3}")]);
    assert_eq!(
        code, 0,
        "the note must never change the exit code: {stderr}"
    );
    assert!(stderr.contains(KEYED), "expected the note, got: {stderr}");
    let note = stderr
        .lines()
        .find(|l| l.contains(KEYED))
        .expect("note line");
    // It must name the slot, the origin AND the excess, or nobody can act on it.
    assert!(note.contains("@0"), "must name the slot: {note}");
    assert!(note.contains("84'/0'/0'/0"), "must echo the origin: {note}");
    assert!(
        note.contains("depth 3"),
        "must name the seated depth: {note}"
    );
    // stdout is BYTE-IDENTICAL to the pre-note binary's output.
    assert_eq!(
        stdout,
        "md1p4fm8sgqyqf02ggqqq92pq76f0qepgngqygax8adlhystu487m8803h3pxgez9hj202tutm3l094ap77\n\
         md1p4fm8sgyx3zjryphwny3pl8s075k3ph2098s6h9wmxh7xz6yhqlhugfmhy5npe7lf0grskgdftf7vepg\n"
    );
}

#[test]
fn the_clause_is_not_hardcoded_to_depth_three() {
    // A DEPTH-4 key with a 5-level origin: same shape, different depth. Without
    // this, a `depth == 3` constant would pass every other test in this file.
    let (stdout, stderr, code) = encode_keyed(
        "wsh(multi(1,@0/48'/0'/0'/2'/0/<0;1>/*))",
        &[&format!("@0={K4}")],
    );
    assert_eq!(code, 0, "{stderr}");
    let note = stderr
        .lines()
        .find(|l| l.contains(KEYED))
        .unwrap_or_else(|| panic!("expected the note, got: {stderr}"));
    assert!(
        note.contains("depth 4"),
        "must name the seated depth: {note}"
    );
    assert_eq!(
        stdout,
        "md1plckgqgqyqtdsssjsyqqcyxqqz4q3waqcl9pvz58pmltjs9tjrg0g2z0agd4urfpzanhaq3uyk3e5dv0f46nl\n\
         md1plckgqg8cdlz64mrqgdrha0m7umapumfj075dhzfzvynh66n94j5lcxlmx9ayav9mj0jjqv3sv6jjuw5l3j\n"
    );
}

#[test]
fn only_the_deeper_slot_is_named() {
    // @0: depth-3 key under a 4-level origin -> fires.
    // @1: depth-4 key under its matching 4-level BIP-48 origin -> silent.
    let (stdout, stderr, code) = encode_keyed(
        "wsh(multi(2,@0/84'/0'/0'/0/<0;1>/*,@1/48'/0'/0'/2'/<0;1>/*))",
        &[&format!("@0={K3}"), &format!("@1={K4}")],
    );
    assert_eq!(code, 0, "{stderr}");
    let note = stderr
        .lines()
        .find(|l| l.contains(KEYED))
        .unwrap_or_else(|| panic!("expected the note, got: {stderr}"));
    assert!(note.contains("@0"), "must name @0: {note}");
    assert!(
        !note.contains("@1"),
        "must NOT sweep in the matching-depth slot @1: {note}"
    );
    assert_eq!(
        stdout,
        "md1psl4vqcq9pf02ggqykcggf2qqvzrqs52uzg0dyhsvs5f5qzywnr7klmjg972nldnnhcn2zsvjp4nhcrz\n\
         md1psl4vqc9h3pxgez9hj202rg3fpjqmhfjgslnc8l2tgsm48jncdtjhdntlrpdzts0m7yfngts34qktw4z\n\
         md1psl4vqcgfmhy5npe7lf0wa6p372zc9gwrh7h9q2hyxs7s5yl6smtcxjz9m806prlsm7j5x4gl29eujtw\n\
         md1psl4vqcvt2hvvpp5wl4l0mn058ndxfl63kufyfsjwlt2vkk2nlqmlvch5n4shwf72gq2ud4u0p7e950z\n"
    );
}

/// ONE LINE PER FIRING SLOT — the rule the emitter states beside itself, and
/// the one that distinguishes this tier from F-410's joined list: each line
/// carries its own depth, level count and excess, which do not collapse into a
/// shared sentence.
///
/// WHAT THIS ROW USED TO SAY, AND WHY IT CHANGED. It used to put ONE
/// placeholder at two occurrences and assert a single line, pinning "per
/// declaration, not per occurrence". Since N1 (`design/SPEC_mdcli_mini.md`
/// R-N1a) a placeholder at two use sites with the same path expression is
/// refused outright, so that template no longer reaches the emitter at all and
/// the per-occurrence half of the rule is unconstructible through the CLI. The
/// per-declaration half is what remains observable, and it is what this row
/// now measures: two firing slots, two lines, neither swallowed.
#[test]
fn note_is_said_once_per_firing_slot() {
    let (_, stderr, code) = encode_keyed(
        "wsh(or_d(pk(@0/84'/0'/0'/0/<0;1>/*),pk(@1/48'/0'/0'/2'/0/<0;1>/*)))",
        &[&format!("@0={K3}"), &format!("@1={K4}")],
    );
    assert_eq!(code, 0, "{stderr}");
    let lines: Vec<&str> = stderr.lines().filter(|l| l.contains(KEYED)).collect();
    assert_eq!(
        lines.len(),
        2,
        "one line per firing slot, and both slots fire here: {stderr}"
    );
    assert!(lines.iter().any(|l| l.contains("@0")), "{stderr}");
    assert!(lines.iter().any(|l| l.contains("@1")), "{stderr}");
}

#[cfg(feature = "json")]
#[test]
fn json_branch_emits_the_note_too() {
    // Advisory parity: `--json` moves the artifact's SHAPE, not which advisories
    // fire. A note that vanished under `--json` would be a silent hole.
    //
    // `--force-chunked` is not incidental: this keyed payload is 118 data
    // symbols and the regular code caps a single string at 80, so the text
    // branch auto-chunks while `--json` refuses (exit 1) without the flag.
    let (stdout, stderr, code) = encode(&[
        "encode",
        "--json",
        "--force-chunked",
        "wpkh(@0/84'/0'/0'/0/*)",
        "--key",
        &format!("@0={K3}"),
    ]);
    assert_eq!(code, 0, "{stderr}");
    assert!(
        stderr.contains(KEYED),
        "expected the note on --json: {stderr}"
    );
    // The artifact is untouched, and these are the SAME two chunk strings the
    // pre-note binary printed on the text branch above — so this is a
    // cross-branch check, not a golden restating itself.
    for chunk in [
        "md1p4fm8sgqyqf02ggqqq92pq76f0qepgngqygax8adlhystu487m8803h3pxgez9hj202tutm3l094ap77",
        "md1p4fm8sgyx3zjryphwny3pl8s075k3ph2098s6h9wmxh7xz6yhqlhugfmhy5npe7lf0grskgdftf7vepg",
    ] {
        assert!(stdout.contains(chunk), "json artifact changed: {stdout}");
    }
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
        "md1pn6rtqgqyq802gggqpsq25zpa5j7pjz3xsqg36v06mlwfqhe20akwwlr0zzv3jyt0y57spsc4laxfv8ufn\n\
         md1pn6rtqgxrg3fpjqmhfjgslnc8l2tgsm48jncdtjhdntlrpdzts0m7yyamj2fsul05h5he5h24swwgvd4\n"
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
