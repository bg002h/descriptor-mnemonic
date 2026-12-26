#![allow(missing_docs)]
//! The wallet that a set of key cards names: the step 3 rows of
//! SPEC_mk1_optional_wallet_tie v0.4 (5.1 to 5.4 and T3), each under its row's name.
//!
//! The cards and the random sets come from `scripts/wallet-tie-oracle.py`, a second program
//! written from the spec: neither md nor mk made them.

use std::process::{Command, Output};

const CARDS: &str = include_str!("fixtures/wallet_tie/cards.txt");
const SETS: &str = include_str!("fixtures/wallet_tie/sets.txt");
const MORE: &str = include_str!("fixtures/wallet_tie/more.txt");

const ONE: &str =
    "wsh(sortedmulti(2,@0/48'/1'/0'/2'/<0;1>/*,@1/48'/1'/0'/2'/<0;1>/*,@2/48'/1'/0'/2'/<0;1>/*))";
const MULTI: &str =
    "wsh(multi(2,@0/48'/1'/0'/2'/<0;1>/*,@1/48'/1'/0'/2'/<0;1>/*,@2/48'/1'/0'/2'/<0;1>/*))";
const SINGLE: &str = "wpkh(@0/48'/1'/0'/2'/<0;1>/*)";

const FIRST_ONE: &str = "tb1qr3az57pxl8z7q6d9q7v0fmeaphuwe3z0ghvkjr457ch4vqwmtkasmn0gme";
const FIRST_TWO: &str = "tb1qmv9kucx4tjtyfwddc3698p2flxqvts89n8kllr0hvdv7qs4z476s70nuf5";
const FIRST_MIX: &str = "tb1q40az9rmmjkv5hx08f7eup75ujt5tumjqyx8u6f33nszv4ka5j3asqkez95";
const SECOND_MIX: &str = "tb1q6g86mt2c4zm4ufph3jpy4vgwzjzht8h0u0sqaa8yr66nu8xuc3rqnz04fd";
/// Address 1 of wallet one, `sortedmulti` of A, B, C.
const SECOND_ONE: &str = "tb1qfd7fatk9l5q75yqft27jsn4uehtkl4eyhalgusnccwtcha362ywskv2che";
/// Address 1 of wallet two, `sortedmulti` of A, B, D.
const SECOND_TWO: &str = "tb1q80kfzwjz9cu95wgvpd9qr8pmkasr8en00ldsy4f9fqryhug4swns0eek2a";
/// Address 1 of `multi` of A, C, B, whose address 0 is that of wallet one.
const SECOND_ACB: &str = "tb1qhleqfp0a4yspzedy69avpe5cfwdgjv33h64qw69940pjzuqvswcsfdz9qc";

const V2_END: &str = "A card of another wallet may be among them. If you know that these keys belong together, add --accept-tie-mismatch, and compare the first two addresses before you trust it.";
/// The same with `--seat`: right cards in a wrong place are named by no card either.
const V2_END_SEATED: &str = "A card of another wallet may be among them, or --seat puts a card in the wrong place: leave --seat out, and md takes the order that a key card names, if there is one. If you know that these keys belong together and that each card is in its place, add --accept-tie-mismatch, and compare the first two addresses before you trust it.";
const V2_ORDERS_END: &str = "A card of another wallet may be among them, or a card is in the wrong place. If you know which place each card has, say it with --seat; if the wallet they then make is still named by no card, --accept-tie-mismatch goes with it. Compare the first two addresses before you trust it.";
const V2_ORDERS_END_SEATED: &str = "A card of another wallet may be among them, or --seat puts a card in the wrong place: leave --seat out, and md takes the order that a key card names, if there is one. If you know which place each card has, say it for every place with --seat; if the wallet they then make is still named by no card, --accept-tie-mismatch goes with it. Compare the first two addresses before you trust it.";
const V3: &str = "warning: no key card names its wallet, so nothing shows that these keys belong together. Compare the first two addresses with ones you know before you trust it.";

fn md(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_md"))
        .args(args)
        .output()
        .unwrap()
}

fn text(b: &[u8]) -> String {
    String::from_utf8(b.to_vec()).unwrap()
}

/// The strings of a card of the fixture.
fn card(name: &str) -> Vec<&'static str> {
    let row = CARDS
        .lines()
        .find(|l| l.split('\t').next() == Some(name))
        .unwrap_or_else(|| panic!("no card {name}"));
    row.split('\t').nth(3).unwrap().split(' ').collect()
}

fn policy(template: &str, more: &[&str]) -> Vec<String> {
    let o = md(&[&["encode", template, "--network", "signet"], more].concat());
    assert!(o.status.success(), "{}", text(&o.stderr));
    text(&o.stdout).lines().map(str::to_string).collect()
}

struct Seated {
    code: i32,
    stdout: String,
    /// The lines of stderr that speak of ties, addresses or a refusal.
    said: Vec<String>,
}

fn said(stderr: &[u8]) -> Vec<String> {
    const OURS: [&str; 10] = [
        "md: ",
        "note: the key makes wallet ",
        "note: the keys make wallet ",
        "note: key card ",
        "note: key cards ",
        "note: address ",
        "warning: key card ",
        "warning: no key card ",
        "warning: the key card ",
        "warning: the keys make ",
    ];
    text(stderr)
        .lines()
        .filter(|l| OURS.iter().any(|p| l.starts_with(p)))
        .map(str::to_string)
        .collect()
}

fn seat(verb: &str, policy: &[String], strings: &[&str], more: &[&str]) -> Seated {
    seat_on("signet", verb, policy, strings, more)
}

fn seat_on(
    network: &str,
    verb: &str,
    policy: &[String],
    strings: &[&str],
    more: &[&str],
) -> Seated {
    let mut args = vec![verb, "--network", network];
    args.extend(policy.iter().map(String::as_str));
    args.push("--from-mk1");
    args.extend(strings);
    args.extend(more);
    let o = md(&args);
    Seated {
        code: o.status.code().unwrap(),
        stdout: text(&o.stdout),
        said: said(&o.stderr),
    }
}

/// `md address` on a policy card without keys and the named cards.
fn address(template: &str, names: &[&str], more: &[&str]) -> Seated {
    let strings: Vec<&str> = names.iter().flat_map(|n| card(n)).collect();
    seat("address", &policy(template, &[]), &strings, more)
}

/// The two verbs in each form that seats key cards.
const EVERY_FORM: [(&str, &[&str]); 6] = [
    ("address", &[]),
    ("address", &["--json"]),
    ("address", &["--chain", "1", "--index", "7"]),
    ("descriptor", &[]),
    ("descriptor", &["--json"]),
    ("descriptor", &["--emit", "md1"]),
];

fn address_line(index: u32, address: &str) -> String {
    format!(
        "note: address {index} (chain 0, index {index}) is {address} — compare against your wallet software before trusting."
    )
}

#[test]
fn seat_right() {
    let s = address(ONE, &["A", "B", "C"], &[]);
    assert_eq!(
        s.said,
        [
            "note: the keys make wallet 7cb27ebf, and 3 of 3 key cards name it: 75d4f, 8a9e0, bddd0"
                .to_string(),
            address_line(0, FIRST_ONE),
        ]
    );
    assert_eq!((s.code, s.stdout.trim()), (0, FIRST_ONE));
}

#[test]
fn seat_foreign_tied_card_is_refused() {
    let want = [format!(
        "md: seating refused: the keys make wallet 4ecb83de, and no key card names it: 1c2f4 names 4bb3aabd; 75d4f names 7cb27ebf; bddd0 names 7cb27ebf. {V2_END}"
    )];
    let s = address(ONE, &["A", "C", "D"], &[]);
    assert_eq!((s.code, s.stdout.as_str(), &s.said[..]), (2, "", &want[..]));
    // The other verb, and the form that would cut a card with keys.
    let strings: Vec<&str> = ["A", "C", "D"].iter().flat_map(|n| card(n)).collect();
    for more in [&[][..], &["--emit", "md1"], &["--json"]] {
        let s = seat("descriptor", &policy(ONE, &[]), &strings, more);
        assert_eq!((s.code, s.stdout.as_str(), &s.said[..]), (2, "", &want[..]));
    }
}

#[test]
fn seat_foreign_untied_card_warns() {
    let s = address(ONE, &["A0", "C0", "D0"], &["--count", "2"]);
    assert_eq!(
        s.said,
        [
            V3.to_string(),
            address_line(0, FIRST_MIX),
            address_line(1, SECOND_MIX),
        ]
    );
    assert_eq!(s.code, 0);
    assert_eq!(s.stdout, format!("{FIRST_MIX}\n{SECOND_MIX}\n"));
}

#[test]
fn seat_one_tied_card_vouches() {
    let s = address(ONE, &["A", "B0", "C0"], &[]);
    assert_eq!(
        s.said,
        [
            "note: the keys make wallet 7cb27ebf, and 1 of 3 key cards name it: 75d4f".to_string(),
            "note: key card 3538b names no wallet; its key is one of this wallet's".to_string(),
            "note: key card af232 names no wallet; its key is one of this wallet's".to_string(),
            address_line(0, FIRST_ONE),
        ]
    );
    assert_eq!(s.code, 0);
}

#[test]
fn seat_key_of_two_wallets() {
    let other = |id: &str| {
        format!(
            "warning: key card {id} names another wallet (7cb27ebf), not the one that these keys make. That is right only if its key is also used in wallet 4bb3aabd. Compare the first two addresses with ones you know before you trust it."
        )
    };
    // T1: a card that names others asks for two addresses, and every form shows both.
    let want = [
        "note: the keys make wallet 4bb3aabd, and 1 of 3 key cards name it: 1c2f4".to_string(),
        other("75d4f"),
        other("8a9e0"),
        address_line(0, FIRST_TWO),
        address_line(1, SECOND_TWO),
    ];
    let strings: Vec<&str> = ["A", "B", "D"].iter().flat_map(|n| card(n)).collect();
    for (verb, more) in EVERY_FORM {
        let s = seat(verb, &policy(ONE, &[]), &strings, more);
        assert_eq!((s.code, &s.said[..]), (0, &want[..]), "{verb} {more:?}");
    }
    let s = seat("address", &policy(ONE, &[]), &strings, &["--count", "2"]);
    assert_eq!(s.stdout, format!("{FIRST_TWO}\n{SECOND_TWO}\n"));
}

#[test]
fn seat_accept_flag() {
    let accepted = format!(
        "warning: the keys make wallet 4ecb83de, and no key card names it: 1c2f4 names 4bb3aabd; 75d4f names 7cb27ebf; bddd0 names 7cb27ebf. {}",
        "Accepted by --accept-tie-mismatch. Compare the first two addresses with ones you know before you trust it."
    );
    let flag = ["--accept-tie-mismatch"];
    let s = address(ONE, &["A", "C", "D"], &flag);
    assert_eq!(
        s.said,
        [
            accepted.clone(),
            address_line(0, FIRST_MIX),
            address_line(1, SECOND_MIX),
        ]
    );
    assert_eq!((s.code, s.stdout.trim()), (0, FIRST_MIX));
    let strings: Vec<&str> = ["A", "C", "D"].iter().flat_map(|n| card(n)).collect();
    let s = seat("descriptor", &policy(ONE, &[]), &strings, &flag);
    assert_eq!(
        s.said,
        [
            accepted,
            address_line(0, FIRST_MIX),
            address_line(1, SECOND_MIX),
        ]
    );
    assert!(s.code == 0 && s.stdout.starts_with("wsh(sortedmulti(2,"));
    // It does nothing in V1, in V3 and with a card missing (V6).
    for names in [&["A", "B", "C"][..], &["A0", "B0", "C0"], &["A", "B"]] {
        let (with, without) = (address(ONE, names, &flag), address(ONE, names, &[]));
        assert_eq!((with.code, with.said), (without.code, without.said));
    }
}

/// `multi` of A, C, B and the wallet that the cards name, `sortedmulti` of A, B, C, have one
/// first address: a policy card of the wrong kind passes a look at one address. So a V2 asks
/// for two, and `md address` and `md descriptor` show both.
#[test]
fn seat_one_address_is_not_enough_after_a_mismatch() {
    let strings: Vec<&str> = ["A", "B", "C"].iter().flat_map(|n| card(n)).collect();
    // The wrong policy card; its fingerprints say which seed has which place.
    let wrong = policy(
        MULTI,
        &[
            "--fingerprint",
            "@0=73c5da0a",
            "--fingerprint",
            "@1=28645006",
            "--fingerprint",
            "@2=b8688df1",
        ],
    );
    let facts = "the keys make wallet c1571a22, and no key card names it: 75d4f names 7cb27ebf; 8a9e0 names 7cb27ebf; bddd0 names 7cb27ebf.";
    let s = seat("address", &wrong, &strings, &[]);
    assert_eq!(s.said, [format!("md: seating refused: {facts} {V2_END}")]);
    assert_eq!((s.code, s.stdout.as_str()), (2, ""));

    let right = seat("address", &policy(ONE, &[]), &strings, &["--count", "2"]);
    assert_eq!(right.stdout, format!("{FIRST_ONE}\n{SECOND_ONE}\n"));
    // With the flag: address 0 is that of the right wallet, address 1 is not; both are shown.
    let accepted = format!(
        "warning: {facts} Accepted by --accept-tie-mismatch. Compare the first two addresses with ones you know before you trust it."
    );
    let want = [
        accepted,
        address_line(0, FIRST_ONE),
        address_line(1, SECOND_ACB),
    ];
    for (verb, form) in EVERY_FORM {
        let more = [&["--accept-tie-mismatch"][..], form].concat();
        let s = seat(verb, &wrong, &strings, &more);
        assert_eq!((s.code, &s.said[..]), (0, &want[..]), "{verb} {form:?}");
    }
}

#[test]
fn help_of_accept_tie_mismatch_asks_for_two_addresses() {
    for verb in ["address", "descriptor"] {
        let o = md(&[verb, "--help"]);
        let words = text(&o.stdout)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            words.contains("compare the first two addresses before you trust it"),
            "{words}"
        );
    }
}

#[test]
fn seat_order_found_by_tie() {
    // Tied to the order A, C, B, and given in another one.
    let strings: Vec<&str> = ["C_acb", "A_acb", "B_acb"]
        .iter()
        .flat_map(|n| card(n))
        .collect();
    let s = seat("descriptor", &policy(MULTI, &[]), &strings, &[]);
    assert_eq!(
        s.said[0],
        "note: the keys make wallet c1571a22, and 3 of 3 key cards name it: 135e1, 8e52b, 8fcef"
    );
    let at = |tpub: &str| s.stdout.find(tpub).unwrap_or(0);
    let (a, b, c) = (at("tpubDFH9dgz"), at("tpubDEfobrr"), at("tpubDEwqCvJ"));
    let by_fingerprint = |fp: &str| s.stdout.find(fp).unwrap();
    assert!(
        by_fingerprint("73c5da0a") < by_fingerprint("28645006")
            && by_fingerprint("28645006") < by_fingerprint("b8688df1"),
        "{a} {b} {c} {}",
        s.stdout
    );
    assert_eq!(s.code, 0);

    // One card names the wallets of two orders: today's refusal, and --seat decides.
    let two = ["A_two_orders", "B0", "C0"];
    let s = address(MULTI, &two, &[]);
    assert_eq!((s.code, s.stdout.as_str(), s.said.len()), (2, "", 1));
    assert!(s.said[0].starts_with(
        "md: seating refused: this card set has 6 complete candidate assignments and they do NOT all compose to the same wallet"
    ));
    let s = address(
        MULTI,
        &two,
        &[
            "--seat", "@0=d3288", "--seat", "@1=3538b", "--seat", "@2=af232",
        ],
    );
    assert!(s.said[0].starts_with("note: the keys make wallet 5073aedb, and 1 of 3"));
    assert_eq!(s.code, 0);
}

#[test]
fn seat_several_orders_and_none_is_named() {
    // V5, V2's second text: the cards name wallet one, which is no order of a `multi`.
    let s = address(MULTI, &["A", "B", "C0"], &[]);
    assert_eq!((s.code, s.stdout.as_str()), (2, ""));
    assert_eq!(
        s.said,
        [format!(
            "md: seating refused: in none of the 6 orders in which they fit do the keys make a wallet that a key card names: 75d4f names 7cb27ebf; 8a9e0 names 7cb27ebf; af232 names no wallet. {V2_ORDERS_END}"
        )]
    );
    // No order can be taken for the holder: the flag alone does not choose one, with --seat it works.
    let s = address(MULTI, &["A", "B", "C0"], &["--accept-tie-mismatch"]);
    assert_eq!((s.code, s.stdout.as_str()), (2, ""));
    assert!(
        s.said[0]
            .starts_with("md: seating refused: this card set has 6 complete candidate assignments")
    );
    let order = ["--seat", "@0=75d4f", "--seat", "@1=8a9e0"];
    let s = address(
        MULTI,
        &["A", "B", "C0"],
        &[&order[..], &["--accept-tie-mismatch"]].concat(),
    );
    assert!(s.said[0].starts_with(
        "warning: the keys make wallet 5073aedb, and no key card names it: 75d4f names 7cb27ebf;"
    ));
    assert_eq!(s.code, 0);
    // No card tied: today's refusal.
    let s = address(MULTI, &["A0", "B0", "C0"], &[]);
    assert!(
        s.said[0]
            .starts_with("md: seating refused: this card set has 6 complete candidate assignments")
    );
    assert_eq!((s.code, s.stdout.as_str()), (2, ""));
}

/// Right cards, a wrong `--seat`: the refusal names `--seat` as a cause, and its advice gives
/// the wallet of the cards.
#[test]
fn seat_by_hand_in_a_wrong_place() {
    let right = address(MULTI, &["A_acb", "B_acb", "C_acb"], &[]);
    assert_eq!(right.code, 0);
    let all = [
        "--seat", "@0=8fcef", "--seat", "@1=8e52b", "--seat", "@2=135e1",
    ];
    let s = address(MULTI, &["A_acb", "B_acb", "C_acb"], &all);
    assert_eq!(
        s.said,
        [format!(
            "md: seating refused: the keys make wallet 5073aedb, and no key card names it: 135e1 names c1571a22; 8e52b names c1571a22; 8fcef names c1571a22. {V2_END_SEATED}"
        )]
    );
    assert_eq!((s.code, s.stdout.as_str()), (2, ""));
    let s = address(MULTI, &["A_acb", "B_acb", "C_acb"], &["--seat", "@0=8e52b"]);
    assert_eq!(
        s.said,
        [format!(
            "md: seating refused: in none of the 2 orders in which they fit do the keys make a wallet that a key card names: 135e1 names c1571a22; 8e52b names c1571a22; 8fcef names c1571a22. {V2_ORDERS_END_SEATED}"
        )]
    );
    assert_eq!((s.code, s.stdout.as_str()), (2, ""));
    // The place that the cards name, by hand.
    let s = address(MULTI, &["A_acb", "B_acb", "C_acb"], &["--seat", "@1=135e1"]);
    assert_eq!((s.code, s.stdout), (0, right.stdout));
}

#[test]
fn seat_four_cards_sorted() {
    let s = address(ONE, &["A", "B", "C", "D"], &[]);
    let end = "Give the cards of one wallet. A wallet made after its cards were cut can need cards from another group: if a group has fewer than 3 cards, try it with cards of the others.";
    assert_eq!(
        s.said,
        [format!(
            "md: seating refused: 4 key cards for 3 places. By the wallet they name: 4bb3aabd: 1c2f4; 7cb27ebf: 75d4f, 8a9e0, bddd0. {end}"
        )]
    );
    assert_eq!((s.code, s.stdout.as_str()), (2, ""));
    // X2: under each of its ties, ids in the order given, `none` last. Key D stands on two cards (J8).
    let s = address(ONE, &["C", "A_both", "D0", "D", "B"], &[]);
    assert_eq!(
        s.said,
        [format!(
            "md: seating refused: 5 key cards for 3 places. By the wallet they name: 4bb3aabd: 54738, 1c2f4; 7cb27ebf: bddd0, 54738, 8a9e0; none: bac70. {end}"
        )]
    );
    // One place.
    let s = address(SINGLE, &["A", "B0"], &[]);
    assert_eq!(
        s.said,
        [
            "md: seating refused: 2 key cards for 1 place. By the wallet they name: 7cb27ebf: 75d4f; none: 3538b. Give the cards of one wallet. A wallet made after its cards were cut can need cards from another group: if a group has fewer than 1 card, try it with cards of the others."
        ]
    );
}

/// Among too many cards: a fault that the list by wallet cannot part is named, not listed.
#[test]
fn seat_too_many_cards_and_a_fault() {
    // One key on two cards of wallet one: "give the cards of one wallet" would be all four again.
    for (names, pair) in [
        (
            ["A", "A_both", "B", "C"],
            "cards 54738 (names 4bb3aabd, 7cb27ebf) and 75d4f (names 7cb27ebf) carry the SAME extended public key.",
        ),
        // One origin, two keys: one of the two cards is wrong, whatever it names.
        (
            ["A", "A_other_key", "B", "C"],
            "cards 75d4f (names 7cb27ebf) and e4021 (names 7cb27ebf) both declare origin ",
        ),
        (
            ["A0", "A_other_key", "B0", "C0"],
            "cards e336c (names no wallet) and e4021 (names 7cb27ebf) both declare origin ",
        ),
    ] {
        let s = address(ONE, &names, &[]);
        assert_eq!((s.code, s.stdout.as_str(), s.said.len()), (2, "", 1));
        let want = format!("md: seating refused: {pair}");
        assert!(s.said[0].starts_with(&want), "{:?}", s.said);
    }
}

#[test]
fn seat_four_untied_cards() {
    let s = address(ONE, &["A0", "B0", "C0", "D0"], &[]);
    assert_eq!(
        s.said,
        [
            "md: seating refused: 4 key cards for 3 places. By the wallet they name: none: e336c, 3538b, af232, bac70. None names its wallet, so md cannot tell which belong together. If you know an address of the wallet and have one of its seeds, let mnemonic restore search: give it the seed with --from, each other key card once with --cosigner, and --search-cosigner-subset and --search-address. Without a seed, try 3 cards at a time and compare the first two addresses with ones you know."
        ]
    );
    assert_eq!((s.code, s.stdout.as_str()), (2, ""));
    let s = address(SINGLE, &["A0", "B0"], &[]);
    assert!(
        s.said[0].starts_with("md: seating refused: 2 key cards for 1 place. By the wallet they name: none: e336c, 3538b.")
            && s.said[0].ends_with(" try 1 card at a time and compare the first two addresses with ones you know."),
        "{:?}",
        s.said
    );
}

#[test]
fn seat_missing_card_two_wallets() {
    let s = address(ONE, &["C", "D"], &[]);
    assert_eq!(
        s.said[0],
        "note: key cards 1c2f4 and bddd0 name different wallets"
    );
    assert!(s.said[1].starts_with(
        "md: seating refused: this card set does not seat. Completeness is total: every slot must be filled"
    ));
    assert_eq!((s.code, s.said.len(), s.stdout.as_str()), (2, 2, ""));
    // A tie in common, or a card without one: no such line.
    for names in [
        &["A", "B"][..],
        &["A", "A_both"],
        &["A", "D0"],
        &["A_both", "D"],
    ] {
        let s = address(ONE, names, &[]);
        assert!(s.code == 2 && s.said.len() == 1, "{names:?}: {:?}", s.said);
    }
}

#[test]
fn seat_one_card_one_place() {
    let s = address(SINGLE, &["A_wpkh"], &[]);
    assert_eq!(
        s.said[0],
        "note: the key makes wallet d0a4532c, and the key card names it: c92d4"
    );
    assert_eq!((s.code, s.said.len()), (0, 2));
    let s = address(SINGLE, &["A0"], &["--count", "2"]);
    assert_eq!(
        s.said[0],
        "warning: the key card names no wallet, so nothing shows that it belongs to this policy. Compare the first two addresses with ones you know before you trust it."
    );
    let two: Vec<&str> = s.stdout.lines().collect();
    assert_eq!(
        s.said[1..],
        [address_line(0, two[0]), address_line(1, two[1])]
    );
    let s = address(SINGLE, &["A"], &[]);
    assert_eq!(
        s.said,
        [format!(
            "md: seating refused: the keys make wallet d0a4532c, and no key card names it: 75d4f names 7cb27ebf. {V2_END}"
        )]
    );
    assert_eq!((s.code, s.stdout.as_str()), (2, ""));
}

#[test]
fn no_checked_word_for_untied() {
    for (template, names) in [
        (ONE, &["A0", "B0", "C0"][..]),
        (ONE, &["A0", "C0", "D0"]),
        (SINGLE, &["A0"]),
    ] {
        let strings: Vec<&str> = names.iter().flat_map(|n| card(n)).collect();
        for verb in ["address", "descriptor"] {
            for more in [&[][..], &["--json"]] {
                let s = seat(verb, &policy(template, &[]), &strings, more);
                assert_eq!((s.code, s.said.len()), (0, 3), "{:?}", s.said);
                // T2's own sentence says that nothing shows it.
                let all = s.said.join("\n").to_lowercase().replace(
                    "nothing shows that it belongs to this policy",
                    "nothing shows it",
                );
                for word in [
                    "checked",
                    "confirmed",
                    "matches",
                    "verified",
                    "belongs to this",
                    "✓",
                ] {
                    assert!(!all.contains(word), "{word}: {all}");
                }
            }
        }
    }
}

#[test]
fn inspect_prints_the_wallet_tie() {
    let line = |p: &[String]| {
        let o = md(&[
            &["inspect"][..],
            &p.iter().map(String::as_str).collect::<Vec<_>>(),
        ]
        .concat());
        let lines: Vec<String> = text(&o.stdout)
            .lines()
            .filter(|l| l.starts_with("wallet-tie"))
            .map(str::to_string)
            .collect();
        lines
    };
    let keys: Vec<String> = [
        "tpubDFH9dgzveyD8zTbPUFuLrGmCydNvxehyNdUXKJAQN8x4aZ4j6UZqGfnqFrD4NqyaTVGKbvEW54tsvPTK2UoSbCC1PJY8iCNiwTL3RWZEheQ",
        "tpubDEfobrrtptRTbKf4gysDhoabneABDTAcdj3Vbn4XwPsLE2pmqpizSPRG6zHsbAMuiSgWmWPsYCLHTKTPpyrGJ5rAoTpKoQNZcxodiPf2tSJ",
        "tpubDEwqCvJxKwKWX9xvRe48uofWJn1Y89Jn8UeH1Efrjb1UEVjUDy3URYTiqWaVCW7WdvHrL8XrSihHEhTwv5H3VDJoakjuCHiAnr6xcF2Xm4s",
    ]
    .iter()
    .enumerate()
    .map(|(i, k)| format!("@{i}={k}"))
    .collect();
    let all = ["--key", &keys[0], "--key", &keys[1], "--key", &keys[2]];
    assert_eq!(line(&policy(ONE, &all)), ["wallet-tie: 7cb27ebf"]);
    assert_eq!(line(&policy(ONE, &[])), ["wallet-tie: needs every key"]);
    let json = |p: &[String]| {
        let o = md(&[
            &["inspect", "--json"][..],
            &p.iter().map(String::as_str).collect::<Vec<_>>(),
        ]
        .concat());
        text(&o.stdout)
            .lines()
            .find(|l| l.starts_with("  \"wallet_tie\""))
            .map(|l| l.trim().trim_end_matches(',').to_string())
    };
    assert_eq!(
        json(&policy(ONE, &all)).as_deref(),
        Some("\"wallet_tie\": \"7cb27ebf\"")
    );
    assert_eq!(
        json(&policy(ONE, &[])).as_deref(),
        Some("\"wallet_tie\": null")
    );
}

/// The random sets of the second program: exit, every line on ties and addresses, both addresses.
/// `more.txt` has the kinds that `sets.txt` leaves out: `--seat`, shared set ids, tap trees, cards
/// that do not fit, damaged strings, many orders, mainnet.
/// The large runs: `scripts/wallet-tie-oracle.py run|more target/debug/md SEED N`.
#[test]
fn random_sets_equal_the_second_program() {
    let sets: Vec<&str> = [SETS, MORE]
        .iter()
        .flat_map(|file| file.split("\n\n"))
        .filter(|s| s.trim_start().starts_with("set "))
        .collect();
    assert_eq!(sets.len(), 400);
    std::thread::scope(|scope| {
        for part in sets.chunks(50) {
            scope.spawn(move || part.iter().for_each(|s| one_random_set(s)));
        }
    });
}

fn one_random_set(set: &str) {
    let all = |word: &str| -> Vec<&str> {
        set.lines()
            .filter_map(|l| l.strip_prefix(word)?.strip_prefix(' '))
            .collect()
    };
    let fingerprints: Vec<&str> = all("fingerprint")
        .into_iter()
        .flat_map(|f| ["--fingerprint", f])
        .collect();
    let policy = policy(all("template")[0], &fingerprints);
    let mut more = vec!["--count", "2"];
    if set.lines().any(|l| l == "accept") {
        more.push("--accept-tie-mismatch");
    }
    let seats = all("seat");
    more.extend(seats.iter().flat_map(|s| ["--seat", s]));
    // The policy strings are the same on every network.
    let network = all("network");
    let s = seat_on(
        network.first().unwrap_or(&"signet"),
        "address",
        &policy,
        &all("mk1"),
        &more,
    );
    let want = all("line");
    let equal = want.len() == s.said.len()
        && want.iter().zip(&s.said).all(|(w, got)| {
            // A run of card ids that were typed in `--seat` too stands as "(not echoed)".
            let hidden = got.split_once("(not echoed)").filter(|_| !seats.is_empty());
            match (w.strip_suffix('~'), hidden) {
                (Some(start), _) => got.starts_with(start),
                (None, Some((start, end))) => w.starts_with(start) && w.ends_with(end),
                (None, None) => got == w,
            }
        });
    assert!(equal, "{set}\ngot: {:#?}", s.said);
    assert_eq!(s.code.to_string(), all("exit")[0], "{set}");
    assert_eq!(
        s.stdout.lines().collect::<Vec<_>>(),
        all("address"),
        "{set}"
    );
}
