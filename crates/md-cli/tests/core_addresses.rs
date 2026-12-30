#![allow(missing_docs)]
//! 1500 random wallets against Bitcoin Core. `fixtures/core_addresses.tsv` holds
//! what Core said (`scripts/core-addresses.py`, which uses no part of md); here
//! `md address`, `md descriptor` and `md encode` followed by `md address` must
//! give the same addresses, or refuse with a reason. Another address is never
//! right. The card is also read back with `md descriptor`: it must hold the very
//! xpubs that went in, and the addresses of that descriptor must be Core's.

use std::collections::HashMap;
use std::process::Command;

const ROWS: &str = include_str!("fixtures/core_addresses.tsv");
/// The rows are shared out over this many tests, which run side by side.
const PARTS: usize = 10;

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

fn md(args: &[&str]) -> Out {
    let o = Command::new(assert_cmd::cargo::cargo_bin("md"))
        .args(args)
        .output()
        .unwrap();
    Out {
        code: o.status.code().unwrap(),
        stdout: String::from_utf8(o.stdout).unwrap(),
        stderr: String::from_utf8(o.stderr).unwrap(),
    }
}

/// The addresses that md gave, or its reason.
fn answer(o: &Out, read: impl Fn(&str) -> Vec<String>) -> Result<Vec<String>, String> {
    if o.code == 0 {
        return Ok(read(&o.stdout));
    }
    assert_eq!(o.stdout, "", "a refusal prints nothing on standard output");
    let reason = o.stderr.lines().find(|l| l.starts_with("md: "));
    Err(reason.expect("a refusal gives its reason").to_string())
}

fn lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_string).collect()
}

/// Two addresses of a printed descriptor of one chain, by rust-miniscript.
fn derived(descriptor: &str, index: u32) -> Vec<String> {
    use miniscript::{Descriptor, DescriptorPublicKey};
    let d: Descriptor<DescriptorPublicKey> = descriptor.trim().parse().unwrap();
    [index, index + 1]
        .iter()
        .map(|i| {
            let at = d.derive_at_index(*i).unwrap();
            at.address(bitcoin::Network::Regtest).unwrap().to_string()
        })
        .collect()
}

/// The rows `part`, `part + PARTS`, ...: how many were compared and refused.
fn compare(part: usize) {
    let mut keys: HashMap<&str, &str> = HashMap::new();
    let mut rows = Vec::new();
    for line in ROWS.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0] == "key" {
            keys.insert(f[1], f[2]);
        } else {
            rows.push(f);
        }
    }
    assert_eq!(rows.len(), 1500);
    let mut wrong = Vec::new();
    for f in rows.iter().skip(part).step_by(PARTS) {
        let [kind, template, names, chain, index, first, second] = f[..] else {
            panic!("{f:?}");
        };
        let want = vec![first.to_string(), second.to_string()];
        let given: Vec<String> = names
            .split(',')
            .enumerate()
            .map(|(i, name)| format!("@{i}={}", keys[name]))
            .collect();
        let key_args: Vec<&str> = given.iter().flat_map(|k| ["--key", k]).collect();
        let pick = ["--chain", chain, "--index", index, "--count", "2"];
        let on = ["--network", "regtest"];
        let start: u32 = index.parse().unwrap();

        let a = md(&[
            &["address", "--template", template][..],
            &key_args,
            &on,
            &pick,
        ]
        .concat());
        // `--chain` picks a branch; a template without a `<...>` has none.
        let one: &[&str] = if template.contains('<') || template.contains("**") {
            &pick[..2]
        } else {
            &[]
        };
        let d = md(&[
            &["descriptor", "--template", template][..],
            &key_args,
            &on,
            one,
        ]
        .concat());
        let e = md(&[&["encode", template][..], &key_args, &on].concat());
        let mut answers = vec![
            ("address", answer(&a, lines)),
            ("descriptor", answer(&d, |t| derived(t, start))),
        ];
        match answer(&e, lines) {
            Ok(card) => {
                let card: Vec<&str> = card.iter().map(String::as_str).collect();
                let o = md(&[&["address"][..], &card, &on, &pick].concat());
                answers.push(("encode, address", answer(&o, lines)));
                let back = md(&[&["descriptor"][..], &card, &on, one].concat());
                // A card holds each key's parent fingerprint, so the xpub
                // text comes back character for character.
                for name in names.split(',') {
                    if !back.stdout.contains(keys[name]) {
                        wrong.push(format!("{template}\n  the card lost {}", keys[name]));
                    }
                }
                answers.push(("encode, descriptor", answer(&back, |t| derived(t, start))));
            }
            Err(reason) => answers.push(("encode", Err(reason))),
        }
        for (verb, got) in answers {
            // Every key that stands at its path is taken; one that stands
            // higher is refused for that reason.
            let right = match (&got, kind) {
                (Ok(got), "at") => *got == want,
                (Err(reason), "below") => reason.contains("runs DEEPER than the key given for it"),
                _ => false,
            };
            if !right {
                wrong.push(format!(
                    "{verb} [{kind}] {template}\n  Core {want:?}\n  md   {got:?}"
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

macro_rules! parts {
    ($($name:ident $part:expr),* $(,)?) => {
        $(#[test] fn $name() { compare($part); })*
        #[test]
        fn every_row_is_in_a_part() {
            assert_eq!([$($part),*], std::array::from_fn::<usize, PARTS, _>(|i| i));
        }
    };
}

parts! {
    md_gives_the_addresses_of_bitcoin_core_0 0,
    md_gives_the_addresses_of_bitcoin_core_1 1,
    md_gives_the_addresses_of_bitcoin_core_2 2,
    md_gives_the_addresses_of_bitcoin_core_3 3,
    md_gives_the_addresses_of_bitcoin_core_4 4,
    md_gives_the_addresses_of_bitcoin_core_5 5,
    md_gives_the_addresses_of_bitcoin_core_6 6,
    md_gives_the_addresses_of_bitcoin_core_7 7,
    md_gives_the_addresses_of_bitcoin_core_8 8,
    md_gives_the_addresses_of_bitcoin_core_9 9,
}
