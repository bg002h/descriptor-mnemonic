#![allow(missing_docs)]
//! What a holder sees when a card has something this version does not know (SPEC_versioning v0.1).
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

const PLAIN: &str = "md1pqpm6j8pqqxqqn59f2l6ztspjm";
/// `PLAIN` with a field of the reserved tag 0x04.
const UNKNOWN_FIELD: &str = "md1pqpm6j8pqqxqz9sg2vsrdu5ptfqxpqw8";
/// A card of version 12.
const UNKNOWN_VERSION: &str = "md1vgjtvyyy5jmpprjjtvyy49gqpsgwzyxhdmf46v9dqfmj";

#[test]
fn reader_unknown_field_is_shown_in_json_only() {
    const T3: &str = "md: codec error: md1 field 0x04 is not one this release reads\nnote: Keep the card. Use a version of md that reads it.\n";
    for verb in ["decode", "inspect"] {
        let (code, out, err) = md(&[verb, UNKNOWN_FIELD]);
        assert_eq!(code, Some(2), "{verb}");
        assert!(err.ends_with(T3), "{verb}: {err}");
        assert!(!err.contains("no keys"), "{err}");
        // The known part: the first line is the one the card without the field gives.
        let known = md(&[verb, PLAIN]).1;
        assert_eq!(out.lines().next(), known.lines().next(), "{verb}: {out}");
        assert!(
            out.lines()
                .any(|l| l == "unknown field 0x04: 16 bits, 4299"),
            "{verb}: {out}"
        );
        assert!(!out.contains("-id"), "{verb} printed an id: {out}");

        let (code, out, err) = md(&[verb, "--json", UNKNOWN_FIELD]);
        assert_eq!(code, Some(2), "{verb} --json");
        assert!(err.ends_with(T3), "{verb} --json: {err}");
        assert!(!err.contains("no keys"), "{err}");
        let flat: String = out.split_whitespace().collect();
        assert!(flat.contains(r#""unknown":[[4,"4299",16]]"#), "{out}");
        for member in [
            "md1_encoding_id",
            "wallet_descriptor_template_id",
            "wallet_policy_id",
        ] {
            assert!(!out.contains(member), "{verb} --json: {out}");
        }
    }
}

#[test]
fn reader_unknown_version_is_refused() {
    let (code, out, err) = md(&["decode", UNKNOWN_VERSION]);
    assert_eq!((code, out.as_str()), (Some(2), ""));
    assert_eq!(
        err,
        "md: codec error: md1 version 12 is not one this release reads (it reads 1)\nnote: Keep the card. Use a version of md that reads it.\n"
    );
}

#[test]
fn both_reserved_fields_are_shown_once_in_order() {
    let card = include_str!("../../../testdata/version-rule.tsv")
        .lines()
        .find(|line| line.starts_with("md1-field-4-and-5\t"))
        .unwrap()
        .split('\t')
        .nth(3)
        .unwrap();
    for verb in ["decode", "inspect"] {
        let (code, out, _) = md(&[verb, card]);
        assert_eq!(code, Some(2));
        assert_eq!(
            out.lines()
                .filter(|l| l.starts_with("unknown field "))
                .collect::<Vec<_>>(),
            [
                "unknown field 0x04: 1 bits, 80",
                "unknown field 0x05: 2 bits, c0"
            ]
        );
    }
}

/// A keyless card that states no path is not shown as the master key `m`, even
/// when it holds a field this release does not read.
#[test]
fn reader_unknown_field_card_without_a_path_is_not_shown_at_m() {
    const CARD: &str = "md1pqqgqpss3vzzny2rrs9t6fewgx2";
    for verb in ["decode", "inspect"] {
        let (code, out, err) = md(&[verb, CARD]);
        assert_eq!(code, Some(2), "{verb}");
        let shown = format!("{out}{err}");
        assert!(
            shown.contains("  @0: (md reads no path on the card)\n"),
            "{verb}: {shown}"
        );
    }
}
