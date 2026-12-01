//! `md repair` is hidden and deprecated in favour of `mnemonic repair`
//! (mnemonic-toolkit `design/SPEC_repair_move.md` §6.1, H-md): it still runs
//! with the same flags, stdout and exit status; it is absent from `--help`
//! and `gui-schema`; `md repair --help` leads with the pointer; one note is
//! the last stderr line, on success and refusal alike; a clap usage error
//! prints clap's error alone.

use assert_cmd::Command;

#[path = "common/repair_note.rs"]
mod repair_note;

const MD1: [&str; 3] = [
    "md1fgdxlpqpqpm6jzzqqvqpdqw0za5zs4gyy55aq4vsmnhy4s6wyaypu34c7raqu8np",
    "md1fgdxlpqf2zcgefcpupmel75q5435j7seugaj5jr7qyur6vt76es5cdeyrq7zdy0d",
    "md1fgdxlpq3xa2dk8vwpj7gx74hwqxqdp083jehp5tdrfa0n5zdfkqcdlrvnh5r62jn",
];

fn md(args: &[&str]) -> (Option<i32>, String, String) {
    let o = Command::cargo_bin("md")
        .unwrap()
        .args(args)
        .output()
        .unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn repair_is_absent_from_root_help() {
    let (code, out, _) = md(&["--help"]);
    assert_eq!(code, Some(0));
    assert!(
        !out.lines().any(|l| l.trim_start().starts_with("repair")),
        "{out}"
    );
}

#[test]
fn repair_help_leads_with_the_pointer() {
    let (code, out, _) = md(&["repair", "--help"]);
    assert_eq!(code, Some(0));
    assert_eq!(
        out.lines().next().unwrap(),
        "Deprecated: use `mnemonic repair` (it takes the same md1 strings)."
    );
}

#[cfg(feature = "json")]
#[test]
fn repair_is_absent_from_gui_schema() {
    let (code, out, _) = md(&["gui-schema"]);
    assert_eq!(code, Some(0));
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let names: Vec<&str> = v["subcommands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert!(!names.contains(&"repair"), "{names:?}");
    assert!(names.contains(&"decode"), "{names:?}");
}

#[test]
fn repair_still_runs_and_the_note_is_last() {
    // A clean, complete set: exit 0, the strings echoed, the note last.
    let (code, out, err) = md(&["repair", MD1[0], MD1[1], MD1[2]]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(out, format!("{}\n{}\n{}\n", MD1[0], MD1[1], MD1[2]));
    // Only the output-class advisory comes before the note.
    assert_eq!(
        repair_note::strip(&err),
        "note: stdout is watch-only — public keys only, cannot spend\n"
    );
    // A refusal (uncorrectable): exit 2, the error first, the note last.
    let (code, out, err) = md(&["repair", "md1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq"]);
    assert_eq!(code, Some(2), "{err}");
    assert_eq!(out, "");
    let rest = repair_note::strip(&err);
    assert!(rest.starts_with("md: "), "{err}");
    // An input error from the verb (an unreadable --in): the note is still
    // last, after md's own error line.
    let (code, _, err) = md(&["repair", "--in", "/nonexistent/card.txt"]);
    assert_eq!(code, Some(32), "{err}");
    assert!(repair_note::strip(&err).starts_with("md: "), "{err}");
}

#[test]
fn a_usage_error_prints_clap_alone() {
    let (code, _, err) = md(&["repair", "--no-such-flag"]);
    assert_eq!(code, Some(64));
    assert!(!err.contains("deprecated"), "{err}");
}
