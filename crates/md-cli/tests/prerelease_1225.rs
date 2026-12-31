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

/// Refused with nothing on standard output, for the reason of C-1.
fn deeper(args: &[&str]) -> String {
    let o = md(args);
    assert_eq!(
        (o.code, o.stdout.as_str()),
        (2, ""),
        "{args:?}: {}",
        o.stderr
    );
    assert!(o.stderr.contains(DEEPER), "{args:?}: {}", o.stderr);
    o.stderr
}

/// `@0/84'/1'/0'/0/*` as Bitcoin Core writes it: md reads the `/0` as part of
/// the key's origin and derives nothing through it, so the result would belong
/// to another wallet. Every verb that takes a template and keys refuses, and
/// the spelling it offers gives the wallet's own first address.
#[test]
fn c1_a_step_below_the_key_is_refused_by_every_verb() {
    let key = format!("@0={A84}");
    let t = "wpkh(@0/84'/1'/0'/0/*)";
    let good = ok(&[
        "encode",
        "--network",
        "signet",
        "wpkh(@0/84'/1'/0'/<0;1>/*)",
        "--key",
        &key,
    ])
    .stdout;
    let cards: Vec<&str> = good.lines().collect();
    let tail = ["--network", "signet", "--key", &key];
    let mut runs: Vec<Vec<&str>> = vec![
        vec!["encode", t],
        vec!["encode", t, "--json"],
        vec!["encode", t, "--path", "m/84h/1h/0h"],
        vec!["address", "--template", t],
        vec!["address", "--template", t, "--json"],
        vec!["descriptor", "--template", t],
        vec!["descriptor", "--template", t, "--json"],
        vec![
            "descriptor",
            "--template",
            t,
            "--fingerprint",
            "@0=73c5da0a",
        ],
    ];
    let mut verify = vec!["verify", "--template", t];
    verify.extend(&cards);
    runs.push(verify);
    for run in &mut runs {
        run.extend(tail);
        let e = deeper(run);
        let way = quoted_after(&e, "derivation step, write");
        assert_eq!(way, "@0/84'/1'/0'/<0;1>/*", "{run:?}");
        assert!(e.contains("stand at `m/84'/1'/0'/0`, give that key"), "{e}");
    }
    let fixed = ok(&[
        "address",
        "--template",
        "wpkh(@0/84'/1'/0'/<0;1>/*)",
        "--network",
        "signet",
        "--key",
        &key,
    ]);
    assert_eq!(fixed.stdout.trim(), A84_FIRST);
}

/// The other way out: the key that does stand at the four steps is taken, and
/// the address is the one rust-bitcoin derives below it.
#[test]
fn c1_the_key_that_stands_at_the_path_is_taken() {
    use bitcoin::bip32::{DerivationPath, Xpub};
    use std::str::FromStr as _;
    let secp = bitcoin::secp256k1::Secp256k1::verification_only();
    let below = |path: &str| {
        Xpub::from_str(A84)
            .unwrap()
            .derive_pub(&secp, &DerivationPath::from_str(path).unwrap())
            .unwrap()
    };
    let want = bitcoin::Address::p2wpkh(
        &bitcoin::CompressedPublicKey(below("m/0/0/0").public_key),
        bitcoin::KnownHrp::Testnets,
    );
    let o = ok(&[
        "address",
        "--network",
        "signet",
        "--template",
        "wpkh(@0/84'/1'/0'/0/<0;1>/*)",
        "--key",
        &format!("@0={}", below("m/0")),
    ]);
    assert_eq!(o.stdout.trim(), want.to_string());
}

/// The path can also stand in the bracket of `--key` or in `--path`.
#[test]
fn c1_the_same_in_a_bracket_or_in_path() {
    let bracket = format!("@0=[73c5da0a/84'/1'/0'/0]{A84}");
    let bare = format!("@0={A84}");
    let t = "wpkh(@0/<0;1>/*)";
    for verb in ["address", "descriptor"] {
        for more in [
            vec!["--key", bracket.as_str()],
            vec!["--key", bare.as_str(), "--path", "m/84h/1h/0h/0"],
        ] {
            let mut args = vec![verb, "--network", "signet", "--template", t];
            args.extend(more);
            let e = deeper(&args);
            assert!(
                e.contains("Give the path at which this key stands, which has 3 steps"),
                "{e}"
            );
        }
    }
}

/// One slot of a multisig, and a step that is neither `/0` nor `/1`: named by
/// slot, and no tail is offered that would make a third wallet.
#[test]
fn c1_the_slot_is_named_and_no_wrong_tail_is_offered() {
    let e = deeper(&[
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
    assert!(e.contains("@1's path") && !e.contains("@0's path"), "{e}");
    assert!(!e.contains("derivation step, write"), "{e}");
    // md takes no key of depth 5, so it must not ask for one.
    assert!(!e.contains("give that key"), "{e}");
    assert!(e.contains("keep its descriptor"), "{e}");

    // `/0/<0;1>/*` is not `/<0;1>/*`; the key at the four steps is one md takes.
    let e = deeper(&[
        "address",
        "--network",
        "signet",
        "--template",
        "wpkh(@0/84'/1'/0'/0/<0;1>/*)",
        "--key",
        &format!("@0={A84}"),
    ]);
    assert!(!e.contains("derivation step, write"), "{e}");
    assert!(e.contains("stand at `m/84'/1'/0'/0`, give that key"), "{e}");
}

/// The key that stands at the stated path draws no word.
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

/// A card made by an earlier md from `wpkh(@0/84'/1'/0'/0/*)` and A84: its
/// address is not the one of that text. The card cannot show it, so every verb
/// that reads it says what the step is, and goes on.
#[test]
fn c1_an_older_card_with_a_step_below_its_key_is_read_with_a_warning() {
    let old = [
        "md1pl3tvsgqyqf02guqqqx4zsqqqqqqrerpqxlhyc93pmgxnfrd4z93hpxnz95xjswxaumvyrg0mf2uhpydxss",
        "md1pl3tvsgyu28mrq8rzqwugura78ajxxdldjw7qcremsslu7lf938j7ezz82nnyqgp84zgtg56c9964fmjxpf",
    ];
    let says = "ends in a step without a hardening mark: @0 m/84'/1'/0'/0.";
    for verb in ["address", "descriptor", "decode", "inspect", "bytecode"] {
        let mut args = vec![verb, old[0], old[1]];
        if ["address", "descriptor"].contains(&verb) {
            args.extend(["--network", "signet"]);
        }
        for json in [&[][..], &["--json"]] {
            let o = ok(&[&args[..], json].concat());
            assert_eq!(o.stderr.matches(says).count(), 1, "{verb}: {}", o.stderr);
            assert!(!o.stdout.contains(says), "{verb}");
            // 0.28.0 was released without the refusal, so it is one of them.
            let who = "md-cli 0.28.0 and earlier could also put a key here";
            assert!(o.stderr.contains(who), "{verb}: {}", o.stderr);
        }
    }
    // A card at an account draws no such word.
    let key = format!("@0={A84}");
    let good = [
        "encode",
        "wpkh(@0/84'/1'/0'/<0;1>/*)",
        "--network",
        "signet",
        "--key",
        &key,
    ];
    let good = ok(&good).stdout;
    for verb in ["decode", "inspect", "bytecode"] {
        let mut args = vec![verb];
        args.extend(good.lines());
        assert!(
            !ok(&args).stderr.contains("without a hardening mark"),
            "{verb}"
        );
    }
}

/// A card without keys tells its maker what a step without a mark means, and
/// the way out it names is the wallet of the account key.
#[test]
fn c1_a_keyless_card_with_a_step_below_the_account_says_so() {
    let says = "ends in a step without a hardening mark: @0 m/84'/1'/0'/0.";
    let typed = "wpkh(@0/84'/1'/0'/0/*)";
    for json in [&[][..], &["--json"]] {
        let o = ok(&[&["encode", typed, "--network", "signet"], json].concat());
        assert_eq!(o.stderr.matches(says).count(), 1, "{}", o.stderr);
        assert!(!o.stdout.contains(says));
    }
    let by_flag = [
        "encode",
        "wpkh(@0/<0;1>/*)",
        "--network",
        "signet",
        "--path",
        "m/84'/1'/0'/0",
    ];
    assert!(ok(&by_flag).stderr.contains(says));
    // The way out: `/<0;1>/*` right after the last step that has a mark.
    let mended = "wpkh(@0/84'/1'/0'/<0;1>/*)";
    let o = ok(&["encode", mended, "--network", "signet"]);
    assert!(
        !o.stderr.contains("without a hardening mark"),
        "{}",
        o.stderr
    );
    let key = format!("@0={A84}");
    let o = ok(&[
        "address",
        "--template",
        mended,
        "--key",
        &key,
        "--network",
        "signet",
    ]);
    // The first BIP 84 test-network address of the seed `abandon ... about`.
    assert_eq!(o.stdout, "tb1q6rz28mcfaxtmd6v789l9rrlrusdprr9pqcpvkl\n");
}

/// Steps behind the key in `--key` are refused in words, not lost.
#[test]
fn c1_steps_behind_the_key_are_refused() {
    let given = format!("@0={A84}/0");
    let origin = format!("@0=[73c5da0a/84'/1'/0']{A84}/<0;1>/*");
    let t = "wpkh(@0/<0;1>/*)";
    for args in [
        vec!["encode", t, "--key", &given],
        vec!["address", "--template", t, "--key", &given],
        vec!["address", "--template", t, "--key", &origin],
        vec!["descriptor", "--template", t, "--key", &origin],
    ] {
        let o = md(&[&args[..], &["--network", "signet"]].concat());
        assert_eq!(
            (o.code, o.stdout.as_str()),
            (2, ""),
            "{args:?}: {}",
            o.stderr
        );
        assert!(
            o.stderr.contains("there are steps behind the key"),
            "{}",
            o.stderr
        );
    }
}

/// `--path m` calls the key the master key, and `md descriptor` would print it
/// anew as a key of depth 0 (`md-descriptor-path-m-shallow-key`).
#[test]
fn m14_path_m_is_refused_for_an_account_key() {
    for verb in ["address", "descriptor"] {
        let o = md(&[
            verb,
            "--network",
            "signet",
            "--template",
            "wpkh(@0/<0;1>/*)",
            "--path",
            "m",
            "--key",
            &format!("@0={A84}"),
        ]);
        assert_eq!((o.code, o.stdout.as_str()), (2, ""), "{verb}: {}", o.stderr);
        assert!(
            o.stderr
                .contains("--path m says that this key is the master key itself"),
            "{}",
            o.stderr
        );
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
        // The name writes the path that BIP-48 has for this script.
        let o = ok(&["encode", "--network", network, t, "--path", "bip48"]);
        let card = o.stdout.trim().to_string();
        let path = format!("m/48h/{coin}h/0h/1h");
        let literal = ok(&["encode", "--network", network, t, "--path", &path]);
        assert_eq!(literal.stdout.trim(), card);
        let shown = ok(&["inspect", &card]).stdout;
        assert!(
            shown.contains(&format!("@0: m/48'/{coin}'/0'/1'")),
            "{shown}"
        );
        // An older card that holds 2' can still be checked: `verify` with the
        // name says which path the name wrote then.
        let old = format!("m/48'/{coin}'/0'/2'");
        let card = ok(&["encode", "--network", network, t, "--path", &old]).stdout;
        let verify = [
            "verify",
            card.trim(),
            "--network",
            network,
            "--template",
            t,
            "--path",
        ];
        let o = md(&[&verify[..], &["bip48"]].concat());
        assert_eq!(o.code, 1, "{}", o.stderr);
        let way = format!("--path \"{old}\"");
        assert!(o.stderr.contains(&way), "{}", o.stderr);
        // 0.28.0 still wrote 2', so it is one of the releases named.
        let who = "as BIP-48 has it. A card made by md-cli 0.28.0 or earlier with --path bip48";
        assert!(o.stderr.contains(who), "{}", o.stderr);
        ok(&[&verify[..], &[old.as_str()]].concat());
    }
    let o = ok(&[
        "encode",
        "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))",
        "--path",
        "bip48",
    ]);
    let shown = ok(&["inspect", o.stdout.trim()]).stdout;
    assert!(shown.contains("@0: m/48'/0'/0'/2'"), "{shown}");
}

/// A name on a script that its BIP does not cover is refused, and the standard
/// path that is named instead makes the card.
#[test]
fn i5_a_name_that_does_not_fit_the_script_is_refused() {
    for (t, name, way) in [
        ("wsh(pk(@0/<0;1>/*))", "bip84", "m/48h/0h/0h/2h"),
        ("wpkh(@0/<0;1>/*)", "bip86", "m/84h/0h/0h"),
        ("tr(@0/<0;1>/*)", "bip48", "m/86h/0h/0h"),
        ("sh(wpkh(@0/<0;1>/*))", "bip44", "m/49h/0h/0h"),
        ("pkh(@0/<0;1>/*)", "bip49", "m/44h/0h/0h"),
    ] {
        let o = md(&["encode", t, "--path", name]);
        assert_eq!((o.code, o.stdout.as_str()), (2, ""), "{t}: {}", o.stderr);
        assert!(
            o.stderr
                .contains(&format!("run the same command with --path {way},")),
            "{}",
            o.stderr
        );
        ok(&["encode", t, "--path", way]);
    }
    for t in ["sh(multi(1,@0/<0;1>/*))", "tr(@0/<0;1>/*,pk(@1/<0;1>/*))"] {
        let o = md(&["encode", t, "--path", "bip48"]);
        assert_eq!((o.code, o.stdout.as_str()), (2, ""), "{t}: {}", o.stderr);
        assert!(
            o.stderr.contains("None of the names is for"),
            "{}",
            o.stderr
        );
    }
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
