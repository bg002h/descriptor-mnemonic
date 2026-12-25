#![allow(missing_docs)]
//! `md descriptor` — the concrete output descriptor.
//!
//! THE GATE IS THE CORPUS. Every keyed conformance vector stores, per chain, the
//! canonical descriptor string the primary produced — checksum and all. This
//! asserts the command reproduces it byte for byte, for every vector and every
//! chain. That is a stronger check than any hand-written expectation: the corpus
//! is what the Go port is measured against, so a command that agreed with a test
//! but not with the corpus would be agreeing with nobody.

use assert_cmd::Command;
use std::path::PathBuf;

fn vectors_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("md-codec/tests/vectors")
}

fn md() -> Command {
    Command::cargo_bin("md").unwrap()
}

/// The md1 chunk strings for a vector, one per line.
fn chunks(name: &str) -> Vec<String> {
    let p = vectors_dir().join(format!("{name}.phrase.txt"));
    std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("read {}: {e}", p.display()))
        .lines()
        .map(str::trim)
        // A chunked vector's phrase file opens with a `chunk-set-id: 0x…`
        // header line. Passing it as a card fails with "string does not start
        // with HRP md1", which reads like a corrupt fixture rather than like a
        // header nobody filtered.
        .filter(|l| l.starts_with("md1"))
        .map(str::to_owned)
        .collect()
}

fn conformance(name: &str) -> serde_json::Value {
    let p = vectors_dir().join(format!("{name}.conformance.json"));
    serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap()
}

fn keyed_vector_names() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(vectors_dir())
        .unwrap()
        .filter_map(|e| {
            let n = e.ok()?.file_name().to_string_lossy().into_owned();
            let n = n.strip_suffix(".conformance.json")?;
            n.starts_with("keyed_").then(|| n.to_owned())
        })
        .collect();
    v.sort();
    v
}

#[test]
fn every_keyed_vector_renders_its_stored_descriptor() {
    let names = keyed_vector_names();
    assert!(
        !names.is_empty(),
        "no keyed vectors found — this gate is checking NOTHING"
    );
    let mut checked = 0;
    for name in &names {
        let rec = conformance(name);
        let chains = rec["chains"].as_object().expect("chains");
        for (chain, body) in chains {
            let want = body["descriptor"].as_str().expect("descriptor");
            let out = md()
                .args(["descriptor", "--chain", chain])
                .args(chunks(name))
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{name} chain {chain}: md descriptor failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            let got = String::from_utf8_lossy(&out.stdout).trim().to_owned();
            // These two cards carry no origin path, and the corpus's
            // fingerprint is not the key's own: a bare `[73c5da0a]` would call
            // an account key the master key, so md leaves the origin out. The
            // corpus files still have it.
            if ["keyed_tr_keyonly", "keyed_wpkh"].contains(&name.as_str()) {
                let body = |s: &str| s.split('#').next().unwrap().to_owned();
                assert!(want.contains("[73c5da0a]"), "{name}: {want}");
                assert_eq!(
                    body(&got),
                    body(want).replace("[73c5da0a]", ""),
                    "{name} chain {chain}: descriptor differs from the corpus"
                );
                // Parsing checks the checksum.
                got.parse::<miniscript::Descriptor<miniscript::DescriptorPublicKey>>()
                    .unwrap();
            } else {
                assert_eq!(
                    got, want,
                    "{name} chain {chain}: descriptor differs from the corpus"
                );
            }
            checked += 1;
        }
    }
    assert!(
        checked >= names.len(),
        "checked {checked} descriptors across {} vectors — fewer than one each",
        names.len()
    );
}

/// Multipath is the DEFAULT because it is the form a coordinator wants: one
/// descriptor carrying `<0;1>` rather than two a human has to keep in step.
#[test]
fn the_default_is_multipath_and_differs_from_both_single_paths() {
    let name = "keyed_tr_depth2";
    let run = |extra: &[&str]| {
        let out = md()
            .arg("descriptor")
            .args(extra)
            .args(chunks(name))
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    };
    let multi = run(&[]);
    let recv = run(&["--chain", "0"]);
    let chg = run(&["--change"]);

    assert!(
        multi.contains("<0;1>"),
        "the default is not multipath: {multi}"
    );
    assert!(
        !recv.contains("<0;1>"),
        "--chain 0 should collapse the group: {recv}"
    );
    assert_ne!(recv, chg, "receive and change render the same string");
    assert_ne!(multi, recv);

    // A BIP-380 checksum on each, and three DIFFERENT ones — the checksum
    // covers the string, so identical checksums across three different
    // descriptors would mean it is not being computed over what is printed.
    let sums: Vec<&str> = [&multi, &recv, &chg]
        .iter()
        .map(|s| s.rsplit_once('#').expect("no checksum").1)
        .collect();
    assert_eq!(sums.len(), 3);
    assert!(
        sums.iter().all(|s| s.len() == 8),
        "checksums are not 8 chars: {sums:?}"
    );
    assert!(
        sums[0] != sums[1] && sums[1] != sums[2] && sums[0] != sums[2],
        "three different descriptors share a checksum: {sums:?}"
    );
}

/// `--change` is sugar for `--chain 1`, and must not drift from it.
#[test]
fn change_is_exactly_chain_one() {
    let name = "keyed_wsh_thresh";
    let run = |extra: &[&str]| {
        let out = md()
            .arg("descriptor")
            .args(extra)
            .args(chunks(name))
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    };
    assert_eq!(run(&["--change"]), run(&["--chain", "1"]));
}

/// A KEYLESS template has no concrete form, and the refusal must say so rather
/// than rendering something that looks like a wallet and is not one.
#[test]
fn a_keyless_template_is_refused_and_pointed_at_decode() {
    let out = md()
        .args([
            "descriptor",
            "--template",
            "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*))",
        ])
        .output()
        .unwrap();
    assert!(
        !out.status.success(),
        "a keyless template produced a descriptor"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    // clap refuses first (--template requires --key); either refusal is correct,
    // but it must not print a descriptor.
    assert!(
        !String::from_utf8_lossy(&out.stdout).contains("wsh("),
        "a descriptor was printed for a keyless template"
    );
    assert!(!err.is_empty(), "refused with no message at all");
}

/// The same requirement, reached through a CARD rather than through clap — and
/// this is the one that actually exercises the check.
///
/// The card is MINTED HERE rather than taken from a fixture. The obvious
/// candidate, `tr_keyonly`, is a keyless vector on an OLDER wire version, so it
/// fails at decode and never reaches `is_wallet_policy` at all: deleting the
/// refusal entirely left the whole suite green. A test whose subject is never
/// reached is decoration, and a fixture is exactly how that happens quietly.
#[test]
fn a_keyless_card_is_refused_by_the_command_not_by_clap() {
    const TEMPLATE: &str = "tr(@0/<0;1>/*,pk(@1/<0;1>/*))";
    let enc = md()
        .args([
            "encode",
            TEMPLATE,
            "--path",
            "48'/0'/0'/2'",
            "--force-chunked",
        ])
        .output()
        .unwrap();
    assert!(
        enc.status.success(),
        "could not mint the keyless card: {}",
        String::from_utf8_lossy(&enc.stderr)
    );
    let card: Vec<String> = String::from_utf8_lossy(&enc.stdout)
        .lines()
        .filter(|l| l.starts_with("md1"))
        .map(str::to_owned)
        .collect();
    assert!(!card.is_empty(), "encode printed no md1 strings");

    // It must DECODE — otherwise this test is the `tr_keyonly` trap again.
    let dec = md().arg("decode").args(&card).output().unwrap();
    assert!(
        dec.status.success(),
        "the minted card does not decode, so `descriptor` would refuse for the wrong reason: {}",
        String::from_utf8_lossy(&dec.stderr)
    );
    assert!(
        String::from_utf8_lossy(&dec.stdout).contains("@0"),
        "the minted card is not a keyless template"
    );

    let out = md().arg("descriptor").args(&card).output().unwrap();
    assert!(
        !out.status.success(),
        "a keyless card produced a descriptor"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("TEMPLATE") || err.contains("template"),
        "the refusal does not say the card is a template: {err}"
    );
    assert!(
        err.contains("md decode"),
        "the refusal does not point at the command that CAN show this card: {err}"
    );
    assert!(
        !String::from_utf8_lossy(&out.stdout).contains('#'),
        "a checksummed descriptor was printed for a keyless card"
    );
}

/// F-601: `md descriptor --help` promises "the CONCRETE output descriptor --
/// real xpubs, key origins and the BIP-380 checksum -- for pasting into a
/// coordinator". With no `--fingerprint` it emitted no `[fingerprint/path]` at
/// all, exit 0, and the only stderr line was the generic watch-only note.
///
/// A descriptor with no key origins CANNOT BE SIGNED -- a signer has nothing to
/// match against its own master fingerprint. It still imports, still derives
/// the right addresses and still watches, which is what makes the silence
/// dangerous: the operator finds out when they try to spend.
///
/// Not a refusal -- a watch-only descriptor is a legitimate thing to want.
///
/// MUTATION: delete the warning -> the first assertion fails. MUTATION: make
/// it unconditional -> the `--fingerprint` control fails.
#[test]
fn a_descriptor_without_key_origins_says_it_cannot_be_signed() {
    const TMPL: &str = "wsh(sortedmulti(2,@0/48'/0'/0'/2'/<0;1>/*,@1/48'/0'/1'/2'/<0;1>/*,@2/48'/0'/2'/2'/<0;1>/*))";
    const K: [&str; 3] = [
        "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf",
        "xpub6DzhyrnFFYQ1HimDiM388xHnDiRPNdZJFBmmxge3Y1WWcHLtMJLfRuhRHqnQCPbTj3fGKTuKFLHzzwpJkp5Dtc3UtLKZKaVZe1yqMBXd6Vk",
        "xpub6EGx8sPr9FxPPE1rbZazhqWwpMXA3Hf5DYKtZbL7c4BSddzmQktp96UaTvecEkoCZysuaj79GMCFZYT1KKk7Ph2M3Kf5g8B82KZ8TZ9SKQR",
    ];

    let bare = md()
        .args(["descriptor", "--template", TMPL])
        .args(["--key", &format!("@0={}", K[0])])
        .args(["--key", &format!("@1={}", K[1])])
        .args(["--key", &format!("@2={}", K[2])])
        .output()
        .unwrap();
    assert!(
        bare.status.success(),
        "a watch-only descriptor is still emitted"
    );
    let err = String::from_utf8_lossy(&bare.stderr);
    assert!(
        err.contains("NO key origins") && err.contains("cannot be signed"),
        "an unsignable descriptor was emitted in silence:\n{err}"
    );
    assert!(
        !String::from_utf8_lossy(&bare.stdout).contains('['),
        "this case is supposed to have no origins; the fixture drifted"
    );

    // Control: with origins present there is nothing to warn about.
    let origins = md()
        .args(["descriptor", "--template", TMPL])
        .args(["--key", &format!("@0={}", K[0])])
        .args(["--key", &format!("@1={}", K[1])])
        .args(["--key", &format!("@2={}", K[2])])
        .args(["--fingerprint", "@0=aabbccdd"])
        .args(["--fingerprint", "@1=11223344"])
        .args(["--fingerprint", "@2=55667788"])
        .output()
        .unwrap();
    assert!(origins.status.success());
    assert!(
        String::from_utf8_lossy(&origins.stdout).contains("[aabbccdd/"),
        "the control does not actually carry origins; it proves nothing"
    );
    assert!(
        !String::from_utf8_lossy(&origins.stderr).contains("NO key origins"),
        "a descriptor WITH origins is told it has none:\n{}",
        String::from_utf8_lossy(&origins.stderr)
    );
}

/// F-611: `--help` used to promise "real xpubs", and every xpub `md descriptor`
/// emitted serialised at DEPTH 0 whatever depth the supplied key had.
///
/// F-611's original note said this was "not fixable here". That was HALF
/// right, and the half that was wrong is now fixed: a card carries the key
/// ORIGIN, and an origin's component count IS the depth while its terminal
/// component IS the child number, so two of the three placeholder fields were
/// recoverable all along. `assemble_origin_and_xkey` now derives the origin
/// and the header from one value instead of two, and a depth-4 key no longer
/// renders as a master-looking xpub under a depth-4 origin.
///
/// The parent fingerprint is the genuinely unrecoverable one -- it is
/// hash160 of the PARENT point, which a card does not store -- so it stays
/// 00000000 and the operator still must not expect a byte-for-byte match
/// against a signer's own export. That narrower warning is what `--help` now
/// carries, and this test pins both halves: what is now right, and what is
/// still lossy.
///
/// MEASURED, both ends: the input below is depth 4, parent fingerprint
/// 1cf29716, child 80000002. What comes back is depth 4 and child 80000002
/// with the parent fingerprint alone zeroed.
///
/// This test pins the FACT, not just the sentence. A test asserting only the
/// help text would stay green if the codec ever started carrying a real parent
/// fingerprint, leaving the warning in place and wrong.
#[test]
fn descriptor_emits_zero_parent_fingerprint_and_says_so() {
    const IN_XPUB: &str = "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";

    let supplied: bitcoin::bip32::Xpub = IN_XPUB.parse().unwrap();
    assert_eq!(supplied.depth, 4, "the fixture must be a non-zero depth");
    assert_ne!(
        supplied.parent_fingerprint.to_string(),
        "00000000",
        "the fixture must carry a REAL parent fingerprint, or the loss this \
         test pins would be invisible"
    );

    let out = md()
        .args([
            "descriptor",
            "--template",
            "wpkh(@0/48'/0'/0'/2'/<0;1>/*)",
            "--key",
            &format!("@0={IN_XPUB}"),
            "--fingerprint",
            "@0=73c5da0a",
        ])
        .assert()
        .success();
    let text = String::from_utf8(out.get_output().stdout.clone()).unwrap();

    let emitted_str = text
        .split(']')
        .nth(1)
        .and_then(|s| s.split('/').next())
        .expect("an xpub after the origin");
    let emitted: bitcoin::bip32::Xpub = emitted_str.parse().unwrap();

    // RECOVERED from the key origin: both of these were zero before the
    // `assemble_origin_and_xkey` fix.
    assert_eq!(
        emitted.depth, supplied.depth,
        "depth is the origin's component count: {emitted_str}"
    );
    assert_eq!(
        emitted.child_number, supplied.child_number,
        "child number is the origin's terminal component: {emitted_str}"
    );
    // STILL LOST, and necessarily: hash160 of the PARENT point is not on the
    // wire. This is the assertion the --help warning stands on.
    assert_eq!(emitted.parent_fingerprint.to_string(), "00000000");
    // The point and chain code -- the parts CKDpub uses -- survive intact,
    // which is why the addresses are right despite the string differing.
    assert_eq!(emitted.public_key, supplied.public_key);
    assert_eq!(emitted.chain_code, supplied.chain_code);
    assert_ne!(
        emitted_str, IN_XPUB,
        "if the strings ever match, the parent fingerprint is no longer lost \
         and the --help warning below must be deleted"
    );

    md().args(["descriptor", "--help"])
        .assert()
        .success()
        .stdout(predicates::prelude::predicate::str::contains(
            "EMITTED XPUBS CARRY A ZERO PARENT FINGERPRINT",
        ));
}
