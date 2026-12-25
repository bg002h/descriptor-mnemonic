#![allow(missing_docs)]
//! Deep read 2026-12-25. The keys and secrets here are published test vectors
//! ("abandon ... about", BIP-32 vector 1, BIP-93).

use std::io::Write;
use std::process::{Command, Stdio};

/// `m/84'/0'/0'`, depth 3.
const K84: &str = "xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V";
/// `m/48'/0'/0'/2'`, depth 4.
const K48A: &str = "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";
const K48B: &str = "xpub6Den8YwXbKQvkwukmx7Uukicw4qDgMEPuuUkhMp3Rn557YSN2uVQnCMQNSfgDtennU9nES3Wbbmz1LAPBydhNpED8NU4mf1SFF41hM7vFrc";
const MULTI: &str = "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))";

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

/// Every program a row starts has its own empty HOME and config directories.
fn run(cmd: &mut Command, stdin: &str) -> Out {
    let home = tempfile::tempdir().unwrap();
    let mut child = cmd
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_DATA_HOME", home.path().join("data"))
        .env("HISTFILE", home.path().join("history"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A run that refuses early can close its stdin before the write.
    let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
    let o = child.wait_with_output().unwrap();
    Out {
        code: o.status.code().unwrap(),
        stdout: String::from_utf8(o.stdout).unwrap(),
        stderr: String::from_utf8(o.stderr).unwrap(),
    }
}

fn md(args: &[&str]) -> Out {
    run(Command::new(env!("CARGO_BIN_EXE_md")).args(args), "")
}

// ── W1: a fingerprint without a path ─────────────────────────────────────

#[test]
fn w1_a_fingerprint_without_a_path_never_names_the_master_key() {
    let bare = format!("@0={K84}");
    let bracket = format!("@0=[73c5da0a]{K84}");
    for args in [
        vec!["--key", &bare, "--fingerprint", "@0=73c5da0a"],
        vec!["--key", &bracket],
    ] {
        let mut all = vec![
            "descriptor",
            "--template",
            "wpkh(@0/<0;1>/*)",
            "--chain",
            "0",
        ];
        all.extend(args);
        let o = md(&all);
        assert_eq!(o.code, 0, "{}", o.stderr);
        assert!(
            o.stdout.starts_with("wpkh([73c5da0a/84'/0'/0']xpub6"),
            "{}",
            o.stdout
        );
        assert!(
            o.stderr.contains("no path was given for @0"),
            "{}",
            o.stderr
        );
    }
}

#[test]
fn w1_a_key_the_standard_path_contradicts_is_refused() {
    // A BIP-84 key in a script whose standard path has four steps, and the same
    // key under `--path m`: neither has an origin md can print.
    let key = format!("@0={K84}");
    for args in [
        &["--template", "wsh(sortedmulti(1,@0/<0;1>/*))"][..],
        &["--template", "wpkh(@0/<0;1>/*)", "--path", "m"][..],
    ] {
        let mut all = vec!["descriptor", "--key", &key, "--fingerprint", "@0=73c5da0a"];
        all.extend(args);
        let o = md(&all);
        assert_eq!(o.code, 2, "{}{}", o.stdout, o.stderr);
        assert!(o.stdout.is_empty(), "{}", o.stdout);
    }
    // Addresses do not depend on the path.
    let o = md(&[
        "address",
        "--template",
        "wsh(sortedmulti(1,@0/<0;1>/*))",
        "--key",
        &key,
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
}

#[test]
fn w1_a_script_with_no_standard_path_and_no_path_given_is_refused() {
    let key = format!("@0={K84}");
    let o = md(&[
        "descriptor",
        "--template",
        "wsh(and_v(v:pk(@0/<0;1>/*),older(144)))",
        "--key",
        &key,
        "--fingerprint",
        "@0=73c5da0a",
    ]);
    assert_eq!(o.code, 2, "{}{}", o.stdout, o.stderr);
    assert!(o.stdout.is_empty(), "{}", o.stdout);
    assert!(
        o.stderr.contains("--key '@0=[<8 hex>/<path>]<xpub>'"),
        "{}",
        o.stderr
    );
}
