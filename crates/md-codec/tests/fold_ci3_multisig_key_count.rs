//! `md-codec-unspendable-multisig-read-without-word`: a card holding a
//! multisig with more keys than consensus lets anyone spend is not read.
//! `OP_CHECKMULTISIG` takes 20 keys; a bare `sh` redeem script is one push of
//! at most 520 bytes, which 15 keys fill. Tapscript `multi_a` is bounded by
//! the stack (999 in Bitcoin Core), above what a card can hold.

use md_codec::origin_path::{OriginPath, PathComponent, PathDecl, PathDeclPaths};
use md_codec::tlv::TlvSection;
use md_codec::tree::{Body, InternalKey, Node};
use md_codec::use_site_path::UseSitePath;
use md_codec::{Descriptor, Error, Tag};

fn node(tag: Tag, body: Body) -> Node {
    Node { tag, body }
}

fn wrap(tag: Tag, child: Node) -> Node {
    node(tag, Body::Children(vec![child]))
}

fn multi(tag: Tag, keys: u8) -> Node {
    node(
        tag,
        Body::MultiKeys {
            k: 2,
            indices: (0..keys).collect(),
        },
    )
}

/// `and_v(multi, pk(@n))`: the multisig one level down.
fn nested(tag: Tag, keys: u8) -> Node {
    let pk = wrap(Tag::Check, node(Tag::PkK, Body::KeyArg { index: keys }));
    node(
        Tag::AndV,
        Body::Children(vec![wrap(Tag::Verify, multi(tag, keys)), pk]),
    )
}

fn card(n: u8, tree: Node) -> Descriptor {
    let path = OriginPath {
        components: [48, 1, 0, 2]
            .iter()
            .map(|&value| PathComponent {
                hardened: true,
                value,
            })
            .collect(),
    };
    Descriptor {
        n,
        path_decl: PathDecl {
            n,
            paths: PathDeclPaths::Shared(path),
        },
        use_site_path: UseSitePath::standard_multipath(),
        tree,
        tlv: TlvSection::new_empty(),
    }
}

/// Every reader of a card, on the card an older writer made.
fn read(d: &Descriptor) -> [Result<Descriptor, Error>; 2] {
    let (bytes, bits) = md_codec::encode_payload_unadmitted(d).expect("an old writer");
    let strings = md_codec::chunk::split_unadmitted(d).expect("an old writer");
    let refs: Vec<&str> = strings.iter().map(String::as_str).collect();
    [
        md_codec::decode_payload(&bytes, bits),
        md_codec::chunk::reassemble(&refs),
    ]
}

type Shape = (&'static str, fn(u8) -> (u8, Node), u8);

fn shapes() -> Vec<Shape> {
    vec![
        (
            "wsh(multi)",
            |k| (k, wrap(Tag::Wsh, multi(Tag::Multi, k))),
            20,
        ),
        (
            "wsh(sortedmulti)",
            |k| (k, wrap(Tag::Wsh, multi(Tag::SortedMulti, k))),
            20,
        ),
        (
            "wsh nested",
            |k| (k + 1, wrap(Tag::Wsh, nested(Tag::Multi, k))),
            20,
        ),
        (
            "sh(wsh(sortedmulti))",
            |k| (k, wrap(Tag::Sh, wrap(Tag::Wsh, multi(Tag::SortedMulti, k)))),
            20,
        ),
        (
            "sh(multi)",
            |k| (k, wrap(Tag::Sh, multi(Tag::Multi, k))),
            15,
        ),
        (
            "sh(sortedmulti)",
            |k| (k, wrap(Tag::Sh, multi(Tag::SortedMulti, k))),
            15,
        ),
        (
            "sh nested",
            |k| (k + 1, wrap(Tag::Sh, nested(Tag::Multi, k))),
            15,
        ),
    ]
}

#[test]
fn multisig_at_the_key_limit_is_read() {
    for (name, shape, max) in shapes() {
        let (n, tree) = shape(max);
        for got in read(&card(n, tree)) {
            assert!(got.is_ok(), "{name} at {max}: {got:?}");
        }
    }
}

#[test]
fn multisig_one_key_over_the_limit_is_not_read() {
    for (name, shape, max) in shapes() {
        let (n, tree) = shape(max + 1);
        let d = card(n, tree);
        let written = md_codec::encode_payload(&d).expect_err(name);
        assert!(
            matches!(written, Error::MultisigKeyCount { .. }),
            "{name}: {written:?}"
        );
        for got in read(&d) {
            let e = got.expect_err(name);
            assert_eq!(
                e.to_string(),
                format!(
                    "a multisig of {} keys is too many for this script (at most {max}): money \
                     sent to it can never be spent",
                    max + 1
                ),
                "{name}"
            );
        }
    }
}

#[test]
fn multi_a_has_no_such_limit() {
    let tree = node(
        Tag::Tr,
        Body::Tr {
            internal_key: InternalKey::NumsPoint,
            tree: Some(Box::new(multi(Tag::MultiA, 32))),
        },
    );
    for got in read(&card(32, tree)) {
        assert!(got.is_ok(), "{got:?}");
    }
}
