#![allow(missing_docs)]
//! `md-codec-unspendable-multisig-read-without-word`: every verb that reads a
//! card refuses a multisig that nobody can spend, naming the count and the
//! limit.

use md_codec::origin_path::{OriginPath, PathDecl, PathDeclPaths};
use md_codec::tlv::TlvSection;
use md_codec::tree::{Body, Node};
use md_codec::use_site_path::UseSitePath;
use md_codec::{Descriptor, Tag};
use std::process::Command;

fn cards(wrapper: Tag, keys: u8) -> Vec<String> {
    let multi = Node {
        tag: Tag::SortedMulti,
        body: Body::MultiKeys {
            k: 2,
            indices: (0..keys).collect(),
        },
    };
    let d = Descriptor {
        n: keys,
        path_decl: PathDecl {
            n: keys,
            paths: PathDeclPaths::Shared(OriginPath { components: vec![] }),
        },
        use_site_path: UseSitePath::standard_multipath(),
        tree: Node {
            tag: wrapper,
            body: Body::Children(vec![multi]),
        },
        tlv: TlvSection::new_empty(),
    };
    md_codec::chunk::split_unadmitted(&d).expect("an old writer")
}

#[test]
fn every_card_reading_verb_refuses_a_multisig_over_the_limit() {
    for (wrapper, keys, max, template) in [
        (
            Tag::Wsh,
            21,
            20,
            "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))",
        ),
        (Tag::Sh, 16, 15, "sh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))"),
    ] {
        let cards = cards(wrapper, keys);
        let want = format!(
            "a multisig of {keys} keys is too many for this script (at most {max}): money sent \
             to it can never be spent"
        );
        for (verb, rest) in [
            ("decode", vec![]),
            ("inspect", vec![]),
            ("bytecode", vec![]),
            ("address", vec![]),
            ("descriptor", vec![]),
            ("verify", vec!["--template", template]),
        ] {
            let o = Command::new(env!("CARGO_BIN_EXE_md"))
                .arg(verb)
                .args(&cards)
                .args(&rest)
                .output()
                .expect("md runs");
            let err = String::from_utf8_lossy(&o.stderr);
            assert!(!o.status.success(), "{verb}: {err}");
            assert!(o.stdout.is_empty(), "{verb}: {:?}", o.stdout);
            assert!(err.contains(&want), "{verb} {keys}: {err}");
        }
    }
}
