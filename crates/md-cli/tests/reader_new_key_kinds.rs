#![allow(missing_docs)]
//! What every `md` reader does with a card a newer writer might make: one with
//! a field (TLV) this build does not know, and one of a wire version this build
//! does not read. `reader_unknown_field.rs` holds the rows for `decode` and
//! `inspect` of a single-string card; these are the rest.
//!
//! Names ending `_wanted` pin behaviour to keep. Names ending
//! `_says_nothing_today` / `_today` pin behaviour that is a finding: a notice,
//! when one is built, is meant to turn them red.
//!
//! All keys are the public "abandon ... about" test vector (signet/testnet path).

use std::process::Command;

fn md(args: &[&str]) -> (Option<i32>, String, String) {
    let o = Command::new(assert_cmd::cargo::cargo_bin("md"))
        .args(args)
        .output()
        .unwrap();
    (
        o.status.code(),
        String::from_utf8(o.stdout).unwrap(),
        String::from_utf8(o.stderr).unwrap(),
    )
}

fn run(head: &[&str], tail: &[&str]) -> (Option<i32>, String, String) {
    md(&[head, tail].concat())
}

/// `wpkh(@0/<0;1>/*)` keyless, one string.
const PLAIN: &str = "md1yq802guyqqcqhk3fxyj2ckj82";
/// `PLAIN` with a field of the reserved tag 0x04.
const UNKNOWN: &str = "md1yq802guyqqcqgkppfjy723ymkue7kt6";
/// The same template with the public key, two chunks.
const KEYED: [&str; 2] = [
    "md1fqn23qspqpm6j8pqqxqp2sg8jxzqdlwfstzrksdxjxm2ytrwzdxytgd9qudmekcgxw9rs7hvnurvrgj9jm",
    "md1fqn23qswccpccsrhz8ql03lv33n0mvnhsxq7wuy8l8h6fvfuhkgs365ueqzqfagjz6q2sqkkq4f788gz",
];
/// `KEYED` with the same unknown field.
const KEYED_UNKNOWN: [&str; 2] = [
    "md1f7putqspqpm6j8pqqxqp2sg8jxzqdlwfstzrksdxjxm2ytrwzdxytgd9qudmekcgxw9ra3sqsx5t8hv6ckhpx",
    "md1f7putqst33q8wywp7lr7errxlke80qvpuacg07005jcne0v3pr4fejqyqn63y95ytqs5eqd85pjpgvuxdts",
];
/// `mk1` cards for the key, to seat into the keyless cards.
const MK1: [&str; 2] = [
    "mk1qpx9yupqqsq52a6af4eutks2zvzrtp70qqqqqqpu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpmsj65nvrj4f93phaj",
    "mk1qpx9yupp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysksc5n3c5ed7f7tcm7x57n",
];

fn template_args(xpub_key: bool) -> Vec<String> {
    let mut a = vec![
        "--template".into(),
        "wpkh(@0/<0;1>/*)".into(),
        "--path".into(),
        "m/84'/1'/0'".into(),
    ];
    if xpub_key {
        a.push("--key".into());
        a.push(format!("@0={XPUB}"));
    }
    a
}

const XPUB: &str = "xpub6BemYiVNp19ZzjaAh6XdDYUzQcjKjq28jwc433FMsQRbhvzaAXkCEQfUJCUrFPjpLLgd2wXsQQa2pGs5h1gEGh9DABJeZCM33t8wDD4p7tF";

/// Every reading command on the unknown-field card gives the exit code, the
/// stdout and the stderr it gives for the card without the field.
fn assert_same_as_known(head: &[&str], known: &[&str], unknown: &[&str]) {
    let k = run(head, known);
    let u = run(head, unknown);
    assert_eq!(k.0, Some(0), "{head:?}: {}", k.2);
    assert_eq!(u, k, "{head:?}");
}

#[test]
fn unknown_field_address_and_descriptor_give_a_result_and_say_nothing_today() {
    for extra in [&[][..], &["--json"][..]] {
        for verb in ["address", "descriptor"] {
            let head = [&[verb][..], extra].concat();
            assert_same_as_known(&head, &KEYED, &KEYED_UNKNOWN);
            let seated = [&head[..], &["--network", "testnet"]].concat();
            let seat = |card| vec![card, "--from-mk1", MK1[0], "--from-mk1", MK1[1]];
            assert_same_as_known(&seated, &seat(PLAIN), &seat(UNKNOWN));
        }
    }
    let (code, out, _) = run(&["address"], &KEYED_UNKNOWN);
    assert_eq!(
        (code, out.as_str()),
        (Some(0), "bc1q6rz28mcfaxtmd6v789l9rrlrusdprr9p276ldv\n")
    );
}

#[test]
fn unknown_field_shape_key_and_repair_say_nothing_today() {
    assert_same_as_known(&["shape-key"], &KEYED, &KEYED_UNKNOWN);
    assert_same_as_known(&["shape-key"], &[PLAIN], &[UNKNOWN]);
    for (known, unknown) in [(&KEYED[..], &KEYED_UNKNOWN[..]), (&[PLAIN], &[UNKNOWN])] {
        for head in [&["repair"][..], &["repair", "--json"]] {
            let (code, out, err) = run(head, unknown);
            assert_eq!(code, Some(0), "{err}");
            assert!(unknown.iter().all(|c| out.contains(c)), "{out}");
            // Nothing beyond what the known card gets.
            assert_eq!(err, run(head, known).2);
        }
    }
}

#[test]
fn unknown_field_decode_inspect_bytecode_of_a_chunked_card_give_no_hint_today() {
    assert_same_as_known(&["decode"], &KEYED, &KEYED_UNKNOWN);
    let lines = |card: &[&str]| {
        let (code, out, err) = run(&["inspect"], card);
        assert_eq!(code, Some(0), "{err}");
        let out: Vec<String> = out
            .lines()
            .filter(|l| !l.starts_with("md1-encoding-id"))
            .map(str::to_owned)
            .collect();
        (out, err)
    };
    assert_eq!(lines(&KEYED_UNKNOWN), lines(&KEYED));
    // `bytecode` prints a longer payload and no word about why.
    for (card, bits) in [(&KEYED[..], 598), (&KEYED_UNKNOWN[..], 628)] {
        let (code, out, err) = run(&["bytecode"], card);
        assert_eq!(code, Some(0));
        assert!(out.starts_with(&format!("payload-bits: {bits}\n")), "{out}");
        assert!(!err.contains("unknown"), "{err}");
    }
    let (code, out, _) = run(&["bytecode", "--json"], &KEYED_UNKNOWN);
    assert_eq!(code, Some(0));
    assert!(!out.contains("unknown"), "{out}");
}

#[test]
fn unknown_field_json_of_a_chunked_card_shows_it_wanted() {
    for verb in ["decode", "inspect"] {
        let (code, out, _) = run(&[verb, "--json"], &KEYED_UNKNOWN);
        assert_eq!(code, Some(0));
        let flat: String = out.split_whitespace().collect();
        assert!(flat.contains(r#""unknown":[[4,"4299",16]]"#), "{out}");
    }
}

#[test]
fn unknown_field_verify_does_not_say_ok_wanted() {
    let t = template_args(true);
    let t: Vec<&str> = t.iter().map(String::as_str).collect();
    assert_eq!(run(&[&["verify"][..], &t].concat(), &KEYED).1, "OK\n");
    let (code, out, err) = run(&[&["verify"][..], &t].concat(), &KEYED_UNKNOWN);
    assert_eq!((code, out.as_str()), (Some(1), ""));
    // The refusal names the size, not the unknown field, and its hint is about
    // fingerprints.
    assert!(
        err.starts_with("md: MISMATCH: expected 598-bit payload, got 628-bit (75 vs 79 bytes)\n"),
        "{err}"
    );
    assert!(!err.contains("unknown"), "{err}");

    let t = template_args(false);
    let t: Vec<&str> = t.iter().map(String::as_str).collect();
    let head = [&["verify"][..], &t].concat();
    assert_eq!(run(&head, &[PLAIN]).1, "OK\n");
    let (code, out, err) = run(&head, &[UNKNOWN]);
    assert_eq!((code, out.as_str()), (Some(1), ""));
    assert!(err.starts_with("md: MISMATCH: "), "{err}");
}

#[test]
fn unknown_field_verify_against_says_not_spend_equal_wanted() {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let known = dir.join("new-key-kinds-known.md1");
    std::fs::write(&known, KEYED.join("\n")).unwrap();
    let known = known.to_str().unwrap();
    let (code, _, err) = run(&["descriptor", "--verify-against", known], &KEYED);
    assert_eq!(code, Some(0), "{err}");
    let (code, _, err) = run(&["descriptor", "--verify-against", known], &KEYED_UNKNOWN);
    assert_eq!(code, Some(1), "{err}");
    assert!(
        err.starts_with("md: --verify-against: NOT spend-equal — the STRUCTURE half differs."),
        "{err}"
    );
}

/// Versions that are even, unassigned, and neither 0 nor 2.
const UNASSIGNED: [u8; 4] = [6, 10, 12, 14];

/// `card` with its header's version set to `v` and a fresh checksum. A single
/// header holds the version in bits 3..0 of the first symbol, a chunk header in
/// bits 4..1.
fn at_version(card: &str, v: u8, chunk: bool) -> String {
    let (mut bytes, bits) = md_codec::codex32::unwrap_string(card).unwrap();
    bytes[0] = if chunk {
        (bytes[0] & 0x0f) | (v << 4)
    } else {
        (bytes[0] & 0x87) | (v << 3)
    };
    md_codec::codex32::wrap_payload(&bytes, bits).unwrap()
}

/// A single string, a one-chunk set and a two-chunk set, all at version `v`.
fn cards_at(v: u8) -> [Vec<String>; 3] {
    let plain = md_codec::decode::decode_md1_string(PLAIN).unwrap();
    let one_chunk = md_codec::chunk::split(&plain).unwrap();
    assert_eq!(one_chunk.len(), 1);
    [
        vec![at_version(PLAIN, v, false)],
        vec![at_version(&one_chunk[0], v, true)],
        KEYED.iter().map(|c| at_version(c, v, true)).collect(),
    ]
}

fn mismatch(v: u8) -> String {
    format!("wire-format version mismatch: got {v}; accepted versions: 4, 8")
}

#[test]
fn unsupported_version_is_refused_by_every_reader_naming_it_wanted() {
    let t = template_args(false);
    let t: Vec<&str> = t.iter().map(String::as_str).collect();
    let verify = [&["verify"][..], &t].concat();
    let heads: [&[&str]; 11] = [
        &["decode"],
        &["decode", "--json"],
        &["inspect"],
        &["inspect", "--json"],
        &["bytecode"],
        &["bytecode", "--json"],
        &["descriptor"],
        &["address"],
        &["address", "--json"],
        &["shape-key"],
        &verify,
    ];
    for v in UNASSIGNED {
        for cards in cards_at(v) {
            let cards: Vec<&str> = cards.iter().map(String::as_str).collect();
            for head in heads {
                let got = run(head, &cards);
                let want = (
                    Some(2),
                    String::new(),
                    format!("md: codec error: {}\n", mismatch(v)),
                );
                assert_eq!(got, want, "v{v} {head:?} {cards:?}");
            }
            for head in [&["repair"][..], &["repair", "--json"]] {
                let (code, out, err) = run(head, &cards);
                assert_eq!((code, out.as_str()), (Some(2), ""), "v{v} {head:?}");
                assert!(
                    err.starts_with(&format!("md: repair: {}\n", mismatch(v))),
                    "{err}"
                );
            }
        }
    }
}

/// No released v0.x wrote anything but version 0, so its strings begin `q`
/// (single, and everything before v0.11), `s` (divergent paths) or `z` (chunk).
#[test]
fn unassigned_version_cards_do_not_start_like_any_v0x_string_wanted() {
    for v in UNASSIGNED {
        for cards in cards_at(v) {
            for card in cards {
                let first = card.chars().nth(3).unwrap();
                assert!(!"qsz".contains(first), "v{v}: {card}");
            }
        }
    }
}

/// `card` with its last character changed: one correctable error.
fn damaged(card: &str) -> String {
    let mut s = card.to_owned();
    let last = s.pop().unwrap();
    s.push(if last == 'q' { 'p' } else { 'q' });
    s
}

const NEWER: &str = "take the corrected card to a newer md, which may read wire version";
const NEVER: &str = "this looks like a pre-v0.30 or misread card; no md release reads wire version";

#[test]
fn unsupported_version_repair_keeps_one_cards_correction_and_exits_22_wanted() {
    for v in [10, 12, 14] {
        for cards in &cards_at(v)[..2] {
            let (code, out, err) = run(&["repair"], &[&damaged(&cards[0])]);
            assert_eq!(code, Some(22), "v{v}: {err}");
            assert!(out.contains(&cards[0]), "{out}");
            assert!(err.contains(&format!("{NEWER} {v}\n")), "{err}");
        }
    }
}

/// 6 is below the newest version this build reads (8), so `repair` calls it
/// dead. Installed copies would go on saying so if 6 were ever assigned.
#[test]
fn unsupported_version_6_repair_says_no_release_reads_it_today() {
    for cards in &cards_at(6)[..2] {
        let (code, out, err) = run(&["repair"], &[&damaged(&cards[0])]);
        assert_eq!(code, Some(22), "{err}");
        assert!(out.contains(&cards[0]), "{out}");
        assert!(err.contains(&format!("{NEVER} 6\n")), "{err}");
    }
}

#[test]
fn unsupported_version_damaged_or_mixed_chunk_set_is_refused_wanted() {
    for v in UNASSIGNED {
        let [_, _, set] = cards_at(v);
        let bad = damaged(&set[0]);
        let cases: [[&str; 2]; 3] = [[&bad, &set[1]], [&set[0], KEYED[1]], [KEYED[0], &set[1]]];
        for cards in cases {
            for verb in ["repair", "decode", "address"] {
                let (code, out, err) = run(&[verb], &cards);
                assert_eq!((code, out.as_str()), (Some(2), ""), "v{v} {verb}: {err}");
                // Readers without correction stop at a damaged checksum.
                if verb == "repair" || cards[0] != bad {
                    assert!(err.contains(&mismatch(v)), "v{v} {verb}: {err}");
                }
            }
        }
    }
}
