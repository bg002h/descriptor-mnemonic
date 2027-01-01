//! A card with keys holds all that the key cards hold but the network: it gives
//! back the signers' xpubs character for character.

use assert_cmd::Command;
use predicates::prelude::*;
use predicates::str::contains;

/// Three published test phrases at m/48'/1'/0'/2': xpub, master fingerprint.
const KEYS: [(&str, &str); 3] = [
    (
        "tpubDFH9dgzveyD8zTbPUFuLrGmCydNvxehyNdUXKJAQN8x4aZ4j6UZqGfnqFrD4NqyaTVGKbvEW54tsvPTK2UoSbCC1PJY8iCNiwTL3RWZEheQ",
        "73c5da0a",
    ),
    (
        "tpubDEfobrrtptRTbKf4gysDhoabneABDTAcdj3Vbn4XwPsLE2pmqpizSPRG6zHsbAMuiSgWmWPsYCLHTKTPpyrGJ5rAoTpKoQNZcxodiPf2tSJ",
        "b8688df1",
    ),
    (
        "tpubDFPtPArj4GzBEFHohegg1Xatrc1Fi9oSox5LzuSRX91miwQxuUrEpBxpvDRsmZYJKYFhgdK3UStsjC8JKXfUbMinjFqiEM4uNwzVaCaHpys",
        "3f635a63",
    ),
];
const TEMPLATE: &str =
    "wsh(sortedmulti(2,@0/48'/1'/0'/2'/<0;1>/*,@1/48'/1'/0'/2'/<0;1>/*,@2/48'/1'/0'/2'/<0;1>/*))";
const KEYLESS: &str = "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*))";
const CARD: [&str; 6] = [
    "md1pukqd3gqyzfds3cf2qqvzrs3pstucw0za5znwrg3hcclkxknrxhn796c9yrj820h67ajelp5avc57670n4ugw",
    "md1pukqd3g9ac5czvh6w8u7ecttn5axqwqgs9mesak5g8twusuqdtgag0nvpgezmk3k6gv88sj5s064dwvzv0r3p",
    "md1pukqd3gfrnsvqajsz7npnjl9q0jjx992d365k0kzhdknu9qjj4flxl5puadal5n2whp75s5vh6u6jpu5cdppt",
    "md1pukqd3gdyl2y4a667n6mt70rfefgf2qu3dnlz3ernec66754la7d7dd8sg9jyglu2mx3hg2yyz6enhrrk7wqn",
    "md1pukqd3gsruvktrj0d6je28wt2qf495r0n6q7qw99uv9n5zjhnweg7yju4d3k6k2t2ft0pyusnzy6cztvz43cv",
    "md1pukqd3g55jy9gp8tam8lfvjkktcc6t38nsw9s4rs4qwunumhpjm40ndg4pflhc4ycqq6j0xxsn7fm58m",
];

fn md() -> Command {
    Command::cargo_bin("md").unwrap()
}

/// `md encode TEMPLATE` with the three keys; `fps` gives the fingerprints.
fn encode(fps: &[Option<&str>; 3]) -> Command {
    let mut c = md();
    c.args(["encode", TEMPLATE, "--network", "testnet"]);
    for (i, (xpub, _)) in KEYS.iter().enumerate() {
        c.args(["--key", &format!("@{i}={xpub}")]);
        if let Some(fp) = fps[i] {
            c.args(["--fingerprint", &format!("@{i}={fp}")]);
        }
    }
    c
}

fn with_all_fingerprints() -> [Option<&'static str>; 3] {
    [Some(KEYS[0].1), Some(KEYS[1].1), Some(KEYS[2].1)]
}

#[test]
fn keyed_card_strings() {
    let out = encode(&with_all_fingerprints()).assert().success();
    let text = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    let cards: Vec<&str> = text.lines().filter(|l| l.starts_with("md1")).collect();
    assert_eq!(cards, CARD);
}

#[test]
fn keyed_card_gives_the_signers_xpubs() {
    let mut want = predicate::str::contains("wsh(sortedmulti(2,").boxed();
    for (xpub, fp) in KEYS {
        want = want
            .and(contains(format!("[{fp}/48'/1'/0'/2']{xpub}/<0;1>/*")))
            .boxed();
    }
    md().args(["descriptor", "--network", "testnet"])
        .args(CARD)
        .assert()
        .success()
        .stdout(want);
}

#[test]
fn keyed_card_json_has_the_parent_fingerprints() {
    let out = md()
        .args(["decode", "--json"])
        .args(CARD)
        .assert()
        .success();
    let v: serde_json::Value = serde_json::from_slice(&out.get_output().stdout).unwrap();
    let tlv = &v["descriptor"]["tlv"];
    assert_eq!(
        tlv["parent_fingerprints"],
        serde_json::json!([[0, "bac14839"], [1, "67d8576d"], [2, "ca8ee5a8"]])
    );
    assert_eq!(tlv["pubkeys"][0][1].as_str().unwrap().len(), 130);
}

#[test]
fn keyed_card_without_a_fingerprint_warns() {
    let warning = |names: &str| {
        format!(
            "warning: this card states no master fingerprint for {names}. A signing device finds \
             its own key by it, so with this card alone no device can sign for {names}. Before \
             you engrave, pass --fingerprint @N=HEX for each (8 hex digits, shown by the signing \
             device).\n"
        )
    };
    encode(&[None, None, None])
        .assert()
        .success()
        .stderr(contains(warning("@0, @1, @2")));
    encode(&[Some(KEYS[0].1), Some("00000000"), None])
        .assert()
        .success()
        .stderr(contains(warning("@1, @2")));
    encode(&with_all_fingerprints())
        .assert()
        .success()
        .stderr(contains("states no master fingerprint").not())
        .stderr(contains("Keep them on a card that holds the keys"));
}

#[test]
fn keyless_card_without_fingerprints_gets_a_note_only() {
    md().args(["encode", KEYLESS])
        .assert()
        .success()
        .stderr(contains("warning:").not())
        .stderr(contains(
            "That is right for a template that is used for many wallets. For one wallet:",
        ));
}

/// `md verify` says it when only the parent fingerprint of a key differs.
#[test]
fn verify_names_a_parent_that_differs() {
    let key = "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";
    let mut bare: bitcoin::bip32::Xpub = key.parse().unwrap();
    bare.parent_fingerprint = Default::default();
    let template = "wpkh(@0/48'/0'/0'/2'/<0;1>/*)";
    let made = md()
        .args(["encode", template, "--key", &format!("@0={bare}")])
        .output()
        .unwrap();
    let card = String::from_utf8(made.stdout).unwrap();
    let mut args = vec!["verify"];
    args.extend(card.lines().filter(|l| l.starts_with("md1")));
    let given = format!("@0={key}");
    args.extend(["--template", template, "--key", &given]);
    let run = md().args(&args).output().unwrap();
    assert_eq!(run.status.code(), Some(1));
    let err = String::from_utf8(run.stderr).unwrap();
    assert!(
        err.contains(
            "Only the parent fingerprint of a key differs: @0 (card 00000000, command 1cf29716). \
             The keys, the paths and the addresses are the same, the xpub text is not. 00000000 \
             means that it was not known when the card was made."
        ),
        "{err}"
    );
}

/// One key is one key, whether a card knows its parent fingerprint or not.
#[test]
fn verify_against_takes_a_card_of_unknown_parents() {
    let mut c = md();
    c.args(["encode", TEMPLATE, "--network", "testnet"]);
    for (i, (xpub, _)) in KEYS.iter().enumerate() {
        let mut bare: bitcoin::bip32::Xpub = xpub.parse().unwrap();
        bare.parent_fingerprint = Default::default();
        c.args(["--key", &format!("@{i}={bare}")]);
    }
    let made = String::from_utf8(c.output().unwrap().stdout).unwrap();
    let bare: Vec<&str> = made.lines().filter(|l| l.starts_with("md1")).collect();
    assert_eq!(bare.len(), 6);
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("card.txt");
    for (first, second) in [(&CARD[..], &bare[..]), (&bare[..], &CARD[..])] {
        std::fs::write(&file, second.join("\n")).unwrap();
        md().args(["descriptor", "--network", "testnet"])
            .args(first)
            .args(["--verify-against", file.to_str().unwrap()])
            .assert()
            .success()
            .stderr(contains("md: --verify-against: SPEND-EQUAL"));
    }
}

/// One key is one key, whether or not its xpub knows the parent fingerprint.
#[test]
fn decompose_knows_one_key_with_two_parents() {
    use std::str::FromStr;
    let mut unknown = bitcoin::bip32::Xpub::from_str(KEYS[0].0).unwrap();
    unknown.parent_fingerprint = Default::default();
    let run = |second: &str| {
        let origin = format!("[{}/48'/1'/0'/2']", KEYS[0].1);
        let first = KEYS[0].0;
        let out = md()
            .args(["decompose", "--network", "testnet"])
            .arg(format!(
                "wsh(or_d(pk({origin}{first}/<0;1>/*),and_v(v:pk({origin}{second}/<2;3>/*),older(52560))))"
            ))
            .assert()
            .failure();
        let out = out.get_output();
        (
            out.status.code(),
            String::from_utf8(out.stderr.clone()).unwrap(),
        )
    };
    let same = run(KEYS[0].0);
    assert!(same.1.contains("appears at 2 positions"), "{}", same.1);
    assert_eq!(run(&unknown.to_string()), same);
}

/// The refusal of one xpub in two slots does not depend on the parent.
#[test]
fn address_knows_one_key_with_two_parents() {
    let mut unknown: bitcoin::bip32::Xpub = KEYS[0].0.parse().unwrap();
    unknown.parent_fingerprint = Default::default();
    md().args(["address", "--network", "testnet", "--template"])
        .arg("wsh(sortedmulti(2,@0/48'/1'/0'/2'/<0;1>/*,@1/48'/1'/0'/2'/<0;1>/*))")
        .args(["--key", &format!("@0={}", KEYS[0].0)])
        .args(["--key", &format!("@1={unknown}")])
        .assert()
        .code(2)
        .stderr(contains(
            "@0 and @1 were given the SAME extended public key at the same use-site",
        ));
}

/// Slots with different paths: the note names the slots without a fingerprint.
#[test]
fn keyless_card_with_different_paths_gets_a_note_only() {
    md().args([
        "encode",
        "wsh(sortedmulti(2,@0/48'/1'/0'/2'/<0;1>/*,@1/48'/1'/1'/2'/<0;1>/*))",
    ])
    .assert()
    .success()
    .stderr(contains("warning:").not())
    .stderr(contains(
        "note: this keyless card states no master fingerprint for @0, @1, so it does not say \
         which seed goes with those keys.",
    ));
}

#[test]
fn single_unknown_fingerprint_is_named() {
    for value in [None, Some("@1=00000000")] {
        let mut args = vec![
            "encode",
            "wsh(sortedmulti(2,@0/48'/1'/0'/2'/<0;1>/*,@1/48'/1'/1'/2'/<0;1>/*))",
            "--network",
            "signet",
            "--fingerprint",
            "@0=11223344",
        ];
        if let Some(v) = value {
            args.extend(["--fingerprint", v]);
        }
        md().args(args)
            .assert()
            .success()
            .stderr(contains("no master fingerprint for @1,"));
    }
}
