#![allow(missing_docs)]
//! What every `md` reader does with a card a newer writer might make: one with
//! a field (TLV) this build does not know, and one of a wire version this build
//! does not read. `reader_unknown_field.rs` holds the rows for `decode` and
//! `inspect` of a single-string card; these are the rest.
//!
//! Names ending `_wanted` pin behaviour to keep (SPEC_versioning v0.1).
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

const T3: &str = "md1 field 0x04 is not one this release reads\nnote: Keep the card. Use a version of md that reads it.";

fn run(head: &[&str], tail: &[&str]) -> (Option<i32>, String, String) {
    md(&[head, tail].concat())
}

/// `wpkh(@0/<0;1>/*)` keyless, one string.
const PLAIN: &str = "md1pqpm6j8pqqxqqn59f2l6ztspjm";
/// `PLAIN` with a field of the reserved tag 0x04.
const UNKNOWN: &str = "md1pqpm6j8pqqxqz9sg2vsrdu5ptfqxpqw8";
/// The same template with the public key, two chunks.
const KEYED: [&str; 2] = [
    "md1pu0y3qgqyq802guyqqcqd29qqqqqqq8jxzqdlwfstzrksdxjxm2ytrwzdxytgd9qudmekcgyqzydaf9k5xzle",
    "md1pu0y3qgxw9ra3sr33q8wywp7lr7errxlke80qvpuacg07005jcne0v3pr4fejqyqn63y95kv3wxr9ujetdg",
];
/// `KEYED` with the same unknown field.
const KEYED_UNKNOWN: [&str; 3] = [
    "md1pccm3qsqyq802guyqqcqgkppfjd29qqqqqqq8jxzqdlwfstzrksdqsfhutz0cz58wl",
    "md1pccm3qs8frd4z93hpxnz95xjswxaumvyr8z37ccpccsrhz8ql03lgtjfg92pkwf9pw",
    "md1pccm3qs2gcehakfmcrq08wzrlnmayky7tmygga2wvspqy75fpdqvukzfeskey8x3",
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

#[test]
fn unknown_field_json_of_a_chunked_card_shows_it_wanted() {
    for verb in ["decode", "inspect"] {
        let (code, out, err) = run(&[verb, "--json"], &KEYED_UNKNOWN);
        assert_eq!(code, Some(2), "{verb}: {err}");
        assert!(
            err.ends_with(&format!("md: codec error: {T3}\n")),
            "{verb}: {err}"
        );
        let flat: String = out.split_whitespace().collect();
        assert!(flat.contains(r#""unknown":[[4,"4299",16]]"#), "{out}");
        for member in [
            "md1_encoding_id",
            "wallet_descriptor_template_id",
            "wallet_policy_id",
        ] {
            assert!(!out.contains(member), "{verb}: {out}");
        }
    }
}

/// Exit 2, nothing on stdout, the unknown-field line.
fn assert_refused_field(head: &[&str], cards: &[&str]) {
    assert_eq!(
        run(head, cards),
        (Some(2), String::new(), format!("md: codec error: {T3}\n")),
        "{head:?}"
    );
}

#[test]
fn unknown_field_verify_does_not_say_ok_wanted() {
    let t = template_args(true);
    let t: Vec<&str> = t.iter().map(String::as_str).collect();
    let head = [&["verify"][..], &t].concat();
    assert_eq!(run(&head, &KEYED).1, "OK\n");
    assert_refused_field(&head, &KEYED_UNKNOWN);

    let t = template_args(false);
    let t: Vec<&str> = t.iter().map(String::as_str).collect();
    let head = [&["verify"][..], &t].concat();
    assert_eq!(run(&head, &[PLAIN]).1, "OK\n");
    assert_refused_field(&head, &[UNKNOWN]);
}

#[test]
fn unknown_field_verify_against_says_not_spend_equal_wanted() {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let known = dir.join("new-key-kinds-known.md1");
    std::fs::write(&known, KEYED.join("\n")).unwrap();
    let known = known.to_str().unwrap();
    // The card's paths are test paths (coin type 1h).
    let head = [
        "descriptor",
        "--network",
        "signet",
        "--verify-against",
        known,
    ];
    let (code, _, err) = run(&head, &KEYED);
    assert_eq!(code, Some(0), "{err}");
    assert_refused_field(&head, &KEYED_UNKNOWN);
}

/// Versions that are even, unassigned, and neither 0 nor 2.
const UNASSIGNED: [u8; 4] = [6, 10, 12, 14];

/// `card` with its header's version set to `v` and a fresh checksum. Both
/// headers hold the version in the first 5-bit symbol.
fn at_version(card: &str, v: u8) -> String {
    let (mut bytes, bits) = md_codec::codex32::unwrap_string(card).unwrap();
    bytes[0] = (bytes[0] & 0x07) | (v << 3);
    md_codec::codex32::wrap_payload(&bytes, bits).unwrap()
}

/// A single string, a one-chunk set and a two-chunk set, all at version `v`.
fn cards_at(v: u8) -> [Vec<String>; 3] {
    let plain = md_codec::decode::decode_md1_string(PLAIN).unwrap();
    let one_chunk = md_codec::chunk::split(&plain).unwrap();
    assert_eq!(one_chunk.len(), 1);
    [
        vec![at_version(PLAIN, v)],
        vec![at_version(&one_chunk[0], v)],
        KEYED.iter().map(|c| at_version(c, v)).collect(),
    ]
}

fn mismatch(v: u8) -> String {
    format!("md1 version {v} is not one this release reads (it reads 1)")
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
                    format!(
                        "md: codec error: {}\nnote: Keep the card. Use a version of md that reads it.\n",
                        mismatch(v)
                    ),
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

#[test]
fn an_older_card_names_the_md_that_reads_it() {
    const OLDER: &str = "note: Keep the card. It may be an older one, which md 0.24.0 reads: https://github.com/bg002h/descriptor-mnemonic/releases/tag/descriptor-mnemonic-md-cli-v0.24.0";
    const OTHER: &str = "note: Keep the card. Use a version of md that reads it.";
    let older: &[u8] = &[4, 8, 9, 17, 20, 24];
    let other: &[u8] = &[0, 2, 3, 5, 7, 16, 25, 31];
    for (versions, note) in [(older, OLDER), (other, OTHER)] {
        for &v in versions {
            for cards in cards_at(v) {
                let cards: Vec<&str> = cards.iter().map(String::as_str).collect();
                assert_eq!(
                    run(&["decode"], &cards),
                    (
                        Some(2),
                        String::new(),
                        format!("md: codec error: {}\n{note}\n", mismatch(v))
                    ),
                    "v{v} {cards:?}"
                );
            }
        }
    }
    // A card that an earlier md made.
    let first = include_str!("../../../testdata/old-md1.txt")
        .lines()
        .next()
        .unwrap();
    let cards: Vec<&str> = first.split_whitespace().collect();
    let (code, out, err) = run(&["decode"], &cards);
    assert_eq!((code, out.as_str()), (Some(2), ""), "{err}");
    assert!(err.ends_with(&format!("{OLDER}\n")), "{err}");
}

/// `card` with its last character changed: one correctable error.
fn damaged(card: &str) -> String {
    let mut s = card.to_owned();
    let last = s.pop().unwrap();
    s.push(if last == 'q' { 'p' } else { 'q' });
    s
}

#[test]
fn unsupported_version_repair_keeps_one_cards_correction_and_exits_22_wanted() {
    for v in [10, 12, 14] {
        for cards in &cards_at(v)[..2] {
            let (code, out, err) = run(&["repair"], &[&damaged(&cards[0])]);
            assert_eq!(code, Some(22), "v{v}: {err}");
            assert!(err.contains("Keep the card."));
            assert!(out.contains(&cards[0]), "{out}");
            let said: Vec<&str> = err
                .lines()
                .filter(|l| l.starts_with("md: repair:"))
                .collect();
            assert_eq!(
                said,
                [format!("md: repair: corrected, but {}", mismatch(v))],
                "{err}"
            );
            assert!(!err.contains("newer md"), "{err}");
        }
    }
}

#[test]
fn unsupported_version_damaged_or_mixed_chunk_set_is_refused_wanted() {
    for v in UNASSIGNED {
        let [_, _, set] = cards_at(v);
        let bad = damaged(&set[0]);
        let mixed: [[&str; 2]; 2] = [[&set[0], KEYED[1]], [KEYED[0], &set[1]]];
        for cards in mixed {
            for verb in ["repair", "decode", "address"] {
                let (code, out, err) = run(&[verb], &cards);
                assert_eq!((code, out.as_str()), (Some(2), ""), "v{v} {verb}: {err}");
                assert!(err.contains(&mismatch(v)), "v{v} {verb}: {err}");
            }
        }
        // Readers without correction stop at a damaged checksum.
        let damaged_set: [&str; 2] = [&bad, &set[1]];
        for verb in ["decode", "address"] {
            let (code, out, err) = run(&[verb], &damaged_set);
            assert_eq!((code, out.as_str()), (Some(2), ""), "v{v} {verb}: {err}");
        }
        let (code, out, err) = run(&["repair"], &damaged_set);
        assert_eq!(code, Some(22), "v{v}: {err}");
        assert!(err.contains("Keep the card."));
        for card in &set {
            assert!(out.lines().any(|l| l == card), "{out}");
        }
        assert_eq!(err.matches("corrected, but ").count(), 1, "{err}");
        assert!(
            err.contains(&format!("md: repair: corrected, but {}", mismatch(v))),
            "{err}"
        );
    }
}
