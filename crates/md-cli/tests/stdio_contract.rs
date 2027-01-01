//! FIX_stdio_contract (md): one test per R row of `design/FIX_stdio_contract.rows.tsv`.
//!
//! Each test runs its row's command as printed in the rows file (read from the
//! committed file, so the command is never retyped), through `bash -c` in a
//! fresh temporary directory, stdin `/dev/null`, with the directory of the
//! `md` binary first on PATH, and asserts the GREEN column of the doc's §5.
//! A row with an `O` row runs the O form too and asserts equal stdout, stderr
//! and exit. Public BIP-39 / signet fixtures only.

use std::process::{Command, Stdio};

const ROWS: &str = include_str!("../../../design/FIX_stdio_contract.rows.tsv");

const CARD: &str = "md1pqqgqpsqw3qj3kpgceney";
/// What `md encode 'wpkh(@0/<0;1>/*)'` puts on stderr (f220: it names the path
/// the card does not state).
const NOTE: &str = "note: this card has no keys and states no path for @0. The standard path of this script type is m/84'/0'/0' (on a test network m/84'/1'/0'). If a key was derived elsewhere, write that key's own path after its placeholder in the template (@N/PATH/<0;1>/*, with ' and not h) and encode again without --path, which puts one path on every key.\nnote: stdout is a keyless descriptor template (no keys)\n";
const J2P12: &str = "md: the first positional and the second positional both read stdin, and stdin can be read once. Give `-` once.\n";
const J2P23: &str = "md: the second positional and the third positional both read stdin, and stdin can be read once. Give `-` once.\n";
const NOT_HRP: &str = "md: codec error: codex32 decode error: string does not start with HRP md1\n";

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

fn row_cmd(id: &str) -> String {
    for line in ROWS.lines() {
        if let Some((rid, cmd)) = line.split_once('\t') {
            if rid == id {
                return cmd.to_string();
            }
        }
    }
    panic!("row {id} is not in the rows file");
}

fn run(id: &str) -> Out {
    let cmd = row_cmd(id);
    let dir = tempfile::tempdir().unwrap();
    let md = std::path::Path::new(env!("CARGO_BIN_EXE_md"));
    let bindir = md.parent().unwrap();
    let path = format!(
        "{}:{}",
        bindir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut bash = Command::new("bash");
    // An exported bash function (BASH_FUNC_md%%) would shadow the build too.
    for (k, _) in std::env::vars_os() {
        if k.to_string_lossy().starts_with("BASH_FUNC_") {
            bash.env_remove(k);
        }
    }
    let o = bash
        .arg("-c")
        .arg(&cmd)
        .current_dir(dir.path())
        .env("PATH", path)
        // util-linux script runs the inner command with $SHELL. A user's
        // login shell can reset PATH and select an installed md instead.
        .env("SHELL", "/bin/bash")
        .env_remove("BASH_ENV")
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .stdin(Stdio::null())
        .output()
        .expect("bash runs");
    Out {
        code: o.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

fn assert_refused_j2p(id: &str, text: &str) {
    let o = run(id);
    assert_eq!(o.code, 64, "{id} stderr: {}", o.stderr);
    assert_eq!(o.stdout, "", "{id}");
    assert_eq!(o.stderr, text, "{id}");
}

/// The R row's output equals its O row's, byte for byte.
fn assert_equals_oracle(r: &str, o: &str) {
    let a = run(r);
    let b = run(o);
    assert_eq!(b.code, 0, "{o} is the oracle and exits 0: {}", b.stderr);
    assert_eq!(a.code, b.code, "{r} vs {o} exit; stderr: {}", a.stderr);
    assert_eq!(a.stdout, b.stdout, "{r} vs {o} stdout");
    assert_eq!(a.stderr, b.stderr, "{r} vs {o} stderr");
}

fn assert_stdout_is(id: &str, code: i32, stdout: &str) {
    let o = run(id);
    assert_eq!(o.code, code, "{id} stderr: {}", o.stderr);
    assert_eq!(o.stdout, stdout, "{id} stderr: {}", o.stderr);
}

/// What the IO library says before it writes a file on a system that is not Unix, where it cannot
/// make the file owner-only; empty on Unix.
fn lib_warning() -> &'static str {
    if cfg!(unix) {
        ""
    } else {
        "Warning: owner-only file permissions cannot be enforced here. Use a private destination.\n"
    }
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn assert_pty_count(id: &str, count: &str) {
    let o = run(id);
    assert_eq!(o.stdout, format!("{count}\n"), "{id} stderr: {}", o.stderr);
}

// ---- J2 two `-` ----

#[test]
fn stdio_r1_decode_dash_dash_refused() {
    assert_refused_j2p("R1", J2P12);
}

#[test]
fn stdio_r2_verify_dash_dash_refused() {
    assert_refused_j2p("R2", J2P12);
}

#[test]
fn stdio_r3_inspect_dash_dash_refused() {
    assert_refused_j2p("R3", J2P12);
}

#[test]
fn stdio_r4_bytecode_dash_dash_refused() {
    assert_refused_j2p("R4", J2P12);
}

#[test]
fn stdio_r5_repair_dash_dash_refused() {
    // `md repair` prints its standing deprecation note on every run (R5 on the
    // base prints it too, appendix R5); the J2 refusal text is the first line
    // and the only other line is that note (builder decision, logged in the report).
    let o = run("R5");
    assert_eq!(o.code, 64, "{}", o.stderr);
    assert_eq!(o.stdout, "");
    let (first, rest) = o.stderr.split_once('\n').unwrap();
    assert_eq!(format!("{first}\n"), J2P12);
    assert!(
        rest.starts_with("note: `md repair` is deprecated") && rest.lines().count() == 1,
        "{rest}"
    );
}

#[test]
fn stdio_r6_dash_places_counted_among_positionals() {
    assert_refused_j2p("R6", J2P23);
}

#[test]
fn stdio_r7_from_mk1_file_and_verify_against_dash_refused() {
    assert_refused_j2p(
        "R7",
        "md: --from-mk1-file and --verify-against both read stdin, and stdin can be read once. Give `-` to one of them and a file to the other.\n",
    );
}

#[test]
fn stdio_r8_decompose_dash_dash_refused() {
    assert_refused_j2p("R8", J2P12);
}

#[test]
fn stdio_r9_one_dash_still_reads_stdin() {
    let o = run("R9");
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_eq!(o.stdout, "wpkh(@0/<0;1>/*)\n");
}

#[test]
fn stdio_r10_verify_against_dash_alone_reads_stdin() {
    assert_stdout_is("R10", 0, "1\n");
}

#[cfg(unix)]
// Windows cannot identify a redirected standard stream through io-lib's same_file, so the exit-8 refusal is unix only.
#[test]
fn stdio_r11_same_file_guard_before_dash_dash() {
    let o = run("R11");
    assert_eq!(o.code, 8, "{}", o.stderr);
    // macOS `wc -l` pads its count with spaces; the count itself is asserted exactly.
    let got = if cfg!(target_os = "macos") {
        o.stdout.trim_start()
    } else {
        o.stdout.as_str()
    };
    assert_eq!(got, "1\n");
    assert!(
        o.stderr
            .starts_with("md: standard output is the same file as standard input"),
        "{}",
        o.stderr
    );
}

#[test]
fn stdio_r12_remedy_single_dash_reads_stdin() {
    assert_stdout_is("R12", 0, "wpkh(@0/<0;1>/*)\nremedy exit 0\n");
}

#[test]
fn stdio_r13_in_dash_dash_keeps_clap_conflict() {
    let o = run("R13");
    assert_eq!(o.code, 64, "{}", o.stderr);
    assert_eq!(o.stdout, "");
    assert!(
        o.stderr
            .starts_with("error: the argument '--in <FILE>' cannot be used with '[STRINGS]...'"),
        "{}",
        o.stderr
    );
    assert!(!o.stderr.contains("both read stdin"), "{}", o.stderr);
}

// ---- J3 terminal hint (a pty from util-linux script(1); fails, not skips, without it) ----

#[cfg(target_os = "linux")]
fn need_script() {
    assert!(
        Command::new("bash")
            .args(["-c", "command -v script >/dev/null"])
            .status()
            .unwrap()
            .success(),
        "util-linux script(1) is required for the pty rows"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn stdio_r20_tty_hint_spec_row() {
    need_script();
    assert_pty_count("R20", "1");
}

#[cfg(target_os = "linux")]
#[test]
fn stdio_r21_tty_hint_decode() {
    need_script();
    assert_pty_count("R21", "1");
}

#[cfg(target_os = "linux")]
#[test]
fn stdio_r22_tty_hint_inspect_in_dash() {
    need_script();
    assert_pty_count("R22", "1");
}

#[cfg(target_os = "linux")]
#[test]
fn stdio_r23_tty_hint_decompose() {
    need_script();
    assert_pty_count("R23", "1");
}

#[cfg(target_os = "linux")]
#[test]
fn stdio_r24_tty_hint_encode() {
    need_script();
    assert_pty_count("R24", "1");
}

#[cfg(target_os = "linux")]
#[test]
fn stdio_r25_tty_hint_from_mk1_file() {
    need_script();
    assert_pty_count("R25", "1");
}

#[cfg(target_os = "linux")]
#[test]
fn stdio_r26_tty_hint_verify_against() {
    need_script();
    assert_pty_count("R26", "1");
}

#[cfg(target_os = "linux")]
#[test]
fn stdio_r28_typed_card_is_shown() {
    need_script();
    assert_pty_count("R28", "1");
}

#[cfg(target_os = "linux")]
#[test]
fn stdio_r29_dash_dash_refused_before_hint() {
    need_script();
    assert_pty_count("R29", "1");
}

#[test]
fn stdio_r27_no_hint_off_a_terminal() {
    let o = run("R27");
    assert_eq!(o.stdout, "0\n", "{}", o.stderr);
}

// ---- J4 BOM ----

#[test]
fn stdio_r30_bom_decode_stdin() {
    assert_equals_oracle("R30", "O30");
}

#[test]
fn stdio_r31_bom_decode_in_file_crlf() {
    assert_equals_oracle("R31", "O31");
}

#[test]
fn stdio_r32_bom_encode_stdin() {
    assert_equals_oracle("R32", "O32");
}

#[test]
fn stdio_r33_bom_encode_in_file() {
    assert_equals_oracle("R33", "O33");
}

#[test]
fn stdio_r34_bom_decompose_stdin() {
    assert_equals_oracle("R34", "O34");
}

#[test]
fn stdio_r35_bom_decompose_in_file() {
    assert_equals_oracle("R35", "O35");
}

#[test]
fn stdio_r36_bom_from_mk1_file() {
    assert_equals_oracle("R36", "O36");
}

#[test]
fn stdio_r37_bom_from_mk1_file_stdin() {
    assert_equals_oracle("R37", "O37");
}

#[test]
fn stdio_r38_bom_verify_against_stdin() {
    // The row prints stderr's first line on stdout (`2>&1 >/dev/null | head -n 1`).
    let a = run("R38");
    let b = run("O38");
    assert!(
        b.stdout.starts_with("md: --verify-against: SPEND-EQUAL"),
        "{}",
        b.stdout
    );
    assert_eq!(a.code, b.code);
    assert_eq!(a.stdout, b.stdout);
}

#[test]
fn stdio_r39_second_bom_kept() {
    let o = run("R39");
    assert_eq!(o.code, 2, "{}", o.stderr);
    assert_eq!(o.stdout, "");
    assert_eq!(o.stderr, NOT_HRP);
}

#[test]
fn stdio_r40_crlf_blank_lines_unchanged() {
    let o = run("R40");
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_eq!(o.stdout, "wpkh(@0/<0;1>/*)\n");
}

#[test]
fn stdio_r41_bom_in_argv_not_removed() {
    let o = run("R41");
    assert_eq!(o.code, 2, "{}", o.stderr);
    assert_eq!(o.stdout, "");
    assert_eq!(o.stderr, NOT_HRP);
}

// ---- J6 `--out -` ----

#[test]
fn stdio_r50_out_dash_is_stdout_encode() {
    assert_equals_oracle("R50", "O50");
}

#[test]
fn stdio_r51_out_dash_with_json_refused() {
    let o = run("R51");
    assert_eq!(o.code, 64, "{}", o.stderr);
    assert_eq!(o.stdout, "");
    assert_eq!(
        o.stderr,
        "md: --out - and --json both write to stdout; give --out FILE, or leave out --out.\n"
    );
}

#[test]
fn stdio_r52_out_dash_is_stdout_descriptor() {
    assert_equals_oracle("R52", "O52");
}

#[test]
fn stdio_r53_out_dash_with_in_dash() {
    assert_equals_oracle("R53", "O53");
}

#[test]
fn stdio_r54_gen_man_out_dash_is_a_directory() {
    assert_stdout_is("R54", 0, "a directory ./- exists\n");
}

#[test]
fn stdio_r55_dot_slash_dash_is_a_file() {
    let o = run("R55");
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_eq!(o.stdout, "a file ./- exists\n");
    assert_eq!(o.stderr, format!("{}{NOTE}", lib_warning()));
}

#[test]
fn stdio_r56_descriptor_out_still_requires_emit() {
    let o = run("R56");
    assert_eq!(o.code, 64, "{}", o.stderr);
    assert_eq!(o.stdout, "");
    assert!(
        o.stderr.starts_with(
            "error: the following required arguments were not provided:\n  --emit <FORM>\n"
        ),
        "{}",
        o.stderr
    );
}

// ---- J8 same file, replace notice ----

#[test]
fn stdio_r60_replaced_line_spec_row() {
    assert_stdout_is("R60", 0, "1\n");
}

#[test]
fn stdio_r61_replaced_line_encode() {
    let o = run("R61");
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_eq!(o.stdout, format!("{CARD}\n"));
    assert_eq!(
        o.stderr,
        format!("{}md: replaced r.txt\n{NOTE}", lib_warning())
    );
}

#[test]
fn stdio_r62_no_replaced_line_for_a_new_file() {
    assert_stdout_is("R62", 1, "0\n");
}

#[test]
fn stdio_r63_replaced_path_single_quoted() {
    // The row keeps the first line of stderr, which off Unix is the library's warning.
    let first = if cfg!(unix) {
        "md: replaced 'a b.txt'\n"
    } else {
        lib_warning()
    };
    assert_stdout_is("R63", 0, first);
}

#[test]
fn stdio_r64_replaced_leading_dash_gets_dot_slash() {
    // The row keeps the first line of stderr, which off Unix is the library's warning.
    let first = if cfg!(unix) {
        "md: replaced ./-r.txt\n"
    } else {
        lib_warning()
    };
    assert_stdout_is("R64", 0, first);
}

#[cfg(unix)]
#[test]
fn stdio_r65_replaced_unprintable_path_named_by_flag() {
    assert_stdout_is("R65", 0, "md: replaced the --out file\n");
}

#[cfg(unix)]
#[test]
fn stdio_r66_replaced_symlink_named_as_given() {
    assert_stdout_is("R66", 0, "md: replaced l.txt\nl.txt is still a link\n");
}

#[test]
fn stdio_r67_replaced_line_after_chunk_set_id() {
    // The row keeps three lines of stderr; off Unix the third is the library's warning.
    let third = if cfg!(unix) {
        "md: replaced o.txt\n"
    } else {
        lib_warning()
    };
    let head = "chunk-set-id: 0x1479f\nwarning: this card will carry master-key fingerprints. A fingerprint identifies the seed behind a key and links the card to that seed's other wallets: anyone who reads the card learns it. Keep them on a card that holds the keys: a signing device finds its own key by its fingerprint.\n";
    assert_stdout_is("R67", 0, &format!("{head}{third}"));
}

#[test]
fn stdio_r68_replaced_line_with_json() {
    let o = run("R68");
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_eq!(
        o.stdout,
        format!(
            "{{\n  \"network\": \"mainnet\",\n  \"phrase\": \"{CARD}\",\n  \"schema\": \"md-cli/2\",\n  \"unstated_origins\": [\n    {{\n      \"slot\": 0,\n      \"standard_path\": \"m/84'/0'/0'\",\n      \"standard_path_test_network\": \"m/84'/1'/0'\"\n    }}\n  ]\n}}\n{CARD}\n"
        )
    );
    assert_eq!(
        o.stderr,
        format!("{}md: replaced r.txt\n{NOTE}", lib_warning())
    );
}

#[test]
fn stdio_r69_in_equals_out_still_refused() {
    let o = run("R69");
    assert_eq!(o.code, 8, "{}", o.stderr);
    assert_eq!(o.stdout, "wpkh(@0/<0;1>/*)\n");
    assert!(
        o.stderr
            .starts_with("md: the --out file is the same file as the --in file"),
        "{}",
        o.stderr
    );
}

#[test]
fn stdio_r70_stdin_is_never_the_same_file() {
    let o = run("R70");
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_eq!(o.stdout, format!("{CARD}\n"));
    assert_eq!(
        o.stderr,
        format!("{}md: replaced t.txt\n{NOTE}", lib_warning())
    );
}

#[test]
fn stdio_r71_no_replaced_line_on_a_failed_write() {
    let o = run("R71");
    assert_eq!(o.code, 32, "{}", o.stderr);
    assert_eq!(o.stdout, "");
    // Windows reports opening a directory for writing as "Access is denied. (os error 5)".
    let want = if cfg!(windows) {
        "md: cannot write the output: the --out file: Access is denied. (os error 5)\n"
    } else {
        "md: cannot write the output: the --out file: Is a directory (os error 21)\n"
    };
    assert_eq!(o.stderr, format!("{}{want}", lib_warning()));
}

#[cfg(unix)]
#[test]
fn stdio_r72_no_replaced_line_for_a_stream_name() {
    assert_stdout_is("R72", 0, &format!("{CARD}\n{NOTE}"));
}

#[test]
fn stdio_r73_descriptor_in_equals_out_still_refused() {
    let o = run("R73");
    assert_eq!(o.code, 8, "{}", o.stderr);
    // macOS `wc -l` pads its count with spaces; the count itself is asserted exactly.
    let got = if cfg!(target_os = "macos") {
        o.stdout.trim_start()
    } else {
        o.stdout.as_str()
    };
    assert_eq!(got, "2\n");
    assert!(
        o.stderr
            .starts_with("md: the --out file is the same file as the --from-mk1-file file"),
        "{}",
        o.stderr
    );
}

#[cfg(unix)]
#[test]
fn stdio_r74_stream_alias_of_stdin_still_refused() {
    let o = run("R74");
    assert_eq!(o.code, 8, "{}", o.stderr);
    assert_eq!(o.stdout, "wpkh(@0/<0;1>/*)\n");
    assert!(
        o.stderr
            .starts_with("md: the --out file is the same file as standard input"),
        "{}",
        o.stderr
    );
}

#[cfg(target_os = "linux")]
#[test]
fn stdio_r75_replaced_line_for_a_regular_file_under_dev_shm() {
    assert_stdout_is("R75", 0, "1\n");
}

#[cfg(unix)]
// MD-12 checks stdin aliases on every supported Unix.
#[test]
fn stdio_r76_in_dev_stdin_same_file_still_refused() {
    let o = run("R76");
    assert_eq!(o.code, 8, "{}", o.stderr);
    assert_eq!(o.stdout, "wpkh(@0/<0;1>/*)\n");
    assert!(
        o.stderr
            .starts_with("md: the --out file is the same file as the --in file"),
        "{}",
        o.stderr
    );
}

// MD-12 (a): --in /dev/stdin names the file the shell redirected onto stdin. macOS does not
// resolve /dev/stdin by path, so md compares the open descriptors; the row is RED only there.
#[cfg(unix)]
#[test]
fn stdio_r77_in_dev_stdin_onto_out_refused_on_every_unix() {
    let o = run("R77");
    assert_eq!(o.code, 8, "{}", o.stderr);
    assert_eq!(o.stdout, "wpkh(@0/<0;1>/*)\n");
    assert_eq!(o.stderr, SAME_AS_IN);
}

// MD-12 (b): --from-mk1-file /dev/fd/3 onto --out, fd 3 redirected from the same file.
#[cfg(unix)]
#[test]
fn stdio_r78_from_mk1_file_dev_fd_onto_out_refused_on_every_unix() {
    let o = run("R78");
    assert_eq!(o.code, 8, "{}", o.stderr);
    // macOS `wc -l` pads its count with spaces; the count itself is asserted exactly.
    assert_eq!(o.stdout.trim_start(), "2\n");
    assert_eq!(o.stderr, SAME_AS_MK1);
}

// MD-12 (c): --json --out /dev/stdout with stdout redirected to a file.
#[cfg(unix)]
#[test]
fn stdio_r79_json_out_dev_stdout_onto_redirect_refused_on_every_unix() {
    let o = run("R79");
    assert_eq!(o.code, 8, "{}", o.stderr);
    assert_eq!(o.stdout, "");
    assert_eq!(o.stderr, SAME_AS_STDOUT);
}

#[cfg(unix)]
#[path = "common/same_file.rs"]
mod same_file;
#[cfg(unix)]
use same_file::{SAME_AS_IN, SAME_AS_MK1, SAME_AS_STDOUT};
