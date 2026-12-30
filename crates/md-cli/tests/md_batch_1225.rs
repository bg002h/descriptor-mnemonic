#![allow(missing_docs)]
//! One row per item of the md batch of 2026-12-25: the texts and refusals that
//! came out of the pre-release review of this program (`prerelease_1225.rs` has
//! the Important ones). The keys are published test vectors.

use md_codec::test_vectors::MANIFEST;
use std::io::Write;
use std::process::{Command, Stdio};

/// `[73c5da0a/84'/1'/0']`, depth 3.
const A84: &str = "tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M";
/// `[73c5da0a/48'/1'/0'/2']` and `[b8688df1/48'/1'/0'/2']`, depth 4.
const A48: &str = "tpubDFH9dgzveyD8zTbPUFuLrGmCydNvxehyNdUXKJAQN8x4aZ4j6UZqGfnqFrD4NqyaTVGKbvEW54tsvPTK2UoSbCC1PJY8iCNiwTL3RWZEheQ";
const B48: &str = "tpubDEfobrrtptRTbKf4gysDhoabneABDTAcdj3Vbn4XwPsLE2pmqpizSPRG6zHsbAMuiSgWmWPsYCLHTKTPpyrGJ5rAoTpKoQNZcxodiPf2tSJ";
const TWO: &str = "wsh(sortedmulti(2,@0/48'/1'/0'/2'/<0;1>/*,@1/48'/1'/0'/2'/<0;1>/*))";
/// The first address of `TWO` with A48 and B48, from Bitcoin Core 31.1.
const TWO_FIRST: &str = "tb1q8ehr5wd4f8v24vhrcvhsrmc9wrgm05ts2ux5l26ec4vg9lrhnc2sevm3ye";
const SIGNET: [&str; 2] = ["--network", "signet"];

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

fn finish(cmd: &mut Command, stdin: &str) -> Out {
    let home = tempfile::tempdir().unwrap();
    let mut child = cmd
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path())
        .env("XDG_DATA_HOME", home.path())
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
    finish(
        Command::new(assert_cmd::cargo::cargo_bin("md")).args(args),
        "",
    )
}

/// A line as a shell runs it, with this md first in PATH.
fn sh(line: &str) -> Out {
    let bin = assert_cmd::cargo::cargo_bin("md");
    let path = format!(
        "{}:{}",
        bin.parent().unwrap().display(),
        std::env::var("PATH").unwrap()
    );
    finish(Command::new("sh").args(["-c", line]).env("PATH", path), "")
}

fn ok(args: &[&str]) -> Out {
    let o = md(args);
    assert_eq!(o.code, 0, "{args:?}: {}", o.stderr);
    o
}

/// Refused with `code`, with nothing on standard output, and with `says`.
fn refused(args: &[&str], code: i32, says: &str) -> String {
    let o = md(args);
    assert_eq!(
        (o.code, o.stdout.as_str()),
        (code, ""),
        "{args:?}: {}",
        o.stderr
    );
    assert!(
        o.stderr.contains(says),
        "{args:?}: no {says:?} in {}",
        o.stderr
    );
    o.stderr
}

fn two_keys() -> [String; 4] {
    [
        "--key".into(),
        format!("@0={A48}"),
        "--key".into(),
        format!("@1={B48}"),
    ]
}

/// The keyed card of `TWO`, four strings.
fn two_card() -> Vec<String> {
    let keys = two_keys();
    let mut args = vec!["encode", TWO];
    args.extend(keys.iter().map(String::as_str));
    args.extend(SIGNET);
    let card: Vec<String> = ok(&args).stdout.lines().map(str::to_string).collect();
    assert_eq!(card.len(), 4);
    card
}

// ─── keys ───────────────────────────────────────────────────────────────────

/// BIP-32 test vector 1, the master private key, and two private keys in
/// wallet import format that are printed in every manual.
const PRIVATE: [&str; 3] = [
    "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi",
    "5HueCGU8rMjxEXxiPuD5BDku4MkFqeZyd4dZ1jvhTVqvbTLvyTJ",
    "KwDiBf89QgGbjEhKnhXJuH7LrciVrZi3qYjgd9M7rFU73sVHnoWn",
];

/// A private key is named as one, wherever it is given, is never repeated, and
/// the warning about the shell's history comes with it.
#[test]
fn m6_a_private_key_is_named_and_not_repeated() {
    for key in PRIVATE {
        let given = format!("@0={key}");
        let origin = format!("@0=[73c5da0a/84'/0'/0']{key}");
        let descriptor = format!("wpkh({key}/0/*)");
        let t = "wpkh(@0/84'/0'/0'/<0;1>/*)";
        let runs: [&[&str]; 6] = [
            &["encode", t, "--key", &given],
            &["address", "--template", t, "--key", &given],
            &["descriptor", "--template", t, "--key", &origin],
            &[
                "verify",
                "--template",
                t,
                "--key",
                &given,
                "md1pqqgqpsqw3qj3kpgceney",
            ],
            &["decompose", &descriptor],
            &["decompose", &descriptor, "--emit", "commands"],
        ];
        for run in runs {
            let e = refused(
                run,
                2,
                "this is a PRIVATE key (not shown), and md takes public keys only",
            );
            assert!(
                e.contains("looks like a PRIVATE key; it is now in your shell history"),
                "{e}"
            );
            assert!(e.contains("YOUR SHELL MAY HAVE KEPT THIS COMMAND"), "{e}");
            assert!(!e.contains(&key[4..20]), "{e}");
        }
    }
    // One wrong letter does not make it public.
    let worn = PRIVATE[0].replacen("QTDL", "QTDM", 1);
    let e = refused(
        &["encode", "wpkh(@0/<0;1>/*)", "--key", &format!("@0={worn}")],
        2,
        "PRIVATE key",
    );
    assert!(!e.contains(&worn[4..20]), "{e}");
    // A public key draws no such word.
    let o = ok(&[
        "encode",
        "wpkh(@0/<0;1>/*)",
        "--key",
        &format!("@0={A84}"),
        "--network",
        "signet",
    ]);
    assert!(!o.stderr.contains("PRIVATE"), "{}", o.stderr);
}

/// `encode` takes the bare key; the refusal of the bracket form says how the
/// three parts are given, and that way makes the card.
#[test]
fn m1_encode_says_how_to_give_a_key_with_its_origin() {
    let bracket = format!("@0=[73c5da0a/84'/1'/0']{A84}");
    let e = refused(
        &[
            "encode",
            "wpkh(@0/<0;1>/*)",
            "--network",
            "signet",
            "--key",
            &bracket,
        ],
        2,
        "this verb takes the key alone, without the [fingerprint/path] before it",
    );
    assert!(
        e.contains("give --key '@0=<xpub>' and --fingerprint '@0=<8 hex>'"),
        "{e}"
    );
    assert!(e.contains("(@0/PATH/<0;1>/*, with ' and not h)"), "{e}");
    let o = ok(&[
        "encode",
        "wpkh(@0/84'/1'/0'/<0;1>/*)",
        "--network",
        "signet",
        "--key",
        &format!("@0={A84}"),
        "--fingerprint",
        "@0=73c5da0a",
    ]);
    let card: Vec<&str> = o.stdout.lines().collect();
    let shown = ok(&[&["descriptor", "--network", "signet"][..], &card].concat());
    assert!(
        shown.stdout.starts_with("wpkh([73c5da0a/84'/1'/0']tpub"),
        "{}",
        shown.stdout
    );
    let first = ok(&[&["address", "--network", "signet"][..], &card].concat());
    assert_eq!(
        first.stdout.trim(),
        "tb1q6rz28mcfaxtmd6v789l9rrlrusdprr9pqcpvkl"
    );
}

#[test]
fn n7_a_slot_number_and_a_hex_path_are_digits_alone() {
    for i in ["@+0", "@00", "+0"] {
        let key = format!("{i}={A84}");
        refused(
            &[
                "encode",
                "wpkh(@0/<0;1>/*)",
                "--network",
                "signet",
                "--key",
                &key,
            ],
            2,
            "--key index must be 0..255",
        );
    }
    refused(
        &["encode", "wpkh(@0/<0;1>/*)", "--path", "0x+5"],
        2,
        "--path hex value invalid",
    );
    ok(&["encode", "wpkh(@0/<0;1>/*)", "--path", "0x5"]);
}

// ─── the strings of a card ──────────────────────────────────────────────────

#[test]
fn m2_a_missing_and_a_doubled_string_are_named() {
    let card = two_card();
    let run = |verb: &str, order: &[usize]| {
        let mut args = vec![verb];
        args.extend(order.iter().map(|i| card[*i].as_str()));
        if verb == "verify" {
            args.extend(["--template", TWO]);
        }
        let o = md(&args);
        assert_eq!((o.code, o.stdout.as_str()), (2, ""), "{verb}: {}", o.stderr);
        o.stderr
    };
    for verb in [
        "decode",
        "inspect",
        "bytecode",
        "verify",
        "address",
        "descriptor",
        "shape-key",
    ] {
        // In any order: the number is the string's own.
        assert!(
            run(verb, &[3, 0, 1]).contains("String 3 of 4 is missing."),
            "{verb}"
        );
        assert!(
            run(verb, &[1]).contains("Strings 1, 3, 4 of 4 are missing."),
            "{verb}"
        );
        let e = run(verb, &[0, 1, 1, 2, 3]);
        assert!(
            e.contains("String 2 of 4 is there more than once: give it once."),
            "{verb}: {e}"
        );
        let e = run(verb, &[0, 1, 1, 3]);
        assert!(
            e.contains("String 3 of 4 is missing. String 2 of 4 is there"),
            "{verb}: {e}"
        );
    }
}

/// `md address "$(cat card.txt)"`: the whole card in one argument is the card.
#[test]
fn m3_a_whole_card_in_one_argument_is_read() {
    let card = two_card();
    let grouped: Vec<String> = card
        .iter()
        .map(|s| {
            let chars: Vec<char> = s.chars().collect();
            let groups: Vec<String> = chars.chunks(5).map(|c| c.iter().collect()).collect();
            groups.join(" ")
        })
        .collect();
    for one in [
        card.join("\n"),
        card.join(" "),
        card.join("\r\n"),
        grouped.join("\n"),
    ] {
        let o = ok(&["address", "--network", "signet", &one]);
        assert_eq!(o.stdout.trim(), TWO_FIRST);
        assert_eq!(
            ok(&["decode", &one]).stdout,
            ok(&["decode", &card.join("\n")]).stdout
        );
        let keys = two_keys();
        let mut verify = vec!["verify", &one, "--template", TWO];
        verify.extend(keys.iter().map(String::as_str));
        verify.extend(SIGNET);
        assert_eq!(ok(&verify).stdout, "OK\n");
        ok(&["shape-key", &one]);
        ok(&["bytecode", &one]);
    }
}

/// A file name where a string belongs, with the way to give the file run as
/// printed.
#[test]
fn m4_a_file_name_as_an_argument_is_named() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("card.txt");
    std::fs::write(&file, two_card().join("\n")).unwrap();
    let name = file.to_str().unwrap();
    for verb in ["decode", "inspect", "bytecode", "verify"] {
        let more: &[&str] = if verb == "verify" {
            &["--template", TWO]
        } else {
            &[]
        };
        let args = [&[verb, name][..], more].concat();
        let e = refused(
            &args,
            2,
            "the first argument is the name of a file, not an md1 string",
        );
        assert!(e.contains("give the file with --in FILE"), "{e}");
        assert!(!e.contains("card.txt"), "an argument is not repeated: {e}");
    }
    ok(&["decode", "--in", name]);
    for verb in ["address", "descriptor", "shape-key"] {
        let e = refused(
            &[verb, name],
            2,
            "the first argument is the name of a file, not an md1 string",
        );
        assert!(
            e.contains("give the file on standard input: - < FILE"),
            "{e}"
        );
        let net = if verb == "shape-key" {
            ""
        } else {
            "--network signet"
        };
        let o = sh(&format!("md {verb} {net} - < '{name}'"));
        assert_eq!(o.code, 0, "{verb}: {}", o.stderr);
        if verb == "address" {
            assert_eq!(o.stdout.trim(), TWO_FIRST);
        }
    }
}

// ─── the wallet from parts ──────────────────────────────────────────────────

/// Key cards A and B of `fixtures/wallet_tie/cards.txt`: the keys A48 and B48
/// with their paths. The policy card states none and md has no standard one for its
/// script, so they cannot be seated; the command that is printed gives the
/// address of the wallet.
#[test]
fn m5_a_card_without_paths_and_its_key_cards_get_a_way_out_that_runs() {
    let cards = include_str!("fixtures/wallet_tie/cards.txt");
    let strings = |name: &str| -> Vec<&str> {
        let row = cards
            .lines()
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap();
        row.split('\t').nth(3).unwrap().split(' ').collect()
    };
    let bare = "tr(@0/<0;1>/*,pk(@1/<0;1>/*))";
    let card = ok(&["encode", bare]).stdout;
    for verb in ["address", "descriptor"] {
        let mut args = vec![verb, card.trim(), "--from-mk1"];
        args.extend(strings("A0"));
        args.extend(strings("B0"));
        args.extend(SIGNET);
        let e = refused(&args, 2, "this policy card states no path for its keys");
        assert!(
            e.contains("You must know which key belongs at which place"),
            "{e}"
        );
        let line = e
            .lines()
            .find(|l| l.trim_start().starts_with("md "))
            .unwrap_or_else(|| panic!("no command in {e}"));
        let mut line = line.trim().to_string();
        for (fp, key) in [("73c5da0a", A48), ("b8688df1", B48)] {
            line = line
                .replacen("<fingerprint>/<path>", &format!("{fp}/48h/1h/0h/2h"), 1)
                .replacen("<xpub>", key, 1);
        }
        let o = sh(&format!("{line} --network signet"));
        assert_eq!(o.code, 0, "{line}: {}", o.stderr);
        if verb == "address" {
            // Bitcoin Core on the descriptor with these keys.
            assert_eq!(
                o.stdout.trim(),
                "tb1pmnhsgyrcz4g8rlqew4774kyu6ldzhkcklus63fsrvlgkdsul5q4s5kamg5"
            );
        } else {
            for origin in ["[73c5da0a/48'/1'/0'/2']tpub", "[b8688df1/48'/1'/0'/2']tpub"] {
                assert!(o.stdout.contains(origin), "{}", o.stdout);
            }
        }
    }
}

/// The remedy that makes a new policy card says what the holder must know.
#[test]
fn m15_the_seating_remedy_says_that_the_order_must_be_known() {
    let src = include_str!("../src/seat/matching.rs").replace("\\\n     ", "");
    assert!(
        src.contains(
            "You must know which key belongs in which slot: with a guess you can make the card \
             of another wallet."
        ),
        "the remedy text lost its warning"
    );
}

/// What the card holds and the command does not is named, each with its flag;
/// with those the same command says OK.
#[test]
fn m7_verify_names_what_the_card_holds_more() {
    let bare = "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))";
    let card = two_card().join("\n");
    let e = refused(
        &["verify", &card, "--template", bare],
        1,
        "The card holds keys and paths, and the command gives none",
    );
    assert!(!e.contains("Fingerprints are part of the payload"), "{e}");
    let e = refused(
        &["verify", &card, "--template", TWO],
        1,
        "The card holds keys, and the command gives none",
    );
    assert!(
        e.contains("--key '@i=<xpub>'") && !e.contains("paths"),
        "{e}"
    );
    let keys = two_keys();
    let mut args = vec!["verify", &card, "--template", TWO];
    args.extend(keys.iter().map(String::as_str));
    args.extend(SIGNET);
    assert_eq!(ok(&args).stdout, "OK\n");

    // Only the fingerprints: the older text, with the same warning.
    let mut mint = vec![
        "encode",
        TWO,
        "--fingerprint",
        "@0=73c5da0a",
        "--fingerprint",
        "@1=b8688df1",
    ];
    mint.extend(keys.iter().map(String::as_str));
    mint.extend(SIGNET);
    let card = ok(&mint).stdout;
    args[1] = card.trim();
    let e = refused(
        &args,
        1,
        "Fingerprints are part of the payload, and none were given here",
    );
    assert!(!e.contains("The card holds"), "{e}");
}

/// `encode` asks before it makes a card whose path is of the other network;
/// `verify` of such a card says so too.
#[test]
fn n2_verify_says_that_path_and_network_disagree() {
    let key = format!("@0={A84}");
    let t = "wpkh(@0/84'/0'/0'/<0;1>/*)";
    let card = ok(&[
        "encode",
        t,
        "--key",
        &key,
        "--network",
        "signet",
        "--accept-coin-type-mismatch",
    ])
    .stdout;
    let o = ok(&[
        "verify",
        &card,
        "--template",
        t,
        "--key",
        &key,
        "--network",
        "signet",
    ]);
    assert_eq!(o.stdout, "OK\n");
    assert!(
        o.stderr
            .contains("key @0's path m/84h/0h/0h is a mainnet path and its key is for signet"),
        "{}",
        o.stderr
    );
    let t = "wpkh(@0/84'/1'/0'/<0;1>/*)";
    let card = ok(&["encode", t, "--key", &key, "--network", "signet"]).stdout;
    let o = ok(&[
        "verify",
        &card,
        "--template",
        t,
        "--key",
        &key,
        "--network",
        "signet",
    ]);
    assert!(
        !o.stderr.contains("warning: the card is as you gave it"),
        "{}",
        o.stderr
    );
}

/// `verify` refuses a name that does not fit the script, and names the path
/// that an earlier md wrote for it: that one checks an old card.
#[test]
fn i5_verify_names_the_old_path_of_a_name() {
    let t = "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))";
    let card = ok(&["encode", t, "--path", "m/84h/0h/0h"]).stdout;
    let args = ["verify", card.trim(), "--template", t, "--path", "bip84"];
    let e = refused(
        &args,
        2,
        "An earlier md wrote m/84'/0'/0' for this name on every script",
    );
    let way = e.split("run the same command with ").last().unwrap();
    assert!(way.starts_with("--path \"m/84'/0'/0'\"."), "{way}");
    ok(&[
        "verify",
        card.trim(),
        "--template",
        t,
        "--path",
        "m/84'/0'/0'",
    ]);
}

// ─── compose ────────────────────────────────────────────────────────────────

/// The refusal is in plain words, and the way out composes the wallet.
#[test]
fn m8_liana_with_sorted_keys_is_refused_in_plain_words() {
    let args = |kind| {
        [
            "compose",
            "--wrapper",
            "tr",
            "--unspendable",
            kind,
            "--spend-path",
            "2of3",
        ]
    };
    let e = refused(
        &args("liana"),
        2,
        "--unspendable liana does not go with a path of several sorted keys",
    );
    for jargon in ["wire kind", "SPEC", "porting"] {
        assert!(!e.contains(jargon), "{e}");
    }
    assert!(e.contains("is composed with --unspendable nums."), "{e}");
    assert!(ok(&args("nums")).stdout.contains("sortedmulti_a(2,"));
}

/// Every byte a8 is the example of the SeedHammer's hashlock template and of
/// md's own vectors, under any kind of hash.
#[test]
fn compose_warns_of_the_example_hash() {
    const LINE: &str = "Nobody has its preimage, so that path can never be spent.";
    for (kind, len) in [
        ("sha256", 32),
        ("hash256", 32),
        ("ripemd160", 20),
        ("hash160", 20),
    ] {
        let example = "a8".repeat(len);
        let path = format!("1of1,{kind}={example},older=144");
        let o = ok(&[
            "compose",
            "--wrapper",
            "tr",
            "--spend-path",
            "1of1",
            "--spend-path",
            &path,
        ]);
        let said: Vec<&str> = o
            .stderr
            .lines()
            .filter(|l| l.contains("example hash"))
            .collect();
        assert_eq!(said.len(), 1, "{}", o.stderr);
        assert!(
            said[0].starts_with("warning: path 2 has the example hash"),
            "{}",
            said[0]
        );
        assert!(said[0].contains(LINE), "{}", said[0]);
        let own = path.replacen("a8", "a9", 1);
        let o = ok(&[
            "compose",
            "--wrapper",
            "tr",
            "--spend-path",
            "1of1",
            "--spend-path",
            &own,
        ]);
        assert!(!o.stderr.contains("example hash"), "{}", o.stderr);
    }
    let scheme = format!("hashlock-gated,sha256={},older=144", "a8".repeat(32));
    for json in [&[][..], &["--json"]] {
        let o = ok(&[
            &["compose", "--wrapper", "wsh", "--scheme", &scheme][..],
            json,
        ]
        .concat());
        assert_eq!(o.stderr.matches(LINE).count(), 1, "{}", o.stderr);
        assert!(!o.stdout.contains("warning"), "{}", o.stdout);
    }
}

/// BIP-48 names 1' and 2' only.
#[test]
fn m16_compose_says_which_paths_are_its_own_choice() {
    for (wrapper, last, own) in [
        ("sh", "2'", Some("sh")),
        ("tr", "3'", Some("taproot")),
        ("wsh", "2'", None),
        ("sh-wsh", "1'", None),
    ] {
        let o = ok(&["compose", "--wrapper", wrapper, "--spend-path", "2of3"]);
        assert!(
            o.stdout.contains(&format!("@0/48'/0'/0'/{last}/")),
            "{}",
            o.stdout
        );
        let said = "so the last step is md's own choice";
        assert_eq!(
            o.stderr.contains(said),
            own.is_some(),
            "{wrapper}: {}",
            o.stderr
        );
        if let Some(name) = own {
            assert!(
                o.stderr
                    .contains(&format!("BIP 48 names no path for {name},")),
                "{}",
                o.stderr
            );
        }
    }
    // One key and no script is BIP 86's own path.
    let o = ok(&["compose", "--wrapper", "tr", "--spend-path", "1of1"]);
    assert_eq!(
        o.stderr.contains("md's own choice"),
        o.stdout.contains("/3'/"),
        "{}",
        o.stderr
    );
}

#[test]
fn n3_a_wrapper_and_a_context_are_read_in_any_case() {
    let compose = |w: &str| ok(&["compose", "--wrapper", w, "--spend-path", "2of3"]).stdout;
    assert_eq!(compose("TR"), compose("tr"));
    assert_eq!(compose("Sh-Wsh"), compose("sh-wsh"));
    #[cfg(feature = "cli-compiler")]
    assert_eq!(
        ok(&["compile", "pk(@0)", "--context", "TAP"]).stdout,
        ok(&["compile", "pk(@0)", "--context", "tap"]).stdout
    );
}

// ─── templates ──────────────────────────────────────────────────────────────

/// White space beside punctuation goes; inside a word its place is named.
#[test]
fn m9_white_space_in_a_template_is_taken_out_or_named() {
    let keys = two_keys();
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    let spaced = [
        " wsh( sortedmulti(2, @0/48'/1'/0'/2'/<0;1>/*, @1/48'/1'/0'/2'/<0;1>/* ) )",
        "wsh(\n  sortedmulti(\n    2,\n    @0/48'/1'/0'/2'/<0;1>/*,\n    @1/48'/1'/0'/2'/<0; 1>/*\n  )\n)\n",
        "wsh(sortedmulti(2,\t@0/48'/1'/0'/2'/<0;1>/*,\u{a0}@1/48'/1'/0'/2'/<0;1>/*))\r\n",
    ];
    let card = two_card().join("\n");
    for t in spaced {
        let on = [&keys[..], &SIGNET].concat();
        let o = ok(&[&["address", "--template", t][..], &on].concat());
        assert_eq!(o.stdout.trim(), TWO_FIRST);
        let o = ok(&[&["encode", t][..], &on].concat());
        assert_eq!(o.stdout.trim(), card);
        assert_eq!(
            ok(&[&["verify", &card, "--template", t][..], &on].concat()).stdout,
            "OK\n"
        );
        ok(&[&["descriptor", "--template", t][..], &on].concat());
        let o = finish(
            Command::new(assert_cmd::cargo::cargo_bin("md"))
                .args(["encode", "--in", "-"])
                .args(&on),
            t,
        );
        assert_eq!(
            (o.code, o.stdout.trim()),
            (0, card.as_str()),
            "{}",
            o.stderr
        );
        assert!(!o.stderr.contains("multiple lines"), "{}", o.stderr);
    }
    for (t, at) in [
        ("wpkh(@0/<0;1>/* x)", 16),
        ("wsh(sorted multi(1,@0/<0;1>/*))", 11),
    ] {
        for args in [
            &["encode", t][..],
            &["address", "--template", t, "--key", "@0=x"],
        ] {
            let e = refused(
                args,
                2,
                "there is white space inside a word of the template",
            );
            assert!(e.contains(&format!("at character {at}.")), "{e}");
        }
    }
}

/// The checksum that would make a changed template pass is not handed out.
#[test]
fn n12_a_wrong_template_checksum_is_not_answered_with_the_right_one() {
    let body = "wsh(multi(1,@0/<0;1>/*,@1/<0;1>/*))";
    let mut engine = miniscript::descriptor::checksum::Engine::new();
    engine.input(body).unwrap();
    let right = engine.checksum();
    ok(&["encode", &format!("{body}#{right}")]);
    let e = refused(
        &["encode", &format!("{body}#qqqqqqqq")],
        2,
        "the checksum after `#` does not belong to the template before it",
    );
    assert!(!e.contains(&right), "{e}");
}

#[test]
fn n14_a_key_written_out_in_a_template_is_named() {
    let t = format!("wsh(multi(1,@0/<0;1>/*,{A48}/<0;1>/*))");
    let e = refused(
        &["encode", &t],
        2,
        "a key is written out in the template (not shown)",
    );
    assert!(!e.contains("internal") && !e.contains(&A48[..20]), "{e}");
}

/// The card has its own numbers; the wallet is the one that was typed.
#[test]
fn n13_encode_says_that_a_card_renumbers_its_keys() {
    let typed = "wsh(multi(2,@1/48'/1'/0'/2'/<0;1>/*,@0/48'/1'/0'/2'/<0;1>/*))";
    let keys = two_keys();
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    for json in [&[][..], &["--json"]] {
        let o = ok(&[&["encode", typed][..], &keys, &SIGNET, json].concat());
        assert!(
            o.stderr
                .contains("@1 is @0 on the card, @0 is @1 on the card"),
            "{}",
            o.stderr
        );
    }
    let card = ok(&[&["encode", typed][..], &keys, &SIGNET].concat()).stdout;
    let here = ok(&[&["address", "--template", typed][..], &keys, &SIGNET].concat()).stdout;
    assert_eq!(ok(&["address", &card, "--network", "signet"]).stdout, here);
    let o = ok(&["encode", TWO]);
    assert!(!o.stderr.contains("on the card,"), "{}", o.stderr);
}

/// BIP 389 allows no number twice in one `<...>`. No card is made of it; one
/// that exists is read.
#[test]
fn a_doubled_branch_number_is_refused_where_a_card_is_made() {
    const SAYS: &str = "the branch number 0 stands twice in one `<...>`";
    let key = format!("@0={A84}");
    for t in ["wpkh(@0/84'/1'/0'/<0;0>/*)", "wpkh(@0/84'/1'/0'/<0;1;0>/*)"] {
        refused(&["encode", t], 2, SAYS);
        refused(&["encode", t, "--json"], 2, SAYS);
        refused(&["encode", t, "--force-chunked"], 2, SAYS);
        refused(
            &["encode", t, "--key", &key, "--network", "signet"],
            2,
            SAYS,
        );
    }
    // The other verb that makes a card: an older policy card of
    // `wpkh(@0/48'/1'/0'/2'/<0;0>/*)` with key card A.
    let cards = include_str!("fixtures/wallet_tie/cards.txt");
    let row = cards.lines().find(|l| l.starts_with("A0\t")).unwrap();
    let mut seat = vec![
        "descriptor",
        "md1pqztvywz2sqqqqzrt5m9073w4r2",
        "--network",
        "signet",
        "--from-mk1",
    ];
    seat.extend(row.split('\t').nth(3).unwrap().split(' '));
    ok(&seat);
    seat.extend(["--emit", "md1"]);
    refused(&seat, 2, SAYS);
    // One key's own `<...>` among right ones.
    refused(
        &[
            "encode",
            "wsh(multi(1,@0/<0;1>/*,@1/<0;0>/*))",
            "--path",
            "bip48",
        ],
        2,
        SAYS,
    );
    // Made by an earlier md from `wpkh(@0/<0;0>/*)`.
    let old = "md1pqqgqqqqz0h8xq3rcv2uu";
    assert_eq!(ok(&["decode", old]).stdout, "wpkh(@0/<0;0>/*)\n");
    ok(&["inspect", old]);
    ok(&["bytecode", old]);
    assert_eq!(
        ok(&["verify", old, "--template", "wpkh(@0/<0;0>/*)"]).stdout,
        "OK\n"
    );
}

// ─── reading, writing ───────────────────────────────────────────────────────

/// `md-decode-silent-on-untyped-tree`: these cards are read with one warning,
/// and with the exit code they had.
#[test]
fn a_card_that_is_no_valid_miniscript_is_read_with_a_warning() {
    const SAYS: &str = "the policy of this card is not valid miniscript";
    const UNCHECKED: &str = "md could not check whether this card can be spent with NO key";
    let cards = [
        // tr(NUMS,and_v(v:pk(@0),0)): nothing was said of it.
        (
            "NOBODY can ever spend from this card",
            "md1plyarssqyq80tgggqpsx5e54zx4zsqqqqqq2329g4z52329g4z52sgz2muhmhlz6k4 \
             md1plyarssy4z52329g4z52329g4z52329g4z52329g4qpy6jmv6ympqxaulk9y2373s8 \
             md1plyarssgxt9fh54wh8vsp2jdghv74kq2e9prxaxy2xnj2ng8vcqrh6aw0urh3ggf",
        ),
        // wsh(or_b(pk(@0),pk(@1))) and tr(NUMS,v:pk(@0)).
        (
            UNCHECKED,
            "md1p6dw7sqq9p8rj5kwl9he470qqxp93g2s6548l4cuyzje5",
        ),
        (UNCHECKED, "md1ps4hgsqq9q8rj5hqqxq6d9qqf8px8u3avrhmq"),
    ];
    for (says, card) in cards {
        for verb in ["decode", "inspect", "bytecode"] {
            for json in [&[][..], &["--json"]] {
                let o = ok(&[&[verb, card][..], json].concat());
                let warned: Vec<&str> = o
                    .stderr
                    .lines()
                    .filter(|l| l.starts_with("warning: "))
                    .collect();
                assert_eq!(warned.len(), 1, "{verb}: {}", o.stderr);
                assert!(warned[0].contains(says), "{verb}: {}", o.stderr);
                assert!(!o.stdout.contains(says), "{verb}: {}", o.stdout);
                assert!(!o.stderr.contains("watch-only"), "{verb}: {}", o.stderr);
            }
        }
    }
    let o = ok(&["decode", "md1pqqgqpsqw3qj3kpgceney"]);
    assert!(!o.stderr.contains(SAYS), "{}", o.stderr);
}

/// `--out` on a closed standard output lost the card with exit 0.
#[cfg(unix)]
#[test]
fn out_to_a_closed_standard_output_fails() {
    let dir = tempfile::tempdir().unwrap();
    let link = dir.path().join("link");
    std::os::unix::fs::symlink("/dev/stdout", &link).unwrap();
    let link = link.to_str().unwrap();
    // `/proc` is Linux's: elsewhere that name is no file at all.
    let mut names = vec!["/dev/stdout", "/dev/fd/1", link];
    if cfg!(target_os = "linux") {
        names.push("/proc/self/fd/1");
    }
    for (n, out) in names.iter().enumerate() {
        let line = format!("md encode 'wpkh(@0/<0;1>/*)' --out '{out}'");
        let o = sh(&format!("{line} >&-"));
        assert_eq!(o.code, 32, "{out}: {}", o.stderr);
        assert!(
            o.stderr
                .contains("standard output is closed. Nothing was written."),
            "{out}: {}",
            o.stderr
        );
        // With one that is open the card arrives, also at a pipe and a file.
        let o = sh(&line);
        assert_eq!(
            (o.code, o.stdout.as_str()),
            (0, "md1pqqgqpsqw3qj3kpgceney\n"),
            "{}",
            o.stderr
        );
        let file = dir.path().join(format!("card{n}"));
        let o = sh(&format!("{line} > '{}'", file.display()));
        assert_eq!(o.code, 0, "{}", o.stderr);
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "md1pqqgqpsqw3qj3kpgceney\n"
        );
    }
    // Another file is written although standard output is closed.
    let file = dir.path().join("other");
    let o = sh(&format!(
        "md encode 'wpkh(@0/<0;1>/*)' --out '{}' >&-",
        file.display()
    ));
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "md1pqqgqpsqw3qj3kpgceney\n"
    );
}

#[test]
fn m13_the_last_address_index_is_named() {
    let key = format!("@0={A84}");
    let t = "wpkh(@0/<0;1>/*)";
    let run = |index| {
        [
            "address",
            "--template",
            t,
            "--key",
            &key,
            "--network",
            "signet",
            "--index",
            index,
        ]
    };
    refused(
        &run("2147483648"),
        2,
        "the last index of a wallet is 2147483647.",
    );
    ok(&run("2147483647"));
    let two = [&run("2147483647")[..], &["--count", "2"]].concat();
    refused(&two, 2, "there is no address with index 2147483648");
}

#[test]
fn n4_a_flag_without_effect_is_named() {
    let t = "wpkh(@0/<0;1>/*)";
    let o = ok(&["encode", t, "--json", "--group-size", "5"]);
    assert!(
        o.stderr.contains("--group-size changes nothing here"),
        "{}",
        o.stderr
    );
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("card");
    let o = ok(&[
        "encode",
        t,
        "--json",
        "--group-size",
        "5",
        "--out",
        file.to_str().unwrap(),
    ]);
    assert!(!o.stderr.contains("changes nothing"), "{}", o.stderr);
    let card = ok(&["encode", "wpkh(@0/48'/1'/0'/2'/<0;1>/*)"]).stdout;
    let row = include_str!("fixtures/wallet_tie/cards.txt");
    let row = row.lines().find(|l| l.starts_with("A0\t")).unwrap();
    let mut emit = vec![
        "descriptor",
        card.trim(),
        "--emit",
        "md1",
        "--network",
        "signet",
        "--from-mk1",
    ];
    emit.extend(row.split('\t').nth(3).unwrap().split(' '));
    let o = ok(&[&emit[..], &["--change"]].concat());
    assert!(
        o.stderr.contains("an md1 card holds both chains"),
        "{}",
        o.stderr
    );
    assert_eq!(o.stdout, ok(&emit).stdout);
}

#[test]
fn n9_vectors_says_where_it_writes() {
    let dir = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let mut cmd = Command::new(assert_cmd::cargo::cargo_bin("md"));
        finish(cmd.args(args).current_dir(dir.path()), "")
    };
    let o = run(&["vectors"]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert!(
        o.stderr
            .contains("writing the test vectors into ./vectors."),
        "{}",
        o.stderr
    );
    assert!(dir.path().join("vectors/keyed_wpkh.phrase.txt").is_file());
    let o = run(&["vectors", "--out", "there"]);
    assert_eq!((o.code, o.stderr.as_str()), (0, ""));
}

// ─── the test vectors ───────────────────────────────────────────────────────

/// Every vector with keys is a card that `md encode` makes from the same
/// template, keys and path: another program that follows a vector and is held to
/// these rules can write it too.
#[test]
fn every_keyed_vector_can_be_written() {
    let mut keyed = 0;
    let mut wrong = Vec::new();
    for v in MANIFEST.iter().filter(|v| !v.keys.is_empty()) {
        keyed += 1;
        let keys: Vec<String> = v.keys.iter().map(|(i, x)| format!("@{i}={x}")).collect();
        let fps: Vec<String> = v
            .fingerprints
            .iter()
            .map(|(i, f)| format!("@{i}={:08x}", u32::from_be_bytes(*f)))
            .collect();
        let mut args = vec!["encode", v.template, "--experimental"];
        args.extend(keys.iter().flat_map(|k| ["--key", k]));
        args.extend(fps.iter().flat_map(|f| ["--fingerprint", f]));
        if let Some(p) = v.path {
            args.extend(["--path", p]);
        }
        if v.force_chunked {
            args.push("--force-chunked");
        }
        let o = md(&args);
        if o.code != 0 {
            let why = o
                .stderr
                .lines()
                .find(|l| l.starts_with("md: "))
                .unwrap_or_default();
            wrong.push(format!("{}: {why}", v.name));
            continue;
        }
        let file = format!("../md-codec/tests/vectors/{}.phrase.txt", v.name);
        let phrase = std::fs::read_to_string(file).unwrap();
        let strings: Vec<&str> = phrase.lines().filter(|l| l.starts_with("md1")).collect();
        // A forced set and one that is long print the same strings.
        if v.force_chunked || strings.len() == 1 && o.stdout.lines().count() == 1 {
            assert_eq!(o.stdout.lines().collect::<Vec<_>>(), strings, "{}", v.name);
        }
    }
    assert_eq!(keyed, 48);
    assert!(
        wrong.is_empty(),
        "{} of {keyed}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// The two single-key vectors are the wallets of BIP 84 and BIP 86: their first
/// addresses stand in those texts.
#[test]
fn the_single_key_vectors_are_those_of_bip_84_and_bip_86() {
    for (name, first) in [
        ("keyed_wpkh", "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu"),
        (
            "keyed_tr_keyonly",
            "bc1p5cyxnuxmeuwuvkwfem96lqzszd02n6xdcjrs20cac6yqjjwudpxqkedrcr",
        ),
    ] {
        let v = MANIFEST.iter().find(|v| v.name == name).unwrap();
        let key = format!("@0={}", v.keys[0].1);
        let o = ok(&["address", "--template", v.template, "--key", &key]);
        assert_eq!(o.stdout.trim(), first, "{name}");
    }
}
