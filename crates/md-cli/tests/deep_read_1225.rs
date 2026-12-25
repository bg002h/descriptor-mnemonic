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

/// `m/84'/1'/0'` on a test network.
const TPUB: &str = "tpubDC9Go1KDateW3gS8VXZ6DD1Xu7PgoTdPcf1MX9Z6qVLiHbaeDJ78swPyuQ8YQY19QjtrzkfkZSXwqCcb7XArtid1iLq8Vy55Ydfm4giZh6X";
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
    let card = mint(&bearer, &[K84], &["--path", "bip84", "--experimental"]);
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
    // `--key` takes a path of 3 or 4 steps; this card records 5.
    let five = "wsh(sortedmulti(2,@0/48'/0'/0'/2'/0/<0;1>/*,@1/48'/0'/0'/2'/0/<0;1>/*))";
    // A card from before md filled the path: it records none.
    let mut old = md_codec::decode::decode_md1_string("md1pqqgqpsqw3qj3kpgceney").unwrap();
    let x: bitcoin::bip32::Xpub = K84.parse().unwrap();
    let mut payload = [0u8; 65];
    payload[..32].copy_from_slice(x.chain_code.as_bytes());
    payload[32..].copy_from_slice(&x.public_key.serialize());
    old.tlv.pubkeys = Some(vec![(0, payload)]);
    let old = md_codec::chunk::split(&old).unwrap().join("\n");

    for card in [mint(five, &[K48A, K48B], &[]), old] {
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
    assert!(o.stderr.contains("(@N/48/0/0/2/<0;1>/*)"), "{}", o.stderr);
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
