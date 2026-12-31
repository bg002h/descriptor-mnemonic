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

/// `line` as a shell reads it, with this `md` first on PATH and the current
/// directory empty.
#[cfg(unix)]
fn sh(line: &str) -> Out {
    let bin = std::path::Path::new(env!("CARGO_BIN_EXE_md"))
        .parent()
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    run(
        Command::new("sh")
            .arg("-c")
            .arg(line)
            .current_dir(dir.path())
            .env("PATH", format!("{}:/usr/bin:/bin", bin.display())),
        "",
    )
}

/// The stdout of `md encode` for a template with keys, which must succeed.
fn mint(template: &str, keys: &[&str], extra: &[&str]) -> String {
    let keys: Vec<String> = keys
        .iter()
        .enumerate()
        .map(|(i, k)| format!("@{i}={k}"))
        .collect();
    let mut args = vec!["encode", template];
    for k in &keys {
        args.extend(["--key", k]);
    }
    args.extend(extra);
    let o = md(&args);
    assert_eq!(o.code, 0, "{}", o.stderr);
    o.stdout
}

/// `md <args> -`, the card on stdin.
fn md_card(args: &[&str], card: &str) -> Out {
    let mut args = args.to_vec();
    args.push("-");
    run(Command::new(env!("CARGO_BIN_EXE_md")).args(&args), card)
}

#[cfg(unix)]
/// The descriptor without its `[fingerprint/path]` brackets and checksum.
fn without_origins(descriptor: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    for c in descriptor.trim().split('#').next().unwrap().chars() {
        match c {
            '[' => depth += 1,
            ']' => depth -= 1,
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

/// The command `md descriptor` printed on stderr, if it printed one.
fn printed_command(stderr: &str) -> Option<&str> {
    stderr
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("md descriptor --template"))
}

/// Run the printed command in a shell, with each `<8 hex>` filled, and check
/// that it gives the card's own descriptor plus the origins.
#[cfg(unix)]
fn command_runs(card: &str, extra: &[&str], fps: &[&str], path: &str) {
    let mut args = vec!["descriptor", "--chain", "0"];
    args.extend(extra);
    let o = md_card(&args, card);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let mut line = printed_command(&o.stderr)
        .unwrap_or_else(|| panic!("no command is printed: {}", o.stderr))
        .to_string();
    for fp in fps {
        line = line.replacen("<8 hex>", fp, 1);
    }
    let again = sh(&line);
    assert_eq!(again.code, 0, "{line}\n{}", again.stderr);
    assert_eq!(
        without_origins(&again.stdout),
        without_origins(&o.stdout),
        "{line}"
    );
    for fp in fps {
        let origin = format!("[{fp}/{path}");
        assert!(again.stdout.contains(&origin), "{line}\n{}", again.stdout);
    }
}

// ── W2, W3: the advice for a key without an origin ───────────────────────

#[cfg(unix)]
/// `m/84'/1'/0'` on a test network.
const TPUB: &str = "tpubDC9Go1KDateW3gS8VXZ6DD1Xu7PgoTdPcf1MX9Z6qVLiHbaeDJ78swPyuQ8YQY19QjtrzkfkZSXwqCcb7XArtid1iLq8Vy55Ydfm4giZh6X";
#[cfg(any(unix, feature = "cli-compiler"))]
const HASH: &str = "0000000000000000000000000000000000000000000000000000000000000001";

#[cfg(unix)]
#[test]
fn w2_the_command_printed_for_a_card_runs_and_gives_the_origins() {
    let two = ["73c5da0a", "c0ffee11"];
    let card = mint(MULTI, &[K48A, K48B], &[]);
    command_runs(&card, &[], &two, "48'/0'/0'/2']xpub");
}

#[cfg(unix)]
#[test]
fn w2_the_printed_command_keeps_the_flags_the_wallet_needs() {
    let three = ["73c5da0a", "c0ffee11", "d00dfeed"];
    let liana = "tr(UNSPENDABLE(liana),{multi_a(2,@0/48'/0'/0'/2'/<0;1>/*,\
                 @1/48'/0'/0'/2'/<0;1>/*),and_v(v:pk(@2/84'/0'/0'/<0;1>/*),older(144))})";
    command_runs(&mint(liana, &[K48A, K48B, K84], &[]), &[], &three, "");

    let bearer = format!("tr(@0/<0;1>/*,and_v(v:sha256({HASH}),older(144)))");
    let card = mint(
        &bearer,
        &[K84],
        &["--path", "m/84'/0'/0'", "--experimental"],
    );
    command_runs(&card, &[], &["73c5da0a"], "84'/0'/0']xpub");

    let card = mint("wpkh(@0/<0;1>/*)", &[TPUB], &["--network", "signet"]);
    command_runs(
        &card,
        &["--network", "signet"],
        &["73c5da0a"],
        "84'/1'/0']tpubD",
    );
}

#[test]
fn w2_no_command_is_printed_where_none_would_run() {
    // `--key` takes a path of 3 or 4 steps; this card records 5. An earlier md
    // made it, of `wsh(sortedmulti(2,@0/48'/0'/0'/2'/0/<0;1>/*,@1/48'/0'/0'/2'/0/<0;1>/*))`
    // with K48A and K48B.
    let five = [
        "md1pj2vhqcqyptdsssjsyqqcy8ppf4c5sqqqqqqhwsv0jskp2rsal4egz4ep5859p875x67qmhgqm8npkvyd9",
        "md1pj2vhqcy6gghvalgy07r0ck4wcczrgalt7lhxlg0x6vnl4rdcjgnpya7k5edv487ph7eslwc3epv6h3aws",
        "md1pj2vhqcgh5n4shwf72vqqqqqq4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w4czvqxxnkn8zv0v",
        "md1pj2vhqcdt4w46h2crrwzv24nmzfjypx2a8m264ws9vht3uxp5vpypnluuzl67n4waq78sc8u8hlajgmx52",
    ]
    .join("\n");
    // A card from before md filled the path: it records none.
    let mut old = md_codec::decode::decode_md1_string("md1pqqgqpsqw3qj3kpgceney").unwrap();
    let x: bitcoin::bip32::Xpub = K84.parse().unwrap();
    let mut payload = [0u8; 65];
    payload[..32].copy_from_slice(x.chain_code.as_bytes());
    payload[32..].copy_from_slice(&x.public_key.serialize());
    old.tlv.pubkeys = Some(vec![(
        0,
        md_codec::AccountKey::with_unknown_parent(payload),
    )]);
    let old = md_codec::chunk::split(&old).unwrap().join("\n");

    for card in [five, old] {
        let o = md_card(&["descriptor", "--chain", "0"], &card);
        assert_eq!(o.code, 0, "{}", o.stderr);
        assert!(o.stderr.contains("NO key origins for @0"), "{}", o.stderr);
        assert!(printed_command(&o.stderr).is_none(), "{}", o.stderr);
        assert!(!o.stderr.contains("Pass --fingerprint"), "{}", o.stderr);
    }
}

#[test]
fn w3_one_key_without_an_origin_is_named() {
    let one = mint(MULTI, &[K48A, K48B], &["--fingerprint", "@0=73c5da0a"]);
    let o = md_card(&["descriptor", "--chain", "0"], &one);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert!(o.stderr.contains("NO key origins for @1"), "{}", o.stderr);
    let full = mint(
        MULTI,
        &[K48A, K48B],
        &[
            "--fingerprint",
            "@0=73c5da0a",
            "--fingerprint",
            "@1=c0ffee11",
        ],
    );
    let o = md_card(&["descriptor", "--chain", "0"], &full);
    assert!(!o.stderr.contains("NO key origins"), "{}", o.stderr);
}

// ── W4: marks taken by the shell ─────────────────────────────────────────

#[cfg(unix)]
#[test]
fn w4_a_path_that_lost_its_marks_is_refused() {
    // The shell takes the marks: md reads m/48/0/0/2.
    let typed = format!("md encode '{MULTI}' --path m/48'/0'/0'/2'");
    let o = sh(&typed);
    assert_eq!(o.code, 2, "{}{}", o.stdout, o.stderr);
    assert!(o.stdout.is_empty(), "{}", o.stdout);
    assert!(
        o.stderr
            .contains("A shell takes a ' away when the path is not in quotes"),
        "{}",
        o.stderr
    );

    // Both ways it names run.
    for path in ["--path \"m/48'/0'/0'/2'\"", "--path m/48h/0h/0h/2h"] {
        assert!(o.stderr.contains(path), "{}", o.stderr);
        let good = sh(&format!("md encode '{MULTI}' {path}"));
        assert_eq!(good.code, 0, "{path}\n{}", good.stderr);
    }

    // So does the way it names to keep a path with no hardened step.
    assert!(
        o.stderr.contains("(\"...@N/48/0/0/2/<0;1>/*...\")"),
        "{}",
        o.stderr
    );
    let odd = "wsh(sortedmulti(2,@0/48/0/0/2/<0;1>/*,@1/48/0/0/2/<0;1>/*))";
    let o = sh(&format!("md encode '{odd}'"));
    assert_eq!(o.code, 0, "{}", o.stderr);

    // A good card is not called wrong because the shell took the marks.
    let card = sh(&format!("md encode '{MULTI}' --path m/48h/0h/0h/2h")).stdout;
    let o = sh(&format!(
        "md verify {} --template '{MULTI}' --path m/48'/0'/0'/2'",
        card.split_whitespace()
            .filter(|w| w.starts_with("md1"))
            .collect::<Vec<_>>()
            .join(" ")
    ));
    assert_eq!(o.code, 2, "{}{}", o.stdout, o.stderr);
    assert!(o.stderr.contains("--path m/48h/0h/0h/2h"), "{}", o.stderr);
}

/// A template takes `'` and refuses `h`, so the way out through the template
/// is written with `'` and in double quotes, and runs as printed.
#[cfg(unix)]
#[test]
fn w4_the_template_way_out_runs_for_a_path_that_kept_some_marks() {
    for (path, inline) in [
        ("m/84h/0h/0", "/84'/0'/0"),
        ("m/84/0h/0h", "/84/0'/0'"),
        ("m/49/0/3", "/49/0/3"),
    ] {
        let refused = sh(&format!("md encode 'wpkh(@0/<0;1>/*)' --path {path}"));
        assert_eq!(refused.code, 2, "{path}: {}", refused.stderr);
        let (_, shown) = refused.stderr.split_once("in double quotes (").unwrap();
        let (shown, _) = shown.split_once(')').unwrap();
        assert_eq!(shown, format!("\"...@N{inline}/<0;1>/*...\""), "{path}");
        let line = format!(
            "md encode {}",
            shown
                .replacen("...", "wpkh(", 1)
                .replace("@N", "@0")
                .replace("...", ")")
        );
        let card = sh_ok(&line).stdout;
        let o = md(&["decode", "--json", card.trim()]);
        assert_eq!(o.code, 0, "{}", o.stderr);
        assert!(o.stdout.contains(&format!("m{inline}")), "{}", o.stdout);
    }
}

/// The shell may also have taken a mark that no standard asks for, and md
/// cannot see it: `m/45'/0'` arrives as `m/45/0`. The path md calls probable is
/// then not the wallet's, so md says to look at the later steps.
#[cfg(unix)]
#[test]
fn w4_a_later_step_that_may_have_lost_its_mark_is_named() {
    const LATER: &str = "The shell may have taken a ' from a later step too, which md cannot see: \
                         put back every mark that your wallet shows.";
    for (typed, says) in [
        ("m/45'/0'", true),
        ("m/45'/0'/0'/1'", true),
        ("m/84/0/0/0", true),
        ("m/48'/0'/0'/2'", false),
        ("m/84/0/0", false),
        ("m/45", false),
        // A later step that has its mark lost none.
        ("m/45/0h", false),
    ] {
        let o = sh(&format!("md encode '{MULTI}' --path {typed}"));
        assert_eq!(o.code, 2, "{typed}: {}", o.stderr);
        assert_eq!(o.stderr.contains(LATER), says, "{typed}: {}", o.stderr);
    }
}

#[test]
fn w4_each_known_purpose_is_held_to_its_hardened_steps() {
    let template = "wpkh(@0/<0;1>/*)";
    for (path, code) in [
        ("m/84/0/0", 2),
        ("m/44h/0/0h", 2),
        ("m/49h/0h/0", 2),
        ("m/86h/0h/0", 2),
        ("m/87h/0/0h", 2),
        ("m/48h/0h/0h/2", 2),
        ("m/45", 2),
        // Steps below the account, or below `45h`, are not hardened anywhere.
        ("m/45h/0", 0),
        ("m/84h/0h/0h/0/5", 0),
        ("m/48h/1h/0h/2h", 0),
        ("m/1/2/3", 0),
        ("bip84", 0),
    ] {
        let o = md(&["encode", template, "--path", path]);
        assert_eq!(o.code, code, "{path}: {}", o.stderr);
    }
}

#[test]
fn lost_marks_under_352_and_270028_are_refused() {
    let encode = |path: &str| md(&["encode", "wsh(pk(@0/<0;1>/*))", "--path", path]);
    let refused = |path: &str| {
        let o = encode(path);
        assert_eq!((o.code, o.stdout.as_str()), (2, ""), "{path}: {}", o.stderr);
        o.stderr
    };
    for (path, start, probably) in [
        (
            "m/270028/1/0",
            "md: the path m/270028/1/0 has no hardening mark on a step that has one in a Refugium path, so md did not use it.",
            "The path is probably m/270028h/1h/0h:",
        ),
        // The own path of `ms derive --origin-path bg002h-tr` and `bg002h-wsh` has four
        // hardened steps: m/270028'/coin'/account'/0' or 1'.
        (
            "m/270028/1/0/0",
            "md: the path m/270028/1/0/0 has no hardening mark on a step that has one in a Refugium path, so md did not use it.",
            "The path is probably m/270028h/1h/0h/0h:",
        ),
        (
            "m/270028/1/0/1",
            "md: the path m/270028/1/0/1 has no hardening mark on a step that has one in a Refugium path, so md did not use it.",
            "The path is probably m/270028h/1h/0h/1h:",
        ),
        (
            "m/352/0/0/1/0",
            "md: the path m/352/0/0/1/0 has no hardening mark on a step that has one in BIP-352, so md did not use it.",
            "The path is probably m/352h/0h/0h/1h/0:",
        ),
    ] {
        let err = refused(path);
        assert!(err.starts_with(start), "{path}: {err}");
        assert!(err.contains(probably), "{path}: {err}");
    }
    let err = refused("m/352h/0h/0h/1/0");
    assert!(
        err.contains("The path is probably m/352h/0h/0h/1h/0:"),
        "{err}"
    );
    for path in [
        "m/270028h/1h/0h",
        "m/270028h/1h/0h/0/0",
        "m/270028h/1h/0h/0h",
        "m/270028h/1h/0h/1h",
        "m/352h/0h/0h/1h/0",
    ] {
        let o = encode(path);
        assert_eq!(o.code, 0, "{path}: {}", o.stderr);
        assert!(
            o.stdout.lines().any(|l| l.starts_with("md1")),
            "{path}: {}",
            o.stdout
        );
        assert!(
            !o.stderr.contains("has no hardening mark on a step"),
            "{path}: {}",
            o.stderr
        );
    }
}

// ── W7: a relative lock that waits less than its number says ─────────────

const NONE: &str = "Zero delay. This relative timelock requires no waiting time.";

/// BIP-68 reads the low 16 bits and bit 22. For each value: the exit code of
/// `md encode`, the exit code of `md compile`, and what a verb that shows the
/// wallet says (`None`: `md` refuses the value everywhere).
type Lock = (u32, i32, i32, Option<&'static str>);
const LOCKS: [Lock; 10] = [
    (0, 2, 2, None),
    (1, 0, 0, Some("")),
    (65535, 0, 0, Some("")),
    (65536, 2, 2, Some(NONE)),
    (65537, 2, 0, Some("this lock waits 1 block.")),
    (210_000, 2, 0, Some("this lock waits 13392 blocks.")),
    (4_194_304, 8, 8, Some(NONE)),
    (4_194_305, 0, 0, Some("")),
    (4_259_839, 0, 0, Some("")),
    (2_147_483_648, 2, 2, None),
];

fn says_no_more_than(stderr: &str, says: &str, what: &str) {
    if says.is_empty() {
        assert!(!stderr.contains("does not wait"), "{what}: {stderr}");
        assert!(!stderr.contains("no waiting time"), "{what}: {stderr}");
    } else {
        assert!(stderr.contains(says), "{what}: {stderr}");
    }
}

#[test]
fn w7_a_verb_that_shows_a_wallet_names_the_real_wait_and_goes_on() {
    let key = format!("@0=[73c5da0a/48'/0'/0'/2']{K48A}");
    for (n, _, _, shown) in LOCKS {
        let t = format!("wsh(and_v(v:pk(@0/<0;1>/*),older({n})))");
        for verb in ["address", "descriptor"] {
            let o = md(&[verb, "--template", &t, "--key", &key]);
            let what = format!("{verb} older({n})");
            if shown == Some(NONE) {
                assert!(o.stderr.contains(&format!("older({n})")), "{}", o.stderr);
            }
            match shown {
                Some(says) => {
                    assert_eq!(o.code, 0, "{what}: {}", o.stderr);
                    assert!(!o.stdout.is_empty(), "{what}");
                    says_no_more_than(&o.stderr, says, &what);
                }
                None => assert_eq!(o.code, 2, "{what}: {}", o.stderr),
            }
        }
    }
    // Cards that exist: `older` 65536, 210000 and 4194304, origin on the card.
    for (card, says) in [
        ("md1pqztvyyy4qqxpye55uqqqsqqqtgrnchdq57m2ffrmf48l9z", NONE),
        (
            "md1pqztvyyy4qqxpye55uqqpng5qtgrnchdq5fnnjwsh0val8e",
            "this lock waits 13392 blocks.",
        ),
        ("md1pqztvyyy4qqxpye55uqpqqqqqqnhn6dk2hwcnu", NONE),
    ] {
        let mut keyed = md_codec::decode::decode_md1_string(card).unwrap();
        let x: bitcoin::bip32::Xpub = K48A.parse().unwrap();
        let mut payload = [0u8; 65];
        payload[..32].copy_from_slice(x.chain_code.as_bytes());
        payload[32..].copy_from_slice(&x.public_key.serialize());
        keyed.tlv.pubkeys = Some(vec![(
            0,
            md_codec::AccountKey::with_unknown_parent(payload),
        )]);
        let keyed = md_codec::chunk::split(&keyed).unwrap().join("\n");
        for verb in ["address", "descriptor"] {
            let o = md_card(&[verb], &keyed);
            assert_eq!(o.code, 0, "{verb}: {}", o.stderr);
            says_no_more_than(&o.stderr, says, verb);
        }
        for verb in ["decode", "inspect"] {
            let o = md(&[verb, card]);
            assert_eq!(o.code, 0, "{verb}: {}", o.stderr);
            says_no_more_than(&o.stderr, says, verb);
        }
    }
}

#[test]
fn w7_encode_makes_no_card_that_waits_less_than_typed() {
    for (n, encode, _, _) in LOCKS {
        let o = md(&[
            "encode",
            &format!("wsh(and_v(v:pk(@0/48'/0'/0'/2'/<0;1>/*),older({n})))"),
        ]);
        assert_eq!(o.code, encode, "older({n}): {}", o.stderr);
        assert_eq!(o.stdout.is_empty(), encode != 0, "older({n})");
    }
}

#[cfg(feature = "cli-compiler")]
#[test]
fn w7_compile_refuses_no_wait_and_names_a_short_one() {
    for (n, _, compile, shown) in LOCKS {
        for context in ["segwitv0", "tap"] {
            let policy = format!("and(pk(@0),older({n}))");
            let o = md(&["compile", &policy, "--context", context]);
            let what = format!("compile {context} older({n})");
            assert_eq!(o.code, compile, "{what}: {}", o.stderr);
            assert_eq!(o.stdout.is_empty(), compile != 0, "{what}: {}", o.stdout);
            if compile == 0 {
                says_no_more_than(&o.stderr, shown.unwrap(), &what);
            }
        }
    }
    // The refusal is the one `md encode` gives.
    for n in [65536, 4_194_304] {
        let policy = format!("and(pk(@0),older({n}))");
        let compiled = md(&["compile", &policy, "--context", "segwitv0", "--json"]);
        let encoded = md(&[
            "encode",
            &format!("wsh(and_v(v:pk(@0/48'/0'/0'/2'/<0;1>/*),older({n})))"),
        ]);
        assert_eq!(compiled.code, encoded.code);
        assert_eq!(compiled.stderr, encoded.stderr);
        assert!(compiled.stdout.is_empty());
    }
    // What `md compile` says of a short wait is what `md encode` then does.
    let o = md(&[
        "compile",
        "and(pk(@0),older(210000))",
        "--context",
        "segwitv0",
    ]);
    assert!(
        o.stderr
            .contains("`md encode` refuses to make a card with it."),
        "{}",
        o.stderr
    );
}

// ── A secret typed where the policy wants a key ──────────────────────────

/// BIP-32 test vector 1 `m`, its test-network form, a WIF, two seeds of the
/// all-zero entropy, and a BIP-93 `ms1` string. All public.
#[cfg(feature = "cli-compiler")]
const SECRETS: [&str; 6] = [
    "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi",
    "tprv8ZgxMBicQKsPe5YMU9gHen4Ez3ApihUfykaqUorj9t6FDqy3nP6eoXiAo2ssvpAjoLroQxHqr3R5nE3a5dU3DHTjTgJDd7zrbniJr6nrCzd",
    "KyZpNDKnfs94vbrwhJneDi77V6jF64PWPF8x5cdJb8ifgg2DUc9d",
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon art",
    "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw",
];

#[cfg(feature = "cli-compiler")]
fn refused_without_a_repeat(args: &[&str], secret: &str, what: &str) {
    let o = md(args);
    let said = format!("{}{}", o.stdout, o.stderr);
    assert!(!said.contains(&secret[..15]), "{what}: repeated");
    assert_eq!(o.code, 2, "{what}: {said}");
    assert!(o.stdout.is_empty(), "{what}: {}", o.stdout);
}

#[cfg(feature = "cli-compiler")]
#[test]
fn secret_compile_refuses_a_key_that_is_no_placeholder_without_echo() {
    for (n, s) in SECRETS.iter().enumerate() {
        for policy in [
            format!("pk({s})"),
            format!("and(pk(@0),pk({s}))"),
            format!("thresh(2,pk(@0),pk({s}))"),
        ] {
            for context in ["tap", "segwitv0"] {
                let what = format!("secret {n}, compile {context}");
                let args = ["compile", &policy, "--context", context];
                refused_without_a_repeat(&args, s, &what);
                let args = ["compile", &policy, "--context", context, "--json"];
                refused_without_a_repeat(&args, s, &what);
                let args = ["encode", "--from-policy", &policy, "--context", context];
                refused_without_a_repeat(&args, s, &what);
            }
        }
    }
}

/// `Policy<String>` also takes any text for a hash, and printed it back.
#[cfg(feature = "cli-compiler")]
#[test]
fn secret_compile_refuses_a_hash_that_is_not_hex_without_echo() {
    for (n, s) in SECRETS.iter().enumerate() {
        for hash in ["sha256", "hash256", "ripemd160", "hash160"] {
            let policy = format!("and(pk(@0),{hash}({s}))");
            for context in ["tap", "segwitv0"] {
                let what = format!("secret {n}, {hash}, compile {context}");
                let args = ["compile", &policy, "--context", context];
                refused_without_a_repeat(&args, s, &what);
                let args = ["encode", "--from-policy", &policy, "--context", context];
                refused_without_a_repeat(&args, s, &what);
            }
        }
    }
    // A hash of the right length still compiles.
    let twenty = "A8".repeat(20);
    for hash in [format!("sha256({HASH})"), format!("ripemd160({twenty})")] {
        let policy = format!("and(pk(@0),{hash})");
        let o = md(&["compile", &policy, "--context", "segwitv0"]);
        assert_eq!(o.code, 0, "{}", o.stderr);
    }
}

// ── W8: every command md prints runs in a shell as printed ───────────────

/// The printed lines that begin with `start`, without their indentation.
#[cfg(unix)]
fn printed<'a>(text: &'a str, start: &str) -> Vec<&'a str> {
    text.lines()
        .map(str::trim)
        .filter(|l| l.starts_with(start))
        .collect()
}

#[cfg(unix)]
fn printed_one<'a>(text: &'a str, start: &str) -> &'a str {
    match printed(text, start)[..] {
        [line] => line,
        ref lines => panic!("one line beginning `{start}`, not {lines:?}: {text}"),
    }
}

#[cfg(unix)]
fn sh_ok(line: &str) -> Out {
    let o = sh(line);
    assert_eq!(o.code, 0, "{line}\n{}", o.stderr);
    o
}

#[cfg(unix)]
#[test]
fn w8_the_address_command_decode_prints_runs_in_a_shell() {
    let bearer = format!("tr(@0/<0;1>/*,and_v(v:sha256({HASH}),older(144)))");
    let older = "wsh(and_v(v:pk(@0/<0;1>/*),older(144)))";
    let cases: [(&str, &[&str], &[&str], &str); 4] = [
        (older, &["--path", "bip48"], &[K48A], "bc1q"),
        (MULTI, &["--path", "bip48"], &[K48A, K48B], "bc1q"),
        (
            &bearer,
            &["--path", "m/84'/0'/0'", "--experimental"],
            &[K84],
            "bc1p",
        ),
        (
            older,
            &["--path", "m/84'/1'/0'", "--network", "signet"],
            &[TPUB],
            "tb1q",
        ),
    ];
    for (template, extra, keys, address) in cases {
        let card = mint(template, &[], extra);
        let o = md_card(&["decode"], &card);
        assert_eq!(o.code, 0, "{}", o.stderr);
        // One blank for the keys, filled with one `--key` per key.
        let slots: Vec<String> = keys
            .iter()
            .enumerate()
            .map(|(i, k)| format!("@{i}={k}"))
            .collect();
        let line = printed_one(&o.stderr, "md address ")
            .replace("<the line above>", o.stdout.lines().next().unwrap())
            .replace("'@i=<xpub>'", &format!("'{}'", slots.join("' --key '")))
            .replace("@i=<xpub>", &slots.join(" --key "))
            .replace("<testnet|signet|regtest>", "signet");
        assert!(!line.contains("<xpub>"), "{line}");
        let again = sh_ok(&line);
        assert!(again.stdout.starts_with(address), "{}", again.stdout);
    }
}

#[cfg(unix)]
#[test]
fn w8_the_commands_bytecode_prints_run_in_a_shell() {
    // A card with no origin, which `md bytecode` cannot read.
    let template = format!("wsh(and_v(v:sha256({HASH}),pk(@0/<0;1>/*)))");
    let card = mint(&template, &[], &[]);
    let o = md_card(&["bytecode"], &card);
    assert_eq!(o.code, 2, "{}", o.stderr);
    // Exit 4: decode prints the policy and says the origin must be confirmed.
    let line = printed_one(&o.stderr, "md decode ");
    let read = sh(line);
    assert_eq!(read.code, 4, "{line}\n{}", read.stderr);
    let policy = read.stdout.lines().next().unwrap();
    assert!(policy.starts_with("wsh("), "{}", read.stdout);
    let line = printed_one(&o.stderr, "md encode ")
        .replace("<policy>", &policy.replace("@0/", "@0/84'/0'/0'/"));
    let again = sh_ok(&line);
    assert_eq!(md_card(&["bytecode"], &again.stdout).code, 0, "{line}");
}

#[cfg(unix)]
#[test]
fn w8_the_commands_for_a_concrete_descriptor_run_in_a_shell() {
    for descriptor in [
        format!("wpkh([73c5da0a/84'/0'/0']{K84}/<0;1>/*)"),
        format!("wpkh([73c5da0a/84'/1'/0']{TPUB}/<0;1>/*)"),
    ] {
        let o = md(&["encode", &descriptor]);
        assert_eq!(o.code, 2, "{}", o.stderr);
        let lines = printed(&o.stderr, "md decompose ");
        assert_eq!(lines.len(), 2, "{}", o.stderr);
        for line in lines {
            sh_ok(
                &line
                    .replace("<DESCRIPTOR>", &descriptor)
                    .replace("<testnet|signet|regtest>", "signet"),
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn w8_the_mint_commands_decompose_prints_run_in_a_shell() {
    let descriptor = format!(
        "wsh(sortedmulti(2,[73c5da0a/48'/0'/0'/2']{K48A}/<0;1>/*,\
         [c0ffee11/48'/0'/0'/2']{K48B}/<0;1>/*))"
    );
    let o = md(&["decompose", &descriptor, "--emit", "commands"]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    // Both routes, as one script; `mk` is another program.
    let script: Vec<&str> = o.stdout.lines().filter(|l| !l.starts_with("mk ")).collect();
    let again = sh_ok(&script.join("\n"));
    assert!(again.stdout.starts_with("md1"), "{}", again.stdout);

    // The keys file holds the key records as printed by `--emit keys`. fish
    // has no `<<`, and a script with one runs none of its lines there.
    assert!(!o.stdout.contains("<<"), "{}", o.stdout);
    let with_file = format!("{}\ncat keys.txt", script.join("\n"));
    let keys = md(&["decompose", &descriptor, "--emit", "keys"]).stdout;
    assert_eq!(keys.lines().count(), 2, "{keys}");
    assert!(sh_ok(&with_file).stdout.ends_with(&keys));
}

#[cfg(unix)]
#[test]
fn w8_the_verify_command_repair_prints_runs_in_a_shell() {
    let o = md(&["repair", "md1pqqgqpsqw3qj3kpgceneq"]);
    assert_eq!(o.code, 20, "{}{}", o.stdout, o.stderr);
    let line = o
        .stderr
        .split('`')
        .find(|s| s.starts_with("md verify "))
        .unwrap_or_else(|| panic!("{}", o.stderr))
        .replace("<TEMPLATE>", "wpkh(@0/<0;1>/*)");
    sh_ok(&line);
}

#[cfg(unix)]
#[test]
fn w8_the_mint_command_emit_md1_names_runs_in_a_shell() {
    let o = md(&["descriptor", "--emit", "md1", "--template", MULTI]);
    assert_eq!(o.code, 64, "{}", o.stderr);
    let line = o
        .stderr
        .split('`')
        .find(|s| s.starts_with("md encode "))
        .unwrap_or_else(|| panic!("{}", o.stderr))
        .replace("<TEMPLATE>", "wpkh(@0/<0;1>/*)")
        .replace("@i=XPUB", &format!("@0={K84}"));
    sh_ok(&line);
}

#[cfg(unix)]
#[test]
fn w8_every_help_example_runs_in_a_shell() {
    let mut ran = 0;
    for verb in [
        "encode",
        "decode",
        "descriptor",
        "address",
        "decompose",
        "repair",
    ] {
        let help = md(&[verb, "--help"]).stdout;
        for line in printed(&help, "$ md ") {
            let o = sh(&line[2..]);
            // 0, or `repair` saying that it corrected something.
            assert!([0, 16, 20].contains(&o.code), "{line}\n{}", o.stderr);
            assert!(!o.stdout.is_empty(), "{line}");
            ran += 1;
        }
    }
    assert_eq!(ran, 8);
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

// ─── W1 on a card: a fingerprint beside a path the card does not carry ──────

const MULTI3: &str = "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*))";
/// The master fingerprint of "abandon ... about": not K84's own.
const FOREIGN: [u8; 4] = [0x73, 0xc5, 0xda, 0x0a];

fn xpub(s: &str) -> bitcoin::bip32::Xpub {
    s.parse().unwrap()
}

/// HASH160 of the public key, first 4 bytes.
fn own(x: &bitcoin::bip32::Xpub) -> [u8; 4] {
    x.fingerprint().to_bytes()
}

fn hex4(fp: [u8; 4]) -> String {
    format!("{:08x}", u32::from_be_bytes(fp))
}

/// A keyed card built through the codec, as other programs and older md wrote
/// them: the keyless card of `template` (no path on it where the template
/// writes none) plus the keys and fingerprints.
fn keyed_card(template: &str, keys: &[bitcoin::bip32::Xpub], fps: &[(u8, [u8; 4])]) -> String {
    let o = md(&["encode", template]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let cards: Vec<&str> = o.stdout.lines().filter(|l| l.starts_with("md1")).collect();
    let mut d = match cards.as_slice() {
        [one] => md_codec::decode::decode_md1_string(one).unwrap(),
        many => md_codec::chunk::reassemble(many).unwrap(),
    };
    d.tlv.pubkeys = Some(
        keys.iter()
            .enumerate()
            .map(|(i, x)| {
                let mut payload = [0u8; 65];
                payload[..32].copy_from_slice(x.chain_code.as_bytes());
                payload[32..].copy_from_slice(&x.public_key.serialize());
                (u8::try_from(i).unwrap(), payload)
            })
            .map(|(i, k)| (i, md_codec::AccountKey::with_unknown_parent(k)))
            .collect(),
    );
    d.tlv.fingerprints = (!fps.is_empty()).then(|| fps.to_vec());
    md_codec::chunk::split(&d).unwrap().join("\n")
}

/// `wpkh(...)` -> the text of each key as printed, with its bracket.
fn printed_keys(descriptor: &str) -> Vec<String> {
    descriptor
        .split(['(', ')', ',', '#'])
        .filter(|w| w.contains("pub"))
        .map(str::to_string)
        .collect()
}

fn origin_warnings(stderr: &str) -> usize {
    stderr
        .lines()
        .filter(|l| l.starts_with("warning: the origin path of"))
        .count()
}

#[test]
fn w1_card_with_a_foreign_fingerprint_gets_no_origin() {
    let card = keyed_card("wpkh(@0/<0;1>/*)", &[xpub(K84)], &[(0, FOREIGN)]);
    let left_out = "md gives no origin for @0 (fingerprint 73c5da0a): the card does not carry \
                    the path";

    let o = md_card(&["descriptor"], &card);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert!(!o.stdout.contains('['), "{}", o.stdout);
    assert!(o.stderr.contains(left_out), "{}", o.stderr);
    assert!(
        o.stderr
            .contains("A signing device may not recognise its key."),
        "{}",
        o.stderr
    );
    assert!(o.stderr.contains("Addresses do not depend"), "{}", o.stderr);
    assert_eq!(origin_warnings(&o.stderr), 1, "{}", o.stderr);
    assert!(!o.stderr.contains("NO key origins"), "{}", o.stderr);

    let o = md_card(&["inspect"], &card);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert!(
        o.stdout.contains("  @0: (origin path not on the card)\n"),
        "{}",
        o.stdout
    );
    assert!(!o.stdout.contains("[73c5da0a"), "{}", o.stdout);
    assert!(o.stderr.contains(left_out), "{}", o.stderr);

    let o = md_card(&["decode"], &card);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert!(
        o.stderr.contains("  @0: (origin path not on the card)\n"),
        "{}",
        o.stderr
    );
    assert!(!o.stderr.contains("[73c5da0a"), "{}", o.stderr);
    assert!(o.stderr.contains(left_out), "{}", o.stderr);
}

#[cfg(feature = "json")]
#[test]
fn w1_card_json_states_an_unknown_path_as_null() {
    let card = keyed_card("wpkh(@0/<0;1>/*)", &[xpub(K84)], &[(0, FOREIGN)]);
    for verb in ["decode", "inspect"] {
        let o = md_card(&[verb, "--json"], &card);
        assert_eq!(o.code, 0, "{verb}: {}", o.stderr);
        let v: serde_json::Value = serde_json::from_str(&o.stdout).unwrap();
        assert_eq!(
            v["descriptor"]["tlv"]["fingerprints"],
            serde_json::json!([[0, "73c5da0a"]]),
            "{verb}: {v}"
        );
        assert!(
            v["descriptor"]["path_decl"]["data"].is_null(),
            "{verb}: {v}"
        );
        assert!(
            o.stderr.contains("@0 (fingerprint 73c5da0a)"),
            "{verb}: {}",
            o.stderr
        );
    }
    let o = md_card(&["descriptor", "--json"], &card);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let v: serde_json::Value = serde_json::from_str(&o.stdout).unwrap();
    assert!(!v["descriptor"].as_str().unwrap().contains('['), "{v}");
    assert!(
        o.stderr.contains("@0 (fingerprint 73c5da0a)"),
        "{}",
        o.stderr
    );
}

#[test]
fn w1_card_with_its_own_fingerprint_keeps_it() {
    let x = xpub(K84);
    let card = keyed_card("wpkh(@0/<0;1>/*)", &[x], &[(0, own(&x))]);
    let o = md_card(&["descriptor"], &card);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let bracket = format!("wpkh([{}]xpub", hex4(own(&x)));
    assert!(o.stdout.starts_with(&bracket), "{}", o.stdout);
    assert!(!o.stderr.contains("md gives no origin"), "{}", o.stderr);
    let o = md_card(&["inspect"], &card);
    assert!(
        o.stdout.contains(&format!("  @0: [{}] ", hex4(own(&x)))),
        "{}",
        o.stdout
    );
}

#[test]
fn w1_card_with_several_slots_treats_each_by_itself() {
    let keys = [xpub(K84), xpub(K48A), xpub(K48B)];
    // @0 its own, @1 foreign, @2 none.
    let card = keyed_card(MULTI3, &keys, &[(0, own(&keys[0])), (1, FOREIGN)]);
    let o = md_card(&["descriptor"], &card);
    assert_eq!(o.code, 0, "{}", o.stderr);
    let printed = printed_keys(&o.stdout);
    assert_eq!(printed.len(), 3, "{}", o.stdout);
    assert!(
        printed[0].starts_with(&format!("[{}]xpub", hex4(own(&keys[0])))),
        "{}",
        o.stdout
    );
    assert!(printed[1].starts_with("xpub"), "{}", o.stdout);
    assert!(printed[2].starts_with("xpub"), "{}", o.stdout);
    assert!(
        o.stderr
            .contains("md gives no origin for @1 (fingerprint 73c5da0a):"),
        "{}",
        o.stderr
    );
    assert_eq!(origin_warnings(&o.stderr), 1, "{}", o.stderr);
    // @2 has no fingerprint at all: the advice of W2 names it, and it alone.
    assert!(o.stderr.contains("NO key origins for @2,"), "{}", o.stderr);
}

#[test]
fn w1_card_with_a_fingerprint_and_a_path_is_unchanged() {
    let card = keyed_card("wpkh(@0/84'/0'/0'/<0;1>/*)", &[xpub(K84)], &[(0, FOREIGN)]);
    let o = md_card(&["descriptor"], &card);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert!(
        o.stdout.starts_with("wpkh([73c5da0a/84'/0'/0']xpub"),
        "{}",
        o.stdout
    );
    assert!(!o.stderr.contains("md gives no origin"), "{}", o.stderr);
    assert_eq!(origin_warnings(&o.stderr), 0, "{}", o.stderr);
    let o = md_card(&["inspect"], &card);
    assert!(
        o.stdout.contains("  @0: [73c5da0a/84'/0'/0']\n"),
        "{}",
        o.stdout
    );
}

/// A small fixed generator, so that a failing card can be made again.
struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

/// Addresses 0..4 of both chains, worked out by rust-miniscript from the
/// descriptor md printed.
fn addresses_of(descriptor: &str) -> Vec<String> {
    use miniscript::{Descriptor, DescriptorPublicKey};
    let d: Descriptor<DescriptorPublicKey> = descriptor.trim().parse().unwrap();
    let mut out = Vec::new();
    for chain in d.into_single_descriptors().unwrap() {
        for index in 0..4 {
            let at = chain.derive_at_index(index).unwrap();
            out.push(at.address(bitcoin::Network::Bitcoin).unwrap().to_string());
        }
    }
    out
}

/// Addresses 0..4 of both chains as `md address` gives them.
fn md_addresses(card: &str) -> Vec<String> {
    ["0", "1"]
        .iter()
        .flat_map(|chain| {
            let o = md_card(&["address", "--chain", chain, "--count", "4"], card);
            assert_eq!(o.code, 0, "{}", o.stderr);
            o.stdout.lines().map(str::to_string).collect::<Vec<_>>()
        })
        .collect()
}

/// The rule on 48 random cards: a bracket only where it is true, and the
/// addresses the same as `md address` gives, with and without fingerprints.
/// The cards are written to the target directory, for a comparison with an
/// older `md`.
#[test]
fn w1_card_random_cards_keep_their_addresses() {
    let secp = bitcoin::secp256k1::Secp256k1::new();
    // BIP-32 test vector 1.
    let seed: Vec<u8> = (0u8..16).collect();
    let master = bitcoin::bip32::Xpriv::new_master(bitcoin::Network::Bitcoin, &seed).unwrap();
    let mut random = Random(0x1225_2026);
    let mut written = String::new();
    let mut seen = [0u32; 3];
    for n in 0..48 {
        let (head, tail, slots) = match random.below(6) {
            0 => ("wpkh(", ")", 1),
            1 => ("pkh(", ")", 1),
            2 => ("sh(wpkh(", "))", 1),
            3 => ("tr(", ")", 1),
            4 => ("wsh(sortedmulti(2,", "))", 3),
            _ => ("wsh(multi(1,", "))", 2),
        };
        // A card states a path on every slot or on none.
        let stated = random.below(4) == 0;
        let mut names = Vec::new();
        let mut keys = Vec::new();
        let mut fps = Vec::new();
        let mut expect = Vec::new();
        for i in 0..slots {
            let path: bitcoin::bip32::DerivationPath =
                format!("m/84'/0'/{}'", n * 4 + i).parse().unwrap();
            let child = master.derive_priv(&secp, &path).unwrap();
            let x = bitcoin::bip32::Xpub::from_priv(&secp, &child);
            let origin = if stated {
                format!("/84'/0'/{i}'")
            } else {
                String::new()
            };
            names.push(format!("@{i}{origin}/<0;1>/*"));
            let kind = random.below(3);
            let fp = match kind {
                0 => None,
                1 => Some(own(&x)),
                _ => Some([
                    0xde,
                    0xad,
                    u8::try_from(n).unwrap(),
                    u8::try_from(i).unwrap(),
                ]),
            };
            if !stated {
                seen[kind as usize] += 1;
            }
            if let Some(fp) = fp {
                fps.push((u8::try_from(i).unwrap(), fp));
            }
            expect.push(match fp {
                Some(fp) if stated => format!("[{}/84'/0'/{i}']xpub", hex4(fp)),
                Some(fp) if fp == own(&x) => format!("[{}]xpub", hex4(fp)),
                _ => "xpub".to_string(),
            });
            keys.push(x);
        }
        let template = format!("{head}{}{tail}", names.join(","));
        let card = keyed_card(&template, &keys, &fps);
        written.push_str(&card.replace('\n', " "));
        written.push('\n');

        let o = md_card(&["descriptor"], &card);
        assert_eq!(o.code, 0, "card {n} {template}: {}", o.stderr);
        let printed = printed_keys(&o.stdout);
        assert_eq!(printed.len(), expect.len(), "card {n}: {}", o.stdout);
        for (printed, expect) in printed.iter().zip(&expect) {
            assert!(
                printed.starts_with(expect.as_str()),
                "card {n} {template}: {expect} in {}",
                o.stdout
            );
        }
        let addresses = md_addresses(&card);
        assert_eq!(addresses.len(), 8, "card {n}");
        assert_eq!(addresses_of(&o.stdout), addresses, "card {n}: {}", o.stdout);
        let bare = keyed_card(&template, &keys, &[]);
        assert_eq!(md_addresses(&bare), addresses, "card {n} {template}");
    }
    // Each of none, own and foreign was met without a path.
    assert!(seen.iter().all(|&s| s > 4), "{seen:?}");
    let out = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("w1_random_cards.txt");
    std::fs::write(out, written).unwrap();
}
