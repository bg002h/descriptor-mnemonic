//! F-449 stage 2 Task 2c (SPEC §8.9's stage-2 row): `md repair` KEEPS a
//! correction on a card whose wire version this build does not support, and
//! reports it distinctly from the atomic-fail exit -- exit 22 (REPAIRED +
//! UNVERIFIED + INVALID: a correction with no second check, to a string this
//! build cannot decode; exit-code spec decision 6), never 2, and never 0.
//!
//! Before this task (measured at 25acb33c) the v12 card below exited 2 with
//! nothing on stdout: the correction was computed and discarded.
//!
//! Fixtures mirror md-codec's `tests/correct_chunks.rs`, where the recipe is
//! written down.

#![allow(missing_docs)]

use std::process::Command as StdCommand;

fn md(args: &[&str]) -> (String, String, i32) {
    let out = StdCommand::new(assert_cmd::cargo::cargo_bin("md"))
        .args(args)
        .output()
        .expect("invoke md");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().expect("md exited normally"),
    )
}

/// Version 12, one correctable error at data position 0.
const V12_ONE_ERROR: &str = "md1qgjtvyyy5jmpprjjtvyy49gqpsgwzyxhdmf46v9dqfmj";
/// The same card, corrected: BCH-valid, zero errors, version 12.
const V12_CLEAN: &str = "md1vgjtvyyy5jmpprjjtvyy49gqpsgwzyxhdmf46v9dqfmj";
/// Version 1, the same payload, five errors: beyond t = 4.
fn v1_uncorrectable() -> String {
    let mut s: Vec<char> = "md1qgjtvyyy5jmpprjjtvyy49gqpsgwzyxkfzydwzt34p0w"
        .chars()
        .collect();
    for (i, pos) in [5usize, 9, 14, 20, 27].iter().enumerate() {
        s[*pos] = if s[*pos] == 'q' {
            'p'
        } else {
            ['q', 'z', 'r', 'y', 'x'][i]
        };
    }
    s.into_iter().collect()
}
/// A `md-codec-v0.16.2` string (pre-v0.30: same HRP and BCH constant, header
/// reads as version 0), as the plan cites it (R4 M-1). MEASURED: it is
/// BCH-CLEAN -- `correct_chunks` returns zero corrections -- not "one error
/// at data position 7" as the plan says. So it is the clean-legacy control
/// here, and `legacy_one_error` injects the error the plan meant.
const LEGACY_CLEAN: &str = "md1qppqqxzxpp29gtcfh4dhmh72l6atuttfxe3cw2xenm";
/// `LEGACY_CLEAN` with one substitution at data position 7 (`x` -> `q`).
fn legacy_one_error() -> String {
    let mut s: Vec<char> = LEGACY_CLEAN.chars().collect();
    assert_eq!(s[3 + 7], 'x', "fixture moved");
    s[3 + 7] = 'q';
    s.into_iter().collect()
}

#[test]
fn a_correction_on_an_unsupported_version_is_kept_and_exits_22() {
    let (out, err, code) = md(&["repair", V12_ONE_ERROR]);
    // 1. stdout carries the corrected string.
    assert!(
        out.lines().any(|l| l == V12_CLEAN),
        "the corrected card must reach stdout: {out}"
    );
    assert!(out.contains("position 0: 'q' -> 'v'"), "the report: {out}");
    // 2. exit 22 (REPAIRED + UNVERIFIED + INVALID), distinct from the
    //    atomic-fail 2.
    assert_eq!(code, 22, "stderr: {err}");
    // 3. stderr names the version AND the one version read.
    assert!(
        err.contains(
            "md: repair: corrected, but md1 version 12 is not one this release reads (it reads 1)"
        ),
        "{err}"
    );
    assert!(!err.contains("newer md"), "{err}");
    // No output-class advisory: there is no descriptor to classify (R3 M-4).
    assert!(!err.contains("note: stdout is"), "{err}");
}

#[test]
fn the_json_report_keeps_the_d27_shape() {
    let (out, err, code) = md(&["repair", "--json", V12_ONE_ERROR]);
    assert_eq!(code, 22, "{err}");
    let v: serde_json::Value =
        serde_json::from_str(&out).unwrap_or_else(|e| panic!("not JSON ({e}): {out}"));
    assert_eq!(v["corrected_chunks"][0], V12_CLEAN, "{v}");
    assert_eq!(v["repairs"].as_array().map(Vec::len), Some(1), "{v}");
    assert_eq!(v["not_a_card"]["kind"], "WireVersionMismatch", "{v}");
    assert!(
        v["not_a_card"]["message"]
            .as_str()
            .is_some_and(|m| m.contains("12")),
        "{v}"
    );
}

#[test]
fn an_uncorrectable_v4_control_still_exits_2_with_empty_stdout() {
    // 4.
    let bad = v1_uncorrectable();
    let (out, err, code) = md(&["repair", &bad]);
    assert_eq!(code, 2, "{err}");
    assert!(
        out.is_empty(),
        "D28: nothing on stdout in the atomic-fail case: {out}"
    );
}

#[test]
fn a_clean_v12_card_exits_2_with_empty_stdout() {
    // 5. The control for a reused `any_correction ? 5 : 0` (R3 M-6): a card
    // with nothing to correct and a version this build cannot read is NOT
    // "already valid".
    let (out, err, code) = md(&["repair", V12_CLEAN]);
    assert_eq!(code, 2, "{err}");
    assert!(out.is_empty(), "{out}");
    assert!(
        err.contains("md: repair: md1 version 12 is not one this release reads (it reads 1)"),
        "{err}"
    );
}

#[test]
fn a_legacy_card_is_corrected_without_the_newer_md_advice() {
    // 6. (R4 M-1): pre-v0.30 cards pass BCH and reach this branch, and no
    // newer md reads version 0.
    let (out, err, code) = md(&["repair", &legacy_one_error()]);
    assert_eq!(code, 22, "{err}");
    assert!(out.contains("position 7: 'q' -> 'x'"), "{out}");
    assert!(out.lines().any(|l| l == LEGACY_CLEAN), "{out}");
    assert!(
        err.contains(
            "md: repair: corrected, but md1 version 0 is not one this release reads (it reads 1)"
        ),
        "{err}"
    );
    assert!(!err.contains("newer md"), "{err}");
    assert!(!out.is_empty(), "the corrected card: {out}");
}

#[test]
fn a_clean_legacy_card_exits_2_with_empty_stdout() {
    let (out, err, code) = md(&["repair", LEGACY_CLEAN]);
    assert_eq!(code, 2, "{err}");
    assert!(out.is_empty(), "{out}");
}

// ---------------------------------------------------------------------------
// Whole-branch review fix wave (F-449 stage 2).
// ---------------------------------------------------------------------------

/// I-1: a SET mixing single-string cards reads each one as a chunk header, so
/// a card this build reads perfectly well reports a bit-shifted "version"
/// (10 here). Before the guard, 0.19.0 exited 5 and advised "take the
/// corrected card to a newer md ... wire version 10"; 0.18.0 exited 2. The
/// exit-5 branch applies to single-string input only (ruling 7).
#[test]
fn a_mixed_set_of_single_string_cards_is_not_an_unsupported_version() {
    // Ae: `md encode "wsh(multi(2,@0/48'/0'/0'/2'/<0;1>/*,@1/48'/0'/1'/2'/<0;1>/*))"`
    // with one substitution at data position 9. B: `md encode
    // "tr(UNSPENDABLE(liana),{pk(@0/<0;1>/*),pk(@1/<0;1>/*)})"`. Both decode alone.
    let (out, err, code) = md(&[
        "repair",
        "md1pg2tvyyy5qmpprj5qqcyxppgudhh4e2u6kzf7",
        "md1pqggqps83fg2sc6ddj7chd3980",
    ]);
    assert_eq!(
        code, 2,
        "the old atomic-fail exit, not REPAIR_APPLIED: {err}"
    );
    assert!(out.is_empty(), "D28: nothing on stdout: {out}");
    assert!(
        !err.contains("newer md"),
        "no card here has version 10: {err}"
    );

    // A chunked string of an unread version with one wrong character, then
    // single-string B: both strings come back, one line says why.
    let (out, err, code) = md(&[
        "repair",
        "md1qkrk7qqq9pfdsssjjtvyyw2sqrqscy9qwadk7kvmkmvsg",
        "md1pqggqps83fg2sc6ddj7chd3980",
    ]);
    assert_eq!(code, 22, "{err}");
    for want in [
        "md1fkrk7qqq9pfdsssjjtvyyw2sqrqscy9qwadk7kvmkmvsg",
        "md1pqggqps83fg2sc6ddj7chd3980",
    ] {
        assert!(out.lines().any(|l| l == want), "{out}");
    }
    assert_eq!(err.matches("corrected, but ").count(), 1, "{err}");
    assert!(
        err.contains(
            "md: repair: corrected, but md1 version 9 is not one this release reads (it reads 1)"
        ),
        "{err}"
    );
}

/// R29: a multi-chunk set at an unsupported version (three chunks made at
/// version 12, one correctable error in chunk 1) gives every corrected string
/// on stdout, one refusal line, exit 22.
#[test]
fn a_multi_chunk_set_at_an_unsupported_version_exits_22() {
    // `md encode` of an 8-key wsh multi with 8 fingerprints: three chunks,
    // made again at version 12.
    let clean = [
        "md1vmphyssps5a9kzzz2fdss3ef9kzz2jjtvyyh9ykcgfe9ykcgfmyyf3p354x66unx",
        "md1vmphyssxedssn62fdssn72sqrqscyuznjacvccqg3zyg3y3zygs7hqvvvgg37mdl",
        "md1vmphyss2y3nxvenx6yg3zyfz42424ttxvenxdnhwamh0ug3zygsdnkjgv0a8ljf8",
    ];
    let damaged = "md1vmphyssqedssn62fdssn72sqrqscyuznjacvccqg3zyg3y3zygs7hqvvvgg37mdl";
    let (out, err, code) = md(&["repair", clean[0], damaged, clean[2]]);
    assert_eq!(code, 22, "{err}");
    for want in clean {
        assert!(out.lines().any(|l| l == want), "{out}");
    }
    assert_eq!(err.matches("corrected, but ").count(), 1, "{err}");
    assert!(
        err.contains(
            "md: repair: corrected, but md1 version 12 is not one this release reads (it reads 1)"
        ),
        "{err}"
    );
    assert!(!err.contains("newer md"), "{err}");
}

/// Re-review NEW-1: two GENUINE chunk-of-1 cards from UNRELATED wallets
/// (`md encode --force-chunked "wsh(pk(@0/48'/0'/0'/2'/<0;1>/*))"`, its
/// header version rewritten to 12 and one error added; and `md encode
/// --force-chunked "wsh(pk(@0/48'/1'/9'/2'/<0;1>/*))"`, a different chunk
/// set at v4). Every string is individually chunked, so the first guard let
/// it through to a correction exit and "take the corrected card to a newer md". No md
/// will ever reassemble these two strings.
#[test]
fn two_unrelated_chunks_are_not_an_unsupported_version() {
    let (out, err, code) = md(&[
        "repair",
        "md1vkpafqqpyqfdsssj5qqcy29m24k7t6m7xmk",
        "md1pup2ssqqyqfds36fj5qqcy2qdvucmgwnjg9cd",
    ]);
    assert_eq!(code, 22, "{err}");
    for want in [
        "md1vkpafqqqyqfdsssj5qqcy29m24k7t6m7xmk",
        "md1pup2ssqqyqfds36fj5qqcy2qdvucmgwnjg9cd",
    ] {
        assert!(out.lines().any(|l| l == want), "{out}");
    }
    assert_eq!(err.matches("corrected, but ").count(), 1, "{err}");
    assert!(
        err.contains(
            "md: repair: corrected, but md1 version 12 is not one this release reads (it reads 1)"
        ),
        "{err}"
    );
    assert!(!err.contains("newer md"), "{err}");
}

/// A chunked card whose version reads 9. Fixtures from md-codec's
/// `tests/correct_chunks.rs`.
#[test]
fn an_odd_version_above_8_is_not_sent_to_a_newer_md() {
    let (out, err, code) = md(&["repair", "md1qkrk7qqq9pfdsssjjtvyyw2sqrqscy9qwadk7kvmkmvsg"]);
    assert_eq!(code, 22, "{err}");
    assert!(
        out.lines()
            .any(|l| l == "md1fkrk7qqq9pfdsssjjtvyyw2sqrqscy9qwadk7kvmkmvsg"),
        "{out}"
    );
    assert!(
        err.contains(
            "md: repair: corrected, but md1 version 9 is not one this release reads (it reads 1)"
        ),
        "{err}"
    );
    assert!(!err.contains("newer md"), "{err}");
}

/// M-9: an all-uppercase card (QR alphanumeric form) is corrected in its own
/// case. Before, the lowercase corrected char made the output MIXED case,
/// which md refuses to read (BIP-173). Covers the success path, and the
/// exit-5 path shares `apply_corrections`.
#[test]
fn an_uppercase_card_is_corrected_in_uppercase_and_still_reads() {
    let (out, err, code) = md(&["repair", "MD1PG2TVYYY5QMPPRJ5QQCYXPPGUDHH4E2U6KZF7"]);
    assert_eq!(code, 20, "{err}");
    let fixed = out.lines().last().expect("corrected card");
    assert_eq!(fixed, "MD1PG2TVYYY5JMPPRJ5QQCYXPPGUDHH4E2U6KZF7");
    let (_, err, code) = md(&["decode", fixed]);
    assert_eq!(code, 0, "the corrected card must decode: {err}");

    let (out, err, code) = md(&["repair", &V12_ONE_ERROR.to_uppercase()]);
    assert_eq!(code, 22, "{err}");
    assert!(out.lines().any(|l| l == V12_CLEAN.to_uppercase()), "{out}");
}
