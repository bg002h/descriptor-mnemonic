#![allow(missing_docs)]
//! Two keys of a wallet that give one public key at one address, on every road
//! of `md` that makes or shows a wallet (`md_codec::same_key` holds the rule).
//!
//! The same extended key at the same steps is in `duplicate_key_slots.rs`. Here
//! the keys differ, or their steps do, and yet they meet: `X/<0;5>/*` beside the
//! key of `X/5` at `/*` is one key on the change chain. All keys come from the
//! published words "abandon ... about".

use bitcoin::bip32::{ChildNumber, DerivationPath, Fingerprint, Xpub};
use bitcoin::secp256k1::Secp256k1;
use md_codec::encode::Descriptor;
use md_codec::origin_path::{OriginPath, PathComponent, PathDecl, PathDeclPaths};
use md_codec::tag::Tag;
use md_codec::tlv::TlvSection;
use md_codec::tree::{Body, Node};
use md_codec::use_site_path::{Alternative, UseSitePath};
use std::process::{Command, Output};
use std::str::FromStr;

/// `m/48'/1'/0'`, `m/48'/1'/1'` and `m/48'/1'/0'/2'`.
const X: &str = "tpubDCAEGbq3DZjU3xe5kuwhddqa4jQDUMw1bnWEL6RqH2LJVREpCZE9BZNHvzcoBEAKqApr85YWPSuvq9NCrCaTtr7rNWRzmJ2ri4CTqWnTH8Z";
const Y: &str = "tpubDCAEGbq3DZjU6kNtAZKFyA6JMSfdtntZisoY8Mjyv6aqtD8oHYRaezThEz8eSFTMn2RUFT8moAsAj41rt97Hoch3We5DjDqAnEcDz6qKXkm";
const FP: &str = "73c5da0a";

const ON: &str = "@0 and @1 give the same key at the same address";

fn md(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_md"))
        .args(args)
        .output()
        .unwrap()
}

fn text(b: &[u8]) -> String {
    String::from_utf8(b.to_vec()).unwrap()
}

/// Refused with status 2, by a sentence with `needle`, and nothing on stdout.
fn refused(out: &Output, needle: &str) {
    let said = text(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{said}\n{}", text(&out.stdout));
    assert!(said.contains(needle), "{said}");
    assert_eq!(text(&out.stdout), "", "nothing is printed beside a refusal");
    assert!(!said.to_lowercase().contains("invalid"), "{said}");
}

fn key(text: &str) -> Xpub {
    Xpub::from_str(text).unwrap()
}

fn below(key: &Xpub, number: u32) -> Xpub {
    let number = ChildNumber::from_normal_idx(number).unwrap();
    key.ckd_pub(&Secp256k1::verification_only(), number)
        .unwrap()
}

/// A template of two keys, `X/<0;5>/*` and the key of `X/5` at `/*`, and its keys.
fn two_depths() -> (&'static str, Vec<String>) {
    (
        "wsh(sortedmulti(2,@0/48'/1'/0'/<0;5>/*,@1/48'/1'/0'/5/*))",
        vec![format!("@0={X}"), format!("@1={}", below(&key(X), 5))],
    )
}

fn with_keys<'a>(args: &[&'a str], keys: &'a [String]) -> Vec<&'a str> {
    let mut all = args.to_vec();
    for k in keys {
        all.extend(["--key", k]);
    }
    all.extend(["--network", "signet"]);
    all
}

fn use_site(alternatives: &[u32]) -> UseSitePath {
    let one = |value: &u32| Alternative {
        hardened: false,
        value: *value,
    };
    UseSitePath {
        multipath: (!alternatives.is_empty()).then(|| alternatives.iter().map(one).collect()),
        wildcard_hardened: false,
    }
}

fn origin(path: &str) -> OriginPath {
    let path = DerivationPath::from_str(path).unwrap();
    let component = |n: &ChildNumber| match *n {
        ChildNumber::Hardened { index } => PathComponent {
            hardened: true,
            value: index,
        },
        ChildNumber::Normal { index } => PathComponent {
            hardened: false,
            value: index,
        },
    };
    OriginPath {
        components: path.into_iter().map(component).collect(),
    }
}

/// A card of `wsh(sortedmulti(2,@0,@1))` as a hand could make it: no mint rule
/// is asked. Each key has its place, its path and its alternatives.
fn card_by_hand(seats: [(&Xpub, &str, &[u32]); 2]) -> Vec<String> {
    let mut tlv = TlvSection::new_empty();
    tlv.fingerprints = Some(vec![
        (0, [0x73, 0xc5, 0xda, 0x0a]),
        (1, [0x73, 0xc5, 0xda, 0x0a]),
    ]);
    let payload = |k: &Xpub| {
        let mut out = [0; 65];
        out[..32].copy_from_slice(k.chain_code.as_ref());
        out[32..].copy_from_slice(&k.public_key.serialize());
        out
    };
    tlv.pubkeys = Some(vec![
        (
            0,
            md_codec::AccountKey::with_unknown_parent(payload(seats[0].0)),
        ),
        (
            1,
            md_codec::AccountKey::with_unknown_parent(payload(seats[1].0)),
        ),
    ]);
    let (first, second) = (use_site(seats[0].2), use_site(seats[1].2));
    tlv.use_site_path_overrides = (first != second).then(|| vec![(1, second)]);
    let d = Descriptor {
        n: 2,
        path_decl: PathDecl {
            n: 2,
            paths: PathDeclPaths::Divergent(vec![origin(seats[0].1), origin(seats[1].1)]),
        },
        use_site_path: first,
        tree: Node {
            tag: Tag::Wsh,
            body: Body::Children(vec![Node {
                tag: Tag::SortedMulti,
                body: Body::MultiKeys {
                    k: 2,
                    indices: vec![0, 1],
                },
            }]),
        },
        tlv,
    };
    md_codec::split_unadmitted(&d).unwrap()
}

/// Cards whose two keys meet: across depths, and one key at steps that share an
/// alternative.
fn cards_that_meet() -> Vec<Vec<String>> {
    let x = key(X);
    let x5 = below(&x, 5);
    vec![
        card_by_hand([(&x, "48'/1'/0'", &[0, 5]), (&x5, "48'/1'/0'/5", &[])]),
        card_by_hand([(&x, "48'/1'/0'", &[0, 1]), (&x, "48'/1'/0'", &[0, 2])]),
        card_by_hand([(&x, "48'/1'/0'", &[0, 1]), (&x, "48'/1'/0'", &[2, 1])]),
        card_by_hand([(&x, "48'/1'/0'", &[0, 1]), (&x, "48'/1'/0'", &[0, 1])]),
    ]
}

#[test]
fn encode_refuses_one_key_at_two_depths() {
    let (template, keys) = two_depths();
    for more in [&[][..], &["--json"][..]] {
        let args = [&["encode", template][..], more].concat();
        refused(&md(&with_keys(&args, &keys)), ON);
    }
}

#[test]
fn descriptor_and_address_refuse_one_key_at_two_depths() {
    let (template, keys) = two_depths();
    for verb in ["descriptor", "address"] {
        let out = md(&with_keys(&[verb, "--template", template], &keys));
        refused(
            &out,
            "md: key reuse refused: @0 and @1 give the SAME public key",
        );
    }
}

/// One extended key at `<0;1>` and at `<0;2>`: one key on the receive chain. It
/// was refused before by a sentence that calls the two sets disjoint.
#[test]
fn one_key_at_steps_that_meet_is_not_called_disjoint() {
    let template = "wsh(multi(2,@0/48'/1'/0'/<0;1>/*,@1/48'/1'/0'/<0;2>/*))";
    let keys = [format!("@0={X}"), format!("@1={X}")];
    for args in [
        &["encode", template][..],
        &["descriptor", "--template", template],
        &["address", "--template", template],
    ] {
        let out = md(&with_keys(args, &keys));
        assert!(!text(&out.stderr).contains("disjoint"));
        refused(&out, "@0 and @1 give the ");
    }
}

#[test]
fn a_card_with_one_key_twice_makes_no_wallet() {
    for card in cards_that_meet() {
        for verb in ["descriptor", "address"] {
            let mut args = vec![verb, "--network", "signet"];
            args.extend(card.iter().map(String::as_str));
            refused(&md(&args), "md: key reuse refused: @0 and @1 ");
        }
    }
}

/// A holder must see what is on the plate, and what is wrong with it.
#[test]
fn a_card_with_one_key_twice_is_shown_with_a_warning() {
    let warning = "md: warning: @0 and @1 give the same key at the same address: this policy \
                   names 2 cosigners but one of them holds two of the seats. This shape can no \
                   longer be minted or composed; the card remains readable.";
    for card in cards_that_meet() {
        for verb in ["decode", "inspect", "bytecode"] {
            for json in [&[][..], &["--json"][..]] {
                let mut args = vec![verb];
                args.extend(card.iter().map(String::as_str));
                args.extend(json);
                let out = md(&args);
                let said = text(&out.stderr);
                assert_eq!(out.status.code(), Some(0), "{said}");
                assert!(!out.stdout.is_empty());
                let ours: Vec<&str> = said.lines().filter(|l| l.starts_with("md: ")).collect();
                assert_eq!(ours, [warning], "{verb}");
            }
        }
    }
}

#[test]
fn verify_still_checks_such_a_card_and_warns() {
    let (template, keys) = two_depths();
    let fingerprints = [format!("@0={FP}"), format!("@1={FP}")];
    let mut args = with_keys(&["verify", "--template", template], &keys);
    for f in &fingerprints {
        args.extend(["--fingerprint", f]);
    }
    let card = &cards_that_meet()[0];
    args.extend(card.iter().map(String::as_str));
    let out = md(&args);
    let said = text(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{said}");
    assert!(text(&out.stdout).contains("OK"));
    assert_eq!(said.matches(ON).count(), 1, "{said}");
}

/// A policy card without keys, and two key cards that give one key.
#[test]
fn key_cards_that_give_one_key_are_not_seated() {
    let template = two_depths().0;
    let policy = md(&["encode", template, "--network", "signet"]);
    let policy = text(&policy.stdout);
    let x = key(X);
    let fp = Fingerprint::from_str(FP).unwrap();
    let mut cards = Vec::new();
    for (key, path) in [(x, "48'/1'/0'"), (below(&x, 5), "48'/1'/0'/5")] {
        let path = DerivationPath::from_str(path).unwrap();
        let card = mk_codec::KeyCard::new(vec![], Some(fp), path, key);
        cards.extend(mk_codec::encode(&card).unwrap());
    }
    for more in [
        &["address"][..],
        &["descriptor"],
        &["descriptor", "--emit", "md1"],
    ] {
        let mut args = more.to_vec();
        args.extend(["--network", "signet"]);
        args.extend(policy.lines());
        args.push("--from-mk1");
        args.extend(cards.iter().map(String::as_str));
        refused(
            &md(&args),
            "md: key reuse refused: @0 and @1 give the SAME public key",
        );
    }
}

#[test]
fn decompose_refuses_a_descriptor_with_one_key_at_two_depths() {
    let x = key(X);
    let (x0, x5) = (below(&x, 0), below(&x, 5));
    for wallet in [
        format!("wsh(sortedmulti(2,{x}/<0;5>/*,{x5}/*))"),
        format!("wsh(sortedmulti(2,{x5}/*,{x}/<0;5>/*))"),
        format!("wsh(sortedmulti(2,{x}/5/*,{x5}/*))"),
        format!("wsh(sortedmulti(2,{x}/*,{x5}))"),
        format!("tr({x}/<0;1>/*,pk({x0}/*))"),
        // Another key stands between the two.
        format!("wsh(sortedmulti(2,{x}/<0;5>/*,{Y}/<0;1>/*,{x5}/*))"),
    ] {
        for more in [&[][..], &["--emit", "descriptor"][..]] {
            let args = [&["decompose", &wallet, "--network", "signet"][..], more].concat();
            refused(&md(&args), "give the same public key at the same address");
        }
    }
}

/// One person may hold several keys of a wallet: accounts of one seed, with one
/// fingerprint, or a key made from another one that no address of it uses.
#[test]
fn one_person_with_several_keys_gets_a_wallet_and_no_word() {
    let x7 = below(&key(X), 7);
    for (template, second) in [
        (
            "wsh(sortedmulti(2,@0/48'/1'/0'/<0;1>/*,@1/48'/1'/1'/<0;1>/*))",
            Y.to_string(),
        ),
        (
            "wsh(sortedmulti(2,@0/48'/1'/0'/<0;1>/*,@1/48'/1'/0'/7/<0;1>/*))",
            x7.to_string(),
        ),
        (
            "wsh(sortedmulti(2,@0/48'/1'/0'/<0;1>/*,@1/48'/1'/0'/7/*))",
            x7.to_string(),
        ),
    ] {
        let keys = [format!("@0={X}"), format!("@1={second}")];
        let fingerprints = [
            "--fingerprint",
            "@0=73c5da0a",
            "--fingerprint",
            "@1=73c5da0a",
        ];
        for verb in [
            &["encode"][..],
            &["descriptor", "--template"],
            &["address", "--template"],
        ] {
            let mut args = with_keys(&[verb, &[template][..]].concat(), &keys);
            args.extend(fingerprints);
            let out = md(&args);
            let said = text(&out.stderr);
            assert_eq!(out.status.code(), Some(0), "{template}: {said}");
            assert!(
                !said.contains("same key") && !said.contains("md: "),
                "{said}"
            );
            if verb[0] != "encode" {
                continue;
            }
            let card = text(&out.stdout);
            let mut args = vec!["inspect"];
            args.extend(card.lines().filter(|l| l.starts_with("md1")));
            let out = md(&args);
            let said = text(&out.stderr);
            assert_eq!(out.status.code(), Some(0), "{said}");
            assert!(
                !said.contains("same key") && !said.contains("md: "),
                "{said}"
            );
        }
    }
}

/// 120 ordinary wallets, half of them with several keys of one person
/// (scripts/ordinary-wallets-core.py): none is refused because two keys meet, and the
/// first two addresses of both chains are Bitcoin Core's. Two older rules refuse some:
/// one key at two pairs of steps, and a key below an account.
#[test]
fn ordinary_wallets_are_taken_with_bitcoin_cores_addresses() {
    let mut seen = std::collections::BTreeMap::<&str, usize>::new();
    for row in include_str!("fixtures/ordinary_wallets.tsv")
        .lines()
        .skip(1)
    {
        let col: Vec<&str> = row.split('\t').collect();
        let (how, wallet, want) = (col[1], col[2], col[4]);
        let mut answer = |what| *seen.entry(what).or_default() += 1;
        if col[3].is_empty() {
            if wallet.starts_with('#') {
                continue;
            }
            let json = serde_json::from_str::<serde_json::Value>(wallet).ok();
            let bare = match &json {
                Some(doc) => doc["descriptor"].as_str().unwrap(),
                None => wallet,
            };
            let out = md(&[
                "decompose",
                bare,
                "--network",
                "signet",
                "--emit",
                "descriptor",
            ]);
            let said = text(&out.stderr);
            assert!(!said.to_lowercase().contains("same key"), "{row}: {said}");
            assert!(!said.contains("same public key"), "{row}: {said}");
            match out.status.code() {
                Some(0) => answer("decomposed"),
                _ if how == "branches" && said.contains("DISJOINT") => answer("one key twice"),
                _ => panic!("{row}: {said}"),
            }
            continue;
        }
        let keys: Vec<String> = col[3].split(' ').map(str::to_string).collect();
        let out = md(&with_keys(&["encode", wallet], &keys));
        let said = text(&out.stderr);
        assert!(!said.contains("same key"), "{row}: {said}");
        if out.status.code() != Some(0) {
            match how {
                "branches" if said.contains("at DIFFERENT use sites") => answer("one key twice"),
                "child" if said.contains("account-level xpub") => answer("below an account"),
                _ => panic!("{row}: {said}"),
            }
            continue;
        }
        let cards = text(&out.stdout);
        let cards: Vec<&str> = cards
            .split_whitespace()
            .filter(|w| w.starts_with("md1"))
            .collect();
        let want: Vec<&str> = want.split(' ').collect();
        for (chain, want) in want.chunks(2).enumerate() {
            let mut args = vec!["address"];
            args.extend(&cards);
            let chain = chain.to_string();
            args.extend(["--network", "signet", "--count", "2", "--chain", &chain]);
            let out = md(&args);
            let said = text(&out.stderr);
            assert!(
                out.status.success() && !said.contains("same key"),
                "{row}: {said}"
            );
            let shown = text(&out.stdout);
            assert!(want.iter().all(|a| shown.contains(a)), "{row}: {shown}");
        }
        answer("made, with the addresses");
    }
    let seen: Vec<(&str, usize)> = seen.into_iter().collect();
    assert_eq!(
        seen,
        [
            ("below an account", 5),
            ("decomposed", 48),
            ("made, with the addresses", 46),
            ("one key twice", 14),
        ]
    );
}
