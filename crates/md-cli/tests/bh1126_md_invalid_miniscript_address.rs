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
const NON_B_LEAF: [&str; 2] = [
    "md1pcjn6sgq9q8rj5hqqxq6d9p2sg4z52329g4z52329g4z52329g4z52329g4z52329g4z52vevrhppegvyww",
    "md1pcjn6sgx9g4z52sqjdfdkdzdssxt9fh54wh8vsp2jdghv74kq2e9prxaxy2xnj2ng8vcqj6zgmrmuhpard",
];
/// Minted by the md before the r4 fold (`md encode
/// 'tr(NUMS,and_v(v:pk(@0/<0;1>/*),0))' --key @0=… --path bip86`): no one
/// can spend it.
const DEAD_LEAF: [&str; 2] = [
    "md1ps9v3qgqyq80tgggqpsx5e54zz4q329g4z52329g4z52329g4z52329g4z52329g4z52329g7zyr300ctm6mf",
    "md1ps9v3qgy4z52329gqfx5kmx3xcgr9j5m62htnkgq4fx5tk02mq9vjs3nwnz9rfe9f5rkvqegejsxlkn3kn6",
];
/// Also pre-r4 (`--experimental`): a dead leaf beside `older(10)`, which
/// anyone can spend 10 blocks after each coin confirms.
const DEAD_LEAF_AND_NO_KEY: [&str; 3] = [
    "md1phyulssqyq80tgggqpsx32v6238qqqqqq592pz52329g4z52329gse8kgkk75kadqa",
    "md1phyulssx329g4z52329g4z52329g4z52329g4z52329gqfx5kmx3qdn0qgyljj5qtu",
    "md1phyulsstvypje2da9t4emyq25n29m84dszkfggehf3z35uj56pmxqvpks8exwvz93u",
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
            "md1pkwqtscqypfdsssj5qqcynxjsy2shs3eutks2ms6yd7y2uzfwaqcl9pvz58pmltjs9tjrg63pe7fqu0umym",
            "md1pkwqtsc9apgfl4pkhsdyytkwl5z8lphut2hvvpp5wl4l0mn058ndxfl63kufyfsjwlt2vk7f2rrx9y44c6a",
            "md1pkwqtsc2e20ur0anz7jwkzae8efejcxy50llpx82qfmryv7l68w6hzragnj3g5qrl85zea4pu50qxeklj2e",
            "md1pkwqtscv8yacpa3hqfysjj3vzpkjnmfvwrkyx47dy9h67qjg38enum27e2ttzcw4e9lwxqmwmchj4psl4fc",
        ],
        [
            "md1pku5wscqypfdsssj5qqcyk9p2z7z883w6ptwrg3hc3tsf9m5rru59s2su80aw2q4wgdpapekkncksxzzd6p",
            "md1pku5wsc9p875x67p5s3wem7sgluxl3d2a3syx3m7halwd7s7d5e8l2xm3y3xzfmadfj6e2xtkgx54676ke3",
            "md1pku5wscflsdlkvt6f6cthyl98xtqcj3lluycagp8vv3nmlgam2ug04zw29zsq0u7st858y467n3k87pwtz7",
            "md1pku5wsc0hq8kxupyjz229sgx620d93cwcs6he5skltczfzylx0ndtm9fdvtp6hyhaccwwf97wfnlcdxl",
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
