//! Brian's decision of 2026-11-26 (bh1125-r3-i1 / bh1125-r4-i1): `md address`
//! and `md descriptor` refuse, by default, to render an EXISTING card whose
//! policy is not valid miniscript (md-codec `policy_type_checks`: untyped,
//! a non-B root or tap leaf, a tap leaf that can never be satisfied), and
//! render it only under `--allow-invalid-miniscript`, with a loud warning.
//! Reading verbs (`decode`, `inspect`, `bytecode`, `verify`) are unchanged.

#![allow(missing_docs)]

use std::process::Command;

fn run(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(assert_cmd::cargo::cargo_bin("md"))
        .args(args)
        .output()
        .expect("invoke md");
    (
        o.status.code().expect("normal exit"),
        String::from_utf8(o.stdout).unwrap(),
        String::from_utf8(o.stderr).unwrap(),
    )
}

/// Hand-built (the parser refuses the text): `tr(NUMS,v:pk(@0))` with a
/// pubkey. Its only leaf leaves an empty stack.
const NON_B_LEAF: [&str; 3] = [
    "md1p34c2qsq9q8rj5hqqxq6d9r23gqqqqqq9g4z52329g4z52329g54rg6dppnekj90",
    "md1p34c2qsx9g4z52329g4z52329g4z52329g4z5232qzf49ke5fkzzr7s70x7wje8s",
    "md1p34c2qsgpje2da9t4emyq25n29m84dszkfggehf3z35uj56pmxq32tk4mhfjjdm5",
];
/// Minted by the md before the r4 fold (`md encode
/// 'tr(NUMS,and_v(v:pk(@0/<0;1>/*),0))' --key @0=… --path bip86`): no one
/// can spend it.
const DEAD_LEAF: [&str; 3] = [
    "md1plyarssqyq80tgggqpsx5e54zx4zsqqqqqq2329g4z52329g4z52sgz2muhmhlz6k4",
    "md1plyarssy4z52329g4z52329g4z52329g4z52329g4qpy6jmv6ympqxaulk9y2373s8",
    "md1plyarssgxt9fh54wh8vsp2jdghv74kq2e9prxaxy2xnj2ng8vcqrh6aw0urh3ggf",
];
/// Also pre-r4 (`--experimental`): a dead leaf beside `older(10)`, which
/// anyone can spend 10 blocks after each coin confirms.
const DEAD_LEAF_AND_NO_KEY: [&str; 3] = [
    "md1p788qssqyq80tgggqpsx32v6238qqqqqq5d29qqqqqqq4z52329g4z5g30s98crtz2r90",
    "md1p788qssx329g4z52329g4z52329g4z52329g4z52329g4z5qyn2tdngs624x23mthm4cc",
    "md1p788qsstvypje2da9t4emyq25n29m84dszkfggehf3z35uj56pmxqrkf3am76yvqna",
];
const FLAG: &str = "--allow-invalid-miniscript";
const NOBODY: &str = "md: NOBODY can ever spend from this card";
const REFUSAL: &str = "this card's policy is not valid miniscript";
const WARNING: &str = "WARNING: --allow-invalid-miniscript";

fn cards() -> Vec<(&'static str, Vec<&'static str>)> {
    vec![
        ("non_b_leaf", NON_B_LEAF.to_vec()),
        ("dead_leaf", DEAD_LEAF.to_vec()),
        ("dead_leaf_and_no_key", DEAD_LEAF_AND_NO_KEY.to_vec()),
    ]
}

#[test]
fn address_and_descriptor_refuse_an_invalid_miniscript_card_by_default() {
    for verb in ["address", "descriptor"] {
        for (name, card) in cards() {
            let mut args = vec![verb];
            args.extend(&card);
            let (code, out, err) = run(&args);
            assert_eq!(code, 8, "{verb} {name}: stderr: {err}");
            assert_eq!(out, "", "{verb} {name}");
            assert!(
                err.contains(if name == "dead_leaf" { NOBODY } else { REFUSAL })
                    && err.contains(FLAG),
                "{verb} {name}: stderr: {err}"
            );
        }
    }
}

#[test]
fn the_override_renders_it_with_a_loud_warning() {
    for verb in ["address", "descriptor"] {
        for (name, card) in cards() {
            let mut args = vec![verb, FLAG];
            args.extend(&card);
            let (code, out, err) = run(&args);
            assert_eq!(code, 0, "{verb} {name}: stderr: {err}");
            let want = if verb == "address" { "bc1p" } else { "tr(" };
            assert!(out.starts_with(want), "{verb} {name}: stdout: {out}");
            assert!(
                err.contains(WARNING)
                    && err.contains("UNSPENDABLE")
                    && err.contains("WITHOUT A SIGNATURE"),
                "{verb} {name}: stderr: {err}"
            );
        }
    }
}

/// A valid card is untouched, and the flag changes nothing for it (no
/// warning: there is nothing to override).
#[test]
fn a_valid_card_is_unaffected() {
    let x = "xpub6BmeGmRo4LosAcU21HDaGcvtaQ7GrqQcY48nBkE22qM6KVwQUjRJ1BGzk84SFVHgLcd61Vcnhr8petHexjjn5WbQ9PriVrRhphw4oCp2z6a";
    let key = format!("@0={x}");
    let (code, out, err) = run(&[
        "encode",
        "tr(@0/<0;1>/*)",
        "--key",
        &key,
        "--path",
        "bip86",
        "--group-size",
        "0",
    ]);
    assert_eq!(code, 0, "stderr: {err}");
    let card: Vec<&str> = out.split_whitespace().collect();
    for flag in [None, Some(FLAG)] {
        let mut args = vec!["address"];
        args.extend(flag);
        args.extend(&card);
        let (code, out, err) = run(&args);
        assert_eq!(code, 0, "{flag:?}: stderr: {err}");
        assert!(out.starts_with("bc1p"), "{flag:?}");
        assert!(!err.contains(WARNING), "{flag:?}: stderr: {err}");
    }
}

/// A script md cannot build a descriptor from gets no address with the flag
/// either, so the refusal must not advise the flag.
#[test]
fn the_flag_is_advised_only_where_it_works() {
    // wsh(and_v(v:pk(@0),wsh(pk(@1)))) and wsh(or_b(pk(@0),pk(@1))).
    for card in [
        [
            "md1phx4fpqqypfdsssj5qqcynxjsy2shs3eutks2ms6yd7y6u2gqqqqqqthgx8egv7y7hhylshnku",
            "md1phx4fpqy9s2su80aw2q4wgdpapgfl4pkhsdyytkwl5z8lphut2hvvpp5wl4lgq5r7vhaxr9jkw",
            "md1phx4fpqtaeh6reknylagmwyjycf8044xtt9flsdlkvt6f6cthyl9xqqqqqqfsvetuxtw9kft4k",
            "md1phx4fpqdvrz28llsnr4qya3jx00arhdt3p75feg52qpln6pv7sunhq8kxupysww053sjgn5vcz",
            "md1phx4fpq3p99zcyrd98kjcu8vgdtu6gt04upy3z0n8ek4aj5kk9satjt7uvqtpc7swc2dygsu",
        ],
        [
            "md1pc0hx3qqypfdsssj5qqcyk9p2z7z883w6ptwrg3hcnt3fqqqqqqpwaqcl9pvqrx2tzuya69nxu",
            "md1pc0hx3q92rsal4egz4ep5859p875x67p5s3wem7sgluxl3d2a3syx3m7halwg5tq0967c9zxgg",
            "md1pc0hx3q2lg0x6vnl4rdcjgnpya7k5edv487ph7e30f8tpwunu5cqqqqqpxtqcxh8vzq2fsuz8s",
            "md1pc0hx3qvfgll7zvw5qnkxgeal5wa4wy86389z3gq870g9n6rjwuq7cmsyjgfghpqslxqhh5msk",
            "md1pc0hx3qs5tqsd5576trsa3p40nfpd7hsyjyf7vlx6hk2j6ckr4wf0m3sa3yklxcg5uq00",
        ],
    ] {
        for verb in ["address", "descriptor"] {
            let mut args = vec![verb];
            args.extend(card);
            let (code, out, err) = run(&args);
            assert_eq!((code, out.as_str()), (8, ""), "{verb}: {err}");
            assert!(
                err.contains(REFUSAL) && !err.contains(FLAG),
                "{verb}: {err}"
            );
            args.push(FLAG);
            let (code, out, err) = run(&args);
            assert_eq!((code, out.as_str()), (2, ""), "{verb}: {err}");
        }
    }
}

/// The reading verbs still read such a card.
#[test]
fn reading_verbs_are_unchanged() {
    for verb in ["decode", "inspect", "bytecode"] {
        for (name, card) in cards() {
            let mut args = vec![verb];
            args.extend(&card);
            let (code, _, err) = run(&args);
            assert_eq!(code, 0, "{verb} {name}: stderr: {err}");
            assert!(!err.contains(REFUSAL), "{verb} {name}: stderr: {err}");
        }
    }
}

#[test]
fn missing_keys_take_precedence_over_policy_warning() {
    let card = "md1pqztvyyy4qqxq69fnf2yuqqqqqzs93e8ar0j8up4k";
    let d = md_codec::decode_md1_string(card).unwrap();
    assert!(!md_codec::policy_shape::policy_type_checks(&d));
    for verb in ["address", "descriptor"] {
        let (code, out, err) = run(&[verb, card]);
        assert_eq!(code, 2, "{err}");
        assert!(out.is_empty());
        assert!(err.contains("keyless TEMPLATE"), "{err}");
        assert!(!err.contains("--allow-invalid-miniscript"));
    }
}
