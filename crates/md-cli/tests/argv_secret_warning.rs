//! `mk-md-argv-ms1-unwarned`: an argument that holds an ms1 string, or a BIP-39 phrase, is warned
//! about and gets the history purge block, on every verb. Exit code and stdout stay. Published
//! test words only.

use std::process::{Command, Output, Stdio};

const TOOL: &str = "md";
const BIN: &str = env!("CARGO_BIN_EXE_md");
const VERBS: [&str; 15] = [
    "encode",
    "decode",
    "verify",
    "inspect",
    "bytecode",
    "vectors",
    "compile",
    "compose",
    "shape-key",
    "descriptor",
    "address",
    "decompose",
    "gui-schema",
    "repair",
    "gen-man",
];

/// What the printed pattern takes between the tool and its verb: no letter, digit, `_`, `.`, `/`
/// or `-`, so `md-inspect` is another command. One form for `sed` and for `sed -E`.
const BETWEEN: &str = "[^[:alnum:]_./-][^[:alnum:]_./-]*";

/// The seed card and a share of the published all-`abandon` entropy.
const CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const S1: &str = "ms12u5fsqxke7qh7zw008cgxpyl9ysgz0qjut9cyj6jqc92lgy";
const PHRASE: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                      abandon abandon about";

const MS1_WARNING: &str = "looks like a secret (an ms1 share); it is now in your shell history. \
                           It was not taken as ms1 input; the channel below names what reads it.";
const PHRASE_WARNING: &str = "looks like a secret (a BIP-39 phrase); it is now in your shell \
                              history. It was not taken as phrase input; the channel below names \
                              what reads it.";
const BROKEN: &str = "A line break was typed inside an argument of that command";

/// The sentence approved for ms, with this tool's name. `PR_SET_DUMPABLE` does not hide
/// `/proc/PID/cmdline`.
fn seen() -> String {
    format!(
        "While a command runs, every user of this machine can read its arguments (`ps`, \
         /proc/$PID/cmdline), and `{TOOL}` cannot prevent that. Your shell has ALREADY written \
         the line to its history. If other people have accounts here, treat the secret as seen."
    )
}

fn run(args: &[&str]) -> Output {
    Command::new(BIN)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// `args` holds the secret `token` at `position` (the tool's name is 0).
fn warned(args: &[&str], position: usize, token: &str, warning: &str) -> String {
    let o = run(args);
    let e = err(&o);
    let what = format!("{TOOL} {} at {position}", args[0]);
    let head = format!(
        "warning: argument {position} ({} characters) {warning}\n",
        token.chars().count()
    );
    assert!(e.starts_with(&head), "{what}: {e}");
    assert!(
        e.contains(&format!(
            "sed -i '/\\b{TOOL}{BETWEEN}{}\\b/d' \"$HISTFILE\"",
            args[0]
        )),
        "{what}: {e}"
    );
    assert_eq!(e.matches("TO PURGE").count(), 1, "{what}: {e}");
    assert_eq!(e.matches(&seen()).count(), 1, "{what}: {e}");
    assert!(e.find(&seen()) < e.find("TO PURGE"), "{what}: {e}");
    assert_eq!(
        e.matches(BROKEN).count(),
        usize::from(token.contains('\n')),
        "{what}: {e}"
    );
    let all = format!("{}{e}", String::from_utf8_lossy(&o.stdout));
    for s in [CARD, S1] {
        for w in s.as_bytes().windows(8).skip(4) {
            let w = std::str::from_utf8(w).unwrap();
            assert!(!all.contains(w), "{what}: a piece of a string is shown");
        }
    }
    assert!(!all.contains("abandon abandon"), "{what}: {e}");
    e
}

#[test]
fn every_verb_warns_an_ms1_string() {
    for verb in VERBS {
        let e = warned(&[verb, CARD], 2, CARD, MS1_WARNING);
        let channel = format!(
            "  Use a private channel next time:\n        none on `{TOOL} {verb}`, which takes no \
             ms1 card; `ms inspect -` and `ms decode -` read one from stdin\n\n"
        );
        assert!(e.contains(&channel), "{verb}: {e}");
    }
}

/// What the warning does not change: the exit code and stdout of the same call with a value of
/// the same shape that is no secret.
#[test]
fn the_exit_code_and_stdout_stay() {
    let control = CARD.replacen("ms1", "zz1", 1);
    for verb in VERBS {
        let (a, b) = (run(&[verb, CARD]), run(&[verb, &control]));
        assert_eq!(a.status.code(), b.status.code(), "{verb}");
        assert_eq!(a.stdout, b.stdout, "{verb}");
        assert!(
            !err(&b).contains("warning: argument"),
            "{verb}: {}",
            err(&b)
        );
    }
}

#[test]
fn a_string_inside_an_argument_is_warned() {
    let labelled = format!("seed card: {CARD}");
    let two = format!("{CARD} {S1}");
    let flag = format!("--nope={CARD}");
    let grouped = format!("{}-{} {}", &CARD[..10], &CARD[10..20], &CARD[20..]).to_uppercase();
    for token in [&labelled, &two, &flag, &grouped] {
        warned(&["inspect", token], 2, token, MS1_WARNING);
    }
    let e = warned(&["decode", "x", CARD], 3, CARD, MS1_WARNING);
    assert_eq!(e.matches("warning: argument").count(), 1, "{e}");
}

#[test]
fn a_phrase_in_one_argument_is_warned() {
    let labelled = format!("phrase: {PHRASE}");
    let commas = PHRASE.replace(' ', ",");
    for token in [PHRASE, &labelled, &commas] {
        let e = warned(&["inspect", token], 2, token, PHRASE_WARNING);
        let channel = format!(
            "        none on `{TOOL} inspect`, which takes no phrase; `ms encode --phrase -` \
             reads one from stdin\n"
        );
        assert!(e.contains(&channel), "{e}");
    }
}

#[test]
fn a_line_break_says_what_the_sed_cannot_reach() {
    let token = format!("first line\n{CARD}");
    let e = warned(&["inspect", &token], 2, &token, MS1_WARNING);
    assert!(
        e.contains(
            "  A line break was typed inside an argument of that command: bash and zsh keep such an entry on \
             more than one history line, and the `sed` in the purge steps removes only the line \
             that names the command. In those steps, in place of the `sed`, open the file \
             \"$HISTFILE\" in an editor, delete every line of that entry, and save.\n  TO PURGE"
        ),
        "{e}"
    );
}

/// A verb that is not one of the tool's is never typed into the pattern.
#[test]
fn an_unknown_verb_gets_the_bare_pattern() {
    let e = err(&run(&[CARD]));
    assert!(
        e.contains(&format!("sed -i '/\\b{TOOL}\\b/d' \"$HISTFILE\"")),
        "{e}"
    );
    assert!(!e.contains(CARD), "{e}");
}

#[test]
fn public_values_are_not_warned() {
    let xpub = "xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V";
    let descriptor = format!("wsh(sortedmulti(2,[73c5da0a/48'/0'/0'/2']{xpub}/<0;1>/*,{xpub}/*))");
    for t in [
        "mk1qpzpg69pqqsq3gsgqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq",
        "md1yqpqqxqq8xtwhw4xwn4qh md1yqpqqxqq8xtwhw4xwn4qh",
        "mt1qpzpg69pqqsq3gsgqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq",
        "mr1qpzpg69pqqsq3gsgqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq",
        descriptor.as_str(),
        "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu",
        "1BvBMSEYstWetqTFn5Au4m4GFg7xJaNVN2",
        "ms1-2026-08-23-backup.txt",
        "/home/user/wallets/ms1/abandon-about.json",
        "Family vault, second card of the abandon set, kept at the bank",
        "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
        "ms1 and ms1",
        &CARD[..47],
    ] {
        for verb in ["inspect", "decode", "encode"] {
            let e = err(&run(&[verb, t]));
            assert!(!e.contains("warning: argument"), "{t:?}: {e}");
            assert!(!e.contains("TO PURGE"), "{t:?}: {e}");
        }
    }
}

/// The card in groups of four, as it is read off a plate.
fn groups(card: &str) -> Vec<&str> {
    (0..card.len())
        .step_by(4)
        .map(|i| &card[i..card.len().min(i + 4)])
        .collect()
}

#[test]
fn a_secret_typed_unquoted_is_warned_by_its_range() {
    let upper = CARD.to_uppercase();
    for (words, last, warning) in [
        (
            PHRASE.split_whitespace().collect::<Vec<_>>(),
            13,
            PHRASE_WARNING,
        ),
        (groups(CARD), 14, MS1_WARNING),
        (groups(&upper), 14, MS1_WARNING),
    ] {
        let mut args = vec!["inspect"];
        args.extend(&words);
        args.push("--json");
        let e = err(&run(&args));
        let head = format!(
            "warning: arguments 2 through {last} {}\n",
            warning.replacen("looks", "look", 1)
        );
        assert!(e.starts_with(&head), "{e}");
        assert_eq!(e.matches("warning: argument").count(), 1, "{e}");
        assert_eq!(e.matches("TO PURGE").count(), 1, "{e}");
        assert!(
            e.contains(&format!("sed -i '/\\b{TOOL}{BETWEEN}inspect\\b/d'")),
            "{e}"
        );
        for piece in ["abandon abandon", "sqqq", "SQQQ", "v34v", "V34V"] {
            assert!(!e.contains(piece), "{e}");
        }
    }
}

#[test]
fn a_run_that_is_no_secret_stays_silent() {
    let eleven = ["abandon"; 11];
    let split_by_a_flag = [
        "about", "above", "absent", "absorb", "abstract", "absurd", "--json", "abuse", "access",
        "accident", "account", "accuse", "achieve",
    ];
    let short = groups(&CARD[..47]);
    for words in [
        &eleven[..],
        &split_by_a_flag[..],
        &short[..],
        &["ms1", "and", "ms1"][..],
        &["act", "add", "age", "all", "--json", "--help"][..],
        &[
            "--origin-fingerprint",
            "73c5da0a",
            "--origin-path",
            "m/48'/0'/0'/2'",
            "--network",
            "signet",
        ][..],
    ] {
        for verb in ["inspect", "encode"] {
            let mut args = vec![verb];
            args.extend(words);
            let e = err(&run(&args));
            assert!(!e.contains("warning: argument"), "{args:?}: {e}");
            assert!(!e.contains("TO PURGE"), "{args:?}: {e}");
        }
    }
}

#[test]
fn a_line_break_in_another_argument_is_said_too() {
    for args in [
        ["inspect", "first\nsecond", CARD],
        ["inspect", CARD, "first\nsecond"],
    ] {
        let e = err(&run(&args));
        assert_eq!(e.matches(BROKEN).count(), 1, "{e}");
    }
}

/// The printed pattern, run by `sed` over the ways the command can stand in a history file.
#[cfg(unix)]
#[test]
fn the_pattern_reaches_other_spellings_and_the_text_says_to_look() {
    let e = err(&run(&["inspect", CARD]));
    let from = e.find("sed -i '").unwrap() + "sed -i '".len();
    let pattern = &e[from..from + e[from..].find('\'').unwrap()];
    let gone = [
        format!("{TOOL} inspect X"),
        format!("{TOOL}  inspect X"),
        format!("{TOOL}\tinspect X"),
        format!("\"{TOOL}\" inspect X"),
        format!("{TOOL} 'inspect' X"),
        format!("/usr/bin/{TOOL} inspect X"),
        format!("\"/opt/bin/{TOOL}\"  \"inspect\" X"),
    ];
    let kept = [
        format!("{TOOL} decode X"),
        format!("echo {TOOL}inspect"),
        format!("{TOOL}-inspect X"),
        format!("{TOOL}_inspect X"),
        format!("cat {TOOL}/inspect.txt {TOOL}.inspect"),
        "grep inspect notes.txt".to_string(),
        // The recipe's own line.
        format!("sed -i '{pattern}' \"$HISTFILE\""),
    ];
    let input = format!("{}\n{}\n", gone.join("\n"), kept.join("\n"));
    // The recipes of mnemonic-io-lib 0.1.7 call `sed`, those of 0.1.9 `sed -E`.
    for dialect in [&[][..], &["-E"][..]] {
        let mut sed = Command::new("sed")
            .args(dialect)
            .arg(pattern)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        std::io::Write::write_all(&mut sed.stdin.take().unwrap(), input.as_bytes()).unwrap();
        let out = sed.wait_with_output().unwrap();
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            format!("{}\n", kept.join("\n")),
            "{dialect:?} {pattern}"
        );
    }
    let look = format!(
        "  Then look at your history and see that the entry is gone; do not type the secret to \
         search for it. If it is still there, run the steps again with `{TOOL}` in \
         place of `{TOOL}{BETWEEN}inspect`: that removes every line that names `{TOOL}`.\n"
    );
    assert!(e.contains(&look), "{e}");
}

/// A string cut where it suits the person, not in groups of one size.
#[test]
fn uneven_pieces_of_a_string_are_warned() {
    let e = err(&run(&["inspect", &CARD[..4], &CARD[4..15], &CARD[15..]]));
    assert!(
        e.contains("warning: arguments 2 through 4 look like a secret (an ms1 share)"),
        "{e}"
    );
    assert_eq!(e.matches("TO PURGE").count(), 1, "{e}");
}

/// One wrong character does not make a card public.
#[test]
fn a_damaged_string_is_warned() {
    for (at, wrong) in [(20, 'b'), (30, 'o'), (12, '?'), (47, 'i')] {
        let mut t = CARD.to_string();
        t.replace_range(at..at + 1, &wrong.to_string());
        for t in [
            t.clone(),
            t.to_uppercase(),
            format!("card: {t}"),
            groups(&t).join(" "),
        ] {
            warned(&["inspect", &t], 2, &t, MS1_WARNING);
        }
        let mut args = vec!["inspect"];
        args.extend(groups(&t));
        let e = err(&run(&args));
        assert!(
            e.contains("warning: arguments 2 through 14 look like a secret (an ms1 share)"),
            "{e}"
        );
        assert_eq!(e.matches("TO PURGE").count(), 1, "{e}");
    }
    let long_name = format!("ms1-{}", "notes-about-the-old-wallet-".repeat(3));
    let five_wrong = CARD.replace("qqqqq", "bqqqq");
    for t in [long_name.as_str(), five_wrong.as_str(), &CARD[..47]] {
        let e = err(&run(&["inspect", t]));
        assert!(!e.contains("warning: argument"), "{t:?}: {e}");
    }
}

#[test]
fn a_joined_or_numbered_phrase_is_warned() {
    for join in ["-", "_", ".", "/"] {
        let token = PHRASE.replace(' ', join);
        warned(&["inspect", &token], 2, &token, PHRASE_WARNING);
    }
    let numbered: Vec<String> = PHRASE
        .split_whitespace()
        .enumerate()
        .map(|(i, w)| format!("{} {w}", i + 1))
        .collect();
    for token in [numbered.join(" "), numbered.join(", ").replace(" a", ". a")] {
        warned(&["inspect", &token], 2, &token, PHRASE_WARNING);
    }
    let mut args = vec!["inspect"];
    args.extend(numbered.iter().flat_map(|p| p.split(' ')));
    let e = err(&run(&args));
    assert!(
        e.starts_with("warning: arguments 3 through 25 look like a secret (a BIP-39 phrase)"),
        "{e}"
    );
}

#[test]
fn paths_dates_and_flags_stay_silent() {
    for t in [
        "/home/user/wallets/family/vault/2026/12/25/backup-card.txt",
        "../../share/doc/notes_about_the_old_wallet.md",
        "2026-12-25 2027-01-01 2028-02-02 2029-03-03 2030-04-04 2031-05-05",
        "1. 2. 3. 4. 5. 6. 7. 8. 9. 10. 11. 12. 13.",
        "wsh(multi(2,[73c5da0a/48h/0h/0h/2h]xpub/<0;1>/*,[b8688df1/48h/0h/0h/2h]xpub/<0;1>/*))",
        "--origin-fingerprint=73c5da0a --origin-path=m/48'/0'/0'/2' --network=signet",
        "abandon-abandon-abandon-abandon-abandon-abandon-abandon-abandon-abandon-abandon-about",
    ] {
        let e = err(&run(&["inspect", t]));
        assert!(!e.contains("warning: argument"), "{t:?}: {e}");
    }
}

/// `address` is a word of the English list; a verb is no part of the range.
#[test]
fn the_verb_is_not_counted_in_a_range() {
    let mut args = vec!["address"];
    args.extend(PHRASE.split_whitespace());
    let e = err(&run(&args));
    assert!(
        e.starts_with("warning: arguments 2 through 13 look like"),
        "{e}"
    );
}
