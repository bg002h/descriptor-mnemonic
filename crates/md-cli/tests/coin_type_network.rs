#![allow(missing_docs)]
//! The network rule, soft half (SPEC_network_rule_rest_v0_1 §2, §3.2): a
//! path's coin type (0h mainnet, 1h test) that disagrees with its key, or with
//! the run's network for an md1 card, is refused (exit 8) unless
//! `--accept-coin-type-mismatch` is given. Keys are the published
//! "abandon … about" keys; the cards are the spec's R8d fixtures.

use assert_cmd::Command;

const X0: &str = "[73c5da0a/84h/0h/0h]xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V";
const X1: &str = "[73c5da0a/84h/1h/0h]xpub6Bm9M1SxZdzL3TxdNV8897FgtTLBgehR1wVNnMyJ5VLRK5n3tFqXxrCVnVQj4zooN4eFSkf6Sma84reWc5ZCXMxPbLXQs3BcaBdTd4YQa3B";
/// The signet account at 84h/1h/0h (BIP-84's `tb1q6rz28mc…` key).
const T1: &str = "[73c5da0a/84h/1h/0h]tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M";
const T0: &str = "[73c5da0a/84h/0h/0h]tpubDCxX2sYFS5bDkSe5GKKYHjBW7tgyN1R3UchpLJvdbf54ohxeGRtd8MbDUe1cguVHe4vnK68DsuD5MXjxi9EXx16rb9EnNsaF5KT99CinaJz";
const WPKH: &str = "wpkh(@0/<0;1>/*)";

/// `mk_X_c1`: the mainnet xpub at m/84'/1'/0', tied to no wallet.
const MK_X_C1: [&str; 2] = [
    "mk1ppv9jupqp3eutks2zvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8q7nzlkkvyfljwl0fpa4kcymy",
    "mk1ppv9juppd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6ndskts9vp2daxd5krxfl0",
];

/// R8d.12's keyed md1: two keys at coin type 1h.
const KEYED_MD1: [&str; 5] = [
    "md1pnj4spqqypfds3cf2qqvzrqs59uyw0za5zk4thnxaxhzjqqqqqqza6p372zcq7v4ge62985c0w",
    "md1pnj4spqx58pmltjs9tjrg0g2z0agd4urfpzanhaq3lcdlz64mrqgdrha0m7uctpms54h0enwgz",
    "md1pnj4spqf7s7d5e8l2xm3y3xzfmadfj6e20ur0anz7jwkzae8efsqqqqqzvkpsdrzezreyu7f3n",
    "md1pnj4spqvj3lluycagp8vv3nmlgam2ug04zw29zsq0u7st858yacpa3hqfysjsg8lv68gkr8ys3",
    "md1pnj4spq3gkpqmffa5k8pmzr2lxjzma0qfygnue7d40v4943v82ujlhrqa7d2e323nl8qq",
];

const FLAG: &str = "--accept-coin-type-mismatch";

struct Run {
    code: i32,
    out: String,
    err: String,
}

fn md(args: &[&str]) -> Run {
    let o = Command::cargo_bin("md")
        .unwrap()
        .args(args)
        .output()
        .unwrap();
    Run {
        code: o.status.code().unwrap(),
        out: String::from_utf8(o.stdout).unwrap(),
        err: String::from_utf8(o.stderr).unwrap(),
    }
}

/// The key's name in the refusal's second sentence.
const FP: &str = "the key with fingerprint 73c5da0a";

/// Amendment 3's row for a typed key and path (and md's descriptors). The
/// middle text is Amendment 8's H1 for a path of a test network.
const TYPED: [&str; 3] = [
    "rerun with the key and the path it shows, without the flag",
    ", and rerun with that key and the wallet's --network (testnet, signet or regtest)",
    "rerun with that key and that path",
];

/// H1 for a path of mainnet.
const SAME_MAINNET: &str = ", and rerun with that key and --network mainnet";

/// H2's whole refusal lines, one per direction.
const TPUB_ON_MAINNET: &str = "md: --key @0: expected mainnet xpub version 0488B21E, got 043587CF. \
     This key is for a test network: if the wallet is too, rerun with --network testnet, --network \
     signet or --network regtest. Otherwise, export the key again from the signer with the wallet's network chosen.";
const XPUB_ON_SIGNET: &str = "md: --key @0: expected signet xpub version 043587CF, got 0488B21E. \
     This key is for mainnet: if the wallet is too, rerun with --network mainnet. Otherwise, export the key again from the signer with the wallet's network chosen.";

/// Amendment 3's row for `--from-mk1` and `--from-mk1-file`.
const CARDS: [&str; 3] = [
    "make both cards again, md1 and mk1, with the key and the path it shows",
    ", and make the mk1 card again from that key",
    "make both cards again, the md1 with that path and the mk1 from that key",
];

/// S-KEY for a mainnet xpub at a test-network path.
fn s_key_from(row: [&str; 3], who: &str, key: &str, path: &str, net: &str) -> String {
    let [again, same, new] = row;
    format!(
        "md: network mismatch (coin type): {who}'s path {path} is a test-network path (coin type 1h), \
         but {who} is a mainnet key (xpub). Nothing was written. If this wallet already exists, first \
         look up the path of {key} in the wallet's own software. If it shows another path, {again}. If \
         it shows {path} and the wallet is on {net}, change neither key nor path (another path is \
         another wallet): add --accept-coin-type-mismatch; the output is then for {net} and this \
         warning is printed every time. If the wallet, old or new, is for a test network, export the \
         key again at {path} with its signer set to a test network (a tpub){same}. For a new wallet on \
         {net}, export the key again from its signer at the mainnet path (coin type 0h), and {new}."
    )
}

fn s_key(who: &str, key: &str, path: &str, net: &str) -> String {
    s_key_from(TYPED, who, key, path, net)
}

/// S-KEY for a tpub at a mainnet path.
fn s_key_tpub(who: &str, key: &str, path: &str, net: &str) -> String {
    let [again, _, new] = TYPED;
    let same = SAME_MAINNET;
    format!(
        "md: network mismatch (coin type): {who}'s path {path} is a mainnet path (coin type 0h), but \
         {who} is a test-network key (tpub). Nothing was written. If this wallet already exists, first \
         look up the path of {key} in the wallet's own software. If it shows another path, {again}. If \
         it shows {path} and the wallet is on {net}, change neither key nor path (another path is \
         another wallet): add --accept-coin-type-mismatch; the output is then for {net} and this \
         warning is printed every time. If the wallet, old or new, is for mainnet, export the key \
         again at {path} with its signer set to mainnet (an xpub){same}. For a new wallet on {net}, \
         export the key again from its signer at the test-network path (coin type 1h), and {new}."
    )
}

fn s_ok_test_path(who: &str, path: &str) -> String {
    format!(
        "warning: network mismatch (coin type) accepted with --accept-coin-type-mismatch: {who}'s path \
         {path} is a test-network path; the output is for mainnet. A signer or recovery tool that looks \
         only at mainnet paths will not find coins sent here."
    )
}

/// Refused without the flag (exit 8, no stdout, exactly `refusal`); with it,
/// exit 0, stdout starting `first`, and `warning` on stderr.
fn refused_then_accepted(args: &[&str], refusal: &[String], first: &str, warning: &[String]) {
    let r = md(args);
    assert_eq!(r.code, 8, "{args:?}: {}{}", r.out, r.err);
    assert_eq!(r.out, "", "{args:?}");
    for line in refusal {
        assert!(r.err.lines().any(|l| l == line), "{args:?}:\n{}", r.err);
    }
    let mut with: Vec<&str> = args.to_vec();
    with.push(FLAG);
    let a = md(&with);
    assert_eq!(a.code, 0, "{with:?}: {}", a.err);
    assert!(a.out.starts_with(first), "{with:?}: {}", a.out);
    for line in warning {
        assert!(a.err.lines().any(|l| l == line), "{with:?}:\n{}", a.err);
    }
}

#[test]
fn r8d_1_md_address_key_mainnet_xpub_at_coin_1() {
    let key = format!("@0={}", X0.replace("84h/0h", "84h/1h"));
    refused_then_accepted(
        &[
            "address",
            "--template",
            WPKH,
            "--key",
            &key,
            "--network",
            "mainnet",
        ],
        &[s_key("key @0", FP, "m/84h/1h/0h", "mainnet")],
        "bc1qcr8te4k",
        &[s_ok_test_path("key @0", "m/84h/1h/0h")],
    );
}

#[test]
fn r8d_2_md_address_key_tpub_at_coin_0() {
    let key = format!("@0={}", T1.replace("84h/1h", "84h/0h"));
    refused_then_accepted(
        &[
            "address",
            "--template",
            WPKH,
            "--key",
            &key,
            "--network",
            "testnet",
        ],
        &[s_key_tpub("key @0", FP, "m/84h/0h/0h", "testnet")],
        "tb1q6rz28mc",
        &["warning: network mismatch (coin type) accepted with --accept-coin-type-mismatch: key @0's path \
           m/84h/0h/0h is a mainnet path; the output is for testnet. A signer or recovery tool that looks \
           only at test-network paths will not find coins sent here."
            .to_string()],
    );
}

/// The inline template origin and `--path` are written origins too; the
/// descriptor verb refuses as the address verb does.
#[test]
fn inline_and_path_flag_origins_are_checked_on_descriptor() {
    let bare = format!("@0={}", &X1[X1.find(']').unwrap() + 1..]);
    for args in [
        vec![
            "descriptor",
            "--template",
            "wpkh(@0/84'/1'/0'/<0;1>/*)",
            "--key",
            &bare,
        ],
        vec![
            "descriptor",
            "--template",
            WPKH,
            "--key",
            &bare,
            "--path",
            "m/84'/1'/0'",
        ],
    ] {
        refused_then_accepted(
            &args,
            &[s_key("key @0", "this key", "m/84h/1h/0h", "mainnet")],
            "wpkh(",
            &[s_ok_test_path("key @0", "m/84h/1h/0h")],
        );
    }
}

#[test]
fn r8d_9_md_address_from_mk1_card_at_coin_1() {
    let who = "--from-mk1 card 6165c (names no wallet)";
    let refusal = s_key_from(CARDS, who, FP, "m/84h/1h/0h", "mainnet");
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("k.mk1");
    std::fs::write(&file, format!("{}\n{}\n", MK_X_C1[0], MK_X_C1[1])).unwrap();
    let file = file.to_str().unwrap();
    for (verb, first) in [("address", "bc1qcr8te4k"), ("descriptor", "wpkh(")] {
        for cards in [
            vec!["--from-mk1", MK_X_C1[0], MK_X_C1[1]],
            vec!["--from-mk1-file", file],
        ] {
            let mut args = vec![verb, "md1pqpm6j8pqqxqqn59f2l6ztspjm"];
            args.extend(cards);
            refused_then_accepted(
                &args,
                std::slice::from_ref(&refusal),
                first,
                &[s_ok_test_path(who, "m/84h/1h/0h")],
            );
        }
    }
}

/// A keyed card carries no key version: the run's network is compared.
#[test]
fn r8d_12_keyed_md1_against_the_run_network() {
    let line = |i: u8, path: &str, run: &str| {
        format!(
            "md: network mismatch (coin type): key @{i}'s path {path} is a test-network path (coin type \
             1h), but {run}. Nothing was written. An md1 card does not say which network its keys are for. \
             For a test-network wallet, rerun with --network signet, \
             --network testnet or --network regtest. To use this path on mainnet as it is, add \
             --accept-coin-type-mismatch: the output is then for mainnet and this warning is printed every \
             time."
        )
    };
    for verb in ["address", "descriptor"] {
        for (extra, run) in [
            (&[][..], "this run is on mainnet (no --network given)"),
            (&["--network", "mainnet"][..], "--network is mainnet"),
        ] {
            let mut args = vec![verb];
            args.extend(KEYED_MD1);
            args.extend(extra);
            let r = md(&args);
            assert_eq!(r.code, 8, "{args:?}: {}", r.err);
            assert_eq!(r.out, "");
            let lines: Vec<&str> = r.err.lines().filter(|l| l.contains("coin type")).collect();
            assert_eq!(lines.len(), 2, "{}", r.err);
            for (i, l) in lines.iter().enumerate() {
                let path = l.split("path ").nth(1).unwrap().split(' ').next().unwrap();
                assert!(path.starts_with("m/") && path.contains("h/1h/"), "{l}");
                assert_eq!(*l, line(i as u8, path, run));
            }
            args.push(FLAG);
            let a = md(&args);
            assert_eq!(a.code, 0, "{}", a.err);
            assert_eq!(a.err.matches("warning: network mismatch").count(), 2);
        }
        let mut args = vec![verb];
        args.extend(KEYED_MD1);
        args.extend(["--network", "signet"]);
        let r = md(&args);
        assert_eq!(r.code, 0, "{}", r.err);
        assert!(!r.err.contains("coin type"), "{}", r.err);
        if verb == "address" {
            assert!(r.out.starts_with("tb1qpa7l8h7"), "{}", r.out);
        }
    }
    let mut args = vec!["address"];
    args.extend(KEYED_MD1);
    args.push(FLAG);
    assert!(md(&args).out.starts_with("bc1qpa7l8h7"));
}

#[test]
fn r8d_11_md_decompose_every_emit() {
    let desc = format!("wpkh({}/<0;1>/*)", X0.replace("84h/0h", "84h/1h"));
    for (emit, first) in [
        ("all", "# template"),
        ("template", "wpkh("),
        ("keys", "[73c5da0a/"),
        ("fingerprints", "--fingerprint"),
        ("descriptor", "wpkh("),
        ("commands", "# "),
    ] {
        refused_then_accepted(
            &["decompose", &desc, "--emit", emit],
            &[s_key("key @0", FP, "m/84h/1h/0h", "mainnet")],
            first,
            &[s_ok_test_path("key @0", "m/84h/1h/0h")],
        );
    }
    // mk checks too, so its line carries the flag (mnemonic-key#65).
    let a = md(&["decompose", &desc, "--emit", "commands", FLAG]);
    assert!(
        a.out
            .lines()
            .any(|l| l == "mk encode --keys keys.txt --tie 24ce9718 --accept-coin-type-mismatch"),
        "{}",
        a.out
    );
    // Route 1's `md encode` line has --key, so it carries the flag.
    let route1: Vec<&str> = a
        .out
        .lines()
        .skip_while(|l| !l.starts_with("md encode "))
        .take_while(|l| l.ends_with('\\') || l.ends_with(FLAG))
        .collect();
    assert!(route1.iter().any(|l| l.contains("--key ")), "{}", a.out);
    assert!(route1.last().unwrap().ends_with(FLAG), "{}", a.out);
    // With nothing to accept, the flag changes no printed line.
    let test_key = format!("wpkh({T0}/<0;1>/*)").replace("84h/0h", "84h/1h");
    let args = [
        "decompose",
        &test_key,
        "--emit",
        "commands",
        "--network",
        "signet",
    ];
    let plain = md(&args);
    assert_eq!(plain.code, 0, "{}", plain.err);
    let with = md(&[&args[..], &[FLAG]].concat());
    assert_eq!(with.out, plain.out);
}

/// `--path` beside a mainnet key at coin type 1h.
#[test]
fn r8d_13_md_address_path_flag_coin_1_with_xpub() {
    let key = format!("@0={}", &X0[X0.find(']').unwrap() + 1..]);
    refused_then_accepted(
        &[
            "address",
            "--template",
            WPKH,
            "--path",
            "m/84'/1'/0'",
            "--key",
            &key,
            "--count",
            "1",
        ],
        &[s_key("key @0", "this key", "m/84h/1h/0h", "mainnet")],
        "bc1qcr8te4k",
        &[s_ok_test_path("key @0", "m/84h/1h/0h")],
    );
}

#[test]
fn r8d_14_md_address_path_flag_coin_0_with_tpub() {
    let key = format!("@0={}", &T1[T1.find(']').unwrap() + 1..]);
    let args = [
        "address",
        "--template",
        WPKH,
        "--path",
        "m/84'/0'/0'",
        "--key",
        &key,
        "--network",
        "signet",
        "--count",
        "1",
    ];
    let r = md(&args);
    assert_eq!(r.code, 8, "{}{}", r.out, r.err);
    assert_eq!(r.out, "");
    let refusal = s_key_tpub("key @0", "this key", "m/84h/0h/0h", "signet");
    assert!(r.err.lines().any(|l| l == refusal), "{}", r.err);
    let a = md(&[&args[..], &[FLAG]].concat());
    assert_eq!(a.code, 0, "{}", a.err);
    assert!(a.out.starts_with("tb1q6rz28mc"), "{}", a.out);
}

/// The minted card would lose the key's version, so `encode` checks too:
/// nothing printed, no `--out` file.
#[test]
fn r8d_15_md_encode_with_key() {
    let key = format!("@0={}", &X0[X0.find(']').unwrap() + 1..]);
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("card.md1");
    let file_arg = file.to_str().unwrap();
    let mut baseline = None;
    for template_path in [
        vec![WPKH, "--path", "m/84'/1'/0'"],
        vec!["wpkh(@0/84'/1'/0'/<0;1>/*)"],
    ] {
        for more in [vec![], vec!["--json"], vec!["--out", file_arg]] {
            let mut args = vec!["encode"];
            args.extend(&template_path);
            args.extend(["--key", &key]);
            args.extend(&more);
            let r = md(&args);
            assert_eq!(r.code, 8, "{args:?}: {}{}", r.out, r.err);
            assert_eq!(r.out, "", "{args:?}");
            assert!(!file.exists(), "{args:?}");
            let refusal = s_key("key @0", "this key", "m/84h/1h/0h", "mainnet");
            assert!(r.err.lines().any(|l| l == refusal), "{}", r.err);
            args.push(FLAG);
            let a = md(&args);
            assert_eq!(a.code, 0, "{args:?}: {}", a.err);
            let card = if more.is_empty() {
                a.out.trim().to_owned()
            } else if more[0] == "--out" {
                std::fs::read_to_string(&file).unwrap().trim().to_owned()
            } else {
                #[cfg(feature = "json")]
                {
                    let data: serde_json::Value = serde_json::from_str(&a.out).unwrap();
                    if let Some(chunks) = data["chunks"].as_array() {
                        chunks
                            .iter()
                            .map(|v| v.as_str().unwrap())
                            .collect::<Vec<_>>()
                            .join("\n")
                    } else {
                        data["phrase"].as_str().unwrap().to_owned()
                    }
                }
                #[cfg(not(feature = "json"))]
                unreachable!()
            };
            assert!(card.starts_with("md1"));
            assert_eq!(&card, baseline.get_or_insert_with(|| card.clone()));
            assert!(
                a.err
                    .lines()
                    .any(|l| l == s_ok_test_path("key @0", "m/84h/1h/0h")),
                "{}",
                a.err
            );
            let _ = std::fs::remove_file(&file);
        }
    }
    // Without --key there is no key, and no check.
    let r = md(&["encode", WPKH, "--path", "m/84'/1'/0'"]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(!r.err.contains("coin type"), "{}", r.err);
}

/// `md encode`: `--path` replaces the template's path, so it is what the card
/// carries and what is checked.
#[test]
fn r8d_16_md_encode_path_flag_replaces_the_template_path() {
    let key = format!("@0={}", &X0[X0.find(']').unwrap() + 1..]);
    refused_then_accepted(
        &[
            "encode",
            "wpkh(@0/84'/0'/0'/<0;1>/*)",
            "--path",
            "m/84'/1'/0'",
            "--key",
            &key,
        ],
        &[s_key("key @0", "this key", "m/84h/1h/0h", "mainnet")],
        "md1",
        &[s_ok_test_path("key @0", "m/84h/1h/0h")],
    );
}

#[test]
fn r8d_17_md_encode_control_template_path_replaced_by_a_matching_one() {
    let key = format!("@0={}", &X0[X0.find(']').unwrap() + 1..]);
    let r = md(&[
        "encode",
        "wpkh(@0/84'/1'/0'/<0;1>/*)",
        "--path",
        "m/84'/0'/0'",
        "--key",
        &key,
    ]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(r.out.starts_with("md1"), "{}", r.out);
    assert!(!r.err.contains("coin type"), "{}", r.err);
}

/// No written origin, a path with no coin type, and a matching path: no
/// refusal, and the flag changes nothing and prints nothing.
#[test]
fn nothing_to_accept_changes_nothing() {
    let bare = format!("@0={}", &X0[X0.find(']').unwrap() + 1..]);
    let k45 = format!("@0={}", X1.replace("84h/1h", "45h/1h"));
    let k0 = format!("@0={X0}");
    for key in [&bare, &k45, &k0] {
        let args = ["address", "--template", WPKH, "--key", key];
        let plain = md(&args);
        assert_eq!(plain.code, 0, "{key}: {}", plain.err);
        let mut with = args.to_vec();
        with.push(FLAG);
        let flagged = md(&with);
        assert_eq!((flagged.code, &flagged.out), (0, &plain.out));
        assert_eq!(flagged.err, plain.err);
    }
}

/// The flag never waives the hard mismatch, and a hard refusal prints no soft
/// line. Each input has both faults.
#[test]
fn flag_never_waives_a_wrong_key_version() {
    let key = format!("@0={T1}");
    // The published xpub at m/84'/0'/0', tied to no wallet.
    let xpub_card_at_0h = [
        "mk1pp5duzpqp3eutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8q7nzlkkvyrxqhaav3c8ckvw3",
        "mk1pp5duzppd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nw3hsg5uw46qyr4qnykx2",
    ];
    for args in [
        vec!["address", "--template", WPKH, "--key", &key, FLAG],
        vec![
            "address",
            "md1pqpm6j8pqqxqqn59f2l6ztspjm",
            "--from-mk1",
            xpub_card_at_0h[0],
            xpub_card_at_0h[1],
            "--network",
            "signet",
            FLAG,
        ],
    ] {
        let r = md(&args);
        assert_ne!(r.code, 0, "{args:?}");
        assert_eq!(r.out, "");
        assert!(!r.err.contains("(coin type)"), "{}", r.err);
    }
}

/// `--json` is a second road to the same output.
#[cfg(feature = "json")]
#[test]
fn json_output_is_refused_as_the_text_is() {
    let key = format!("@0={}", X0.replace("84h/0h", "84h/1h"));
    for verb in ["address", "descriptor"] {
        refused_then_accepted(
            &[verb, "--template", WPKH, "--key", &key, "--json"],
            &[s_key("key @0", FP, "m/84h/1h/0h", "mainnet")],
            "{",
            &[s_ok_test_path("key @0", "m/84h/1h/0h")],
        );
    }
}

/// The key is named by its fingerprint when one is known, from `--fingerprint`
/// as from brackets; 00000000 counts as unknown (Amendment 5, D4).
#[test]
fn s_key_names_the_key_by_a_known_fingerprint() {
    let bare = format!("@0={}", &X1[X1.find(']').unwrap() + 1..]);
    let zero = format!("@0={}", X1.replace("73c5da0a", "00000000"));
    let path = "m/84h/1h/0h";
    for (args, key) in [
        (
            vec![
                "encode",
                WPKH,
                "--path",
                "m/84'/1'/0'",
                "--key",
                &bare,
                "--fingerprint",
                "@0=73c5da0a",
            ],
            FP,
        ),
        (
            vec!["address", "--template", WPKH, "--key", &zero],
            "this key",
        ),
    ] {
        let r = md(&args);
        assert_eq!(r.code, 8, "{args:?}: {}{}", r.out, r.err);
        let refusal = s_key("key @0", key, path, "mainnet");
        assert!(r.err.lines().any(|l| l == refusal), "{args:?}:\n{}", r.err);
    }
}

/// Spec §1: the purposes that carry a coin type, and one that does not.
#[test]
fn every_purpose_with_a_coin_type_is_checked() {
    let bare = &X0[X0.find(']').unwrap() + 1..];
    for purpose in [44, 45, 48, 49, 84, 86, 87, 352, 270028] {
        let key = format!("@0=[73c5da0a/{purpose}h/1h/0h]{bare}");
        let r = md(&["address", "--template", WPKH, "--key", &key]);
        let want = if purpose == 45 { 0 } else { 8 };
        assert_eq!(r.code, want, "{purpose}h: {}", r.err);
    }
}

/// S-RUN the other way: a card at coin type 0h on a test network is sent to
/// `--network mainnet`, and that run goes on.
#[test]
fn s_run_names_the_mainnet_remedy_for_a_card_at_coin_0() {
    let key = format!("@0={}", &X0[X0.find(']').unwrap() + 1..]);
    let minted = md(&["encode", WPKH, "--path", "m/84'/0'/0'", "--key", &key]);
    assert_eq!(minted.code, 0, "{}", minted.err);
    let card: Vec<&str> = minted
        .out
        .lines()
        .filter(|l| l.starts_with("md1"))
        .collect();
    let mut args = vec!["address"];
    args.extend(&card);
    let r = md(&[&args[..], &["--network", "signet"]].concat());
    assert_eq!(r.code, 8, "{}{}", r.out, r.err);
    let refusal = "md: network mismatch (coin type): key @0's path m/84h/0h/0h is a mainnet path (coin \
                   type 0h), but --network is signet. Nothing was written. An md1 card does not say which \
                   network its keys are for. For a mainnet wallet, rerun with --network mainnet. To use \
                   this path on signet as it is, add --accept-coin-type-mismatch: the output is then for \
                   signet and this warning is printed every time.";
    assert!(r.err.lines().any(|l| l == refusal), "{}", r.err);
    let a = md(&[&args[..], &["--network", "mainnet"]].concat());
    assert_eq!(a.code, 0, "{}", a.err);
    assert!(a.out.starts_with("bc1qcr8te4k"), "{}", a.out);
}

/// The refusal names the slot of the mismatched key, and only that one.
#[test]
fn decompose_names_the_slot_of_the_mismatched_key() {
    let desc = format!("wsh(sortedmulti(2,{X0}/<0;1>/*,{X1}/<0;1>/*))");
    let r = md(&["decompose", &desc]);
    assert_eq!(r.code, 8, "{}{}", r.out, r.err);
    let lines: Vec<&str> = r.err.lines().filter(|l| l.contains("coin type")).collect();
    assert_eq!(
        lines,
        [s_key("key @1", FP, "m/84h/1h/0h", "mainnet")],
        "{}",
        r.err
    );
}

/// `md encode` checks the slots that have a key, no other.
#[test]
fn md_encode_checks_only_the_slots_with_a_key() {
    let key = format!("@0={}", &X0[X0.find(']').unwrap() + 1..]);
    let r = md(&[
        "encode",
        "wsh(sortedmulti(2,@0/84'/0'/0'/<0;1>/*,@1/84'/1'/0'/<0;1>/*))",
        "--key",
        &key,
    ]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert!(!r.err.contains("coin type"), "{}", r.err);
}

/// Today's checks come before the coin type's (spec §1).
#[test]
fn decompose_commands_own_refusals_come_first() {
    let bare = &X0[X0.find(']').unwrap() + 1..];
    let desc = format!("wsh(sortedmulti(2,{bare}/<0;1>/*,{X1}/<0;1>/*))");
    let r = md(&["decompose", &desc, "--emit", "commands"]);
    assert_eq!(r.code, 2, "{}{}", r.out, r.err);
    assert!(r.err.contains("state no origin"), "{}", r.err);
    assert!(!r.err.contains("coin type"), "{}", r.err);
}

/// Amendment 8, H1: the whole refusal of every typed-key verb, a path of each
/// network.
#[test]
fn s_key_rerun_names_network_both_directions() {
    let x = format!("@0={}", &X0[X0.find(']').unwrap() + 1..]);
    let t = format!("@0={}", &T1[T1.find(']').unwrap() + 1..]);
    for verb in ["address", "descriptor", "encode"] {
        let template = if verb == "encode" {
            vec![verb, WPKH]
        } else {
            vec![verb, "--template", WPKH]
        };
        for (path, key, extra, want) in [
            (
                "m/84'/1'/0'",
                &x,
                &[][..],
                s_key("key @0", "this key", "m/84h/1h/0h", "mainnet"),
            ),
            (
                "m/84'/0'/0'",
                &t,
                &["--network", "signet"][..],
                s_key_tpub("key @0", "this key", "m/84h/0h/0h", "signet"),
            ),
        ] {
            let mut args = template.clone();
            args.extend(["--path", path, "--key", key]);
            args.extend(extra);
            let r = md(&args);
            assert_eq!(r.code, 8, "{args:?}: {}{}", r.out, r.err);
            assert_eq!(r.out, "", "{args:?}");
            assert_eq!(r.err, format!("{want}\n"), "{args:?}");
        }
    }
}

/// Amendment 8, H2: the key-version refusal says which `--network` to give.
#[test]
fn key_version_refusal_names_network_both_directions() {
    let x = format!("@0={}", &X0[X0.find(']').unwrap() + 1..]);
    let t = format!("@0={}", &T1[T1.find(']').unwrap() + 1..]);
    for verb in [
        vec!["address", "--template", WPKH],
        vec!["descriptor", "--template", WPKH],
        vec!["encode", WPKH],
        vec![
            "verify",
            "md1pqpm6j8pqqxqqn59f2l6ztspjm",
            "--template",
            WPKH,
        ],
    ] {
        for (key, extra, want) in [
            (&t, &[][..], TPUB_ON_MAINNET),
            (&x, &["--network", "signet"][..], XPUB_ON_SIGNET),
        ] {
            let mut args = verb.clone();
            args.extend(["--key", key]);
            args.extend(extra);
            let r = md(&args);
            assert_eq!(r.code, 8, "{args:?}: {}{}", r.out, r.err);
            assert_eq!(r.out, "", "{args:?}");
            assert_eq!(r.err, format!("{want}\n"), "{args:?}");
        }
    }
}

/// H2 adds nothing where the refusal already names `--network`.
#[test]
fn decompose_and_from_mk1_do_not_name_network_twice() {
    let mainnet = format!("wpkh({X0}/<0;1>/*)");
    let test = format!("wpkh({T1}/<0;1>/*)");
    for args in [
        vec!["decompose", &test, "--emit", "commands"],
        vec![
            "decompose",
            &mainnet,
            "--emit",
            "commands",
            "--network",
            "signet",
        ],
        vec![
            "address",
            "md1pqpm6j8pqqxqqn59f2l6ztspjm",
            "--from-mk1",
            MK_X_C1[0],
            MK_X_C1[1],
            "--network",
            "signet",
        ],
    ] {
        let r = md(&args);
        assert_eq!(r.code, 8, "{args:?}: {}{}", r.out, r.err);
        assert!(r.err.contains("Re-run with `--network "), "{}", r.err);
        assert!(!r.err.contains("This key is for"), "{}", r.err);
    }
}

#[test]
fn verify_fills_the_canonical_origin_for_each_network() {
    for (net, record) in [("mainnet", X0), ("testnet", T1)] {
        let key = format!("@0={}", record.split_once(']').unwrap().1);
        let args = ["--key", &key, "--network", net];
        let card = md(&[&["encode", WPKH][..], &args].concat());
        assert_eq!(card.code, 0, "{}", card.err);
        let mut check = vec!["verify"];
        check.extend(card.out.split_whitespace());
        check.extend(["--template", WPKH]);
        check.extend(args);
        let r = md(&check);
        assert_eq!(r.code, 0, "{}", r.err);
        assert!(r.out.contains("OK"));
    }
}

#[test]
fn mixed_paths_do_not_suggest_switching_networks() {
    let keys = [X0, X1].map(|x| x.split_once(']').unwrap().1);
    let card = md(&[
        "encode",
        "wsh(multi(2,@0/84'/0'/0'/<0;1>/*,@1/84'/1'/0'/<0;1>/*))",
        "--key",
        &format!("@0={}", keys[0]),
        "--key",
        &format!("@1={}", keys[1]),
        FLAG,
    ]);
    assert_eq!(card.code, 0, "{}", card.err);
    for verb in ["address", "descriptor"] {
        for net in ["mainnet", "signet"] {
            let mut args = vec![verb];
            args.extend(card.out.split_whitespace());
            args.extend(["--network", net]);
            let result = md(&args);
            assert_eq!(result.code, 8, "{}", result.err);
            assert!(result.out.is_empty());
            assert!(result.err.contains(FLAG));
            assert!(!result.err.contains("rerun with --network"));
        }
    }
}
