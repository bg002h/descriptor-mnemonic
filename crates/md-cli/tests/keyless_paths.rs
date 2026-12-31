#![allow(missing_docs)]
//! md's warning for a card that can be spent without a key
//! (`md-keyless-warning-silent-mixed-locks`, `md-keyless-warning-older-wrong-wait`).
//!
//! The cards here are ones that `md encode` does not mint, also not with
//! `--experimental`; md-codec writes and reads them, so another program can
//! have made them.
//!
//! `keyless_warning_equals_the_brute_force` reads the claim out of the printed
//! text, waits included, and compares it with trying every nSequence and
//! nLockTime that matters, with every set of known preimages. A larger run:
//! `KEYLESS_POLICIES=20000 KEYLESS_SEED=7 cargo nextest run --locked -p md-cli
//! --test keyless_paths --no-capture`.

use bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
use bitcoin::hashes::{Hash as _, hash160, ripemd160, sha256, sha256d};
use bitcoin::hex::DisplayHex as _;
use bitcoin::secp256k1::Secp256k1;
use bitcoin::{Network, Sequence, absolute};
use md_codec::origin_path::{OriginPath, PathComponent, PathDecl, PathDeclPaths};
use md_codec::tlv::TlvSection;
use md_codec::tree::{Body, InternalKey, Node};
use md_codec::use_site_path::UseSitePath;
use md_codec::{Descriptor, Tag};
use miniscript::expression::{FromTree as _, Tree};
use miniscript::{DefiniteDescriptorKey, Preimage32, Satisfier, hash256};
use std::process::Command;
use std::str::FromStr as _;

const LOCK: &str = " A path there needs no secret at all: once its timelock condition is met, anyone who has this policy and its public keys can spend it.";
const HASH: &str = " Whoever learns a preimage named there can spend that path without a key once any timelock beside it is met. If such a preimage is engraved, THE PLATE IS BEARER ACCESS.";
const TAIL: &str =
    " The card carries no record of how it was made; this is read from the policy itself.";
const UNCHECKED: &str = "warning: md could not check whether this card can be spent with NO key. Check each spend path before you fund this wallet.";
const NOBODY: &str = "warning: NOBODY can ever spend from this card: every path in it asks for something that can never be met. Coins paid to it are lost.";
const PART: &str = " It has bits that BIP 68 does not count: ";

/// Exit code and stderr.
fn md(verb: &str, cards: &[String]) -> (i32, String) {
    let o = Command::new(assert_cmd::cargo::cargo_bin("md"))
        .arg(verb)
        .args(cards)
        .output()
        .expect("invoke md");
    (
        o.status.code().expect("normal exit"),
        String::from_utf8(o.stderr).unwrap(),
    )
}

/// The lines about spending without a key.
fn warnings(stderr: &str) -> Vec<&str> {
    stderr
        .lines()
        .filter(|l| {
            l.contains("with NO key") || l.contains("needs a signature") || l.contains("NOBODY")
        })
        .collect()
}

/// The policy of this card, `tr(NUMS,{pk(@0),or_i(1,after(1073741824))})`, is
/// malleable too, and `md encode` refuses it: whether a path needs no signature
/// does not depend on any other rule. Anyone can take its coins now.
#[test]
fn a_malleable_policy_that_anyone_can_spend_is_named() {
    let cards = [
        "md1plw7ussqyqfdssj55qdzjnxxmgqqqqqqtgpxqypaxd29qqqqqqqw2zd2ws9lzqlgh33k8xg",
        "md1plw7uss8fcfw4j49dk5quwg20f299t8cvv928tm8r85scvxt4mgsqp5j5qaygf6l5u8p0uk",
        "md1plw7ussfa25qu9t0wz6u59977sd68tadgjs23uc4dnv4t489e0vc5x45qqsux2ctfa8sydu",
    ];
    let want = format!(
        "warning: this card can be spent with NO key, NO secret and NO timelock: anyone who has \
         this policy and its public keys can spend it now.{TAIL}"
    );
    for verb in ["decode", "inspect", "bytecode", "address", "descriptor"] {
        assert_lines("malleable", verb, &cards, std::slice::from_ref(&want));
        let (_, err) = md(verb, &cards.map(str::to_string));
        assert!(!err.contains("cannot spend"), "{verb}: {err}");
        assert!(!err.contains("--experimental;"), "{verb}: {err}");
    }
}

/// The warning for one lock that anyone can spend after.
fn one_lock(lock: &str, sentence: &str) -> String {
    format!(
        "warning: this card can be spent with NO key when: {lock}.{LOCK} {lock} {sentence}{TAIL}"
    )
}

fn assert_lines(name: &str, verb: &str, cards: &[&str], want: &[String]) {
    let cards: Vec<String> = cards.iter().map(|c| c.to_string()).collect();
    let (code, err) = md(verb, &cards);
    assert_eq!(code, 0, "{name} {verb}: {err}");
    assert_eq!(warnings(&err), want, "{name} {verb}");
}

const KEYED_MIXED: [&str; 3] = [
    "md1p5p46ssqyq802gggqpsfjnxjjv6uqqqqpyrsqyqqyswqqqqqjq652qqqqqqqs3srq23fn4r78m",
    "md1p5p46ss9ff6p2eph8wftp5uf6f2zcgefcpupmel75q5435j7seugaj5jr7qyc3e22yyh08unc0",
    "md1p5p46ss2pax9ldvcfh2nd3mrsvhjph4dmspsrgteuvkdcdzmg60tuaqn2dsmftmj50ffqq6e",
];

/// Height and time locks in one path of another branch: miniscript gives no
/// policy for such a script, and md said nothing.
#[test]
fn keyless_path_beside_mixed_locks_is_named() {
    let want = [one_lock(
        "older(144)",
        "is 144 blocks after each coin confirms.",
    )];
    for (name, card) in [
        (
            "or_i, older",
            "md1p4rywsqqyq802gggqpsfjnxjjv6uqqqqpyrsqyqqyswqqqqqjqq9p2ztjhrswqc8",
        ),
        (
            "or_i, after",
            "md1pnnjeqqqyq802gggqpsfjnxjjv6mqq85ysrdcnlvcqwqqqqqjqqh4w6ge9xzfxg4",
        ),
        (
            "taproot leaves",
            "md1pjsuwsqq9p802ggrh4yywqqvpy2nxj4xdwqqqqqjpcqzqqzg8qqqqqfqqqjftwnt2v0z4m6",
        ),
        (
            "last part of andor",
            "md1p75ywsqq9p802ggrh4yywqqvz2j3xd92v6uqqqqpyrsqyqqyswqqqqqjqq6wk76jh83arnp",
        ),
    ] {
        for verb in ["decode", "inspect", "bytecode"] {
            assert_lines(name, verb, &[card], &want);
        }
    }
    for verb in ["decode", "inspect", "bytecode", "address", "descriptor"] {
        assert_lines("with keys", verb, &KEYED_MIXED, &want);
    }
    let cards = KEYED_MIXED.map(str::to_string);
    let (_, err) = md("address", &cards);
    assert!(!err.contains("watch-only"), "anyone can spend it: {err}");
}

#[test]
fn keyless_check_that_cannot_be_made_is_said() {
    let itself = "md1pjs87qqqyq802gggqpsfj2fntsqqqqyswqqsqqjqzngfp0enmpzad";
    let both = "md1pluvgsqqyq802gggqpsfj2v5e4cqqqqzg8qqgqqfquqqqq8uqquup478hugrtpq";
    let signed = "md1p7jd4qqqyq802gggqpsfxd9ye4cqqqqzg8qqgqqfqqf63xew3k03790";
    let named = one_lock("older(1008)", "is 1008 blocks after each coin confirms.");
    for verb in ["decode", "inspect", "bytecode"] {
        // No one can ever use the path with mixed locks.
        assert_lines("mixed itself", verb, &[itself], &[]);
        assert_lines("both", verb, &[both], std::slice::from_ref(&named));
        assert_lines(
            "mixed, with a signature",
            verb,
            &[signed],
            &[NOBODY.to_string()],
        );
    }
    // andor(nl:older(144),or_i(older(4194448),older(10)),pk(@0)): the first two
    // open after 144 blocks.
    let older = |v| Node {
        tag: Tag::Older,
        body: Body::Timelock(v),
    };
    let first = node(
        Tag::ZeroNotEqual,
        vec![node(Tag::OrI, vec![zero(), older(144)])],
    );
    let second = node(Tag::OrI, vec![older(TIME | 144), older(10)]);
    let key = Node {
        tag: Tag::PkK,
        body: Body::KeyArg { index: 0 },
    };
    let wallet = node(Tag::Wsh, vec![node(Tag::AndOr, vec![first, second, key])]);
    let cards = card(&wallet, 1, None);
    let cards: Vec<&str> = cards.iter().map(String::as_str).collect();
    assert_lines("andor", "decode", &cards, &[UNCHECKED.to_string()]);
}

/// md cannot read these scripts at all, or finds the open path in a plain `sh()`.
#[test]
fn keyless_check_of_unreadable_and_plain_sh_cards_is_said() {
    let older = |v| Node {
        tag: Tag::Older,
        body: Body::Timelock(v),
    };
    let key = || Node {
        tag: Tag::PkK,
        body: Body::KeyArg { index: 0 },
    };
    let verify = |n| node(Tag::Verify, vec![n]);
    let raw_hash = Node {
        tag: Tag::RawPkH,
        body: Body::Hash160Body([7; 20]),
    };
    // With bit 31 the chain skips the lock (BIP 112): this path is open now.
    let bit_31 = node(Tag::OrI, vec![key(), older((1 << 31) | 144)]);
    let no_wait = node(Tag::OrI, vec![key(), older(0)]);
    let badly_typed = node(Tag::OrB, vec![key(), older(144)]);
    let raw = node(Tag::AndV, vec![verify(raw_hash), key()]);
    for (name, script) in [
        ("bit 31", bit_31),
        ("older(0)", no_wait),
        ("badly typed", badly_typed),
        ("raw key hash", raw),
    ] {
        let cards = card(&node(Tag::Wsh, vec![script]), 1, None);
        let cards: Vec<&str> = cards.iter().map(String::as_str).collect();
        for verb in ["decode", "inspect", "bytecode"] {
            assert_lines(name, verb, &cards, &[UNCHECKED.to_string()]);
        }
    }
    let mixed = node(Tag::AndV, vec![verify(older(TIME | 144)), older(144)]);
    let signed = node(Tag::AndV, vec![verify(key()), mixed]);
    let script = node(Tag::OrI, vec![signed, older(144)]);
    let cards = card(&node(Tag::Sh, vec![script]), 1, None);
    let cards: Vec<&str> = cards.iter().map(String::as_str).collect();
    let want = one_lock("older(144)", "is 144 blocks after each coin confirms.");
    assert_lines("plain sh", "decode", &cards, &[want]);
}

/// BIP 68: the low 16 bits are the wait and bit 22 is its unit.
#[test]
fn keyless_warning_gives_the_wait_of_the_chain() {
    let part = |bits: &str| format!("{PART}{bits}.");
    for (card, lock, sentence) in [
        (
            "md1p69m4qqqyq802gggqpsfj2wqqq8llu93q3hyqty6aaj",
            "older(65535)",
            "is 65535 blocks after each coin confirms.".to_string(),
        ),
        (
            "md1pnxh3qqqyq802gggqpsfj2wqqqgqqqgc4htf3ysjz9u",
            "older(65536)",
            format!(
                "is 0 blocks after each coin confirms, so this lock is open at once.{}",
                part("0x00010000")
            ),
        ),
        // The card of the SeedHammer report.
        (
            "md1pjs4hsqqyqfdsssj5qqcyexznsqqzqqpqq8ve8p7cjsd0x5",
            "older(65537)",
            format!("is 1 block after each coin confirms.{}", part("0x00010000")),
        ),
        (
            "md1pnxcjsqqyq802gggqpsfj2wqqqgqjql2rruquqdfjkw",
            "older(65680)",
            format!(
                "is 144 blocks after each coin confirms.{}",
                part("0x00010000")
            ),
        ),
        (
            "md1pm5nasqqyq802gggqpsfj2wqqsqqqq9kzna405w54nu",
            "older(4194304)",
            "is 0 seconds after each coin confirms, so this lock is open at once.".to_string(),
        ),
        (
            "md1pnahhsqqyq802gggqpsfj2wqqsgqjqrtll40cyhymfv",
            "older(4259984)",
            format!(
                "is 73728 seconds after each coin confirms.{}",
                part("0x00010000")
            ),
        ),
        (
            "md1p3cnzsqqyq802gggqpsfj2wqpqqqjq6vw5agx90uzx7",
            "older(8388752)",
            format!(
                "is 144 blocks after each coin confirms.{}",
                part("0x00800000")
            ),
        ),
    ] {
        assert_lines(lock, "decode", &[card], &[one_lock(lock, &sentence)]);
    }
}

/// BIP 112: with bit 31 in the script's number the chain skips the check, so
/// the low bits are no wait.
#[test]
fn a_lock_with_bit_31_is_not_said_to_wait() {
    let older = |v| Node {
        tag: Tag::Older,
        body: Body::Timelock(v),
    };
    let key = Node {
        tag: Tag::PkK,
        body: Body::KeyArg { index: 0 },
    };
    for v in [(1 << 31) | 144, (1 << 31) | TIME | 1] {
        let script = node(Tag::OrI, vec![key.clone(), older(v)]);
        let cards = card(&node(Tag::Wsh, vec![script]), 1, None);
        for verb in ["decode", "inspect"] {
            let (code, err) = md(verb, &cards);
            assert_eq!(code, 0, "{err}");
            let says = format!(
                "warning: older({v}) does not wait at all: it has bit 31, and the chain skips \
                 such a lock (BIP 112)."
            );
            assert_eq!(err.matches(&says).count(), 1, "{verb}: {err}");
            assert!(!err.contains("this lock waits"), "{verb}: {err}");
        }
    }
}

// ─── The random comparison ──────────────────────────────────────────────

/// splitmix64
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u32) -> u32 {
        (self.next() % u64::from(n)) as u32
    }
    fn range(&mut self, from: u32, to: u32) -> u32 {
        from + self.below(to - from + 1)
    }
    fn chance(&mut self, percent: u32) -> bool {
        self.below(100) < percent
    }
    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len() as u32) as usize]
    }
}

/// Which units one policy uses.
#[derive(Clone, Copy)]
enum Units {
    Heights,
    Times,
    Either,
}

const HASHES: [Tag; 4] = [Tag::Sha256, Tag::Hash256, Tag::Ripemd160, Tag::Hash160];

fn preimage(id: usize) -> [u8; 32] {
    [id as u8 + 1; 32]
}

fn digest(id: usize) -> Vec<u8> {
    let p = preimage(id);
    match HASHES[id] {
        Tag::Sha256 => sha256::Hash::hash(&p).to_byte_array().to_vec(),
        Tag::Hash256 => sha256d::Hash::hash(&p).to_byte_array().to_vec(),
        Tag::Ripemd160 => ripemd160::Hash::hash(&p).to_byte_array().to_vec(),
        _ => hash160::Hash::hash(&p).to_byte_array().to_vec(),
    }
}

/// Makes well-typed miniscript, as md-codec's tree. `b`, `du` and `v` give the
/// miniscript types B, Bdu and V.
struct Maker {
    rng: Rng,
    tap: bool,
    older: Units,
    after: Units,
    /// Percent of the places for a B that get [`Maker::mixed`].
    mixes: u32,
    keys: u8,
    liana: bool,
}

fn node(tag: Tag, children: Vec<Node>) -> Node {
    Node {
        tag,
        body: Body::Children(children),
    }
}

fn zero() -> Node {
    Node {
        tag: Tag::False,
        body: Body::Empty,
    }
}

impl Maker {
    /// A W: `a:` over a Bdu, or `s:` over a Bdu that takes one stack item.
    fn w(&mut self, depth: u32) -> Node {
        if self.rng.chance(40) {
            let one = if self.rng.chance(50) {
                let index = self.key();
                Node {
                    tag: Tag::PkK,
                    body: Body::KeyArg { index },
                }
            } else if self.rng.chance(50) {
                self.hash()
            } else {
                // s:nl:older
                let either = node(Tag::OrI, vec![zero(), self.lock()]);
                node(Tag::ZeroNotEqual, vec![either])
            };
            return node(Tag::Swap, vec![one]);
        }
        let child = self.du(depth);
        node(Tag::Alt, vec![child])
    }

    /// nj:and_v(v:X,B) with X a key or a hash, so that the first item is not 0.
    fn j(&mut self, depth: u32) -> Node {
        let index = self.rng.below(2);
        let first = if index == 0 {
            self.hash()
        } else {
            self.signature_n()
        };
        let rest = self.b(depth);
        let both = node(Tag::AndV, vec![node(Tag::Verify, vec![first]), rest]);
        node(Tag::ZeroNotEqual, vec![node(Tag::NonZero, vec![both])])
    }

    fn signature_n(&mut self) -> Node {
        let index = self.key();
        Node {
            tag: Tag::PkH,
            body: Body::KeyArg { index },
        }
    }

    fn key(&mut self) -> u8 {
        if self.keys > 0 && self.rng.chance(8) {
            return self.rng.below(u32::from(self.keys)) as u8;
        }
        self.keys += 1;
        self.keys - 1
    }

    fn signature(&mut self) -> Node {
        if self.rng.chance(25) {
            let most = if self.rng.chance(10) { 12 } else { 3 };
            let n = self.rng.range(1, most);
            let indices = (0..n).map(|_| self.key()).collect();
            let sorted = self.rng.chance(50) && !self.liana;
            let tag = match (self.tap, sorted) {
                (true, true) => Tag::SortedMultiA,
                (true, false) => Tag::MultiA,
                (false, true) => Tag::SortedMulti,
                (false, false) => Tag::Multi,
            };
            let k = self.rng.range(1, n) as u8;
            return Node {
                tag,
                body: Body::MultiKeys { k, indices },
            };
        }
        let tag = self.rng.pick(&[Tag::PkK, Tag::PkK, Tag::PkH]);
        let index = self.key();
        Node {
            tag,
            body: Body::KeyArg { index },
        }
    }

    fn hash(&mut self) -> Node {
        let id = self.rng.below(4) as usize;
        let d = digest(id);
        let body = match d.len() {
            32 => Body::Hash256Body(d.try_into().unwrap()),
            _ => Body::Hash160Body(d.try_into().unwrap()),
        };
        Node {
            tag: HASHES[id],
            body,
        }
    }

    fn lock(&mut self) -> Node {
        let time = |rng: &mut Rng, units| match units {
            Units::Heights => false,
            Units::Times => true,
            Units::Either => rng.chance(50),
        };
        let (tag, value) = if self.rng.chance(65) {
            let time = time(&mut self.rng, self.older);
            let wait = match self.rng.below(10) {
                0 => 0,
                1 => 65535,
                2..=5 => self.rng.range(1, 5),
                _ => self.rng.range(1, 65535),
            };
            // Bits that BIP 68 does not read: 16 to 21 and 23 to 30.
            let junk = if wait == 0 || self.rng.chance(25) {
                (self.rng.next() as u32) & 0x7fbf_0000
            } else {
                0
            };
            let value = wait | junk | if time { 1 << 22 } else { 0 };
            // older(0) is no card: md refuses it.
            (Tag::Older, if value == 0 { 1 << 16 } else { value })
        } else if time(&mut self.rng, self.after) {
            let any = self.rng.range(500_000_000, 0x7fff_ffff);
            let v = self.rng.pick(&[500_000_000, 0x7fff_ffff, any, any, any]);
            (Tag::After, v)
        } else {
            let any = self.rng.range(1, 499_999_999);
            let v = self.rng.pick(&[1, 499_999_999, any, any, any]);
            (Tag::After, v)
        };
        Node {
            tag,
            body: Body::Timelock(value),
        }
    }

    /// Two locks of one kind, one a height and one a time, in one path: nobody
    /// can open it. With a signature beside them, or without.
    fn mixed(&mut self) -> Node {
        let (tag, height, time) = if self.rng.chance(50) {
            (Tag::Older, 144, TIME | 144)
        } else {
            (Tag::After, 1_000_000, 1_700_000_000)
        };
        let lock = |v| Node {
            tag,
            body: Body::Timelock(v),
        };
        let both = node(
            Tag::AndV,
            vec![node(Tag::Verify, vec![lock(height)]), lock(time)],
        );
        if self.rng.chance(50) {
            return both;
        }
        let signature = node(Tag::Verify, vec![self.signature()]);
        node(Tag::AndV, vec![signature, both])
    }

    fn b(&mut self, depth: u32) -> Node {
        if self.rng.chance(self.mixes) {
            return self.mixed();
        }
        if depth == 0 {
            return match self.rng.below(20) {
                0 => zero(),
                1 => Node {
                    tag: Tag::True,
                    body: Body::Empty,
                },
                2..=9 => self.lock(),
                10..=12 => self.hash(),
                _ => self.signature(),
            };
        }
        let d = depth - 1;
        match self.rng.below(9) {
            0..=2 => {
                let first = self.v(d);
                node(Tag::AndV, vec![first, self.b(d)])
            }
            3 | 4 => {
                let first = self.b(d);
                node(Tag::OrI, vec![first, self.b(d)])
            }
            5 => {
                let first = self.du(d);
                let second = self.b(d);
                node(Tag::AndOr, vec![first, second, self.b(d)])
            }
            6 => {
                let first = self.du(d);
                node(Tag::OrD, vec![first, self.b(d)])
            }
            7 => {
                let first = self.b(d);
                let second = self.b(d);
                node(Tag::AndB, vec![first, node(Tag::Alt, vec![second])])
            }
            _ => self.du(depth),
        }
    }

    fn du(&mut self, depth: u32) -> Node {
        if depth == 0 {
            return match self.rng.below(10) {
                0..=3 => self.signature(),
                4 => node(Tag::NonZero, vec![self.hash()]),
                5 | 6 => self.hash(),
                // ndv:older(n)
                7 => {
                    let lock = self.lock();
                    let dv = node(Tag::DupIf, vec![node(Tag::Verify, vec![lock])]);
                    node(Tag::ZeroNotEqual, vec![dv])
                }
                // nl:older(n)
                _ => {
                    let either = node(Tag::OrI, vec![zero(), self.lock()]);
                    node(Tag::ZeroNotEqual, vec![either])
                }
            };
        }
        let d = depth - 1;
        if self.rng.chance(12) {
            return self.j(d);
        }
        match self.rng.below(6) {
            0..=2 => {
                let n = self.rng.range(2, 4);
                let children = (0..n)
                    .map(|i| if i == 0 { self.du(d) } else { self.w(d) })
                    .collect();
                let k = self.rng.range(1, n) as u8;
                Node {
                    tag: Tag::Thresh,
                    body: Body::Variable { k, children },
                }
            }
            3 => {
                let first = self.du(d);
                let second = self.w(d);
                node(Tag::OrB, vec![first, second])
            }
            4 => {
                let any = self.b(d);
                node(Tag::ZeroNotEqual, vec![node(Tag::OrI, vec![any, zero()])])
            }
            _ => self.du(0),
        }
    }

    fn v(&mut self, depth: u32) -> Node {
        if depth > 0 && self.rng.chance(20) {
            let first = self.du(depth - 1);
            return node(Tag::OrC, vec![first, self.v(depth - 1)]);
        }
        node(Tag::Verify, vec![self.b(depth)])
    }

    fn leaves(&mut self, depth: u32) -> Node {
        if depth > 0 && self.rng.chance(60) {
            let first = self.leaves(depth - 1);
            return node(Tag::TapTree, vec![first, self.leaves(depth - 1)]);
        }
        let deep = self.rng.below(3);
        self.b(deep)
    }

    fn wallet(&mut self) -> Node {
        if self.tap {
            self.liana = self.rng.chance(20);
            let internal_key = if self.liana {
                InternalKey::LianaUnspendable
            } else if self.rng.chance(50) {
                InternalKey::NumsPoint
            } else {
                InternalKey::Slot(self.key())
            };
            let tree = Some(Box::new(self.leaves(3)));
            return Node {
                tag: Tag::Tr,
                body: Body::Tr { internal_key, tree },
            };
        }
        let deep = self.rng.range(1, 4);
        let script = self.b(deep);
        match self.rng.below(6) {
            0 => node(Tag::Sh, vec![node(Tag::Wsh, vec![script])]),
            1 => node(Tag::Sh, vec![script]),
            _ => node(Tag::Wsh, vec![script]),
        }
    }
}

/// One try to spend: what the transaction says, and the preimages known.
#[derive(Clone, Copy, Debug)]
struct Spend {
    sequence: u32,
    lock_time: u32,
    known: u32,
    /// With a signature of every key.
    signed: bool,
}

const TIME: u32 = 1 << 22;
const LOCK_TIMES: u32 = 500_000_000;

/// Whether the script passes: BIP 112 for `older`, BIP 65
/// for `after`.
fn passes(n: &Node, s: Spend) -> bool {
    let all = |c: &[Node]| c.iter().all(|c| passes(c, s));
    let any = |c: &[Node]| c.iter().any(|c| passes(c, s));
    match (&n.tag, &n.body) {
        (Tag::Older, Body::Timelock(v)) => {
            s.sequence & (1 << 31) == 0
                && s.sequence & TIME == v & TIME
                && v & 0xffff <= s.sequence & 0xffff
        }
        (Tag::After, Body::Timelock(v)) => {
            s.sequence != u32::MAX
                && (*v < LOCK_TIMES) == (s.lock_time < LOCK_TIMES)
                && *v <= s.lock_time
        }
        (Tag::True, _) => true,
        (Tag::False, _) => false,
        (_, Body::KeyArg { .. } | Body::MultiKeys { .. }) => s.signed,
        (tag, Body::Hash256Body(_) | Body::Hash160Body(_)) => {
            let id = HASHES.iter().position(|h| h == tag).unwrap();
            s.known & (1 << id) != 0
        }
        (Tag::AndV | Tag::AndB, Body::Children(c)) => all(c),
        (Tag::AndOr, Body::Children(c)) => all(&c[..2]) || passes(&c[2], s),
        (Tag::Thresh, Body::Variable { k, children }) => {
            children.iter().filter(|c| passes(c, s)).count() >= usize::from(*k)
        }
        // The or-forms, the wrappers, the script types and taproot trees.
        (_, Body::Children(c)) => any(c),
        (Tag::Tr, Body::Tr { internal_key, tree }) => {
            s.signed && matches!(internal_key, InternalKey::Slot(_))
                || tree.as_ref().is_some_and(|t| passes(t, s))
        }
        other => panic!("not made here: {other:?}"),
    }
}

/// Whether some path needs no signature, each lock and each preimage granted.
fn some_path_needs_no_key(n: &Node) -> bool {
    let count = |c: &[Node]| c.iter().filter(|c| some_path_needs_no_key(c)).count();
    match (&n.tag, &n.body) {
        (Tag::False, _) | (_, Body::KeyArg { .. } | Body::MultiKeys { .. }) => false,
        (Tag::True, _) => true,
        (_, Body::Timelock(_) | Body::Hash256Body(_) | Body::Hash160Body(_)) => true,
        (Tag::AndV | Tag::AndB, Body::Children(c)) => count(c) == c.len(),
        (Tag::AndOr, Body::Children(c)) => count(&c[..2]) == 2 || count(&c[2..]) == 1,
        (Tag::Thresh, Body::Variable { k, children }) => count(children) >= usize::from(*k),
        (_, Body::Children(c)) => count(c) > 0,
        (Tag::Tr, Body::Tr { tree, .. }) => {
            tree.as_ref().is_some_and(|t| some_path_needs_no_key(t))
        }
        other => panic!("not made here: {other:?}"),
    }
}

fn has_nonzero(n: &Node) -> bool {
    n.tag == Tag::NonZero
        || match &n.body {
            Body::Children(c) | Body::Variable { children: c, .. } => c.iter().any(has_nonzero),
            Body::Tr { tree: Some(t), .. } => has_nonzero(t),
            _ => false,
        }
}

fn collect(n: &Node, locks: &mut Vec<(Tag, u32)>, hashes: &mut u32) {
    match &n.body {
        Body::Timelock(v) => locks.push((n.tag, *v)),
        Body::Hash256Body(_) | Body::Hash160Body(_) => {
            *hashes |= 1 << HASHES.iter().position(|h| *h == n.tag).unwrap();
        }
        Body::Children(c) | Body::Variable { children: c, .. } => {
            c.iter().for_each(|c| collect(c, locks, hashes));
        }
        Body::Tr { tree: Some(t), .. } => collect(t, locks, hashes),
        _ => {}
    }
}

/// The chain as the spender finds it: the age of the coin in blocks and in
/// units of 512 seconds, the height and the median time; and what he knows.
#[derive(Clone, Copy, Debug)]
struct Chain {
    blocks: u32,
    units: u32,
    height: u32,
    time: u32,
    known: u32,
    signed: bool,
}

/// Whether anything the spender may write into the transaction lets the
/// script pass: BIP 68 and the lock time rule say what he may write.
fn spendable(wallet: &Node, sequences: &[u32], lock_times: &[u32], c: Chain) -> bool {
    sequences.iter().any(|&sequence| {
        let aged = sequence & (1 << 31) != 0
            || sequence & 0xffff
                <= if sequence & TIME != 0 {
                    c.units
                } else {
                    c.blocks
                };
        aged && lock_times.iter().any(|&lock_time| {
            let final_now = lock_time == 0
                || sequence == u32::MAX
                || lock_time
                    < if lock_time < LOCK_TIMES {
                        c.height
                    } else {
                        c.time
                    };
            final_now
                && passes(
                    wallet,
                    Spend {
                        sequence,
                        lock_time,
                        known: c.known,
                        signed: c.signed,
                    },
                )
        })
    })
}

/// What the printed warning claims at `c`, by its own words: the policy after
/// "when:", with each lock's wait as its sentence gives it.
fn claimed(policy: &str, line: &str, c: Chain) -> bool {
    let (name, rest) = policy.split_once('(').expect("a named condition");
    let inner = rest.strip_suffix(')').expect("a closed condition");
    let sentence = |lead: String| {
        let at = line
            .find(&lead)
            .unwrap_or_else(|| panic!("no {lead:?} in {line}"));
        &line[at + lead.len()..]
    };
    let number = |text: &str| -> u32 { text.split(' ').next().unwrap().parse().unwrap() };
    match name {
        "older" => {
            let said = sentence(format!(" older({inner}) is "));
            let wait = number(said);
            let end = match wait {
                0 => ", so this lock is open at once.",
                _ => ".",
            };
            let bits = inner.parse::<u32>().unwrap() & !(TIME | 0xffff);
            let end = match bits {
                0 => end.to_string(),
                _ => format!("{end}{PART}0x{bits:08x}."),
            };
            let after = said.split(end.as_str()).next().unwrap();
            assert!(said.len() > after.len(), "{end:?} is not said: {line}");
            assert!(
                bits != 0 || !said[after.len() + end.len()..].starts_with(PART),
                "{line}"
            );
            if after
                == format!(
                    "{wait} {} after each coin confirms",
                    if wait == 1 { "block" } else { "blocks" }
                )
            {
                c.blocks >= wait
            } else {
                assert_eq!(after, format!("{wait} seconds after each coin confirms"));
                c.units * 512 >= wait
            }
        }
        "after" => {
            let said = sentence(format!(" after({inner}) is "));
            if let Some(height) = said.strip_prefix("block height ") {
                c.height > height.split(',').next().unwrap().parse().unwrap()
            } else {
                let time = said.strip_prefix("Unix time ").expect("height or time");
                c.time > time.split(';').next().unwrap().parse().unwrap()
            }
        }
        "sha256" | "hash256" | "ripemd160" | "hash160" => {
            let id = (0..4)
                .find(|id| digest(*id).to_lower_hex_string() == inner)
                .expect("a hash of this policy");
            c.known & (1 << id) != 0
        }
        _ => {
            let mut parts = Vec::new();
            let (mut depth, mut start) = (0, 0);
            for (i, ch) in inner.char_indices() {
                match ch {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    ',' if depth == 0 => {
                        parts.push(&inner[start..i]);
                        start = i + 1;
                    }
                    _ => {}
                }
            }
            parts.push(&inner[start..]);
            let k = match name {
                "and" => parts.len(),
                "or" => 1,
                "thresh" => parts.remove(0).parse().unwrap(),
                other => panic!("{other}: {line}"),
            };
            parts.iter().filter(|p| claimed(p, line, c)).count() >= k
        }
    }
}

/// The preimages in `Spend::known`, for miniscript's own satisfier.
struct Known(u32);

impl Known {
    fn get(&self, tag: Tag) -> Option<Preimage32> {
        let id = HASHES.iter().position(|h| *h == tag).unwrap();
        (self.0 & (1 << id) != 0).then(|| preimage(id))
    }
}

impl Satisfier<DefiniteDescriptorKey> for Known {
    fn lookup_sha256(&self, _: &sha256::Hash) -> Option<Preimage32> {
        self.get(Tag::Sha256)
    }
    fn lookup_hash256(&self, _: &hash256::Hash) -> Option<Preimage32> {
        self.get(Tag::Hash256)
    }
    fn lookup_ripemd160(&self, _: &ripemd160::Hash) -> Option<Preimage32> {
        self.get(Tag::Ripemd160)
    }
    fn lookup_hash160(&self, _: &hash160::Hash) -> Option<Preimage32> {
        self.get(Tag::Hash160)
    }
}

fn xpub(i: u8) -> Xpub {
    let words = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                 abandon about";
    let seed = bip39::Mnemonic::parse(words).unwrap().to_seed("");
    let secp = Secp256k1::new();
    let path = DerivationPath::from_str(&format!("m/48'/0'/{i}'/2'")).unwrap();
    let key = Xpriv::new_master(Network::Bitcoin, &seed)
        .and_then(|m| m.derive_priv(&secp, &path))
        .unwrap();
    Xpub::from_priv(&secp, &key)
}

const MOST_KEYS: u8 = 28;

fn card(tree: &Node, keys: u8, xpubs: Option<&[Xpub]>) -> Vec<String> {
    let origin = |i: u32| OriginPath {
        components: [48, 0, i, 2]
            .map(|value| PathComponent {
                hardened: true,
                value,
            })
            .to_vec(),
    };
    let mut tlv = TlvSection::new_empty();
    tlv.pubkeys = xpubs.map(|x| {
        let bytes = |x: &Xpub| {
            let mut out = [0u8; 65];
            out[..32].copy_from_slice(x.chain_code.as_ref());
            out[32..].copy_from_slice(&x.public_key.serialize());
            out
        };
        (0..keys)
            .map(|i| (i, bytes(&x[usize::from(i)])))
            .map(|(i, k)| (i, md_codec::AccountKey::with_unknown_parent(k)))
            .collect()
    });
    let paths = if keys == 1 {
        PathDeclPaths::Shared(origin(0))
    } else {
        PathDeclPaths::Divergent((0..keys).map(|i| origin(i.into())).collect())
    };
    let d = Descriptor {
        n: keys,
        path_decl: PathDecl { n: keys, paths },
        use_site_path: UseSitePath::standard_multipath(),
        tree: tree.clone(),
        tlv,
    };
    md_codec::chunk::split_unadmitted(&d).expect("a card")
}

#[derive(Default, Debug)]
struct Counts {
    policies: usize,
    named: usize,
    named_and_unchecked: usize,
    unchecked: usize,
    nobody: usize,
    nothing_said: usize,
    every_path_needs_a_key: usize,
    with_keys: usize,
    states: usize,
    satisfier_agrees: usize,
    sh_too_long: usize,
}

/// One random policy; an error says what is wrong with md's lines for it.
fn compare(seed: u64, xpubs: &[Xpub], counts: &mut Counts) -> Result<(), String> {
    let mut rng = Rng(seed);
    let tap = rng.chance(35);
    let units = [Units::Heights, Units::Times, Units::Either];
    let (older, after) = (rng.pick(&units), rng.pick(&units));
    let mixes = rng.pick(&[0, 0, 25]);
    let mut maker = Maker {
        rng,
        tap,
        older,
        after,
        mixes,
        keys: 0,
        liana: false,
    };
    let (wallet, locks, hashes) = loop {
        maker.keys = 0;
        let wallet = maker.wallet();
        let (mut locks, mut hashes) = (Vec::new(), 0);
        collect(&wallet, &mut locks, &mut hashes);
        if (1..=MOST_KEYS).contains(&maker.keys)
            && locks.len() <= 12
            && locks.len() + hashes as usize > 0
        {
            break (wallet, locks, hashes);
        }
    };
    let keys = maker.keys;
    let mut rng = maker.rng;

    let cards = card(&wallet, keys, None);
    let out = Command::new(assert_cmd::cargo::cargo_bin("md"))
        .arg("decode")
        .args(&cards)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let err = String::from_utf8(out.stderr).unwrap();
    let template = text.lines().next().unwrap_or_default();
    let fail = |what: &str| Err(format!("{what}\nseed {seed}\n{template}\n{err}{cards:?}"));
    if out.status.code() != Some(0) {
        return fail("md decode refuses the card");
    }

    // What the spender may write: each wait and each lock time of the policy,
    // no lock, and the two values that switch the rules off.
    let mut sequences = vec![0, TIME, u32::MAX, u32::MAX - 1];
    let mut lock_times = vec![0];
    let (mut blocks, mut spans) = (vec![0], vec![0]);
    let (mut heights, mut times) = (vec![1], vec![1]);
    for (tag, v) in &locks {
        let wait = v & 0xffff;
        if *tag == Tag::After {
            lock_times.push(*v);
            let bounds = if *v < LOCK_TIMES {
                &mut heights
            } else {
                &mut times
            };
            bounds.extend([*v, v + 1]);
        } else {
            sequences.push(v & (TIME | 0xffff));
            let bounds = if v & TIME == 0 {
                &mut blocks
            } else {
                &mut spans
            };
            bounds.extend([wait.saturating_sub(1), wait]);
        }
    }

    // The brute force and miniscript's satisfier agree on the script itself.
    // Not asked for `j:`: this miniscript has no way to leave a `j:` unsatisfied,
    // though BIP 379 gives one (an empty push).
    let mut script = template.replace(
        "UNSPENDABLE(liana)",
        "50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0",
    );
    for i in (0..keys).rev() {
        let key = if tap {
            xpubs[usize::from(i)]
                .public_key
                .x_only_public_key()
                .0
                .to_string()
        } else {
            xpubs[usize::from(i)].public_key.to_string()
        };
        script = script.replace(&format!("@{i}/<0;1>/*"), &key);
    }
    let tree = Tree::from_str(&script).unwrap();
    let Ok(built) = miniscript::Descriptor::<DefiniteDescriptorKey>::from_tree(tree.root()) else {
        // A plain sh() script of more than 520 bytes: nobody can spend it.
        if template.starts_with("sh(") && warnings(&err) == [UNCHECKED] {
            counts.sh_too_long += 1;
            return Ok(());
        }
        return fail("the policy made here is not well typed");
    };
    let tries = if has_nonzero(&wallet) { 0 } else { 40 };
    for _ in 0..tries {
        let s = Spend {
            sequence: rng.pick(&sequences),
            lock_time: rng.pick(&lock_times),
            known: rng.next() as u32 & hashes,
            signed: false,
        };
        let lock_time = if s.sequence == u32::MAX {
            0
        } else {
            s.lock_time
        };
        let by_miniscript = built
            .get_satisfaction_mall((
                Sequence(s.sequence),
                absolute::LockTime::from_consensus(lock_time),
                Known(s.known),
            ))
            .is_ok();
        if by_miniscript != passes(&wallet, s) {
            return fail(&format!(
                "the judges differ at {s:?}: miniscript {by_miniscript}"
            ));
        }
        counts.satisfier_agrees += 1;
    }

    let lines = warnings(&err);
    let unchecked = lines.contains(&UNCHECKED);
    let named: Vec<&&str> = lines.iter().filter(|l| **l != UNCHECKED).collect();
    let nobody = !spendable(
        &wallet,
        &sequences,
        &lock_times,
        Chain {
            blocks: 0xffff,
            units: 0xffff,
            height: LOCK_TIMES,
            time: u32::MAX,
            known: hashes,
            signed: true,
        },
    );
    if nobody != (lines == [NOBODY]) {
        return fail(&format!(
            "NOBODY can spend it is {nobody}, and md says else"
        ));
    }
    if nobody {
        let cards = card(&wallet, keys, Some(xpubs));
        for verb in ["address", "descriptor"] {
            let (code, keyed) = md(verb, &cards);
            if code == 0 {
                return fail(&format!("md {verb} renders it: {keyed}"));
            }
        }
        counts.nobody += 1;
        return Ok(());
    }
    if named.len() > 1 {
        return fail("two warnings");
    }
    if !some_path_needs_no_key(&wallet) {
        counts.every_path_needs_a_key += 1;
        if !lines.is_empty() {
            return fail("NOISE: a warning, and every path needs a key");
        }
    }
    let claim = |c: Chain| {
        named.first().is_some_and(|line| {
            if line.contains("with NO key, NO secret and NO timelock:") {
                return true;
            }
            let from = line.find("NO key when: ").expect("a condition") + "NO key when: ".len();
            let to = from + line[from..].find(". ").unwrap();
            claimed(&line[from..to], line, c)
        })
    };
    let open = |c: Chain| spendable(&wallet, &sequences, &lock_times, c);
    let check = |c: Chain| match (claim(c), open(c)) {
        (true, false) => fail(&format!("WRONG: said to be open, and it is not, at {c:?}")),
        (false, true) if !unchecked => fail(&format!("SILENT: open, and not said, at {c:?}")),
        _ => Ok(()),
    };
    let last = |known| Chain {
        blocks: 0xffff,
        units: 0xffff,
        height: LOCK_TIMES,
        time: u32::MAX,
        known,
        signed: false,
    };
    let mut ever = false;
    for known in (0..16).filter(|k| k & !hashes == 0) {
        check(last(known))?;
        ever |= open(last(known));
    }
    for _ in 0..200 {
        check(Chain {
            blocks: rng.pick(&blocks),
            units: rng.pick(&spans),
            height: rng.pick(&heights),
            time: rng.pick(&times),
            known: rng.next() as u32 & hashes,
            signed: false,
        })?;
        counts.states += 1;
    }
    if unchecked && !ever {
        return fail("NOISE: could not check, and no path without a key ever opens");
    }
    if let Some(line) = named.first().filter(|l| l.contains("NO key when: ")) {
        if line.contains(LOCK) != claim(last(0)) {
            return fail("the sentence on a path without any secret");
        }
        let policy = line.split(LOCK).next().unwrap().split(HASH).next().unwrap();
        let hashed = policy.contains("sha256(")
            || policy.contains("hash256(")
            || policy.contains("ripemd160(")
            || policy.contains("hash160(");
        if line.contains(HASH) != hashed {
            return fail("the sentence on preimages");
        }
    }

    // A card with its keys gets the same lines, and no word that it cannot
    // spend.
    if rng.chance(30) {
        let cards = card(&wallet, keys, Some(xpubs));
        for verb in ["address", "descriptor", "inspect", "bytecode"] {
            let (code, keyed) = md(verb, &cards);
            if code != 0 {
                // Refused: a tap leaf that can never be satisfied, a sortedmulti
                // below the top, and one key at two places.
                if keyed.contains("--allow-invalid-miniscript")
                    || keyed.contains("No flag renders it")
                    || keyed.contains("declines to mint or compose this shape")
                {
                    continue;
                }
                return fail(&format!("md {verb} with keys: {keyed}"));
            }
            if warnings(&keyed) != lines {
                return fail(&format!("md {verb} says something else: {keyed}"));
            }
            let said = !lines.is_empty() || keyed.contains("is not valid miniscript");
            if keyed.contains("watch-only") == said {
                return fail(&format!("md {verb}, the watch-only note: {keyed}"));
            }
            if keyed.contains("cannot spend") && some_path_needs_no_key(&wallet) && ever {
                return fail(&format!("md {verb} says cannot spend: {keyed}"));
            }
        }
        counts.with_keys += 1;
    }

    counts.policies += 1;
    counts.named += usize::from(!named.is_empty() && !unchecked);
    counts.named_and_unchecked += usize::from(!named.is_empty() && unchecked);
    counts.unchecked += usize::from(named.is_empty() && unchecked);
    counts.nothing_said += usize::from(lines.is_empty());
    Ok(())
}

#[test]
fn keyless_warning_equals_the_brute_force() {
    let from_env = |name: &str| std::env::var(name).ok().map(|v| v.parse::<u64>().unwrap());
    let policies = from_env("KEYLESS_POLICIES").unwrap_or(1000);
    let seed = from_env("KEYLESS_SEED").unwrap_or(1224) << 32;
    let xpubs: Vec<Xpub> = (0..MOST_KEYS).map(xpub).collect();
    let workers = 8;
    let results: Vec<(Counts, Vec<String>)> = std::thread::scope(|scope| {
        let run = |w: u64| {
            let xpubs = &xpubs;
            scope.spawn(move || {
                let (mut counts, mut faults) = (Counts::default(), Vec::new());
                for i in (w..policies).step_by(workers) {
                    faults.extend(compare(seed + i, xpubs, &mut counts).err());
                }
                (counts, faults)
            })
        };
        let running: Vec<_> = (0..workers as u64).map(run).collect();
        running.into_iter().map(|r| r.join().unwrap()).collect()
    });
    let mut faults = Vec::new();
    for (counts, some) in results {
        println!("{counts:?}");
        faults.extend(some);
    }
    let count = |what: &str| faults.iter().filter(|f| f.starts_with(what)).count();
    println!(
        "{policies} policies: {} silent, {} wrong, {} warned of without reason, {} other",
        count("SILENT"),
        count("WRONG"),
        count("NOISE"),
        faults.len() - count("SILENT") - count("WRONG") - count("NOISE")
    );
    faults.truncate(3);
    assert!(faults.is_empty(), "{}", faults.join("\n\n"));
}
