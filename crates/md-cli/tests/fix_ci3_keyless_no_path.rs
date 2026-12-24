#![allow(missing_docs)]
//! `f220-keyless-card-records-no-origin` (Brian 2026-12-24): a keyless card
//! that states no key path is minted as before, with a note naming the
//! standard path of its script type; no surface shows that path as `m`.

use std::process::Command;

const WPKH: &str = "wpkh(@0/<0;1>/*)";
/// What `md encode 'wpkh(@0/<0;1>/*)'` printed before this change.
const WPKH_CARD: &str = "md1pqqgqpsqw3qj3kpgceney";
const MULTI: &str = "wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*))";
const FPS: [&str; 6] = [
    "--fingerprint",
    "@0=73c5da0a",
    "--fingerprint",
    "@1=704c7836",
    "--fingerprint",
    "@2=b8688df1",
];
const STD84: &str = "m/84'/0'/0' (on a test network m/84'/1'/0')";
const STD48: &str = "m/48'/0'/0'/2' (on a test network m/48'/1'/0'/2')";

fn md(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_md"))
        .args(args)
        .output()
        .expect("md runs");
    (
        o.status.code().expect("an exit code"),
        String::from_utf8(o.stdout).expect("utf-8 stdout"),
        String::from_utf8(o.stderr).expect("utf-8 stderr"),
    )
}

fn multi_card() -> String {
    let mut a = vec!["encode", MULTI];
    a.extend(FPS);
    let (code, out, err) = md(&a);
    assert_eq!(code, 0, "{err}");
    out.trim().to_string()
}

fn json(s: &str) -> serde_json::Value {
    serde_json::from_str(s).expect("json")
}

#[test]
fn f220_encode_keyless_names_the_standard_path_and_keeps_the_card() {
    let (code, out, err) = md(&["encode", WPKH]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(out, format!("{WPKH_CARD}\n"));
    let want = format!(
        "note: this card has no keys and states no path for @0. The standard path of this \
         script type is {STD84}."
    );
    assert!(err.contains(&want), "{err}");
    assert!(err.contains("encode again without --path"), "{err}");
}

#[test]
fn f220_encode_keyless_multisig_names_every_slot() {
    let mut a = vec!["encode", MULTI];
    a.extend(FPS);
    let (code, _, err) = md(&a);
    assert_eq!(code, 0, "{err}");
    let want =
        format!("states no path for @0, @1, @2. The standard path of this script type is {STD48}.");
    assert!(err.contains(&want), "{err}");
}

#[test]
fn f220_encode_keyless_json_carries_the_standard_path() {
    let (code, out, err) = md(&["encode", WPKH, "--json"]);
    assert_eq!(code, 0, "{err}");
    assert!(err.contains("states no path for @0"), "{err}");
    let v = json(&out);
    assert_eq!(v["phrase"], WPKH_CARD, "{v}");
    let u = &v["unstated_origins"][0];
    assert_eq!(u["slot"], 0, "{v}");
    assert_eq!(u["standard_path"], "m/84'/0'/0'", "{v}");
    assert_eq!(u["standard_path_test_network"], "m/84'/1'/0'", "{v}");
}

#[test]
fn f220_control_a_stated_path_draws_no_note() {
    for args in [
        vec!["encode", WPKH, "--path", "m/84'/0'/0'"],
        vec!["encode", "wpkh(@0/84'/0'/0'/<0;1>/*)"],
    ] {
        let mut args = args;
        args.push("--json");
        let (code, out, err) = md(&args);
        assert_eq!(code, 0, "{err}");
        assert!(!err.contains("states no path"), "{err}");
        assert!(!out.contains("unstated_origins"), "{out}");
    }
}

#[test]
fn f220_inspect_and_decode_never_show_the_path_as_m() {
    let multi = multi_card();
    for verb in ["inspect", "decode"] {
        let (code, out, err) = md(&[verb, WPKH_CARD]);
        assert_eq!(code, 0, "{err}");
        let all = format!("{out}{err}");
        assert!(!all.contains("@0: m\n"), "{verb}: {all}");
        let want = format!("  @0: (the card states no path; the standard one is {STD84})");
        assert!(all.contains(&want), "{verb}: {all}");

        let (code, out, err) = md(&[verb, &multi]);
        assert_eq!(code, 0, "{err}");
        let all = format!("{out}{err}");
        assert!(!all.contains("/m]"), "{verb}: {all}");
        let want =
            format!("  @1: [704c7836] (the card states no path; the standard one is {STD48})");
        assert!(all.contains(&want), "{verb}: {all}");
    }
}

#[test]
fn f220_inspect_and_decode_json_carry_the_standard_path() {
    for verb in ["inspect", "decode"] {
        let (code, out, err) = md(&[verb, WPKH_CARD, "--json"]);
        assert_eq!(code, 0, "{err}");
        let v = json(&out);
        assert_eq!(
            v["unstated_origins"][0]["standard_path"], "m/84'/0'/0'",
            "{v}"
        );
    }
}

#[test]
fn f220_unseatable_warning_does_not_say_m() {
    let (code, _, err) = md(&["encode", MULTI]);
    assert_eq!(code, 0, "{err}");
    assert!(!err.contains("all declare m."), "{err}");
    let want = format!("@0, @1, @2 all state no path (the standard one is {STD48}).");
    assert!(err.contains(&want), "{err}");
}
