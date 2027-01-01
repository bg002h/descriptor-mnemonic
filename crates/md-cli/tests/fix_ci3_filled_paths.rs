#![allow(missing_docs)]
//! `bh1125-r1-m4-fill-unannounced`: every derivation path md fills in itself
//! is named on stderr (and in `--json`), with the way to give the right one.
//! A path the key's own header contradicts is refused.
//!
//! The keys are published test-vector keys ("abandon ... about").

use std::process::Command;

/// `m/84'/1'/0'`, depth 3.
const KA: &str = "tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M";
/// `m/48'/1'/0'/2'`, depth 4.
const KB: &str = "tpubDFH9dgzveyD8zTbPUFuLrGmCydNvxehyNdUXKJAQN8x4aZ4j6UZqGfnqFrD4NqyaTVGKbvEW54tsvPTK2UoSbCC1PJY8iCNiwTL3RWZEheQ";
const V_ROW1: &str = include_str!("fixtures/seating/v-ap-row1-e2e.txt");
/// The keyless 2-of-2 policy card that states no path.
const DEFAULT_KEYLESS: &str = "md1pqggqpsgwzzsgjdamx9rutn2h";

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

fn md(args: &[&str]) -> Out {
    let o = Command::new(env!("CARGO_BIN_EXE_md"))
        .args(args)
        .output()
        .expect("md runs");
    Out {
        code: o.status.code().expect("an exit code"),
        stdout: String::from_utf8(o.stdout).expect("utf-8 stdout"),
        stderr: String::from_utf8(o.stderr).expect("utf-8 stderr"),
    }
}

fn md1_lines(s: &str) -> Vec<&str> {
    s.lines().filter(|l| l.starts_with("md1")).collect()
}

/// The one stderr line that names a filled path.
fn fill_line(o: &Out) -> String {
    let found: Vec<&str> = o
        .stderr
        .lines()
        .filter(|l| l.contains("no path was given for"))
        .collect();
    assert_eq!(found.len(), 1, "one line names the fill:\n{}", o.stderr);
    found[0].to_string()
}

fn assert_names(line: &str, needles: &[&str]) {
    for n in needles {
        assert!(line.contains(n), "missing {n:?}: {line}");
    }
}

#[test]
fn bh1125_r1_m4_encode_names_the_path_it_filled() {
    let key = format!("@0={KA}");
    let o = md(&[
        "encode",
        "pkh(@0/<0;1>/*)",
        "--network",
        "signet",
        "--key",
        &key,
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_names(
        &fill_line(&o),
        &[
            "warning: ",
            "@0",
            "m/44'/1'/0'",
            "--network signet",
            "--path",
            "after @0 in the template",
        ],
    );
}

#[test]
fn bh1125_r1_m4_encode_json_names_the_path_it_filled() {
    let key = format!("@0={KA}");
    let o = md(&[
        "encode",
        "wpkh(@0/<0;1>/*)",
        "--network",
        "signet",
        "--key",
        &key,
        "--json",
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_names(&fill_line(&o), &["@0", "m/84'/1'/0'"]);
    let v: serde_json::Value = serde_json::from_str(&o.stdout).expect("json");
    assert_eq!(v["filled_origins"][0]["slot"], 0, "{v}");
    assert_eq!(v["filled_origins"][0]["path"], "m/84'/1'/0'", "{v}");
    let remedy = v["filled_origins"][0]["remedy"].as_str().expect("remedy");
    assert!(remedy.contains("--path"), "{remedy}");
}

#[test]
fn bh1125_r1_m4_encode_names_every_filled_slot() {
    let a = format!("@0={KB}");
    let o = md(&[
        "encode",
        "wsh(sortedmulti(1,@0/<0;1>/*))",
        "--network",
        "signet",
        "--key",
        &a,
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_names(&fill_line(&o), &["@0", "m/48'/1'/0'/2'"]);
}

#[test]
fn bh1125_r1_m4_control_a_given_path_is_not_announced() {
    let key = format!("@0={KA}");
    for extra in [
        vec!["encode", "wpkh(@0/<0;1>/*)", "--path", "m/84'/1'/0'"],
        vec!["encode", "wpkh(@0/84'/1'/0'/<0;1>/*)"],
    ] {
        let mut args = extra;
        args.extend(["--network", "signet", "--key", &key, "--json"]);
        let o = md(&args);
        assert_eq!(o.code, 0, "{}", o.stderr);
        assert!(!o.stderr.contains("no path was given"), "{}", o.stderr);
        assert!(!o.stdout.contains("filled_origins"), "{}", o.stdout);
    }
}

#[test]
fn bh1125_r1_m4_verify_names_the_path_it_filled() {
    let key = format!("@0={KA}");
    let t = "wpkh(@0/<0;1>/*)";
    let card = md(&["encode", t, "--network", "signet", "--key", &key]);
    assert_eq!(card.code, 0, "{}", card.stderr);
    let mut args = vec!["verify"];
    args.extend(md1_lines(&card.stdout));
    args.extend(["--template", t, "--network", "signet", "--key", &key]);
    let o = md(&args);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_names(
        &fill_line(&o),
        &["warning: ", "@0", "m/84'/1'/0'", "--path"],
    );
}

#[test]
fn bh1125_r1_m4_verify_refuses_a_fill_the_key_header_contradicts() {
    let a = format!("@0={KA}");
    let b = format!("@0={KB}");
    let t = "wpkh(@0/<0;1>/*)";
    let card = md(&["encode", t, "--network", "signet", "--key", &a]);
    assert_eq!(card.code, 0, "{}", card.stderr);
    let mut args = vec!["verify"];
    args.extend(md1_lines(&card.stdout));
    args.extend(["--template", t, "--network", "signet", "--key", &b]);
    let o = md(&args);
    assert_eq!(o.code, 2, "stdout={} stderr={}", o.stdout, o.stderr);
    assert_eq!(o.stdout, "");
    assert_names(
        &o.stderr,
        &["no origin was given for @0", "in the template"],
    );
}

#[test]
fn bh1125_r1_m4_compose_names_the_paths_it_wrote() {
    let args = ["compose", "--wrapper", "wsh", "--spend-path", "2of2"];
    let o = md(&args);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let line = o
        .stderr
        .lines()
        .find(|l| l.contains("md wrote these paths"))
        .unwrap_or_else(|| panic!("compose names no path:\n{}", o.stderr));
    assert_names(
        line,
        &[
            "warning: ",
            "@0 m/48'/0'/0'/2'",
            "@1 m/48'/0'/1'/2'",
            "md encode",
        ],
    );
    let mut j = args.to_vec();
    j.push("--json");
    let o = md(&j);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert!(o.stderr.contains("md wrote these paths"), "{}", o.stderr);
    let v: serde_json::Value = serde_json::from_str(&o.stdout).expect("json");
    assert_eq!(v["filled_origins"][1]["slot"], 1, "{v}");
    assert_eq!(v["filled_origins"][1]["path"], "m/48'/0'/1'/2'", "{v}");
}

#[test]
fn bh1125_r1_m4_seating_names_the_path_it_filled() {
    let mk: Vec<&str> = V_ROW1
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("mk1"))
        .collect();
    for emit in [false, true] {
        let mut args = vec!["descriptor", DEFAULT_KEYLESS];
        for c in &mk {
            args.extend(["--from-mk1", c]);
        }
        if emit {
            args.extend(["--emit", "md1"]);
        }
        let o = md(&args);
        assert_eq!(o.code, 0, "{}", o.stderr);
        let line = o
            .stderr
            .lines()
            .find(|l| l.contains("md wrote m/48'/0'/0'/2'"))
            .unwrap_or_else(|| panic!("seating names no path:\n{}", o.stderr));
        assert_names(line, &["@0", "@1", "key card"]);
    }
}

#[test]
fn descriptor_template_reports_only_implicit_origins_in_json() {
    let key = format!("@0={KA}");
    let common = [
        "descriptor",
        "--template",
        "wpkh(@0/<0;1>/*)",
        "--network",
        "signet",
        "--key",
        &key,
        "--json",
    ];
    let mut args = common.to_vec();
    args.extend(["--fingerprint", "@0=12345678"]);
    let o = md(&args);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let v: serde_json::Value = serde_json::from_str(&o.stdout).unwrap();
    let fills = v["filled_origins"].as_array().expect("template fill");
    assert_eq!(fills.len(), 1);
    assert_eq!(fills[0]["slot"], 0);
    assert_eq!(fills[0]["path"], "m/84'/1'/0'");
    assert!(fills[0]["remedy"].as_str().unwrap().contains("--key"));
    args.extend(["--path", "bip84"]);
    for input in [&args[..], &common[..]] {
        let o = md(input);
        assert_eq!(o.code, 0, "{}", o.stderr);
        assert!(!o.stdout.contains("filled_origins"));
    }
}

#[test]
fn template_path_refusals_describe_the_actual_input() {
    for verb in ["address", "descriptor"] {
        let args = [
            verb,
            "--template",
            "wpkh(@0/<0;1>/*)",
            "--network",
            "signet",
            "--key",
        ];
        let a = format!("@0={KA}");
        let b = format!("@0={KB}");
        let mut explicit = args.to_vec();
        explicit.extend([&a, "--path", "m/84/1/0"]);
        let out = md(&explicit);
        assert_eq!(out.code, 2);
        assert!(out.stderr.contains("shell"), "{}", out.stderr);
        if verb == "address" {
            continue;
        }
        let mut implicit = args.to_vec();
        implicit.extend([&b, "--fingerprint", "@0=12345678"]);
        let out = md(&implicit);
        assert_eq!(out.code, 2);
        assert!(
            out.stderr.contains("standard") && !out.stderr.contains("on the card"),
            "{}",
            out.stderr
        );
    }
}
