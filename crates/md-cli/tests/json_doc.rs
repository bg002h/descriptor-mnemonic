#![cfg(feature = "json")]
#![allow(missing_docs)]
//! `docs/json-schema-v1.md` against what the verbs print: every member of an
//! output stands in the table of its verb, and every row of a table is a member
//! of an output here.

use std::collections::BTreeSet;
use std::process::Command;

const DOC: &str = include_str!("../../../docs/json-schema-v1.md");

/// `[73c5da0a/84'/1'/0']` and `[73c5da0a/48'/1'/0'/2']` of the published phrase
/// "abandon ... about".
const A84: &str = "@0=tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M";
const NET: [&str; 2] = ["--network", "signet"];

fn run(args: &[&str]) -> (i32, String) {
    let o = Command::new(assert_cmd::cargo::cargo_bin("md"))
        .args(args)
        .output()
        .unwrap();
    assert!(
        matches!(o.status.code(), Some(0 | 4 | 20)),
        "{args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    (
        o.status.code().unwrap(),
        String::from_utf8(o.stdout).unwrap(),
    )
}

fn members(args: &[&str]) -> BTreeSet<String> {
    let (_, out) = run(args);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    v.as_object().unwrap().keys().cloned().collect()
}

/// The first column of the table under `heading`.
fn table(heading: &str) -> BTreeSet<String> {
    let (_, rest) = DOC
        .split_once(&format!("\n### {heading}\n"))
        .unwrap_or_else(|| panic!("no section {heading}"));
    rest.split("\n### ")
        .next()
        .unwrap()
        .lines()
        .filter_map(|l| l.strip_prefix("| `")?.split_once('`'))
        .map(|(name, _)| name.to_string())
        .collect()
}

fn same(verb: &str, runs: &[&[&str]]) {
    let printed: BTreeSet<String> = runs.iter().flat_map(|a| members(a)).collect();
    assert_eq!(table(&format!("`{verb} --json`")), printed);
}

#[test]
fn m10_the_json_document_names_what_the_verbs_print() {
    let card = |args: &[&str]| run(args).1.lines().map(str::to_string).collect::<Vec<_>>();
    let keyed = card(&["encode", "wpkh(@0/<0;1>/*)", "--key", A84, NET[0], NET[1]]);
    let keyed: Vec<&str> = keyed.iter().map(String::as_str).collect();
    let bare = card(&["encode", "wpkh(@0/<0;1>/*)"]);
    // A card that states no path, in a script without a standard one.
    let pathless = card(&["encode", "tr(@0/<0;1>/*,pk(@1/<0;1>/*))"]);
    let with = |verb: &'static str, card: &[&'static str]| -> Vec<&'static str> {
        [&[verb, "--json"][..], card].concat()
    };
    let leak = |v: Vec<&str>| -> Vec<&'static str> {
        v.into_iter()
            .map(|s| &*Box::leak(s.to_string().into_boxed_str()))
            .collect()
    };
    let keyed = leak(keyed);
    let bare = leak(vec![&bare[0]]);
    let pathless = leak(vec![&pathless[0]]);

    same(
        "encode",
        &[
            &[
                "encode",
                "--json",
                "wpkh(@0/<0;1>/*)",
                "--policy-id-fingerprint",
            ],
            &["encode", "--json", "wpkh(@0/<0;1>/*)", "--force-chunked"],
            &[
                "encode",
                "--json",
                "wpkh(@0/<0;1>/*)",
                "--key",
                A84,
                NET[0],
                NET[1],
            ],
        ],
    );
    for verb in ["decode", "inspect"] {
        same(
            verb,
            &[
                &with(verb, &keyed),
                &with(verb, &bare),
                &with(verb, &pathless),
            ],
        );
    }
    same("bytecode", &[&with("bytecode", &bare)]);
    same(
        "compose",
        &[
            &[
                "compose",
                "--json",
                "--wrapper",
                "tr",
                "--unspendable",
                "liana",
                "--spend-path",
                "2of2,unsorted",
                "--experimental",
            ],
            &[
                "compose",
                "--json",
                "--wrapper",
                "wsh",
                "--scheme",
                "plain-multisig,2of3",
            ],
        ],
    );
    // `filled_origins` of these two needs key cards seated on a card without a
    // path: `fix_ci3_filled_paths.rs` has that run.
    for verb in ["address", "descriptor"] {
        let mut printed = members(&[&with(verb, &keyed)[..], &NET].concat());
        assert!(printed.insert("filled_origins".into()));
        assert_eq!(table(&format!("`{verb} --json`")), printed);
    }
    same(
        "repair",
        &[&["repair", "--json", "md1pqqgqpsqw3qj3kpgcenez"]],
    );
    #[cfg(feature = "cli-compiler")]
    same(
        "compile",
        &[&["compile", "--json", "pk(@0)", "--context", "tap"]],
    );
}

/// The members of the objects that several verbs share.
#[test]
fn m10_the_json_document_names_the_shared_objects() {
    let value =
        |args: &[&str]| -> serde_json::Value { serde_json::from_str(&run(args).1).unwrap() };
    let names = |v: &serde_json::Value| -> BTreeSet<String> {
        v.as_object().unwrap().keys().cloned().collect()
    };
    let filled = value(&[
        "encode",
        "--json",
        "wpkh(@0/<0;1>/*)",
        "--key",
        A84,
        NET[0],
        NET[1],
    ]);
    assert_eq!(table("`FilledOrigin`"), names(&filled["filled_origins"][0]));
    let unstated = value(&["encode", "--json", "wpkh(@0/<0;1>/*)"]);
    assert_eq!(
        table("`UnstatedOrigin`"),
        names(&unstated["unstated_origins"][0])
    );
    let card = run(&["encode", "tr(@0/<0;1>/*,pk(@1/<0;1>/*))"]).1;
    let partial = value(&["decode", "--json", card.trim()]);
    assert_eq!(table("`Partial`"), names(&partial["partial"]));
}
