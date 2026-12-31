//! What `md` says of a wallet's `after(n)` locks and of its hash paths.

use assert_cmd::Command;
use bitcoin::Network;
use bitcoin::bip32::{DerivationPath, Fingerprint, Xpriv, Xpub};
use bitcoin::secp256k1::Secp256k1;
use std::str::FromStr;

// ─── the lines, in full ─────────────────────────────────────────────────

const MAKES_52560: &str = "warning: after(52560) is block height 52560, not a date and not 52560 blocks from now. Bitcoin mainnet has already passed it, by this computer's clock: on mainnet it holds nobody back. Where a spend path has no other wait, its keys can spend from the first coin on. If it should wait, use a block height that is still ahead. But a wallet that already holds coins keeps its number: with another number it is another wallet, with other addresses.";
const SHOWS_52560: &str = "note: after(52560) is block height 52560, not a date and not 52560 blocks from now. Bitcoin mainnet has passed it, by this computer's clock: on mainnet this lock is open.";
const TEST_52560: &str = "note: after(52560) is block height 52560, not a date and not 52560 blocks from now. Each test network counts its own blocks: ask a node of that network for its height (getblockcount).";
const FAR_20270101: &str = "warning: after(20270101) is block height 20270101, not a date and not 20270101 blocks from now. Bitcoin mainnet reaches it about the year 2393. Until then nobody can use a spend path that needs it; if every path needs it, the coins are frozen. Check the number before you pay to this wallet.";
// This row holds until May 2046, when the chain is due at the height.
const AHEAD_2000000: &str = "note: after(2000000) is block height 2000000, not a date and not 2000000 blocks from now. Bitcoin mainnet reaches it about May 2046.";
// This row holds until 18 May 2033, when the lock opens.
const AHEAD_TIME: &str =
    "note: after(2000000000) is the Unix time 2000000000: 18 May 2033, 03:33 UTC.";
const MAKES_PAST_TIME: &str = "warning: after(1700000000) is the Unix time 1700000000: 14 November 2023, 22:13 UTC. That is already past, by this computer's clock: it holds nobody back. Where a spend path has no other wait, its keys can spend from the first coin on. If it should wait, use a Unix time that is still ahead. But a wallet that already holds coins keeps its number: with another number it is another wallet, with other addresses.";
const HASH_MAKES: &str = "warning: a hash path opens only with a secret of exactly 32 bytes (64 hex characters). md sees only the hash, so it cannot check that. The hash of anything else, such as the text of a passphrase or the 64 characters themselves, gives a path that nobody can ever spend. For a new wallet, `ms hashlock` makes a secret of the right length, and its hash.";
const HASH_SHOWS: &str = "note: a hash path opens only with a secret of exactly 32 bytes (64 hex characters). md sees only the hash, so it cannot check that.";

// ─── wallets ────────────────────────────────────────────────────────────

const H32: &str = "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";
const H20: &str = "09e7bb5051d89788fb4e4b374126721dbcc2946b";
const KINDS: [(&str, &str); 4] = [
    ("sha256", H32),
    ("hash256", H32),
    ("ripemd160", H20),
    ("hash160", H20),
];
const LOCKED: &str =
    "wsh(or_d(pk(@0/48'/0'/0'/2'/<0;1>/*),and_v(v:pkh(@1/48'/0'/1'/2'/<0;1>/*),after(52560))))";
const ONE_KEY: &str = "wsh(and_v(v:pk(@0/48'/0'/0'/2'/<0;1>/*),after(52560)))";
const ONE_TEST_KEY: &str = "wsh(and_v(v:pk(@0/48'/1'/0'/2'/<0;1>/*),after(52560)))";

fn hashed(kind: &str, digest: &str) -> String {
    format!("wsh(and_v(v:pk(@0/48'/0'/0'/2'/<0;1>/*),{kind}({digest})))")
}

// ─── helpers ────────────────────────────────────────────────────────────

struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Run {
    /// The lines this file is about, in the order they were printed.
    fn notes(&self) -> Vec<&str> {
        self.stderr
            .lines()
            .filter(|l| {
                l.starts_with("note: after(")
                    || l.starts_with("warning: after(")
                    || l.contains(": a hash path opens only")
            })
            .collect()
    }
}

fn md(args: &[&str]) -> Run {
    let out = Command::cargo_bin("md")
        .unwrap()
        .args(args)
        .output()
        .unwrap();
    Run {
        code: out.status.code(),
        stdout: String::from_utf8(out.stdout).unwrap(),
        stderr: String::from_utf8(out.stderr).unwrap(),
    }
}

/// `md` that must succeed, with `notes` as its lines about locks and hashes.
fn says(args: &[&str], notes: &[&str]) -> Run {
    let run = md(args);
    assert_eq!(run.code, Some(0), "{args:?}: {}", run.stderr);
    assert_eq!(run.notes(), notes, "{args:?}: {}", run.stderr);
    run
}

fn compose(locks: &[&str], notes: &[&str]) -> Run {
    let paths: Vec<String> = locks.iter().map(|l| format!("1of1,{l}")).collect();
    let mut args = vec!["compose", "--wrapper", "wsh", "--spend-path", "1of1"];
    for p in &paths {
        args.extend(["--spend-path", p]);
    }
    says(&args, notes)
}

/// The key of the published all-`abandon` phrase at `path`, and its master
/// fingerprint.
fn key(path: &str, network: Network) -> (Xpub, Fingerprint) {
    let phrase = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    let seed = bip39::Mnemonic::parse(phrase).unwrap().to_seed("");
    let secp = Secp256k1::new();
    let master = Xpriv::new_master(network, &seed).unwrap();
    let path = DerivationPath::from_str(path).unwrap();
    let xpriv = master.derive_priv(&secp, &path).unwrap();
    (Xpub::from_priv(&secp, &xpriv), master.fingerprint(&secp))
}

/// The md1 strings `md encode` makes.
fn card(args: &[&str]) -> Vec<String> {
    let run = md(&[&["encode"], args].concat());
    assert_eq!(run.code, Some(0), "{args:?}: {}", run.stderr);
    run.stdout.lines().map(str::to_string).collect()
}

fn on_card(verb: &str, card: &[String], more: &[&str], notes: &[&str]) -> Run {
    let mut args = vec![verb];
    args.extend(card.iter().map(String::as_str));
    args.extend(more);
    says(&args, notes)
}

// ─── compose ────────────────────────────────────────────────────────────

#[test]
fn compose_warns_of_a_past_height() {
    let run = compose(&["after=52560"], &[MAKES_52560]);
    assert_eq!(
        run.stdout,
        "wsh(or_i(pkh(@0/48'/0'/0'/2'/<0;1>/*),and_v(v:pkh(@1/48'/0'/1'/2'/<0;1>/*),after(52560))))\n"
    );
}

#[test]
fn compose_says_what_each_kind_of_lock_means() {
    compose(&["after=20270101"], &[FAR_20270101]);
    compose(&["after=2000000"], &[AHEAD_2000000]);
    compose(&["after=2000000000t"], &[AHEAD_TIME]);
    compose(&["after=1700000000t"], &[MAKES_PAST_TIME]);
}

#[test]
fn locks_come_smallest_first_and_once_each() {
    compose(
        &["after=2000000", "after=52560"],
        &[MAKES_52560, AHEAD_2000000],
    );
    compose(&["after=52560", "after=52560"], &[MAKES_52560]);
}

// ─── encode, and the verbs that read ────────────────────────────────────

#[test]
fn encode_says_it_in_text_and_in_json() {
    says(&["encode", LOCKED], &[MAKES_52560]);
    says(&["encode", LOCKED, "--json"], &[MAKES_52560]);
    says(&["encode", LOCKED, "--network", "signet"], &[TEST_52560]);
    says(
        &["encode", LOCKED, "--network", "signet", "--json"],
        &[TEST_52560],
    );
}

#[test]
fn decode_inspect_and_verify_say_the_lock_is_open() {
    let card = card(&[LOCKED]);
    on_card("decode", &card, &[], &[SHOWS_52560]);
    on_card("decode", &card, &["--json"], &[SHOWS_52560]);
    on_card("inspect", &card, &[], &[SHOWS_52560]);
    on_card("inspect", &card, &["--json"], &[SHOWS_52560]);
    on_card("verify", &card, &["--template", LOCKED], &[SHOWS_52560]);
    on_card(
        "verify",
        &card,
        &["--template", LOCKED, "--network", "signet"],
        &[TEST_52560],
    );
}

#[test]
fn address_and_descriptor_say_it_for_the_network_given() {
    let main = format!("@0={}", key("m/48'/0'/0'/2'", Network::Bitcoin).0);
    let test = format!("@0={}", key("m/48'/1'/0'/2'", Network::Testnet).0);
    let main_card = card(&[ONE_KEY, "--key", &main]);
    for verb in ["address", "descriptor"] {
        on_card(verb, &main_card, &[], &[SHOWS_52560]);
        says(
            &[verb, "--template", ONE_KEY, "--key", &main],
            &[SHOWS_52560],
        );
        says(
            &[
                verb,
                "--template",
                ONE_TEST_KEY,
                "--key",
                &test,
                "--network",
                "signet",
            ],
            &[TEST_52560],
        );
    }
}

#[test]
fn descriptor_emit_md1_speaks_as_of_a_new_card() {
    for (coin, network, chain, line) in [
        (0, "mainnet", Network::Bitcoin, MAKES_52560),
        (1, "signet", Network::Testnet, TEST_52560),
    ] {
        let paths = [format!("48'/{coin}'/0'/2'"), format!("48'/{coin}'/1'/2'")];
        let policy = card(&[&format!(
            "wsh(and_v(v:multi(2,@0/{}/<0;1>/*,@1/{}/<0;1>/*),after(52560)))",
            paths[0], paths[1]
        )]);
        let mut cards = Vec::new();
        for path in &paths {
            let (xpub, fp) = key(&format!("m/{path}"), chain);
            let path = DerivationPath::from_str(path).unwrap();
            let card = mk_codec::KeyCard::new(vec![], Some(fp), path, xpub);
            cards.extend(mk_codec::encode(&card).unwrap());
        }
        let mut more = vec!["--network", network, "--emit", "md1", "--from-mk1"];
        more.extend(cards.iter().map(String::as_str));
        on_card("descriptor", &policy, &more, &[line]);
    }
}

// ─── hash paths ─────────────────────────────────────────────────────────

#[test]
fn every_hash_kind_is_warned_of_and_noted() {
    for (kind, digest) in KINDS {
        let lock = format!("{kind}={digest}");
        compose(&[&lock], &[HASH_MAKES]);
        let template = hashed(kind, digest);
        says(&["encode", &template], &[HASH_MAKES]);
        says(&["encode", &template, "--json"], &[HASH_MAKES]);
        let card = card(&[&template]);
        on_card("decode", &card, &[], &[HASH_SHOWS]);
    }
}

#[test]
fn two_hashes_get_one_line_after_the_locks() {
    let sha = format!("sha256={H32}");
    let ripemd = format!("after=52560,ripemd160={H20}");
    let run = compose(&[&sha, &ripemd], &[MAKES_52560, HASH_MAKES]);
    assert!(
        run.stderr
            .contains(&format!("{MAKES_52560}\n{HASH_MAKES}\n")),
        "{}",
        run.stderr
    );
    let template = format!(
        "wsh(or_i(and_v(v:pkh(@0/48'/0'/0'/2'/<0;1>/*),sha256({H32})),and_v(v:pkh(@1/48'/0'/1'/2'/<0;1>/*),hash160({H20}))))"
    );
    says(&["encode", &template], &[HASH_MAKES]);
}

#[test]
fn a_branch_of_a_thresh_is_read_too() {
    says(
        &[
            "encode",
            "wsh(thresh(2,pk(@0/48'/0'/0'/2'/<0;1>/*),s:pk(@1/48'/0'/1'/2'/<0;1>/*),snl:after(52560)))",
        ],
        &[MAKES_52560],
    );
}

#[test]
fn a_taproot_leaf_is_read_too() {
    let template = format!(
        "tr(@0/48'/0'/0'/2'/<0;1>/*,and_v(v:and_v(v:pk(@1/48'/0'/1'/2'/<0;1>/*),sha256({H32})),after(52560)))"
    );
    says(&["encode", &template], &[MAKES_52560, HASH_MAKES]);
}

// ─── compile ────────────────────────────────────────────────────────────

#[cfg(feature = "cli-compiler")]
#[test]
fn compile_says_both() {
    let policy = format!("and(pk(@0),and(after(52560),sha256({H32})))");
    let args = ["compile", &policy, "--context", "segwitv0"];
    says(&args, &[MAKES_52560, HASH_MAKES]);
    says(
        &[&args[..], &["--json"]].concat(),
        &[MAKES_52560, HASH_MAKES],
    );
    for (kind, digest) in KINDS {
        let policy = format!("and(pk(@0),{kind}({digest}))");
        says(
            &["compile", &policy, "--context", "segwitv0"],
            &[HASH_MAKES],
        );
    }
}

// ─── no lock, no hash, no line ──────────────────────────────────────────

#[test]
fn a_wallet_without_locks_and_hashes_gets_no_line() {
    for template in ["wpkh(@0/<0;1>/*)", "pkh(@0/<0;1>/*)"] {
        says(&["encode", template], &[]);
        let card = card(&[template]);
        on_card("decode", &card, &[], &[]);
    }
}

// ─── the refusal that names after() ─────────────────────────────────────

#[test]
fn a_truncated_older_is_refused_with_what_after_takes() {
    let run = md(&["encode", "wsh(and_v(v:pk(@0/<0;1>/*),older(210000)))"]);
    assert_eq!(run.code, Some(2), "{}", run.stderr);
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        "md: codec error: older(210000) is not what consensus enforces: BIP-68 reads only the low 16 bits (and bit 22 for units), so this locks for 13392 blocks, not 210000. A relative timelock cannot exceed 65535 blocks. For a longer wait use after(), which takes the block height or the Unix time at which the lock opens, not a number of blocks to wait. It then opens for every coin at once, however new\n"
    );
}
