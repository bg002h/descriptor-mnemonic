#![allow(missing_docs)]
//! The review of md #119: no advice of md puts one path on every key where a
//! key already states its own, `--path` names every stated path it replaces,
//! and a card holding a multisig that nobody can spend is not read.
//!
//! The keys are published test-vector keys ("abandon ... about").

use std::process::Command;

/// Depth 4, child 2'.
const KB: &str = "tpubDFH9dgzveyD8zTbPUFuLrGmCydNvxehyNdUXKJAQN8x4aZ4j6UZqGfnqFrD4NqyaTVGKbvEW54tsvPTK2UoSbCC1PJY8iCNiwTL3RWZEheQ";
/// Depth 4, child 3'.
const KC: &str = "tpubDFH9dgzveyD94P86sEzUzWtd2wxFkUoK78rSBqSWyXNuFq46dy4HbPTEZEP4fbSY4L5Vb2LFnm23JeGQppq5SPcPDNuHZU3JQwMSFXLdudh";
/// The policy card with `@0` at `m/48'/1'/5'/2'` and `@1` at `m/48'/1'/0'/3'`.
const PATHS_POLICY: &str = "md1pg2tvywwef9kz8p9cqpsgwzzsed5m4nudkv5yf";
/// Its two key cards (`mk encode --from-md1`).
const PATHS_KEY_CARDS: [&str; 6] = [
    "mk1qp2gyxzqqsq6458qupeutks2lcztpqyqsqygrqyqsqygtqyqsqyg9qyqsqyqgdv8e7avzjper48ma0wevls67u2vpxtaxqu7xxdr7dzk5lwc",
    "mk1qp2gyxzp3l8kwz6ua8fsrszypw7v8d4zp6mhy8qr2682rumq2xgka5dkjrpeuy4guurq8v5qh5cvuhegru533f2nvw49yhgtgk8r7ztdvdct",
    "mk1qp2gyxzzpp56y98clcyw0u30uk",
    "mk1qpw6lfzqqsq6458qupeutks2lcztpqyqsqygrqyqsqygpqyqsqyg8qyqsqyqgdv8e7avzjpe5atps4cfpcj6s2kca4q7gqqtqkhwt8yyclw5",
    "mk1qpw6lfzplesunlrnjptll5nqh65de99r8uezm0qrnv8x7mq3tu7rcgtc58kcfymtdkgfdkfztzyakqdlvrkhdmcg3gchvfk6vl67cxca96p3",
    "mk1qpw6lfzzh62zyyks8vy89nm5y6",
];
/// The keyless 2-of-2 policy card that states no path.
const DEFAULT_KEYLESS: &str = "md1pqggqpsgwzzsgjdamx9rutn2h";
/// A key card at `m/48'/1'/5'/2'` for that card.
const ACCOUNT_5_CARD: [&str; 3] = [
    "mk1qp2gyxzqqsq6458qupeutks2lcztpqyqsqygrqyqsqygtqyqsqyg9qyqsqyqgdv8e7avzjper48ma0wevls67u2vpxtaxqu7xxdr7dzk5lwc",
    "mk1qp2gyxzp3l8kwz6ua8fsrszypw7v8d4zp6mhy8qr2682rumq2xgka5dkjrpeuy4guurq8v5qh5cvuhegru533f2nvw49yhgtgk8r7ztdvdct",
    "mk1qp2gyxzzpp56y98clcyw0u30uk",
];

const STATED: &str = "wsh(sortedmulti(2,@0/48'/1'/1'/2'/<0;1>/*,@1/<0;1>/*))";
const BOTH: &str = "wsh(sortedmulti(2,@0/48'/1'/1'/2'/<0;1>/*,@1/48'/1'/5'/2'/<0;1>/*))";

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

fn md1_lines(s: &str) -> Vec<String> {
    s.lines()
        .filter(|l| l.starts_with("md1"))
        .map(str::to_string)
        .collect()
}

fn with_cards(verb: &str, cards: &[String], rest: &[&str]) -> Out {
    let mut a = vec![verb];
    a.extend(cards.iter().map(String::as_str));
    a.extend(rest);
    md(&a)
}

fn replaced_line(slot: u8, new: &str, old: &str) -> String {
    format!(
        "warning: --path put {new} on @{slot}, in place of {old}, which the template states. \
         If @{slot} was derived at {old}, a card with {new} is wrong: run again without --path, \
         with each key's path written after its placeholder."
    )
}

fn assert_no_path_advice(o: &Out) {
    for bad in [
        "with --path <",
        "with --path or",
        "supply --path",
        "pass --path",
        "Pass --path",
    ] {
        assert!(!o.stderr.contains(bad), "advises {bad:?}:\n{}", o.stderr);
    }
}

#[test]
fn review_c1_the_printed_advice_followed_keeps_each_keys_path() {
    let key = format!("@0={KB}");
    let first = md(&["encode", STATED, "--key", &key, "--network", "signet"]);
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert!(
        first.stderr.contains(
            "If @1 was derived elsewhere, do not keep this card: write that key's own path \
             after @1 in the template (@N/PATH/<0;1>/*, with ' and not h) and encode again \
             without --path, which puts one path on every key."
        ),
        "{}",
        first.stderr
    );
    assert_no_path_advice(&first);

    // Word for word: `@1/48'/1'/5'/2'` in the template, no `--path`.
    let again = md(&["encode", BOTH, "--key", &key, "--network", "signet"]);
    assert_eq!(again.code, 0, "{}", again.stderr);
    let d = with_cards("decode", &md1_lines(&again.stdout), &["--json"]);
    assert_eq!(d.code, 0, "{}", d.stderr);
    let shown = with_cards("inspect", &md1_lines(&again.stdout), &[]);
    for p in ["m/48'/1'/1'/2'", "m/48'/1'/5'/2'"] {
        assert!(shown.stdout.contains(p), "{p}: {}", shown.stdout);
    }
}

#[test]
fn review_c1_path_names_the_stated_path_it_replaces() {
    let key = format!("@0={KB}");
    let want = replaced_line(0, "m/48'/1'/5'/2'", "m/48'/1'/1'/2'");
    let args = [
        "--key",
        &key,
        "--network",
        "signet",
        "--path",
        "m/48'/1'/5'/2'",
    ];
    let mut a = vec!["encode", STATED];
    a.extend(args);
    let e = md(&a);
    assert_eq!(e.code, 0, "{}", e.stderr);
    let lines: Vec<&str> = e
        .stderr
        .lines()
        .filter(|l| l.contains("--path put"))
        .collect();
    assert_eq!(lines, [want.as_str()], "{}", e.stderr);

    let cards = md1_lines(&e.stdout);
    let mut rest = vec!["--template", STATED];
    rest.extend(args);
    let v = with_cards("verify", &cards, &rest);
    assert_eq!(v.code, 0, "{}", v.stderr);
    assert!(v.stderr.contains(&want), "{}", v.stderr);
}

#[test]
fn review_c1_path_names_every_key_it_moves() {
    let o = md(&["encode", BOTH, "--path", "m/48'/1'/0'/2'"]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    for (i, old) in [(0, "m/48'/1'/1'/2'"), (1, "m/48'/1'/5'/2'")] {
        assert!(
            o.stderr.contains(&replaced_line(i, "m/48'/1'/0'/2'", old)),
            "{}",
            o.stderr
        );
    }
}

#[test]
fn review_c1_path_is_silent_where_it_changes_no_stated_path() {
    for (template, path) in [
        (STATED, "m/48'/1'/1'/2'"),
        (
            "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))",
            "m/48'/1'/5'/2'",
        ),
    ] {
        let o = md(&["encode", template, "--path", path]);
        assert_eq!(o.code, 0, "{}", o.stderr);
        assert!(!o.stderr.contains("--path put"), "{}", o.stderr);
    }
}

#[test]
fn review_c1_address_and_descriptor_keep_a_stated_path() {
    let k0 = format!("@0={KB}");
    let k1 = format!("@1={KC}");
    for verb in ["descriptor", "address"] {
        let o = md(&[
            verb,
            "--template",
            STATED,
            "--key",
            &k0,
            "--key",
            &k1,
            "--network",
            "signet",
            "--fingerprint",
            "@0=73c5da0a",
            "--fingerprint",
            "@1=73c5da0a",
            "--path",
            "m/48'/1'/5'/3'",
        ]);
        assert!(!o.stderr.contains("--path put"), "{}", o.stderr);
        if verb == "descriptor" {
            assert_eq!(o.code, 0, "{}", o.stderr);
            assert!(o.stdout.contains("/48'/1'/1'/2']"), "{}", o.stdout);
        }
    }
}

#[test]
fn review_c1_keyless_note_advises_no_path_flag() {
    let o = md(&["encode", STATED]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert!(
        o.stderr.contains(
            "If a key was derived elsewhere, write that key's own path after its placeholder \
             in the template (@N/PATH/<0;1>/*, with ' and not h) and encode again without \
             --path, which puts one path on every key."
        ),
        "{}",
        o.stderr
    );
    assert_no_path_advice(&o);
}

#[test]
fn review_c1_json_remedy_and_verify_line_advise_no_path_flag() {
    let key = format!("@0={KB}");
    let e = md(&[
        "encode",
        STATED,
        "--key",
        &key,
        "--network",
        "signet",
        "--json",
    ]);
    assert_eq!(e.code, 0, "{}", e.stderr);
    let v: serde_json::Value = serde_json::from_str(&e.stdout).unwrap();
    assert_eq!(
        v["filled_origins"][0]["remedy"],
        "if the key was derived elsewhere, write its own path after its placeholder in the \
         template and encode again without --path, which puts one path on every key"
    );
    let plain = md(&["encode", STATED, "--key", &key, "--network", "signet"]);
    let out = with_cards(
        "verify",
        &md1_lines(&plain.stdout),
        &["--template", STATED, "--key", &key, "--network", "signet"],
    );
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stderr.contains(
            "a card with this path is wrong: write that key's own path after @1 in the \
             template (@N/PATH/<0;1>/*, with ' and not h), verify without --path, which puts \
             one path on every key, and make a new card if that does not match."
        ),
        "{}",
        out.stderr
    );
    assert_no_path_advice(&out);
}

#[test]
fn review_c1_refusals_advise_no_path_flag_beside_a_stated_path() {
    let key = format!("@0={KB}");
    // `@0` states a path, the wrapper has no standard one for `@1`.
    let t = "wsh(and_v(v:pk(@0/48'/1'/1'/2'/<0;1>/*),pk(@1/<0;1>/*)))";
    let keyed = md(&["encode", t, "--key", &key, "--network", "signet"]);
    assert_ne!(keyed.code, 0, "{}", keyed.stdout);
    assert!(
        keyed
            .stderr
            .contains("after the placeholder in the template"),
        "{}",
        keyed.stderr
    );
    assert_no_path_advice(&keyed);
    let keyless = md(&["encode", t]);
    assert_eq!(keyless.code, 0, "{}", keyless.stderr);
    assert!(
        keyless
            .stderr
            .contains("write each key's path after its placeholder in the template"),
        "{}",
        keyless.stderr
    );
    assert_no_path_advice(&keyless);
    // A stated path the key contradicts (child 3' against the key's 2').
    let wrong = md(&[
        "encode",
        "wsh(sortedmulti(2,@0/48'/1'/1'/3'/<0;1>/*,@1/<0;1>/*))",
        "--key",
        &key,
        "--network",
        "signet",
    ]);
    assert_ne!(wrong.code, 0, "{}", wrong.stdout);
    assert_no_path_advice(&wrong);
    // A filled path the key contradicts, beside a stated one.
    let filled = md(&[
        "encode",
        "wsh(sortedmulti(2,@0/<0;1>/*,@1/48'/1'/5'/2'/<0;1>/*))",
        "--key",
        "@0=tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M",
        "--network",
        "signet",
    ]);
    assert_ne!(filled.code, 0, "{}", filled.stdout);
    assert_no_path_advice(&filled);
}

#[test]
fn review_c1_mismatch_hints_advise_no_path_flag_beside_a_stated_path() {
    let card = md1_lines(&md(&["encode", BOTH]).stdout);
    let v = with_cards(
        "verify",
        &card,
        &[
            "--template",
            STATED,
            "--path",
            "bip48",
            "--network",
            "signet",
        ],
    );
    assert_ne!(v.code, 0, "{}", v.stdout);
    assert!(
        v.stderr.contains(
            "if this card is that old, take --path off and write m/48'/0'/0'/2' as the path of \
             each key in the template (@N/48'/0'/0'/2'/<0;1>/*), in place of any path there."
        ),
        "{}",
        v.stderr
    );
    assert!(!v.stderr.contains("with --path \""), "{}", v.stderr);
}

#[test]
fn review_i1_seating_note_names_both_cards_and_following_it_seats() {
    let mut a = vec!["descriptor", DEFAULT_KEYLESS];
    for c in ACCOUNT_5_CARD {
        a.extend(["--from-mk1", c]);
    }
    a.extend(["--network", "signet"]);
    let refused = md(&a);
    assert_eq!(refused.code, 2, "{}", refused.stderr);

    // The advice followed: the policy card again with each key's path, and the
    // key cards at those paths.
    let policy = md(&[
        "encode",
        "wsh(sortedmulti(2,@0/48'/1'/5'/2'/<0;1>/*,@1/48'/1'/0'/3'/<0;1>/*))",
    ]);
    assert_eq!(
        md1_lines(&policy.stdout),
        [PATHS_POLICY],
        "{}",
        policy.stderr
    );
    let mut a = vec!["descriptor", PATHS_POLICY];
    for c in PATHS_KEY_CARDS {
        a.extend(["--from-mk1", c]);
    }
    a.extend(["--network", "signet"]);
    let o = md(&a);
    assert_eq!(o.code, 0, "{}", o.stderr);
    for p in ["/48'/1'/5'/2']", "/48'/1'/0'/3']"] {
        assert!(o.stdout.contains(p), "{p}: {}", o.stdout);
    }

    // The note itself, on the card set that does seat on the pathless card.
    let v = include_str!("fixtures/seating/v-ap-row1-e2e.txt");
    let mut a = vec!["descriptor", DEFAULT_KEYLESS, "--json"];
    for c in v.lines().map(str::trim).filter(|l| l.starts_with("mk1")) {
        a.extend(["--from-mk1", c]);
    }
    let o = md(&a);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert!(
        o.stderr.contains(
            "Each seated key card states that path; if a key was derived elsewhere, make its \
             key card again with the right path, and make the policy card again with each \
             key's path written after its placeholder (@N/PATH/<0;1>/*): this policy card \
             seats a key card at m/48'/0'/0'/2' only."
        ),
        "{}",
        o.stderr
    );
    assert!(
        o.stdout.contains(
            "the seated key card states this path; if the key was derived elsewhere, make the \
             key card again with the right path, and the policy card again with each key's path \
             in its template"
        ),
        "{}",
        o.stdout
    );
}

/// No standard path and none stated: `--path` would put one path on two keys
/// of different accounts, and nothing on the way would say so.
#[test]
fn a_pathless_template_is_told_to_state_each_keys_path() {
    let first = md(&["encode", "wsh(and_v(v:pk(@0/<0;1>/*),pk(@1/<0;1>/*)))"]);
    assert_eq!(first.code, 0, "{}", first.stderr);
    let how = "write each key's path after its placeholder in the template \
               (@N/PATH/<0;1>/*, with ' and not h)";
    assert!(first.stderr.contains(how), "{}", first.stderr);
    assert_no_path_advice(&first);
    assert!(!first.stderr.contains("--path bip"), "{}", first.stderr);

    let b = with_cards("bytecode", &md1_lines(&first.stdout), &[]);
    assert_eq!(b.code, 2, "{}", b.stderr);
    assert!(
        b.stderr
            .contains("with each key's own path after its placeholder (@N/PATH/<0;1>/*"),
        "{}",
        b.stderr
    );
    assert!(!b.stderr.contains("--path"), "{}", b.stderr);

    // Followed: each key keeps its own path, and `md bytecode` reads the card.
    let again = md(&[
        "encode",
        "wsh(and_v(v:pk(@0/48'/1'/1'/2'/<0;1>/*),pk(@1/48'/1'/5'/2'/<0;1>/*)))",
    ]);
    assert_eq!(again.code, 0, "{}", again.stderr);
    let cards = md1_lines(&again.stdout);
    let shown = with_cards("inspect", &cards, &[]);
    for p in ["@0: m/48'/1'/1'/2'", "@1: m/48'/1'/5'/2'"] {
        assert!(shown.stdout.contains(p), "{p}: {}", shown.stdout);
    }
    assert_eq!(with_cards("bytecode", &cards, &[]).code, 0);
}

/// The old-card hint, followed word for word on the old card, says OK.
#[test]
fn the_old_card_hint_followed_verifies_the_old_card() {
    let old = md(&[
        "encode",
        "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))",
        "--path",
        "m/48'/0'/0'/2'",
    ]);
    let card = md1_lines(&old.stdout);
    let net = ["--network", "signet"];
    let mut rest = vec!["--template", BOTH, "--path", "bip48"];
    rest.extend(net);
    let hint = with_cards("verify", &card, &rest);
    assert_eq!(hint.code, 1, "{}", hint.stderr);
    assert!(
        hint.stderr
            .contains("(@N/48'/0'/0'/2'/<0;1>/*), in place of any path there"),
        "{}",
        hint.stderr
    );
    let mut rest = vec![
        "--template",
        "wsh(sortedmulti(2,@0/48'/0'/0'/2'/<0;1>/*,@1/48'/0'/0'/2'/<0;1>/*))",
    ];
    rest.extend(net);
    let v = with_cards("verify", &card, &rest);
    assert_eq!((v.code, v.stdout.as_str()), (0, "OK\n"), "{}", v.stderr);
}
