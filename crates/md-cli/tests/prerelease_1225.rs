#![allow(missing_docs)]
//! Pre-release review 2026-12-25, half B (the program). One row per Critical or
//! Important finding. The keys are published test vectors ("abandon ... about"
//! and two more published phrases), test network only.

use std::io::Write;
use std::process::{Command, Stdio};

/// `[73c5da0a/84'/1'/0']`, depth 3.
const A84: &str = "tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M";
/// `[73c5da0a/48'/1'/0'/2']`, depth 4.
const A48: &str = "tpubDFH9dgzveyD8zTbPUFuLrGmCydNvxehyNdUXKJAQN8x4aZ4j6UZqGfnqFrD4NqyaTVGKbvEW54tsvPTK2UoSbCC1PJY8iCNiwTL3RWZEheQ";
/// `[b8688df1/48'/1'/0'/2']`, depth 4.
const B48: &str = "tpubDEfobrrtptRTbKf4gysDhoabneABDTAcdj3Vbn4XwPsLE2pmqpizSPRG6zHsbAMuiSgWmWPsYCLHTKTPpyrGJ5rAoTpKoQNZcxodiPf2tSJ";
/// First receive address of `[73c5da0a/84'/1'/0']`, from an independent BIP-32 program.
const A84_FIRST: &str = "tb1q6rz28mcfaxtmd6v789l9rrlrusdprr9pqcpvkl";

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

/// Every run has its own empty HOME and config directories.
fn md_in(args: &[&str], stdin: &str) -> Out {
    let home = tempfile::tempdir().unwrap();
    let mut child = Command::new(assert_cmd::cargo::cargo_bin("md"))
        .args(args)
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_DATA_HOME", home.path().join("data"))
        .env_remove("HISTFILE")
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
    md_in(args, "")
}

fn ok(args: &[&str]) -> Out {
    let o = md(args);
    assert_eq!(o.code, 0, "{args:?}: {}", o.stderr);
    o
}

/// The text between the first pair of backticks after `after`.
fn quoted_after<'a>(text: &'a str, after: &str) -> &'a str {
    let at = text
        .find(after)
        .unwrap_or_else(|| panic!("`{after}` not in: {text}"));
    let rest = &text[at + after.len()..];
    let open = rest.find('`').expect("an opening backtick");
    let close = rest[open + 1..].find('`').expect("a closing backtick");
    &rest[open + 1..open + 1 + close]
}

// ─── C-1 ────────────────────────────────────────────────────────────────────

const DEEPER: &str = "runs DEEPER than the key given for it";

/// `@0/84'/1'/0'/0/*` as Bitcoin Core writes it: md reads the `/0` as part of
/// the key's origin and derives nothing through it, so the result belongs to
/// another wallet. `address` and `descriptor` must say so, and the spelling
/// they offer must give the wallet's own first address.
#[test]
fn c1_a_step_below_the_key_is_said_by_address_and_descriptor() {
    let key = format!("@0={A84}");
    for json in [false, true] {
        for verb in ["address", "descriptor"] {
            let mut args = vec![
                verb,
                "--network",
                "signet",
                "--template",
                "wpkh(@0/84'/1'/0'/0/*)",
                "--key",
                &key,
            ];
            if json {
                args.push("--json");
            }
            let o = ok(&args);
            assert!(o.stderr.contains(DEEPER), "{verb}: {}", o.stderr);
            assert!(!o.stdout.contains(DEEPER), "{verb}: {}", o.stdout);
            let tail = quoted_after(&o.stderr, "derivation step, write");
            assert_eq!(tail, "@0/84'/1'/0'/<0;1>/*", "{verb}");
            let fixed = ok(&[
                "address",
                "--network",
                "signet",
                "--template",
                &format!("wpkh({tail})"),
                "--key",
                &key,
            ]);
            assert_eq!(fixed.stdout.trim(), A84_FIRST);
            assert!(!fixed.stderr.contains(DEEPER), "{}", fixed.stderr);
        }
    }
}

/// One slot of a multisig, and a step that is neither `/0` nor `/1`: named by
/// slot, and no tail is offered that would make a third wallet.
#[test]
fn c1_the_slot_is_named_and_no_wrong_tail_is_offered() {
    let o = ok(&[
        "descriptor",
        "--network",
        "signet",
        "--template",
        "wsh(sortedmulti(2,@0/48'/1'/0'/2'/<0;1>/*,@1/48'/1'/0'/2'/7/<0;1>/*))",
        "--key",
        &format!("@0={A48}"),
        "--key",
        &format!("@1={B48}"),
    ]);
    assert!(o.stderr.contains(DEEPER), "{}", o.stderr);
    assert!(o.stderr.contains("@1's path"), "{}", o.stderr);
    assert!(!o.stderr.contains("@0's path"), "{}", o.stderr);
    assert!(!o.stderr.contains("derivation step, write"), "{}", o.stderr);
    // md takes no key of depth 5, so it must not ask for one.
    assert!(!o.stderr.contains("give that key"), "{}", o.stderr);
    assert!(o.stderr.contains("keep its descriptor"), "{}", o.stderr);

    // `/0/<0;1>/*` is not `/<0;1>/*`; the key at the four steps is one md takes.
    let o = ok(&[
        "address",
        "--network",
        "signet",
        "--template",
        "wpkh(@0/84'/1'/0'/0/<0;1>/*)",
        "--key",
        &format!("@0={A84}"),
    ]);
    assert!(o.stderr.contains(DEEPER), "{}", o.stderr);
    assert!(!o.stderr.contains("derivation step, write"), "{}", o.stderr);
    assert!(
        o.stderr.contains("stand at `m/84'/1'/0'/0`, give that key"),
        "{}",
        o.stderr
    );
}

/// The key that stands at the stated path draws no warning.
#[test]
fn c1_a_key_at_its_own_path_is_silent() {
    for verb in ["address", "descriptor"] {
        let o = ok(&[
            verb,
            "--network",
            "signet",
            "--template",
            "wpkh(@0/84'/1'/0'/<0;1>/*)",
            "--key",
            &format!("@0={A84}"),
        ]);
        assert!(!o.stderr.contains("DEEPER"), "{}", o.stderr);
    }
}

// ─── I-1 ────────────────────────────────────────────────────────────────────

/// A 2-of-2 whose `2` became `1` on the way: only the checksum tells. The
/// refusal must not send the holder round it.
#[test]
fn i1_a_wrong_checksum_is_not_to_be_dropped() {
    let d = ok(&[
        "descriptor",
        "--network",
        "signet",
        "--template",
        "wsh(sortedmulti(2,@0/48'/1'/0'/2'/<0;1>/*,@1/48'/1'/0'/2'/<0;1>/*))",
        "--key",
        &format!("@0={A48}"),
        "--key",
        &format!("@1={B48}"),
    ]);
    let altered = d.stdout.trim().replace("sortedmulti(2,", "sortedmulti(1,");
    let o = md(&["decompose", "--network", "signet", &altered]);
    assert_eq!(o.code, 2, "{}", o.stderr);
    assert!(o.stderr.contains("checksum does not match"), "{}", o.stderr);
    for advice in ["drop the", "bare descriptor", "recomputes"] {
        assert!(!o.stderr.contains(advice), "{advice}: {}", o.stderr);
    }
    assert!(
        o.stderr.contains("Copy the descriptor again"),
        "{}",
        o.stderr
    );
}

// ─── I-3 ────────────────────────────────────────────────────────────────────

const RENUMBERED: &str = "not in the order of the paths you listed";

#[test]
fn i3_compose_says_which_path_each_slot_belongs_to_when_the_order_moved() {
    let paths = [
        "--spend-path",
        "2of2",
        "--spend-path",
        "1of1,older=4320",
        "--spend-path",
        "1of1",
    ];
    for json in [false, true] {
        let mut args = vec!["compose", "--wrapper", "tr"];
        args.extend(paths);
        if json {
            args.push("--json");
        }
        let o = ok(&args);
        assert!(o.stderr.contains(RENUMBERED), "{}", o.stderr);
        for part in ["@0 is path 3", "@1, @2 are path 1", "@3 is path 2"] {
            assert!(o.stderr.contains(part), "{part}: {}", o.stderr);
        }
    }
    let mut args = vec!["compose", "--wrapper", "wsh"];
    args.extend(paths);
    let o = ok(&args);
    assert!(!o.stderr.contains(RENUMBERED), "{}", o.stderr);
}

// ─── I-4 ────────────────────────────────────────────────────────────────────

const PARTLY: &str = "holds no key for";

#[test]
fn i4_a_card_with_only_some_of_the_keys_is_named() {
    let t = "wsh(sortedmulti(2,@0/48'/1'/0'/2'/<0;1>/*,@1/48'/1'/0'/2'/<0;1>/*))";
    let (a, b) = (format!("@0={A48}"), format!("@1={B48}"));
    let base = ["encode", "--network", "signet", "--group-size", "0", t];

    for json in [false, true] {
        let mut args = base.to_vec();
        args.extend(["--key", &a]);
        if json {
            args.push("--json");
        }
        let o = ok(&args);
        assert!(
            o.stderr.contains("holds no key for @1"),
            "json {json}: {}",
            o.stderr
        );
        assert!(o.stderr.contains("--key '@1="), "{}", o.stderr);
    }

    let mut args = base.to_vec();
    args.extend(["--key", &a]);
    let card = ok(&args).stdout;
    let strings: Vec<&str> = card.lines().collect();
    for verb in ["inspect", "decode"] {
        let mut args = vec![verb];
        args.extend(&strings);
        let o = ok(&args);
        assert!(
            o.stderr.contains("holds no key for @1"),
            "{verb}: {}",
            o.stderr
        );
    }

    let mut args = base.to_vec();
    args.extend(["--key", &a, "--key", &b]);
    assert!(!ok(&args).stderr.contains(PARTLY));
    assert!(!ok(&base).stderr.contains(PARTLY));
}

// ─── I-5 ────────────────────────────────────────────────────────────────────

/// BIP-48: script type 1' is p2sh-p2wsh, 2' is p2wsh.
#[test]
fn i5_path_bip48_does_not_write_the_wsh_path_on_a_nested_wallet() {
    let t = "sh(wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*)))";
    for (network, coin) in [("mainnet", 0), ("signet", 1)] {
        let o = md(&["encode", "--network", network, t, "--path", "bip48"]);
        assert_eq!(o.code, 2, "{}", o.stderr);
        assert_eq!(o.stdout, "");
        let path = format!("m/48h/{coin}h/0h/1h");
        assert!(o.stderr.contains(&format!("--path {path}")), "{}", o.stderr);
        // The way out runs, and the card holds the path BIP-48 names.
        let o = ok(&["encode", "--network", network, t, "--path", &path]);
        let card = o.stdout.trim().to_string();
        let shown = ok(&["inspect", &card]).stdout;
        assert!(
            shown.contains(&format!("@0: m/48'/{coin}'/0'/1'")),
            "{shown}"
        );
        // An older card that holds 2' can still be checked.
        let old = format!("m/48h/{coin}h/0h/2h");
        ok(&["encode", "--network", network, t, "--path", &old]);
    }
    ok(&[
        "encode",
        "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))",
        "--path",
        "bip48",
    ]);
}

// ─── I-6 ────────────────────────────────────────────────────────────────────

const NUMS: &str = "50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0";

/// The point md writes when no path is a single key (`md compose --wrapper tr`)
/// is nobody's key: the wallet reads back from its own descriptor.
#[test]
fn i6_the_nums_internal_key_gets_no_slot() {
    let t = format!("tr({NUMS},multi_a(2,@0/48'/1'/0'/2'/<0;1>/*,@1/48'/1'/0'/2'/<0;1>/*))");
    let d = ok(&[
        "descriptor",
        "--network",
        "signet",
        "--template",
        &t,
        "--key",
        &format!("@0={A48}"),
        "--key",
        &format!("@1={B48}"),
        "--fingerprint",
        "@0=73c5da0a",
        "--fingerprint",
        "@1=b8688df1",
    ]);
    let d = d.stdout.trim();
    let back = ok(&["decompose", "--network", "signet", "--emit", "template", d]);
    assert_eq!(back.stdout.trim(), t);
    let same = ok(&[
        "decompose",
        "--network",
        "signet",
        "--emit",
        "descriptor",
        d,
    ]);
    assert_eq!(same.stdout.trim(), d);

    // The same point as a leaf key is a raw key like any other.
    let k = format!("[73c5da0a/48'/1'/0'/2']{A48}/<0;1>/*");
    for bad in [
        format!("tr({NUMS},multi_a(2,{NUMS},{k}))"),
        format!("tr({k},pk({NUMS}))"),
        format!("tr(79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798,pk({k}))"),
    ] {
        let o = md(&["decompose", "--network", "signet", &bad]);
        assert_eq!(o.code, 2, "{bad}: {}", o.stderr);
        assert_eq!(o.stdout, "");
        // Another key in its place would be another wallet.
        assert!(!o.stderr.contains("replace the raw key"), "{}", o.stderr);
    }
}

// ─── I-7 ────────────────────────────────────────────────────────────────────

/// No tool of the set takes a wallet with one key at two places, so none is named.
#[test]
fn i7_a_key_at_two_places_is_not_sent_to_a_command_that_refuses_it() {
    let k = format!("[73c5da0a/48'/1'/0'/2']{A48}");
    let b = format!("[b8688df1/48'/1'/0'/2']{B48}/<0;1>/*");
    let d = format!("wsh(or_d(multi(2,{k}/<0;1>/*,{b}),and_v(v:pkh({k}/<2;3>/*),older(4320))))");
    let from_descriptor = md(&["decompose", "--network", "signet", &d]);
    let one = format!("@0={A48}");
    let from_template = md(&[
        "encode",
        "--network",
        "signet",
        "wsh(multi(2,@0/<0;1>/*,@0/<2;3>/*))",
        "--key",
        &one,
    ]);
    let two_slots = md(&[
        "encode",
        "--network",
        "signet",
        "wsh(multi(2,@0/<0;1>/*,@1/<2;3>/*))",
        "--key",
        &one,
        "--key",
        &format!("@1={A48}"),
    ]);
    for o in [from_descriptor, from_template, two_slots] {
        assert_ne!(o.code, 0);
        assert!(!o.stderr.contains("me sysw pack"), "{}", o.stderr);
        assert!(
            o.stderr.contains("Keep the descriptor text itself"),
            "{}",
            o.stderr
        );
    }
}
