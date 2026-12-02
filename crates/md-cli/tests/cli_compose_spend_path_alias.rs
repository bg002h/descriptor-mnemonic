//! `md compose --spend-path` is the flag's name (one SPEND path); `--path`, its
//! old spelling, is kept as a HIDDEN clap alias. The alias must parse to the
//! very same argument: byte-identical stdout and stderr and the same exit code
//! as `--spend-path`, on success and on refusal, and `md compose --help` must
//! show `--spend-path` and never `--path`.
//! Rows R1-R6 of design/FIX_md_compose_spend_path.md section 4.

use assert_cmd::Command;

type Run = (Vec<u8>, Vec<u8>, Option<i32>);

fn md(args: &[&str]) -> Run {
    let out = Command::cargo_bin("md")
        .expect("md binary")
        .args(args)
        .output()
        .expect("run md");
    (out.stdout, out.stderr, out.status.code())
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn assert_same(got: &Run, want: &Run, what: &str) {
    assert_eq!(got.2, want.2, "{what}: exit code differs");
    assert_eq!(text(&got.0), text(&want.0), "{what}: stdout differs");
    assert_eq!(text(&got.1), text(&want.1), "{what}: stderr differs");
}

/// Runs compose with `before`, then each path spelling/form of `paths`, then
/// `after`. `flag_forms` picks the spelling; joined uses `flag=value`.
fn compose(before: &[&str], flag: &str, joined: bool, paths: &[&str], after: &[&str]) -> Run {
    let mut args: Vec<String> = vec!["compose".into()];
    args.extend(before.iter().map(|s| s.to_string()));
    for p in paths {
        if joined {
            args.push(format!("{flag}={p}"));
        } else {
            args.push(flag.to_string());
            args.push(p.to_string());
        }
    }
    args.extend(after.iter().map(|s| s.to_string()));
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    md(&refs)
}

/// Asserts `--path X`, `--path=X`, `--spend-path=X` all match `--spend-path X`.
fn assert_alias_identical(before: &[&str], paths: &[&str], after: &[&str]) -> Option<i32> {
    let want = compose(before, "--spend-path", false, paths, after);
    for (flag, joined) in [("--path", false), ("--path", true), ("--spend-path", true)] {
        let got = compose(before, flag, joined, paths, after);
        assert_same(
            &got,
            &want,
            &format!("{flag} joined={joined} {paths:?} {after:?}"),
        );
    }
    want.2
}

#[test]
fn spend_path_is_accepted() {
    let want = "wsh(sortedmulti(2,@0/48'/0'/0'/2'/<0;1>/*,@1/48'/0'/1'/2'/<0;1>/*,@2/48'/0'/2'/2'/<0;1>/*))";
    for args in [
        vec!["compose", "--wrapper", "wsh", "--spend-path", "2of3"],
        vec!["compose", "--wrapper", "wsh", "--spend-path=2of3"],
    ] {
        let got = md(&args);
        assert_eq!(got.2, Some(0), "{args:?}: stderr {}", text(&got.1));
        assert_eq!(text(&got.0).trim_end(), want, "{args:?}");
    }
}

#[test]
fn path_alias_is_byte_identical_to_spend_path() {
    let digest = "a".repeat(64);
    let kl = format!("keyless,sha256={digest}");
    // (i) success.
    assert_eq!(
        assert_alias_identical(&["--wrapper", "wsh"], &["2of3"], &[]),
        Some(0)
    );
    // (ii) tr, --json, two paths in order.
    assert_eq!(
        assert_alias_identical(
            &["--wrapper", "tr", "--json"],
            &["2of3", "1of1,older=26280"],
            &[]
        ),
        Some(0)
    );
    // (iii) bad spec.
    assert_eq!(
        assert_alias_identical(&["--wrapper", "wsh"], &["frob"], &[]),
        Some(2)
    );
    // (iv) keyless hashlock without --experimental: a refusal.
    let code = assert_alias_identical(&["--wrapper", "wsh"], &[kl.as_str()], &[]);
    assert_ne!(code, Some(0));
    // (v) conflict with --scheme.
    assert_eq!(
        assert_alias_identical(
            &["--wrapper", "wsh"],
            &["2of3"],
            &["--scheme", "plain-multisig,2of3"]
        ),
        Some(64)
    );
}

#[test]
fn mixed_spellings_keep_command_line_order() {
    let a = md(&[
        "compose",
        "--wrapper",
        "wsh",
        "--path",
        "2of3",
        "--spend-path",
        "1of1,older=100",
    ]);
    let a_ref = md(&[
        "compose",
        "--wrapper",
        "wsh",
        "--spend-path",
        "2of3",
        "--spend-path",
        "1of1,older=100",
    ]);
    assert_eq!(a_ref.2, Some(0), "{}", text(&a_ref.1));
    assert_same(&a, &a_ref, "path then spend-path");
    assert!(
        text(&a.0).starts_with("wsh(or_d(multi(2,"),
        "first order: {}",
        text(&a.0)
    );
    assert!(text(&a.0).contains("and_v(v:pkh(@3/"), "{}", text(&a.0));

    let b = md(&[
        "compose",
        "--wrapper",
        "wsh",
        "--spend-path",
        "1of1,older=100",
        "--path",
        "2of3",
    ]);
    let b_ref = md(&[
        "compose",
        "--wrapper",
        "wsh",
        "--spend-path",
        "1of1,older=100",
        "--spend-path",
        "2of3",
    ]);
    assert_eq!(b_ref.2, Some(0), "{}", text(&b_ref.1));
    assert_same(&b, &b_ref, "spend-path then path");
    assert!(
        text(&b.0).starts_with("wsh(or_i(and_v(v:pkh(@0/"),
        "second order: {}",
        text(&b.0)
    );
    assert!(
        text(&b.0).contains("older(100)),multi(2,"),
        "{}",
        text(&b.0)
    );
}

#[test]
fn compose_help_shows_spend_path_and_not_path() {
    for flag in ["-h", "--help"] {
        let got = md(&["compose", flag]);
        assert_eq!(got.2, Some(0), "{flag}");
        // Windows prints the binary name as `md.exe`.
        let out = text(&got.0).replace("Usage: md.exe ", "Usage: md ");
        assert!(out.contains("--spend-path <SPEND_PATH>"), "{flag}: {out}");
        assert!(
            out.contains("Mutually exclusive with --spend-path"),
            "{flag}: {out}"
        );
        assert!(
            out.contains(
                "Usage: md compose [OPTIONS] --wrapper <WRAPPER> <--spend-path <SPEND_PATH>|--scheme <SCHEME>>"
            ),
            "{flag}: {out}"
        );
        assert!(!out.contains("--path"), "{flag}: {out}");
    }
}

#[test]
fn compose_refusals_name_the_spend_path_flag() {
    // (1) D3.
    let r = md(&[
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "simple-timelocked-inheritance,older=100u",
    ]);
    assert_eq!(r.2, Some(2));
    assert_eq!(
        text(&r.1).trim_end(),
        "md: scheme simple-timelocked-inheritance older: `100u` is --spend-path's `u` (older in 512-second units) spelling, which schemes cannot express -- use --spend-path with `older=100u` instead"
    );
    // (2) D4.
    let r = md(&[
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "decaying-multisig,2of2,1of1,older1=100,older2=200,after=1893456000",
    ]);
    assert_eq!(r.2, Some(2));
    assert_eq!(
        text(&r.1).trim_end(),
        "md: scheme decaying-multisig: after=1893456000 reads as a block height and is above the height band (1..=499999999); schemes cannot express a Unix time -- use --spend-path with `after=1893456000t` instead"
    );
    // (3) clap conflict, both spellings.
    for flag in ["--path", "--spend-path"] {
        let r = md(&[
            "compose",
            "--wrapper",
            "wsh",
            flag,
            "2of3",
            "--scheme",
            "plain-multisig,2of3",
        ]);
        assert_eq!(r.2, Some(64), "{flag}");
        assert!(
            text(&r.1).contains(
                "error: the argument '--spend-path <SPEND_PATH>' cannot be used with '--scheme <SCHEME>'"
            ),
            "{flag}: {}",
            text(&r.1)
        );
        assert!(!text(&r.1).contains("--path"), "{flag}: {}", text(&r.1));
    }
    // (4) neither given.
    let r = md(&["compose", "--wrapper", "wsh"]);
    assert_eq!(r.2, Some(64));
    assert!(
        text(&r.1).contains("  <--spend-path <SPEND_PATH>|--scheme <SCHEME>>"),
        "{}",
        text(&r.1)
    );
    assert!(!text(&r.1).contains("--path"), "{}", text(&r.1));
}

#[test]
fn gui_schema_names_spend_path_for_compose() {
    let got = md(&["gui-schema"]);
    assert_eq!(got.2, Some(0));
    let v: serde_json::Value = serde_json::from_slice(&got.0).expect("gui-schema json");
    let compose = v["subcommands"]
        .as_array()
        .expect("subcommands")
        .iter()
        .find(|s| s["name"] == "compose")
        .expect("compose subcommand");
    let names: Vec<&str> = compose["flags"]
        .as_array()
        .expect("flags")
        .iter()
        .map(|f| f["name"].as_str().expect("name"))
        .collect();
    assert_eq!(
        names,
        [
            "--wrapper",
            "--spend-path",
            "--scheme",
            "--experimental",
            "--json",
            "--unspendable",
            "--md-only"
        ]
    );
}
