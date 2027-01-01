//! **`md` never prints back the text of an argument it could not use**
//! (architect tools-clap-echo-1208; secret row md-clap-error-argv-echo-class).
//!
//! A phrase or a card typed in the wrong slot reached clap, which printed it
//! back in its error, or a parser (md's own, miniscript's, the codec's), which
//! quoted it, or a file reader, which printed it as a path. These rows close
//! the CLASS at its source: a parse error names an argument by its position
//! and the flag by its declared name (MDE-W1), a file is named by its flag
//! (MDE-W2), and every error line is scrubbed of the text it shares with an
//! argument, md's own vocabulary, numbers and public keys aside (MDE-W5).
//!
//! Out of these rows by ruling: a file `md` has just written is named as
//! typed, text read from a FILE is not argv (a separate row), and `md compile`
//! under `cli-compiler` takes any name as a key and prints it as output.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Public fixture: the BIP-32 test-vector xpub every md suite uses.
const X: &str = "xpub6Den8YwXbKQvkwukmx7Uukicw4qDgMEPuuUkhMp3Rn557YSN2uVQnCMQNSfgDtennU9nES3Wbbmz1LAPBydhNpED8NU4mf1SFF41hM7vFrc";

fn md() -> PathBuf {
    assert_cmd::cargo::cargo_bin("md")
}

struct Run {
    rc: Option<i32>,
    text: String,
    stderr: String,
}

fn run_in(dir: &Path, args: &[String]) -> Run {
    let o = Command::new(md())
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .output()
        .expect("md should run");
    let stderr = String::from_utf8_lossy(&o.stderr).into_owned();
    Run {
        rc: o.status.code(),
        text: format!("{}{stderr}", String::from_utf8_lossy(&o.stdout)),
        stderr,
    }
}

/// Whether `text` holds `t`, or (for 12 or more characters) any 12 characters
/// of it in a row, ignoring case.
fn echoes(text: &str, t: &str) -> bool {
    let text = text.to_lowercase();
    let t: Vec<char> = t.to_lowercase().chars().collect();
    if t.len() < 12 {
        return text.contains(&t.iter().collect::<String>());
    }
    t.windows(12)
        .any(|w| text.contains(&w.iter().collect::<String>()))
}

/// Every argv slot a rejected argument can sit in, with `{T}` the argument
/// and `{X}` the fixture xpub. Each one fails: clap rejects it, a parser or a
/// check refuses it, a reader cannot open it, or a writer cannot create it.
const SLOTS: &[&str] = &[
    "{T}",
    "help {T}",
    "--{T}",
    "encode --{T}",
    "encode {T}",
    "encode wsh(pk(@0/<0;1>/*),{T})",
    "encode wsh(pk(@0/{T}/*))",
    "encode wsh(pk(@0/<0;1>/*)) --network {T}",
    "encode wsh(pk(@0/<0;1>/*)) --context {T}",
    "encode wsh(pk(@0/<0;1>/*)) --key @0={T}",
    "encode wsh(pk(@0/<0;1>/*)) --key @0={X} --path {T}",
    "encode wsh(pk(@0/<0;1>/*)) --key @0={X} --fingerprint @0={T}",
    "encode --from-policy pk({T}) --context tap",
    "encode wsh(pk(@0/<0;1>/*)) --out nodir/{T}",
    "encode --in {T}",
    "decode {T}",
    "inspect {T}",
    "descriptor {T}",
    "descriptor --template {T} --key @0={X}",
    "address {T}",
    "compose --wrapper {T} --scheme plain-multisig,2of3",
    "compose --wrapper wsh --scheme {T}",
    "compose --wrapper wsh --scheme kofn-recovery,2of3,older={T}",
    "compose --wrapper wsh --spend-path {T}",
    "shape-key --descriptor {T}",
    "decompose {T}",
    "decompose wsh(pk([aabbccdd/{T}]{X}/<0;1>/*))",
    "decompose --in nodir/{T}",
    "repair {T}",
];

/// Run every slot with `t`; return the rows that echoed it, or that exited 0
/// or wrote a file (each slot fails, and fails closed).
fn bad_rows(t: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for slot in SLOTS {
        let dir = tempfile::tempdir().unwrap();
        let args: Vec<String> = slot
            .split(' ')
            .map(|w| w.replace("{T}", t).replace("{X}", X))
            .collect();
        let r = run_in(dir.path(), &args);
        let wrote: Vec<String> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        if echoes(&r.text, t) || r.rc == Some(0) || !wrote.is_empty() {
            bad.push(format!(
                "md {slot} with T = {t:?}: rc {:?}, echoed {}, wrote {wrote:?}: {}",
                r.rc,
                echoes(&r.text, t),
                r.stderr.lines().next().unwrap_or("")
            ));
        }
    }
    bad
}

/// Phrase-shaped forms (public BIP-39 words): the phrase itself, two words
/// off the list, glued words in two cases, words cut below four letters, and
/// hyphen-joined words with two off.
fn phrase_forms() -> [&'static str; 6] {
    [
        "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
        "abnadon abandon abandon abandon abandon abandn abandon abandon abandon abandon abandon about",
        "abandonabandonabandonabandonabandonabandonabandonabandonabandonabandonabandonabout",
        "AbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbout",
        "aba aba aba aba aba aba aba aba aba aba aba abo",
        "abandon-abandon-abandon-abandon-abandon-abandn-abandon-abandon-abandon-abandon-abndon-about",
    ]
}

#[test]
fn phrase_shaped_arguments_are_never_printed_back_in_any_slot() {
    let mut bad = Vec::new();
    let mut rows = 0;
    for t in phrase_forms() {
        bad.extend(bad_rows(t));
        rows += SLOTS.len();
    }
    assert_eq!(rows, 6 * SLOTS.len());
    assert!(
        bad.is_empty(),
        "{} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// The property, over tokens nothing classifies: letters, digits, spaces and
/// punctuation from a fixed xorshift stream (seed printed on failure), every
/// one of them in every slot.
#[test]
fn no_argument_md_rejects_is_printed_back() {
    const SEED: u64 = 0x1208_c1a9_ec43;
    const ALPHABET: &[u8] =
        b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789     .,_+:@%^";
    let mut x = SEED;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let mut bad = Vec::new();
    let mut rows = 0;
    for _ in 0..24 {
        let n = 12 + (next() % 40) as usize;
        let body: String = (0..n)
            .map(|_| ALPHABET[(next() % ALPHABET.len() as u64) as usize] as char)
            .collect();
        // `zq` first and `q` last: never a flag's dash, never edge whitespace.
        let t = format!("zq{}q", body.trim());
        bad.extend(bad_rows(&t));
        rows += SLOTS.len();
    }
    assert_eq!(rows, 24 * SLOTS.len());
    assert!(
        bad.is_empty(),
        "seed {SEED:#x}: {} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

fn args(s: &[&str]) -> Vec<String> {
    s.iter().map(|a| (*a).to_string()).collect()
}

const FOOTER: &str = "\nFor more information, try '--help'.\n";

/// What the IO library says before it writes a file on a system that is not Unix, where it cannot
/// make the file owner-only; empty on Unix.
fn lib_warning() -> &'static str {
    if cfg!(unix) {
        ""
    } else {
        "Warning: owner-only file permissions cannot be enforced here. Use a private destination.\n"
    }
}

/// MDE-W1, W2 and W5, exact: the kind, the position (`md` is 0), the declared
/// names, clap's usage line and footer; a file named by its flag; a quoted
/// fragment not echoed while md's own words stay.
/// A missing argument keeps clap's own text: it names only the grammar.
#[test]
fn an_error_names_the_position_or_the_flag_and_never_the_text() {
    let dir = tempfile::tempdir().unwrap();
    let phrase = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    let rows: Vec<(Vec<String>, i32, String)> = vec![
        (
            args(&["zqhunter2abandon"]),
            64,
            format!("error: unrecognized subcommand at position 1 (not echoed)\n\nUsage: md <COMMAND>\n{FOOTER}"),
        ),
        (
            args(&["decod"]),
            64,
            format!("error: unrecognized subcommand at position 1 (not echoed)\n\n  tip: some similar subcommands exist: 'decompose', 'bytecode', 'encode', 'decode'\n\nUsage: md <COMMAND>\n{FOOTER}"),
        ),
        (
            args(&["shape-key", "--descriptor", phrase]),
            2,
            "md: shape-key: not a descriptor: unrecognized name '(not echoed)'\n".to_string(),
        ),
        (
            args(&["encode", "wsh(pk(@0/<0;1>/*),zqhunter2abandon)"]),
            2,
            "md: template parse error: miniscript parse failed: unrecognized name '(not echoed)'\n".to_string(),
        ),
        (
            args(&["encode", "wsh(pk(@0/<0;1>/*))", "--network", "zqhunter2"]),
            64,
            format!("error: invalid value for '--network <NETWORK>' at position 4 (not echoed)\n  [possible values: mainnet, testnet, signet, regtest]\n{FOOTER}"),
        ),
        (
            args(&["encode", "--in", "zqhunter2.txt"]),
            32,
            "md: the --in file: No such file or directory (os error 2)\n".to_string(),
        ),
        (
            args(&["encode", "wsh(pk(@0/<0;1>/*))", "--out", "nodir/zqhunter2"]),
            32,
            "md: cannot write the output: the --out file: No such file or directory (os error 2). Nothing was written.\n".to_string(),
        ),
        (
            args(&["compose", "--wrapper", "wsh"]),
            64,
            format!("error: the following required arguments were not provided:\n  <--spend-path <SPEND_PATH>|--scheme <SCHEME>>\n\nUsage: md compose --wrapper <WRAPPER> <--spend-path <SPEND_PATH>|--scheme <SCHEME>>\n{FOOTER}"),
        ),
    ];
    for (a, rc, want) in rows {
        let r = run_in(dir.path(), &a);
        assert_eq!(r.rc, Some(rc), "md {a:?}: {}", r.stderr);
        // Windows prints the program name as `md.exe` in clap's usage line and its own OS texts for
        // a missing file (os error 2) or directory (os error 3); only those spellings are normalised.
        let got = if cfg!(windows) {
            r.stderr
                .replace("Usage: md.exe ", "Usage: md ")
                .replace(
                    "The system cannot find the file specified. (os error 2)",
                    "No such file or directory (os error 2)",
                )
                .replace(
                    "The system cannot find the path specified. (os error 3)",
                    "No such file or directory (os error 2)",
                )
                .replace(lib_warning(), "")
        } else {
            r.stderr.clone()
        };
        // A phrase or an ms1 string on the command line also gets the argv warning first
        // (`argv_secret_warning.rs`); the error after it is what this row pins.
        let got = match got.find("\nmd: ").or_else(|| got.find("\nerror: ")) {
            Some(i) if got.starts_with("warning: argument") => {
                assert!(!got[..i].contains("abandon"), "md {a:?}: {got}");
                got[i + 1..].to_string()
            }
            _ => got,
        };
        assert_eq!(got, want, "md {a:?}");
    }
}

fn raw_reads(text: &str) -> Vec<&str> {
    // Every way to read a file or standard input, as the gate's `scan` stage greps it.
    let readers = regex::Regex::new(
        r"read_to_string\(|io::stdin\(\)|fs::read\(|File::open\(|read_to_end\(|read_line\(|\.read\(true\)|io::\{[^}]*\bstdin\b|io::stdin\b",
    )
    .unwrap();
    readers.find_iter(text).map(|m| m.as_str()).collect()
}

#[test]
fn production_after_test_module_is_still_scanned() {
    let source = "#[cfg(test)]\nmod tests {}\nfn load() { std::io::stdin(); }";
    assert_eq!(raw_reads(source), ["io::stdin()"]);
}

/// md-file-content-echo: every read of a file or stdin goes through
/// `no_echo::read_path` / `no_echo::read_stdin`, which hand the text to the
/// scrub. A reader added elsewhere would print file text back unscrubbed.
#[test]
fn every_file_and_stdin_read_goes_through_no_echo() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut stack = vec![src.clone()];
    let mut bad = Vec::new();
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            if p.extension().is_none_or(|x| x != "rs") || p == src.join("no_echo.rs") {
                continue;
            }
            let text = std::fs::read_to_string(&p).unwrap();
            for found in raw_reads(&text) {
                bad.push(format!("{}: {}", p.display(), found));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "file or stdin read outside no_echo.rs: {bad:?}"
    );
}

/// md-file-content-echo (review I-1): the text of a file or of standard input
/// is never printed back. Each read must reach the scrub (`no_echo.rs`
/// `remember`); a read that skips it prints the phrase as an unrecognized name.
#[test]
fn file_and_stdin_text_is_never_printed_back() {
    const T: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("f.txt"), format!("{T}\n")).unwrap();

    for verb in ["descriptor", "address"] {
        let r = run_in(
            dir.path(),
            &args(&[
                verb,
                "md1pqztvyyy4qqxpzsdllwl0fk9k6rx",
                "--from-mk1-file",
                "f.txt",
            ]),
        );
        assert_eq!(r.rc, Some(2), "{verb}");
        assert!(r.stderr.contains("--from-mk1-file") && r.stderr.contains("line 1"));
        assert!(!echoes(&r.text, T) && !echoes(&r.stderr, T));
    }
    let file = run_in(dir.path(), &args(&["decompose", "--in", "f.txt"]));
    assert!(
        file.rc.is_some_and(|c| c != 0),
        "file case must refuse: {:?}",
        file.rc
    );
    assert!(
        !echoes(&file.stderr, T) && !echoes(&file.text, T),
        "file text echoed: {}",
        file.text
    );

    let mut child = Command::new(md())
        .args(["decompose", "-"])
        .current_dir(dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("md should run");
    {
        use std::io::Write;
        let mut si = child.stdin.take().unwrap();
        si.write_all(format!("{T}\n").as_bytes()).unwrap();
    }
    let o = child.wait_with_output().unwrap();
    let all = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(!o.status.success(), "stdin case must refuse");
    assert!(!echoes(&all, T), "stdin text echoed: {all}");
}
