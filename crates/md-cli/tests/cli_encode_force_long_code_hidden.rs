//! `md encode --force-long-code` is hidden (FIX_md_deadcode_g3, md-2): absent
//! from `--help`, `-h` and `gui-schema`, but it still refuses with the same
//! text and exit 64, before `--in` is read.

#![allow(missing_docs)]

use assert_cmd::Command;

const REFUSAL: &str = "md: the long BCH code was removed in v0.12.0; md1 is regular-code-only (payloads >400 bits are chunked)\n";

fn md(args: &[&str]) -> (Option<i32>, String, String) {
    let o = Command::cargo_bin("md")
        .unwrap()
        .args(args)
        .output()
        .unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn encode_help_omits_force_long_code() {
    for flag in ["--help", "-h"] {
        let (code, out, _) = md(&["encode", flag]);
        assert_eq!(code, Some(0));
        assert!(
            out.contains("Encode a wallet policy into MD backup string(s)"),
            "{flag}: {out}"
        );
        assert!(!out.contains("--force-long-code"), "{flag}: {out}");
    }
}

#[cfg(feature = "json")]
#[test]
fn gui_schema_omits_force_long_code() {
    let (code, out, _) = md(&["gui-schema"]);
    assert_eq!(code, Some(0));
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let subs = v["subcommands"].as_array().expect("subcommands array");
    let enc = subs
        .iter()
        .find(|s| s["name"] == "encode")
        .expect("encode subcommand");
    let names: Vec<&str> = enc["flags"]
        .as_array()
        .expect("flags array")
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert!(!names.contains(&"--force-long-code"), "{names:?}");
    assert!(names.contains(&"--force-chunked"), "{names:?}");
    assert!(names.contains(&"--policy-id-fingerprint"), "{names:?}");
}

#[test]
fn force_long_code_still_refused() {
    let (code, out, err) = md(&["encode", "wpkh(@0/<0;1>/*)", "--force-long-code"]);
    assert_eq!(code, Some(64));
    assert_eq!(out, "");
    assert_eq!(err, REFUSAL);
}

#[test]
fn force_long_code_refused_before_in_is_read() {
    let (code, out, err) = md(&[
        "encode",
        "--in",
        "/nonexistent/md-dc-g3/missing.txt",
        "--force-long-code",
    ]);
    assert_eq!(code, Some(64));
    assert_eq!(out, "");
    assert_eq!(err, REFUSAL);
}
