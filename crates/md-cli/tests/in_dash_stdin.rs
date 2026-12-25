#![allow(missing_docs)]
//! FIX_in_dash_stdin (`design/FIX_in_dash_stdin.md` section 6): `-` is stdin on
//! every input-file flag (`--in`, `--from-mk1-file`, `--verify-against`), §6j J1.
//! One test per RED row (R1-R18); an `O` row is today's positional or file form,
//! and its R row must equal it (stdout, stderr, exit). Each test runs the built
//! `md` in a fresh directory. Public vectors only.

use std::io::Write;
use std::process::{Command, Stdio};

const MD1: &str = "md1pqqgqpsqw3qj3kpgceney";
const TPL: &str = "wpkh(@0/<0;1>/*)";
const DESC: &str = "wpkh(xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8/<0;1>/*)";
const MK1_A: &str = "mk1qpqns3pqqsq52a6af4eutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qkeqmdaqv4gxj2wu";
const MK1_B: &str =
    "mk1qpqns3pp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nvzwz8qpqu9p8uylelrd5";

#[derive(Debug, PartialEq)]
struct Res {
    rc: i32,
    stdout: String,
    stderr: String,
}

/// Run `md ARGS` in `dir` with `stdin` bytes on its standard input.
fn md(dir: &std::path::Path, args: &[&str], stdin: &str) -> Res {
    let mut child = Command::new(env!("CARGO_BIN_EXE_md"))
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let o = child.wait_with_output().unwrap();
    Res {
        rc: o.status.code().unwrap(),
        stdout: String::from_utf8(o.stdout).unwrap(),
        stderr: String::from_utf8(o.stderr).unwrap(),
    }
}

fn cards() -> String {
    format!("{MK1_A}\n{MK1_B}\n")
}

/// `R == O`, and the pair really ran (exit 0 unless `rc` says otherwise).
fn same(r: &Res, o: &Res, rc: i32) {
    assert_eq!(o.rc, rc, "the O row itself: {o:?}");
    assert_eq!(r, o);
}

#[test]
fn in_dash_r1_decode_reads_stdin() {
    let d = tempfile::tempdir().unwrap();
    let r = md(d.path(), &["decode", "--in", "-"], &format!("{MD1}\n"));
    let o = md(d.path(), &["decode", "-"], &format!("{MD1}\n"));
    same(&r, &o, 0);
}

#[test]
fn in_dash_r2_inspect_reads_stdin() {
    let d = tempfile::tempdir().unwrap();
    let r = md(d.path(), &["inspect", "--in", "-"], &format!("{MD1}\n"));
    let o = md(d.path(), &["inspect", "-"], &format!("{MD1}\n"));
    same(&r, &o, 0);
}

#[test]
fn in_dash_r3_bytecode_reads_stdin() {
    let d = tempfile::tempdir().unwrap();
    let r = md(d.path(), &["bytecode", "--in", "-"], &format!("{MD1}\n"));
    let o = md(d.path(), &["bytecode", "-"], &format!("{MD1}\n"));
    same(&r, &o, 0);
}

#[test]
fn in_dash_r4_repair_reads_stdin() {
    let d = tempfile::tempdir().unwrap();
    let r = md(d.path(), &["repair", "--in", "-"], &format!("{MD1}\n"));
    let o = md(d.path(), &["repair", "-"], &format!("{MD1}\n"));
    same(&r, &o, 0);
}

#[test]
fn in_dash_r5_verify_reads_stdin() {
    let d = tempfile::tempdir().unwrap();
    let r = md(
        d.path(),
        &["verify", "--template", TPL, "--in", "-"],
        &format!("{MD1}\n"),
    );
    let o = md(
        d.path(),
        &["verify", "--template", TPL, "-"],
        &format!("{MD1}\n"),
    );
    same(&r, &o, 0);
    assert_eq!(r.stdout, "OK\n");
}

#[test]
fn in_dash_r6_encode_reads_template_from_stdin() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("t.txt"), format!("{TPL}\n")).unwrap();
    let r = md(
        d.path(),
        &["encode", "--in", "-", "--group-size", "0"],
        &format!("{TPL}\n"),
    );
    let o = md(
        d.path(),
        &["encode", "--in", "t.txt", "--group-size", "0"],
        "",
    );
    same(&r, &o, 0);
    assert_eq!(r.stdout, format!("{MD1}\n"));
}

#[test]
fn in_dash_r7_decompose_reads_stdin() {
    let d = tempfile::tempdir().unwrap();
    let r = md(d.path(), &["decompose", "--in", "-"], &format!("{DESC}\n"));
    let o = md(d.path(), &["decompose", "-"], &format!("{DESC}\n"));
    same(&r, &o, 0);
}

#[test]
fn in_dash_r8_descriptor_from_mk1_file_reads_stdin() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("c.txt"), cards()).unwrap();
    let r = md(
        d.path(),
        &["descriptor", MD1, "--from-mk1-file", "-"],
        &cards(),
    );
    let o = md(
        d.path(),
        &["descriptor", MD1, "--from-mk1-file", "c.txt"],
        "",
    );
    same(&r, &o, 0);
}

#[test]
fn in_dash_r9_address_from_mk1_file_reads_stdin() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("c.txt"), cards()).unwrap();
    let r = md(
        d.path(),
        &["address", MD1, "--from-mk1-file", "-"],
        &cards(),
    );
    let o = md(d.path(), &["address", MD1, "--from-mk1-file", "c.txt"], "");
    same(&r, &o, 0);
    assert!(
        r.stdout
            .contains("bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu")
    );
}

#[test]
fn in_dash_r10_verify_against_reads_stdin() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("c.txt"), cards()).unwrap();
    let r = md(
        d.path(),
        &[
            "descriptor",
            MD1,
            "--from-mk1-file",
            "c.txt",
            "--verify-against",
            "-",
        ],
        &format!("{MD1}\n"),
    );
    let o = md(
        d.path(),
        &[
            "descriptor",
            MD1,
            "--from-mk1-file",
            "c.txt",
            "--verify-against",
            MD1,
        ],
        "",
    );
    same(&r, &o, 1);
    assert!(
        r.stderr
            .contains("md: --verify-against: NOT spend-equal — the VALUES half differs.")
    );
}

#[test]
fn in_dash_r11_empty_stdin_text() {
    let d = tempfile::tempdir().unwrap();
    let r = md(d.path(), &["decode", "--in", "-"], "");
    let o = md(d.path(), &["decode", "-"], "");
    same(&r, &o, 2);
    assert_eq!(
        r.stderr,
        "md: expected at least one md1 string (positional or via stdin with '-')\n"
    );
}

#[test]
fn in_dash_r12_dot_slash_dash_is_a_file() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("-"), format!("{MD1}\n")).unwrap();
    let r = md(d.path(), &["decode", "--in", "./-"], "");
    assert_eq!(r.rc, 0, "{r:?}");
    assert_eq!(r.stdout, format!("{TPL}\n"));
}

#[test]
fn in_dash_r13_decompose_empty_stdin_text() {
    let d = tempfile::tempdir().unwrap();
    let r = md(d.path(), &["decompose", "--in", "-"], "");
    let o = md(d.path(), &["decompose", "-"], "");
    same(&r, &o, 2);
    assert!(
        r.stderr.starts_with("md: -: no descriptor on stdin"),
        "{r:?}"
    );
}

#[test]
fn in_dash_r14_encode_empty_stdin_text() {
    let d = tempfile::tempdir().unwrap();
    let r = md(d.path(), &["encode", "--in", "-"], "");
    assert_eq!(r.rc, 2, "{r:?}");
    assert_eq!(
        r.stderr,
        "md: --in -: no BIP-388 template on stdin (it is empty or blank)\n"
    );
    let b = md(d.path(), &["encode", "--in", "-"], "  \n\n");
    assert_eq!(b, r);
}

#[test]
fn in_dash_r15_verify_against_stdin_decode_failure_text() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("c.txt"), cards()).unwrap();
    let r = md(
        d.path(),
        &[
            "descriptor",
            MD1,
            "--from-mk1-file",
            "c.txt",
            "--verify-against",
            "-",
        ],
        "zz\n",
    );
    assert_eq!(r.rc, 2, "{r:?}");
    assert_eq!(
        r.stderr,
        "md: --verify-against -: read from stdin (`-` is stdin), but its content did not decode: codex32 decode error: string does not start with HRP md1\n"
    );
}

#[test]
fn in_dash_r16_from_mk1_file_empty_stdin_text() {
    let d = tempfile::tempdir().unwrap();
    let r = md(d.path(), &["descriptor", MD1, "--from-mk1-file", "-"], "");
    assert_eq!(r.rc, 2, "{r:?}");
    assert_eq!(
        r.stderr,
        "md: seating refused: --from-mk1-file -: no mk1 strings on stdin.\n"
    );
}

#[test]
fn in_dash_r17_from_mk1_file_stdin_bad_line_text() {
    let d = tempfile::tempdir().unwrap();
    let r = md(
        d.path(),
        &["descriptor", MD1, "--from-mk1-file", "-"],
        "zz\n",
    );
    assert_eq!(r.rc, 2, "{r:?}");
    assert_eq!(
        r.stderr,
        "md: seating refused: --from-mk1-file -: line 1 is not an mk1 string (it does not start with mk1). Blank lines and `#` comments are skipped; anything else is refused rather than ignored.\n"
    );
}

#[test]
fn in_dash_r18_encode_stdin_parse_error_is_scrubbed() {
    let d = tempfile::tempdir().unwrap();
    let t = "wsh(and_v(v:pk(@0/<0;1>/*),abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about(@1/<0;1>/*)))";
    let r = md(d.path(), &["encode", "--in", "-"], &format!("{t}\n"));
    assert_ne!(r.rc, 0, "{r:?}");
    assert_ne!(r.rc, 32, "{r:?}");
    let all = format!("{}{}", r.stdout, r.stderr);
    assert_eq!(all.matches("abandon about").count(), 0, "{all}");
    assert!(r.stderr.contains("(not echoed)"), "{r:?}");
}
