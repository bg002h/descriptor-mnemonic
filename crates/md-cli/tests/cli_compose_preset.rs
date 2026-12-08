//! `md compose --scheme` (F-453, SPEC_wallet_policy_composer.md §4d, C2;
//! spelled `--preset` until 2026-11-26, still a hidden alias): the six
//! archetypes as named wallet schemes, mutually exclusive with `--path`, still
//! honouring `--wrapper`/`--experimental`/`--json`. Grammar:
//! `--scheme <name>[,<k>of<n>]*[,<param>=<value>]*`.

use assert_cmd::Command;
use predicates::prelude::*;

fn md() -> Command {
    Command::cargo_bin("md").expect("md binary")
}

#[test]
fn preset_plain_multisig_matches_the_equivalent_path_list() {
    let preset = md()
        .args([
            "compose",
            "--wrapper",
            "wsh",
            "--scheme",
            "plain-multisig,2of3",
        ])
        .output()
        .unwrap();
    let path = md()
        .args(["compose", "--wrapper", "wsh", "--path", "2of3"])
        .output()
        .unwrap();
    assert!(preset.status.success());
    assert_eq!(preset.stdout, path.stdout);
}

#[test]
fn preset_kofn_recovery_matches_the_equivalent_path_list_under_tr() {
    let preset = md()
        .args([
            "compose",
            "--wrapper",
            "tr",
            "--scheme",
            "kofn-recovery,2of3,older=26280",
        ])
        .output()
        .unwrap();
    let path = md()
        .args([
            "compose",
            "--wrapper",
            "tr",
            "--path",
            "2of3",
            "--path",
            "1of1,older=26280",
        ])
        .output()
        .unwrap();
    assert!(preset.status.success());
    assert_eq!(preset.stdout, path.stdout);
}

#[test]
fn preset_tiered_recovery_and_decaying_multisig_and_hashlock_gated_compose() {
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "tiered-recovery,2of2,1of2,older=26280",
    ])
    .assert()
    .success()
    .stdout(predicate::str::contains(
        "wsh(or_d(multi(2,@0/48'/0'/0'/2'/<0;1>/*,@1/48'/0'/1'/2'/<0;1>/*),and_v(v:multi(1,@2/48'/0'/2'/2'/<0;1>/*,@3/48'/0'/3'/2'/<0;1>/*),older(26280))))",
    ));
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "decaying-multisig,2of2,1of1,older1=13140,older2=26280,after=1000000",
    ])
    .assert()
    .success()
    .stdout(predicate::str::contains(
        "wsh(or_i(and_v(v:multi(2,@0/48'/0'/0'/2'/<0;1>/*,@1/48'/0'/1'/2'/<0;1>/*),older(13140)),or_i(and_v(v:pkh(@2/48'/0'/2'/2'/<0;1>/*),older(26280)),and_v(v:pkh(@3/48'/0'/3'/2'/<0;1>/*),after(1000000)))))",
    ));
    let h = "a8".repeat(32);
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        &format!("hashlock-gated,sha256={h},older=26280"),
    ])
    .assert()
    .success()
    .stdout(predicate::str::contains(format!(
        "sha256({h})),and_v(v:pkh(@1/48'/0'/1'/2'/<0;1>/*),older(26280))"
    )));
}

#[test]
fn preset_and_path_are_mutually_exclusive() {
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--path",
        "2of3",
        "--scheme",
        "plain-multisig,2of3",
    ])
    .assert()
    .failure()
    .code(64)
    .stderr(predicate::str::contains("cannot be used with"));
}

#[test]
fn compose_refuses_when_neither_path_nor_preset_given() {
    md().args(["compose", "--wrapper", "wsh"])
        .assert()
        .failure()
        .code(64);
}

#[test]
fn preset_refuses_an_unknown_name() {
    md().args(["compose", "--wrapper", "wsh", "--scheme", "frobnicate,2of3"])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "expected one of plain-multisig, simple-timelocked-inheritance, kofn-recovery, tiered-recovery, hashlock-gated, decaying-multisig",
        ));
}

#[test]
fn preset_refuses_a_missing_parameter() {
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "kofn-recovery,2of3",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "scheme kofn-recovery needs older=<n>",
    ));
}

#[test]
fn preset_refuses_an_extra_parameter() {
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "plain-multisig,2of3,older=10",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "scheme plain-multisig admits no older= parameter",
    ));
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "plain-multisig,2of3,1of1",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "scheme plain-multisig needs exactly 1 <k>of<n> parameter, got 2",
    ));
}

#[test]
fn preset_names_an_unknown_parameter_before_counting_kofn() {
    // S0b whole-diff review M-2: a stray `=x` after a well-formed `2of3` turns
    // the token into a named parameter; the refusal must name that token, not
    // report "got 0" about a command that visibly contains `2of3`.
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "plain-multisig,2of3=x",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "scheme plain-multisig admits no 2of3= parameter",
    ));
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "plain-multisig,bogus=1",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "scheme plain-multisig admits no (not echoed) parameter",
    ));
}

#[test]
fn preset_names_the_path_remedy_for_u_and_t_suffixes() {
    // S0b whole-diff review M-3: `older=<n>u` and `after=<t>t` are legal
    // `--path` spellings the preset grammar cannot express; the refusal says
    // what the suffix means and where it works, as the band case already did.
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "simple-timelocked-inheritance,older=100u",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "scheme simple-timelocked-inheritance older: `100u` is --spend-path's `u` (older in 512-second units) spelling, which schemes cannot express -- use --spend-path with `older=100u` instead",
    ));
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "decaying-multisig,2of2,1of1,older1=13140,older2=26280,after=500000001t",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "scheme decaying-multisig after: `500000001t` is --spend-path's `t` (after as a Unix time) spelling, which schemes cannot express -- use --spend-path with `after=500000001t` instead",
    ));
    // A suffix on a non-number stays the generic refusal.
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "simple-timelocked-inheritance,older=xu",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "scheme simple-timelocked-inheritance older: `(not echoed)` is not a number in 0..=4294967295",
    ));
}

#[test]
fn preset_propagates_a_parameter_the_constructor_rejects() {
    // kofn_recovery's own `blocks()` guard, not the CLI's --path pre-check:
    // exercises the SAME ComposeError::LockOutOfRange a hand-built --path list
    // would hit, propagated verbatim.
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "kofn-recovery,2of3,older=70000",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "path 2: older in blocks needs 1..=65535",
    ));
}

#[test]
fn preset_every_non_plain_archetype_refuses_under_both_legacy_wrappers_spec_4d_shape() {
    // SPEC §4d: "under sh/sh(wsh) only the plain k-of-n preset is offered."
    // No CLI special-case is needed: every non-plain archetype's PathList
    // fails `validate`'s legacy-wrapper-shape check the same way a hand-built
    // --path list with the same shape would. R0 fidelity M-2: this was tested
    // for one of the ten (archetype, wrapper) pairs; all ten now run.
    let non_plain: [(&str, &str); 5] = [
        ("simple-timelocked-inheritance", "older=100"),
        ("kofn-recovery", "2of3,older=100"),
        ("tiered-recovery", "2of2,1of2,older=100"),
        (
            "hashlock-gated",
            "sha256=a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8,older=100",
        ),
        (
            "decaying-multisig",
            "2of2,1of1,older1=100,older2=200,after=1000",
        ),
    ];
    for wrapper in ["sh", "sh-wsh"] {
        for (name, params) in &non_plain {
            md().args(["compose", "--wrapper", wrapper, "--scheme", &format!("{name},{params}")])
                .assert()
                .failure()
                .code(2)
                .stderr(predicate::str::contains(
                    "legacy wrappers hold one plain sorted multisig only (n >= 2, no lock, no hash); use wsh or tr",
                ));
        }
        md().args([
            "compose",
            "--wrapper",
            wrapper,
            "--scheme",
            "plain-multisig,2of3",
        ])
        .assert()
        .success();
    }
}

#[test]
fn preset_decaying_multisig_propagates_preset_shape_refusals() {
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "decaying-multisig,2of2,2of3,older1=2000,older2=1000,after=100",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "scheme: decaying tiers must unlock progressively later (the second older must exceed the first)",
    ));
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "decaying-multisig,1of2,2of3,older1=1000,older2=2000,after=100",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "scheme: a decaying multisig decays: the recovery threshold cannot exceed the primary threshold",
    ));
}

#[test]
fn preset_unknown_name_wins_over_a_malformed_token() {
    // R0 fidelity I-3: `parse_preset` checks the NAME before parsing any
    // token, so an unknown name is reported even when a token is ALSO
    // malformed -- not "`2/3` is not <k>of<n>" for a name that was never a
    // preset in the first place.
    md().args(["compose", "--wrapper", "wsh", "--scheme", "multisig,2/3"])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "expected one of plain-multisig, simple-timelocked-inheritance, kofn-recovery, tiered-recovery, hashlock-gated, decaying-multisig",
        ));
}

#[test]
fn preset_refuses_a_duplicate_named_parameter() {
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "kofn-recovery,2of3,older=100,older=200",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "scheme kofn-recovery: `older=` given twice",
    ));
}

#[test]
fn preset_refuses_a_malformed_kofn_token() {
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "plain-multisig,2/3",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "scheme plain-multisig: `2/3` is not <k>of<n>",
    ));
}

#[test]
fn preset_refuses_a_kofn_magnitude_that_does_not_fit_a_small_number() {
    // R0 fidelity I-3: this is a DIFFERENT failure class from BadThreshold --
    // 300 does not fit u8 at all, so there is no (k, n) pair yet to name in
    // BadThreshold's "1 <= k <= n <= 9" wording. A value that DOES fit u8 but
    // violates that band (e.g. 2of15) already reaches the real constructor and
    // surfaces BadThreshold's own text verbatim (asserted below).
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "plain-multisig,300of3",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "scheme plain-multisig: k `300` is not a small number",
    ));
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "plain-multisig,2of300",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "scheme plain-multisig: n `300` is not a small number",
    ));
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "plain-multisig,2of15",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "2-of-15 is not admitted (1 <= k <= n <= 9)",
    ));
}

#[test]
fn preset_refuses_a_non_numeric_named_value() {
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "kofn-recovery,2of3,older=soon",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "scheme kofn-recovery older: `(not echoed)` is not a number in 0..=4294967295",
    ));
}

#[test]
fn preset_refuses_a_missing_or_malformed_hash() {
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "hashlock-gated,older=1",
    ])
    .assert()
    .failure()
    .code(2)
    // The preset takes FOUR sibling options now (SPEC_hashlock_kinds §9), so
    // the refusal names all four with their own widths -- naming only sha256
    // would send an operator holding a ripemd160 digest looking for a 64-hex
    // value they do not have.
    .stderr(predicate::str::contains(
        "needs one of sha256=<64 hex>, hash256=<64 hex>, ripemd160=<40 hex> or hash160=<40 hex>",
    ));
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "hashlock-gated,sha256=ab,older=1",
    ])
    .assert()
    .failure()
    .code(2)
    // F-551: the refusal names the clause the input VIOLATED. A wrong WIDTH is
    // told the number it gave; a wrong CASE is told about case and not about a
    // length it already satisfied.
    .stderr(predicate::str::contains(
        "sha256 needs exactly 64 hex characters, got 2",
    ));
    // A 20-byte kind is refused at ITS width, not at sha256's.
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "hashlock-gated,ripemd160=ab,older=1",
    ])
    .assert()
    .failure()
    .code(2)
    // F-551, and this row is why it mattered: a 20-byte kind refused at ITS
    // width now says the number it counted, so the message cannot be read as
    // md being wrong about the length.
    .stderr(predicate::str::contains(
        "ripemd160 needs exactly 40 hex characters, got 2",
    ));
    // Two kinds is a refusal, not a precedence rule: the wrong one composes a
    // wallet the operator's plate does not satisfy.
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "hashlock-gated,sha256=a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8a8,ripemd160=09e7bb5051d89788fb4e4b374126721dbcc2946b,older=1",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains("at most one hash per path"));
}

#[test]
fn preset_decaying_multisig_after_in_the_time_band_names_path_as_the_remedy() {
    // R0 fidelity M-3: decaying-multisig's `after` always builds a HEIGHT lock
    // (`presets::decaying_multisig` never emits `AfterTime`) and the preset
    // grammar has no `t` suffix to ask for a time lock -- unlike --path's
    // `after=<T>t`. A Unix-time-sized value therefore names --path, the only
    // way to express it, rather than a bare band refusal with no remedy.
    md().args([
        "compose",
        "--wrapper",
        "wsh",
        "--scheme",
        "decaying-multisig,2of2,1of1,older1=100,older2=200,after=1893456000",
    ])
    .assert()
    .failure()
    .code(2)
    .stderr(predicate::str::contains(
        "after=1893456000 reads as a block height and is above the height band (1..=499999999); schemes cannot express a Unix time -- use --spend-path with `after=1893456000t` instead",
    ));
}

#[test]
fn preset_never_needs_experimental() {
    // Every presets::* key set is `sorted: true` and every archetype is keyed
    // (never a bare hash-only path), so `composed.experimental` is always
    // empty for a preset -- --experimental is accepted but never required.
    for args in [
        vec![
            "compose",
            "--wrapper",
            "wsh",
            "--scheme",
            "plain-multisig,2of3",
        ],
        vec![
            "compose",
            "--wrapper",
            "tr",
            "--scheme",
            "kofn-recovery,2of3,older=26280",
        ],
    ] {
        md().args(&args)
            .assert()
            .success()
            .stderr(predicate::str::contains("EXPERIMENTAL").not());
    }
}

#[cfg(feature = "json")]
#[test]
fn preset_json_names_the_preset_and_its_resolved_parameters() {
    let out = md()
        .args([
            "compose",
            "--wrapper",
            "tr",
            "--json",
            "--scheme",
            "kofn-recovery,2of3,older=26280",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["preset"]["name"], "kofn-recovery");
    assert_eq!(v["preset"]["params"]["k"], 2);
    assert_eq!(v["preset"]["params"]["n"], 3);
    assert_eq!(v["preset"]["params"]["older_blocks"], 26280);
}

#[cfg(feature = "json")]
#[test]
fn path_json_names_no_preset() {
    let out = md()
        .args(["compose", "--wrapper", "wsh", "--json", "--path", "2of3"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(v["preset"].is_null());
}
