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

/// `mk_X_c1`: the mainnet xpub at m/84'/1'/0', stub 00000000.
const MK_X_C1: [&str; 2] = [
    "mk1qphcqmpqqsqsqqqqqpeutks2zvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qq24s8h4fk2lq2y6",
    "mk1qphcqmpp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nwlqrw3uq6pjkkt34stcn",
];

/// R8d.12's keyed md1: two keys at coin type 1h.
const KEYED_MD1: [&str; 4] = [
    "md1p7jevscqypfds3cf2qqvzrqs59uyw0za5zk4thnxazhqjthgx8egtq4pcwl6u5p2us6r6z60rmh08edqknh",
    "md1p7jevscxz0agd4urfpzanhaq3lcdlz64mrqgdrha0m7umapumfj075dhzfzvynh66n94j5vwgzhytysyvy6",
    "md1p7jevsctlqmlvch5n4shwf72wvkp39rllcf36szwcer8h73mk4csl2yu529qqleaqk0gwf9h02c9vwzk8s5",
    "md1p7jevsc0wq0vdczfyy55tqsd5576trsa3p40nfpd7hsyjyf7vlx6hk2j6ckr4wf0m3swujkjv9r7y8ge",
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

fn s_key(who: &str, path: &str, net: &str) -> String {
    format!(
        "md: network mismatch (coin type): {who}'s path {path} is a test-network path (coin type 1h), \
         but {who} is a mainnet key (xpub). Nothing was written. If this wallet already exists, change \
         neither key nor path (another path is another wallet): add --accept-coin-type-mismatch; the \
         output is then for {net} and this warning is printed every time. Only for a new wallet whose \
         path is a mistake: export the key again from its signer at the mainnet path (coin type 0h)."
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
        &[s_key("key @0", "m/84h/1h/0h", "mainnet")],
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
        &["md: network mismatch (coin type): key @0's path m/84h/0h/0h is a mainnet path (coin type 0h), \
           but key @0 is a test-network key (tpub). Nothing was written. If this wallet already exists, \
           change neither key nor path (another path is another wallet): add --accept-coin-type-mismatch; \
           the output is then for testnet and this warning is printed every time. Only for a new wallet \
           whose path is a mistake: export the key again from its signer at the test-network path (coin \
           type 1h)."
            .to_string()],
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
            &[s_key("key @0", "m/84h/1h/0h", "mainnet")],
            "wpkh(",
            &[s_ok_test_path("key @0", "m/84h/1h/0h")],
        );
    }
}

#[test]
fn r8d_9_md_address_from_mk1_card_at_coin_1() {
    let who = "--from-mk1 card be01b (stub 00000000)";
    let refusal = format!(
        "{}, and make the mk1 card again from that key.",
        s_key(who, "m/84h/1h/0h", "mainnet").trim_end_matches('.')
    );
    for (verb, first) in [("address", "bc1qcr8te4k"), ("descriptor", "wpkh(")] {
        refused_then_accepted(
            &[
                verb,
                "md1pqpm6j8pqqxqqn59f2l6ztspjm",
                "--from-mk1",
                MK_X_C1[0],
                MK_X_C1[1],
            ],
            std::slice::from_ref(&refusal),
            first,
            &[s_ok_test_path(who, "m/84h/1h/0h")],
        );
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
            &[s_key("key @0", "m/84h/1h/0h", "mainnet")],
            first,
            &[s_ok_test_path("key @0", "m/84h/1h/0h")],
        );
    }
    // The `mk encode` line is today's: the released mk has no such flag yet.
    let a = md(&["decompose", &desc, "--emit", "commands", FLAG]);
    assert!(
        a.out
            .lines()
            .any(|l| l == "mk encode --keys keys.txt --from-md1-set policy.md1"),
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
        &[s_key("key @0", "m/84h/1h/0h", "mainnet")],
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
    assert!(
        r.err.contains("key @0 is a test-network key (tpub)"),
        "{}",
        r.err
    );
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
            assert!(
                r.err
                    .lines()
                    .any(|l| l == s_key("key @0", "m/84h/1h/0h", "mainnet")),
                "{}",
                r.err
            );
            args.push(FLAG);
            let a = md(&args);
            assert_eq!(a.code, 0, "{args:?}: {}", a.err);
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
        &[s_key("key @0", "m/84h/1h/0h", "mainnet")],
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

/// The flag never waives the hard mismatch, and a hard refusal prints no soft line.
#[test]
fn flag_never_waives_a_wrong_key_version() {
    let key = format!("@0={T0}");
    for args in [
        vec!["address", "--template", WPKH, "--key", &key, FLAG],
        vec![
            "address",
            "md1pqpm6j8pqqxqqn59f2l6ztspjm",
            "--from-mk1",
            MK_X_C1[0],
            MK_X_C1[1],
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
