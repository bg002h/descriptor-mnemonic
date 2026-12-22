#![allow(missing_docs)]
//! What a holder sees when a card has something this version does not know (FIX_pq_protect_v0_1).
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

const PLAIN: &str = "md1yq802guyqqcqhk3fxyj2ckj82";
/// `PLAIN` with a field of the reserved tag 0x04.
const UNKNOWN_FIELD: &str = "md1yq802guyqqcqgkppfjy723ymkue7kt6";
/// A card of version 12.
const UNKNOWN_VERSION: &str = "md1uzfdsssjjtvyyw2fdssj54qqxppcgscu5e7m9jgawlhg";

#[test]
fn reader_unknown_field_is_shown_in_json_only() {
    let lines = |verb, card| {
        let (code, out, err) = md(&[verb, card]);
        assert_eq!(code, Some(0), "{verb}");
        assert!(!err.contains("unknown"), "{err}");
        (out + &err)
            .lines()
            .filter(|l| !l.starts_with("md1-encoding-id"))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    for verb in ["decode", "inspect"] {
        assert_eq!(lines(verb, PLAIN), lines(verb, UNKNOWN_FIELD), "{verb}");
        let (code, out, _) = md(&[verb, "--json", UNKNOWN_FIELD]);
        assert_eq!(code, Some(0));
        let flat: String = out.split_whitespace().collect();
        assert!(flat.contains(r#""unknown":[[4,"4299",16]]"#), "{out}");
    }
}

#[test]
fn reader_unknown_version_is_refused() {
    let (code, out, err) = md(&["decode", UNKNOWN_VERSION]);
    assert_eq!((code, out.as_str()), (Some(2), ""));
    assert_eq!(
        err,
        "md: codec error: wire-format version mismatch: got 12; accepted versions: 4, 8\n"
    );
}
