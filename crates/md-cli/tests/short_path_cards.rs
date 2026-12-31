//! Key cards (`mk1`) whose origin path is in the short form: `md address` seats
//! them as it seats the same cards with the path written out.
//!
//! Test network only. The three seeds are published BIP-39 test phrases
//! (fingerprints `73c5da0a`, `3f635a63`, `b8688df1`) and no card names a wallet.
//! "Long" is a card with its path written out, "short" the same key and path
//! with `KeyCard::short_path` set.

use std::process::Command;

/// `wsh(sortedmulti(2,@0,@1,@2))`, a policy card without keys.
const TEMPLATE: &str = "md1pqjtvyw89gqpsgwzyxp0npeutks2flvddx8ts6yd7y2utglw7gysu56";
/// Its keys are at `m/48'/1'/1'/2'`.
const LONG_1: [&str; 2] = [
    "mk1ppdjdtpqp3eutks2lcztpqyqsqygrqyqsqygrqyqsqyg9qyqsqyqgdv8eat9julfecdn7k23zsqzp08rxv5j2x8wj783sulajaa2ngku9phu",
    "mk1ppdjdtpplv2mawvw6k5mqf63snkswzczkujtcjmpq3qjhtke63865crkay8cyg828daxw9l3k2hq009tstnkex4m4qvw2jcmcfsyjz53c",
];
const LONG_2: [&str; 2] = [
    "mk1pps8qupqpslkxknrlcztpqyqsqygrqyqsqygrqyqsqyg9qyqsqyqgdv8eusstq5xcwqktar6w2f9r38yv7cyu9qrltndct8k5htx8wkjxjqx",
    "mk1pps8quppyynt2zqysycapldvty0evfczw523ax7uqrzrhczrh7tsgj5699v3rzw2vuvlhsw8rdqsz2pldnmcrswyeqq86zgm0acjyz540",
];
const LONG_3: [&str; 2] = [
    "mk1pp02edpqpjux3r03lcztpqyqsqygrqyqsqygrqyqsqyg9qyqsqyqgdv8eufzsnr9lgz9qjz7frsdv80rnx87ss5rxv69qv65z52a6h2sp8cp",
    "mk1pp02edpp0padrh3c25kq6lqd5sa7skcrl6r980rsqnldyh7v5zjn5w9vc8r62vj44w6e6y6yc0zd9cx2hm4h4vkl2yluuakq4lkajz5y7",
];
const SHORT_1: [&str; 2] = [
    "mk1ppf0gjpqp3eutks2x5qsgdv8eat9julfecdn7k23zsqzp08rxv5j2x8wj78337c4h6uca4dfkqn4rp8dqu9s9deyh39kzd300utqrhpt28qp",
    "mk1ppf0gjppq3qjhtke63865crkay8cyg828daxw9l3k2hq009tstn5h5f9syxenl94d5a9t36",
];
const SHORT_2: [&str; 2] = [
    "mk1ppz6uhpqpslkxknrx5qsgdv8eusstq5xcwqktar6w2f9r38yv7cyu9qrltndcgfxk5yqfqf36r76ckgljcnsyag4r6dac2un8052e2hpnnas",
    "mk1ppz6uhppqrzrhczrh7tsgj5699v3rzw2vuvlhsw8rdqsz2pldnm3dwtjq5f9v93g49xky7z",
];
const SHORT_3: [&str; 2] = [
    "mk1ppdp0kpqpjux3r03x5qsgdv8eufzsnr9lgz9qjz7frsdv80rnx87ss5rxv69q7r6680rs4fvp47qmfpmapds8l5x2w78q8u5h9e43d8u8mn5",
    "mk1ppdp0kppqnldyh7v5zjn5w9vc8r62vj44w6e6y6yc0zd9cx2hm4kshmq45mdzcsysapmp3q",
];

const ADDRESSES: &str = "tb1qkmqr6jyane07ng4wkejgux8twm5sclkd0udzj3snglscku3km07qvp5qnz\n\
                         tb1q7v8wsp3n5j8d3vwj7sua5rh9akq4p55cx39mlpt7hsen8sasnfas8qwewv\n";

/// `tr(NUMS,sortedmulti_a(2,@0,@1,@2))`, a policy card without keys.
const TAPROOT_TEMPLATE: &str = "md1pqjtvywztsqrqdys3pstucw0za5zj0mrtf36ux3r03na5lfy5hc490m";
/// Its keys are at `m/48'/1'/0'/3'`, one byte in the short form.
const TAPROOT_LONG_1: [&str; 2] = [
    "mk1ppdqdlpqp3eutks2lcztpqyqsqygrqyqsqygpqyqsqyg8qyqsqyqgdv8e7avzjpe5atps4cfpcj6s2kca4q7flnpe878x0c558a5hqgryh7w",
    "mk1ppdqdlppjptll5nqh65de99r8uezm0qrnv8x7mq3tu7rcgtc58kcfymtdkgfdkfztzyakqdlvrkhdmcg3gcksxlmk5e46qd3j0ddlnveu",
];
const TAPROOT_LONG_2: [&str; 2] = [
    "mk1ppvvjjpqpslkxknrlcztpqyqsqygrqyqsqygpqyqsqyg8qyqsqyqgdv8el9gaedgej8zdzwf00zc6y2knzezazapee2ducpupecy7ctwu7ah",
    "mk1ppvvjjpph7t4285sm4pcuwv8wh853lqz86dgkmmvc3xqedz6q4u59mk4n09hpycf62uym7m2z62r9gst0f6xxffgqgtqluke635xgpyee",
];
const TAPROOT_LONG_3: [&str; 2] = [
    "mk1ppt05zpqpjux3r03lcztpqyqsqygrqyqsqygpqyqsqyg8qyqsqyqgdv8eanas4md2c7u94j8ljjlpjz9mta03asjwfp0qufyzle5qpda5v6v",
    "mk1ppt05zpp9snlhuctudr5y66qhkuf27granw7r5vp9plqehm88gr537y0t6xx44ksmgnrccnuf49rvsvyfpm4h6pw3v2jdulm4x0qv3xjx",
];
const TAPROOT_SHORT_1: [&str; 2] = [
    "mk1ppfq9fpqp3eutks2rqzrtp70htq5swd82cv9wzgwyk5z4k8dg8j0ucwfl3eeq4ll6fsta2xujj3n7v3dhspekrn0dsg47fm95urwfty3z8ey",
    "mk1ppfq9fpp8s7zz79pakzfx6mdjztdjgjc38dsr0mqa4mw7zy2x9yq48f03z9hzz4yk4zyk",
];
const TAPROOT_SHORT_2: [&str; 2] = [
    "mk1pplfkxpqpslkxknrrqzrtp70e28wt2xv3cngnjtmckx3z45ckghghgww2n0tl964r6gd6suw8xrhtn6glsprax5tdakvgjwz0z70nxt26vgp",
    "mk1pplfkxppfsxtgks909pwa4vmedcfxzwjhpxlk6skjse2yzm6wnaxcmse0luj2xmycznw2",
];
const TAPROOT_SHORT_3: [&str; 2] = [
    "mk1pp6zktpqpjux3r03rqzrtp70vlv9wm2k8hpdv3lu5hcvs3w6ltu0vynjgtczcflm7v97x36zddqtmwy40yp7eh0p6xqjs48vp625xneeveyv",
    "mk1pp6zktpp0cxd7ee6qay03r67334dd5x6yc7xylzdfgmyrpzgwlg2ewnlgfykm2gmxa9hs",
];

const TAPROOT_ADDRESSES: &str = "tb1pqh24wx2tfxedcq9tmj7r2e424n59zfqw54rehz4rh3kqws7kgqasdacmuj\n\
                                 tb1ppepcpgf0h6e408cwgayzpgze2r8yrwjxyaj37du50jl79hunyq5sgr2px7\n";

#[derive(Debug, PartialEq)]
struct Out {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

/// `md address <template> --network testnet --from-mk1-file <cards> --count 2`.
fn address(template: &str, cards: &[[&str; 2]]) -> Out {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("cards.txt");
    std::fs::write(&file, cards.concat().join("\n")).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_md"))
        .args(["address", template, "--network", "testnet", "--count", "2"])
        .arg("--from-mk1-file")
        .arg(&file)
        .output()
        .unwrap();
    Out {
        code: o.status.code(),
        stdout: String::from_utf8(o.stdout).unwrap(),
        stderr: String::from_utf8(o.stderr).unwrap(),
    }
}

#[test]
fn seat_short_set() {
    let long = address(TEMPLATE, &[LONG_1, LONG_2, LONG_3]);
    assert_eq!(long.code, Some(0), "{}", long.stderr);
    assert_eq!(long.stdout, ADDRESSES, "{}", long.stderr);
    let short = address(TEMPLATE, &[SHORT_1, SHORT_2, SHORT_3]);
    assert_eq!(short, long);
    let mixed = address(TEMPLATE, &[LONG_1, SHORT_2, LONG_3]);
    assert_eq!(mixed, long);
}

#[test]
fn seat_short_taproot() {
    let short = address(
        TAPROOT_TEMPLATE,
        &[TAPROOT_SHORT_1, TAPROOT_SHORT_2, TAPROOT_SHORT_3],
    );
    assert_eq!(short.code, Some(0), "{}", short.stderr);
    assert_eq!(short.stdout, TAPROOT_ADDRESSES, "{}", short.stderr);
    let long = address(
        TAPROOT_TEMPLATE,
        &[TAPROOT_LONG_1, TAPROOT_LONG_2, TAPROOT_LONG_3],
    );
    assert_eq!(long, short);
}

/// The long and the short card of one key are two cards of one key, not two keys.
#[test]
fn seat_short_and_long_of_one_key() {
    let out = address(TEMPLATE, &[LONG_1, SHORT_1, SHORT_2, LONG_3]);
    assert_eq!(out.code, Some(2), "{}", out.stderr);
    assert_eq!(out.stdout, "", "{}", out.stderr);
    assert!(
        out.stderr.starts_with(
            "md: seating refused: cards 4bd12 (names no wallet) and 6c9ab (names no wallet) \
             carry the SAME extended public key"
        ),
        "{}",
        out.stderr
    );
}
