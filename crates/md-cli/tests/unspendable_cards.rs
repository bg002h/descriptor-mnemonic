//! A card that nobody can ever spend: every path asks for a wait in blocks and
//! one in time, or for something that is never met. `md encode` does not write
//! one; another program can.
#![allow(missing_docs)]

use assert_cmd::Command;
use bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
use bitcoin::{Network, secp256k1::Secp256k1};
use md_codec::origin_path::{OriginPath, PathComponent, PathDecl, PathDeclPaths};
use md_codec::tlv::TlvSection;
use md_codec::tree::{Body, InternalKey, Node};
use md_codec::use_site_path::UseSitePath;
use md_codec::{Descriptor, Tag};
use std::str::FromStr;

const NOBODY: &str = "warning: NOBODY can ever spend from this card: every path in it asks for \
                      something that can never be met. Coins paid to it are lost.";

fn node(tag: Tag, children: Vec<Node>) -> Node {
    Node {
        tag,
        body: Body::Children(children),
    }
}
fn pk(index: u8) -> Node {
    let body = Body::KeyArg { index };
    node(
        Tag::Check,
        vec![Node {
            tag: Tag::PkK,
            body,
        }],
    )
}
fn older(n: u32) -> Node {
    Node {
        tag: Tag::Older,
        body: Body::Timelock(n),
    }
}
fn after(n: u32) -> Node {
    Node {
        tag: Tag::After,
        body: Body::Timelock(n),
    }
}
fn never() -> Node {
    Node {
        tag: Tag::False,
        body: Body::Empty,
    }
}
fn hash() -> Node {
    Node {
        tag: Tag::Sha256,
        body: Body::Hash256Body([7; 32]),
    }
}
fn both(a: Node, b: Node) -> Node {
    node(Tag::AndV, vec![node(Tag::Verify, vec![a]), b])
}
fn either(a: Node, b: Node) -> Node {
    node(Tag::OrI, vec![a, b])
}
fn wsh(x: Node) -> Node {
    node(Tag::Wsh, vec![x])
}
fn tr(internal_key: InternalKey, x: Node) -> Node {
    Node {
        tag: Tag::Tr,
        body: Body::Tr {
            internal_key,
            tree: Some(Box::new(x)),
        },
    }
}
/// A wait in blocks and one in time: one input cannot give both.
fn clash() -> Node {
    both(older(256), older(4_194_305))
}
fn clash_of_dates() -> Node {
    both(after(900_000), after(1_800_000_000))
}

fn card(tree: &Node, keys: u8) -> Vec<String> {
    let seed = bip39::Mnemonic::parse(
        "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon \
         about",
    )
    .unwrap()
    .to_seed("");
    let master = Xpriv::new_master(Network::Bitcoin, &seed).unwrap();
    let secp = Secp256k1::new();
    let at = |i: u8| DerivationPath::from_str(&format!("m/48'/0'/{i}'/2'")).unwrap();
    let origin = |i: u8| OriginPath {
        components: [48, 0, u32::from(i), 2]
            .map(|value| PathComponent {
                hardened: true,
                value,
            })
            .to_vec(),
    };
    let bytes = |i: u8| {
        let x = Xpub::from_priv(&secp, &master.derive_priv(&secp, &at(i)).unwrap());
        let mut out = [0u8; 65];
        out[..32].copy_from_slice(x.chain_code.as_ref());
        out[32..].copy_from_slice(&x.public_key.serialize());
        (i, out)
    };
    let mut tlv = TlvSection::new_empty();
    tlv.pubkeys = Some(
        (0..keys)
            .map(bytes)
            .map(|(i, k)| (i, md_codec::AccountKey::with_unknown_parent(k)))
            .collect(),
    );
    let paths = if keys == 1 {
        PathDeclPaths::Shared(origin(0))
    } else {
        PathDeclPaths::Divergent((0..keys).map(origin).collect())
    };
    md_codec::chunk::split_unadmitted(&Descriptor {
        n: keys,
        path_decl: PathDecl { n: keys, paths },
        use_site_path: UseSitePath::standard_multipath(),
        tree: tree.clone(),
        tlv,
    })
    .expect("a card")
}

/// Exit code, stdout, stderr.
fn md(verb: &str, card: &[String], more: &[&str]) -> (i32, String, String) {
    let out = Command::cargo_bin("md")
        .unwrap()
        .arg(verb)
        .args(card)
        .args(more)
        .output()
        .unwrap();
    let text = |b: Vec<u8>| String::from_utf8(b).unwrap();
    (
        out.status.code().unwrap(),
        text(out.stdout),
        text(out.stderr),
    )
}

fn nobody_can_spend() -> Vec<(&'static str, u8, Node)> {
    use InternalKey::NumsPoint;
    let leaves = |a, b| tr(NumsPoint, node(Tag::TapTree, vec![a, b]));
    vec![
        ("older", 1, wsh(both(pk(0), clash()))),
        ("after", 1, wsh(both(pk(0), clash_of_dates()))),
        (
            "no key either",
            1,
            wsh(either(both(pk(0), clash()), clash())),
        ),
        (
            "two paths",
            2,
            wsh(either(both(pk(0), clash()), both(pk(1), clash_of_dates()))),
        ),
        ("a leaf", 1, tr(NumsPoint, both(pk(0), clash()))),
        (
            "two leaves",
            2,
            leaves(both(pk(0), clash()), both(pk(1), clash_of_dates())),
        ),
        ("0", 1, wsh(both(pk(0), never()))),
        ("0 in a leaf", 1, tr(NumsPoint, both(pk(0), never()))),
        (
            "three of three",
            1,
            wsh(Node {
                tag: Tag::Thresh,
                body: Body::Variable {
                    k: 3,
                    children: [older(9), older(4_194_305)].into_iter().fold(
                        vec![pk(0)],
                        |mut all, lock| {
                            let zero_or = either(never(), lock);
                            let x = node(Tag::ZeroNotEqual, vec![zero_or]);
                            all.push(node(Tag::Alt, vec![x]));
                            all
                        },
                    ),
                },
            }),
        ),
    ]
}

#[test]
fn a_card_that_nobody_can_spend_gets_no_address() {
    for (name, keys, tree) in nobody_can_spend() {
        let card = card(&tree, keys);
        for verb in ["address", "descriptor"] {
            for more in [&[][..], &["--json"]] {
                let (code, out, err) = md(verb, &card, more);
                assert_eq!((code, out.as_str()), (8, ""), "{name} {verb}: {err}");
                assert!(
                    err.contains(
                        "md: NOBODY can ever spend from this card: every path in it asks for \
                         something that can never be met. Coins paid to it are lost, so"
                    ) && err.contains("To render it anyway, pass --allow-invalid-miniscript."),
                    "{name} {verb}: {err}"
                );
            }
        }
    }
}

#[test]
fn every_verb_that_shows_the_card_says_it() {
    for (name, keys, tree) in nobody_can_spend() {
        let card = card(&tree, keys);
        let json = &["--json"][..];
        for (verb, more) in [
            ("decode", &[][..]),
            ("decode", json),
            ("inspect", &[]),
            ("inspect", json),
            ("bytecode", &[]),
            ("bytecode", json),
        ] {
            let (code, _, err) = md(verb, &card, more);
            assert_eq!(code, 0, "{name} {verb}: {err}");
            assert_eq!(err.matches(NOBODY).count(), 1, "{name} {verb}: {err}");
            for other in ["with NO key", "is not valid miniscript", "cannot spend"] {
                assert!(!err.contains(other), "{name} {verb}: {err}");
            }
        }
        // The person asked for it by name: the address, and the warning with it.
        let allow = ["--allow-invalid-miniscript"];
        let (code, out, err) = md("address", &card, &allow);
        assert!(
            code == 0 && out.starts_with("bc1") && err.contains(NOBODY),
            "{name}: {code} {err}"
        );
    }
}

/// A path that nobody can use is not a way to spend without a key, and a card
/// with one good path is not lost.
#[test]
fn a_dead_path_is_left_out_of_the_no_key_warning() {
    use InternalKey::{NumsPoint, Slot};
    let leaves = |a, b| tr(NumsPoint, node(Tag::TapTree, vec![a, b]));
    for (name, keys, tree) in [
        ("a dead path without a key", 1, wsh(either(pk(0), clash()))),
        (
            "a dead leaf",
            1,
            leaves(pk(0), both(hash(), clash_of_dates())),
        ),
        ("the internal key", 2, tr(Slot(0), both(pk(1), clash()))),
        (
            "a date in blocks, a wait in time",
            1,
            wsh(both(pk(0), both(after(900_000), older(4_194_305)))),
        ),
    ] {
        let card = card(&tree, keys);
        let (code, _, err) = md("address", &card, &[]);
        assert_eq!(code, 0, "{name}: {err}");
        for text in ["NOBODY", "NO key"] {
            assert!(!err.contains(text), "{name}: {err}");
        }
    }
    // Beside a dead path, an open one is still named, and alone.
    let open = either(pk(0), both(hash(), older(9)));
    let open = card(&leaves(both(hash(), clash()), open), 1);
    let (_, _, err) = md("decode", &open, &[]);
    assert!(err.contains("can be spent with NO key when: "), "{err}");
    assert!(err.contains(" older(9) is 9 blocks after"), "{err}");
    assert!(!err.contains("older(256)"), "{err}");
    assert!(!err.contains("could not check"), "{err}");
}

/// One good leaf and one that can never be met: somebody can spend, so it is
/// not NOBODY; the reading verbs still say that the policy is not valid.
#[test]
fn a_good_leaf_beside_a_dead_one_is_called_not_valid() {
    let dead = both(pk(1), never());
    let tree = tr(
        InternalKey::NumsPoint,
        node(Tag::TapTree, vec![pk(0), dead]),
    );
    let card = card(&tree, 2);
    for verb in ["decode", "inspect", "bytecode", "repair"] {
        let (code, _, err) = md(verb, &card, &[]);
        assert_eq!(code, 0, "{verb}: {err}");
        assert!(!err.contains("NOBODY"), "{verb}: {err}");
        let says = "warning: the policy of this card is not valid miniscript";
        assert!(err.contains(says), "{verb}: {err}");
    }
}
