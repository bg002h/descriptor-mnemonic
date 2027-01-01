//! bughunt-1119 `bh-md-C4`, `bh-md-I1` and `bh-md-I7` (`design/FIX_bh1119_md_out_writes.md`): an
//! `--out` write that fails closed (the old file survives), `md encode --json --out` that writes
//! both, and a failing `md encode` that has written nothing. One test per FIX section 4 row, named
//! exactly as the row. `<dir>` in an expected text is the test's temp dir.
//!
//! FSIZE rows run the built `md` under `RLIMIT_FSIZE` with `SIGXFSZ` ignored, so a write past the
//! limit returns `EFBIG`; this stands in for a full disk or a quota.

#![allow(missing_docs)]
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const T: &str = "wpkh(@0/<0;1>/*)";
const P: &str = "pkh(@0/<0;1>/*)";
const W: &str = "wsh(pk(@0/<0;1>/*))";
const CARD: &str = "md1pqqgqpsqw3qj3kpgceney\n";
/// Both stderr lines of `md encode T` (f220 added the first).
const NOTE: &str = "note: this card has no keys and states no path for @0. The standard path of this script type is m/84'/0'/0' (on a test network m/84'/1'/0'). If a key was derived elsewhere, write that key's own path after its placeholder in the template (@N/PATH/<0;1>/*, with ' and not h) and encode again without --path, which puts one path on every key.\nnote: stdout is a keyless descriptor template (no keys)";
const CODEC: &str =
    "md: codec error: non-canonical wrapper requires explicit origin for @0, but none provided";
const V_B1_WALLET: &str = include_str!("fixtures/seating/v-b1-wallet.txt");

fn md_cmd(args: &[&str]) -> Command {
    let mut c = Command::new(assert_cmd::cargo::cargo_bin("md"));
    c.args(args);
    c
}

/// Run with `RLIMIT_FSIZE = limit` and `SIGXFSZ` ignored.
fn fsize(mut c: Command, limit: u64) -> Command {
    unsafe {
        c.pre_exec(move || {
            let lim = libc::rlimit {
                rlim_cur: limit as libc::rlim_t,
                rlim_max: limit as libc::rlim_t,
            };
            libc::signal(libc::SIGXFSZ, libc::SIG_IGN);
            libc::setrlimit(libc::RLIMIT_FSIZE, &lim);
            Ok(())
        });
    }
    c
}

// Absolute temporary names can share four letters with an OS error ("target"
// and "large" share "arge"). Keep the exact stderr contract without relying
// on how no_echo handles an incidental match in a test runner's directory.
fn in_dir(dir: &Path, args: &[&str]) -> Command {
    let mut c = md_cmd(args);
    c.current_dir(dir);
    c
}

fn run(mut c: Command) -> Output {
    c.output().unwrap()
}
fn rc(o: &Output) -> i32 {
    o.status.code().unwrap()
}
fn so(o: &Output) -> String {
    String::from_utf8(o.stdout.clone()).unwrap()
}
fn se(o: &Output) -> String {
    String::from_utf8(o.stderr.clone()).unwrap()
}
fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}
fn tmp_files(d: &Path) -> Vec<String> {
    std::fs::read_dir(d)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".tmp"))
        .collect()
}
/// The --out file is named by its flag (MDE-W2); `_x` is the path the row wrote.
fn err27(_x: &Path) -> String {
    "md: cannot write the output: the --out file: File too large (os error 27). It is unchanged.\n"
        .to_string()
}
fn mint(f: &Path, tpl: &str) {
    let o = run(md_cmd(&["encode", tpl, "--out", s(f)]));
    assert_eq!(rc(&o), 0, "{}", se(&o));
}

#[test]
fn o1_failed_overwrite_keeps_previous_file() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("F");
    mint(&f, T);
    assert_eq!(std::fs::read_to_string(&f).unwrap(), CARD);
    let o = run(fsize(in_dir(d.path(), &["encode", P, "--out", "F"]), 8));
    assert_eq!(rc(&o), 32);
    assert_eq!(se(&o), err27(&f));
    assert_eq!(so(&o), "");
    assert_eq!(std::fs::read_to_string(&f).unwrap(), CARD);
    assert_eq!(tmp_files(d.path()), Vec::<String>::new());
}

#[test]
fn o2_failed_overwrite_keeps_previous_file_descriptor_emit_md1() {
    let d = tempfile::tempdir().unwrap();
    let dd = d.path().join("D");
    let kf = d.path().join("mk1.txt");
    let mk1: Vec<&str> = V_B1_WALLET
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("mk1"))
        .collect();
    std::fs::write(&kf, mk1.join("\n") + "\n").unwrap();
    let md1: Vec<&str> = V_B1_WALLET
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("md1"))
        .collect();
    let mut args: Vec<&str> = vec!["descriptor"];
    args.extend(md1.iter());
    args.extend(["--from-mk1-file", "mk1.txt", "--emit", "md1", "--out", "D"]);
    let o = run(in_dir(d.path(), &args));
    assert_eq!(rc(&o), 0, "{}", se(&o));
    let before = std::fs::read(&dd).unwrap();
    assert!(before.len() > 8);
    let o = run(fsize(in_dir(d.path(), &args), 8));
    assert_eq!(rc(&o), 32);
    let want = format!(
        "chunk-set-id: 0xa0066\nwarning: this card will carry master-key fingerprints. A fingerprint identifies the seed behind a key and links the card to that seed's other wallets: anyone who reads the card learns it. Keep them on a card that holds the keys: a signing device finds its own key by its fingerprint.\n{}",
        err27(&dd)
    );
    assert_eq!(se(&o), want);
    assert_eq!(std::fs::read(&dd).unwrap(), before);
}

#[test]
fn o3_out_write_error_text_and_exit() {
    let d = tempfile::tempdir().unwrap();
    let x = d.path().join("nodir").join("x.md1");
    let o = run(md_cmd(&["encode", T, "--out", s(&x)]));
    assert_eq!(rc(&o), 32);
    assert_eq!(
        se(&o),
        "md: cannot write the output: the --out file: No such file or directory (os error 2). Nothing was written.\n"
            .to_string()
    );
    assert_eq!(so(&o), "");
}

#[test]
fn o4_read_only_dir_refuses_and_keeps_file() {
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("skipping o4: root bypasses directory permissions");
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let ro = d.path().join("ro");
    std::fs::create_dir(&ro).unwrap();
    let f = ro.join("F");
    mint(&f, T);
    std::fs::set_permissions(&ro, std::fs::Permissions::from_mode(0o500)).unwrap();
    // Keep arbitrary TMPDIR components out of argv. Otherwise a shared
    // substring can legitimately redact part of "Permission denied".
    let o = run(in_dir(d.path(), &["encode", P, "--out", "ro/F"]));
    std::fs::set_permissions(&ro, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(rc(&o), 32);
    assert_eq!(
        se(&o),
        "md: cannot write the output: the --out file: Permission denied (os error 13). It is unchanged.\n"
    );
    assert_eq!(std::fs::read_to_string(&f).unwrap(), CARD);
    assert_eq!(tmp_files(&ro), Vec::<String>::new());
}

#[test]
fn o5_symlink_out_replaces_target_keeps_link() {
    let d = tempfile::tempdir().unwrap();
    let t = d.path().join("T.md1");
    let l = d.path().join("L.md1");
    std::fs::write(&t, "OLD\n").unwrap();
    std::fs::set_permissions(&t, std::fs::Permissions::from_mode(0o644)).unwrap();
    std::os::unix::fs::symlink(&t, &l).unwrap();
    let o = run(md_cmd(&["encode", T, "--out", s(&l)]));
    assert_eq!(rc(&o), 0, "{}", se(&o));
    assert!(
        std::fs::symlink_metadata(&l)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(std::fs::read_to_string(&t).unwrap(), CARD);
    assert_eq!(
        std::fs::metadata(&t).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

#[test]
fn o6_json_with_out_writes_both() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("F");
    let o = run(md_cmd(&["encode", T, "--json", "--out", s(&f)]));
    assert_eq!(rc(&o), 0, "{}", se(&o));
    assert_eq!(std::fs::read_to_string(&f).unwrap(), CARD);
    assert_eq!(
        std::fs::metadata(&f).unwrap().permissions().mode() & 0o777,
        0o600
    );
    let plain = run(md_cmd(&["encode", T, "--json"]));
    assert_eq!(so(&o), so(&plain));
    assert_eq!(se(&o), format!("{NOTE}\n"));
}

#[test]
fn o7_json_with_out_grouped_file_unbroken_json() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("F");
    let o = run(md_cmd(&[
        "encode",
        T,
        "--json",
        "--group-size",
        "5",
        "--out",
        s(&f),
    ]));
    assert_eq!(rc(&o), 0, "{}", se(&o));
    assert_eq!(
        std::fs::read_to_string(&f).unwrap(),
        "md1pq qgqps qw3qj 3kpgc eney\n"
    );
    let v: serde_json::Value = serde_json::from_str(&so(&o)).unwrap();
    assert_eq!(v["phrase"], "md1pqqgqpsqw3qj3kpgceney");
}

#[test]
fn o8_json_with_unwritable_out_fails() {
    let d = tempfile::tempdir().unwrap();
    let x = d.path().join("nodir").join("x.md1");
    let o = run(md_cmd(&["encode", T, "--json", "--out", s(&x)]));
    assert_eq!(rc(&o), 32);
    assert_eq!(so(&o), "");
    assert_eq!(
        se(&o),
        "md: cannot write the output: the --out file: No such file or directory (os error 2). Nothing was written.\n"
            .to_string()
    );
}

#[test]
fn o9_json_with_out_and_full_stdout_keeps_file() {
    if !Path::new("/dev/full").exists() {
        eprintln!("skipping o9: /dev/full is unavailable");
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("F");
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .unwrap();
    let mut c = md_cmd(&["encode", T, "--json", "--out", s(&f)]);
    c.stdout(Stdio::from(full));
    let o = run(c);
    assert_eq!(rc(&o), 32);
    assert_eq!(
        se(&o),
        format!("{NOTE}\nmd: cannot write the output: No space left on device (os error 28)\n")
    );
    assert_eq!(std::fs::read_to_string(&f).unwrap(), CARD);
}

#[test]
fn o10_failed_policy_id_keeps_prior_file() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("F");
    std::fs::write(&f, "PRIOR\n").unwrap();
    let o = run(md_cmd(&[
        "encode",
        W,
        "--policy-id-fingerprint",
        "--out",
        s(&f),
    ]));
    assert_eq!(rc(&o), 2);
    assert_eq!(se(&o), format!("{CODEC}\n"));
    assert_eq!(so(&o), "");
    assert_eq!(std::fs::read_to_string(&f).unwrap(), "PRIOR\n");
}

#[test]
fn o11_failed_policy_id_prints_nothing_on_stdout() {
    let o = run(md_cmd(&["encode", W, "--policy-id-fingerprint"]));
    assert_eq!(rc(&o), 2);
    assert_eq!(so(&o), "");
    assert_eq!(se(&o), format!("{CODEC}\n"));
}

#[test]
fn o12_failed_policy_id_absent_out_stays_absent() {
    let d = tempfile::tempdir().unwrap();
    let n = d.path().join("N");
    let o = run(md_cmd(&[
        "encode",
        W,
        "--policy-id-fingerprint",
        "--out",
        s(&n),
    ]));
    assert_eq!(rc(&o), 2);
    assert_eq!(se(&o), format!("{CODEC}\n"));
    assert!(!n.exists());
}

#[test]
fn o13_failed_policy_id_force_chunked_prints_only_the_error() {
    let o = run(md_cmd(&[
        "encode",
        W,
        "--policy-id-fingerprint",
        "--force-chunked",
    ]));
    assert_eq!(rc(&o), 2);
    assert_eq!(so(&o), "");
    assert_eq!(se(&o), format!("{CODEC}\n"));
}

#[test]
fn o14_failed_policy_id_json_out_keeps_prior_file() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("F");
    std::fs::write(&f, "PRIOR\n").unwrap();
    let o = run(md_cmd(&[
        "encode",
        W,
        "--policy-id-fingerprint",
        "--json",
        "--out",
        s(&f),
    ]));
    assert_eq!(rc(&o), 2);
    assert_eq!(se(&o), format!("{CODEC}\n"));
    assert_eq!(std::fs::read_to_string(&f).unwrap(), "PRIOR\n");
}

/// Run `encode T --out <out>` with RLIMIT_FSIZE 0 and stdout appended to `s.txt` (`OLD BACKUP\n`);
/// the stream is the target, so md must say nothing about the disk. Skips where `/dev/stdout` is absent.
fn alias_row(out_of: impl Fn(&Path) -> std::path::PathBuf) {
    if !Path::new("/dev/stdout").exists() {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let out = out_of(d.path());
    let sfile = d.path().join("s.txt");
    std::fs::write(&sfile, "OLD BACKUP\n").unwrap();
    let appended = std::fs::OpenOptions::new()
        .append(true)
        .open(&sfile)
        .unwrap();
    // The direct /proc alias is already independent of the temp directory.
    let arg = out.strip_prefix(d.path()).unwrap_or(&out);
    let mut c = fsize(in_dir(d.path(), &["encode", T, "--out", s(arg)]), 0);
    c.stdout(Stdio::from(appended));
    let o = run(c);
    assert_eq!(rc(&o), 32);
    assert_eq!(
        se(&o),
        "md: cannot write the output: the --out file: File too large (os error 27)\n".to_string()
    );
    assert_eq!(std::fs::read_to_string(&sfile).unwrap(), "OLD BACKUP\n");
}

#[test]
fn o15b_symlink_to_stdout() {
    // L -> /dev/stdout, L2 -> L: the chain's first hop starts with /dev/.
    alias_row(|d| {
        std::os::unix::fs::symlink("/dev/stdout", d.join("L")).unwrap();
        std::os::unix::fs::symlink("L", d.join("L2")).unwrap();
        d.join("L2")
    });
}

// This test uses the Linux /proc/self/fd interface.
#[cfg(target_os = "linux")]
#[test]
fn o15c_proc_fd_name() {
    alias_row(|_| std::path::PathBuf::from("/proc/self/fd/1"));
}

#[test]
fn o15d_dir_symlink_to_dev() {
    // dl -> /dev: both the hop walk and the canonical parent can identify the alias.
    alias_row(|d| {
        std::os::unix::fs::symlink("/dev", d.join("dl")).unwrap();
        d.join("dl").join("stdout")
    });
}

#[test]
fn o16_link_through_dev_dir_link_names_no_state() {
    // d -> /dev, L -> d/fd/1: no hop starts with /dev/, only a hop's canonical parent does.
    alias_row(|d| {
        std::os::unix::fs::symlink("/dev", d.join("d")).unwrap();
        std::os::unix::fs::symlink("d/fd/1", d.join("L")).unwrap();
        d.join("L")
    });
}

#[test]
fn o15_stdio_alias_onto_a_file_names_no_state() {
    if !Path::new("/dev/stdout").exists() {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let sfile = d.path().join("s.txt");
    std::fs::write(&sfile, "OLD BACKUP\n").unwrap();
    let appended = std::fs::OpenOptions::new()
        .append(true)
        .open(&sfile)
        .unwrap();
    let mut c = fsize(md_cmd(&["encode", T, "--out", "/dev/stdout"]), 0);
    c.stdout(Stdio::from(appended));
    let o = run(c);
    assert_eq!(rc(&o), 32);
    assert_eq!(
        se(&o),
        "md: cannot write the output: the --out file: File too large (os error 27)\n"
    );
    assert_eq!(std::fs::read_to_string(&sfile).unwrap(), "OLD BACKUP\n");
}

const MK1_C1: &str = "mk1ppync0pqp3eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpm3rs0hclkgf9ms44m7hdspckw";
const MK1_C2: &str = "mk1ppync0ppvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysksj0p7rseahka905ygx0n";

/// MD-12 (a): `md encode --in /dev/stdin --out t.txt < t.txt` refuses and leaves the file as it was
/// (macOS does not resolve `/dev/stdin` by path, so only a descriptor comparison catches it).
#[test]
fn md12a_in_dev_stdin_onto_out_is_refused_and_the_input_survives() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("t.txt");
    std::fs::write(&f, format!("{T}\n")).unwrap();
    let mut c = in_dir(
        d.path(),
        &["encode", "--in", "/dev/stdin", "--out", "t.txt"],
    );
    c.stdin(Stdio::from(std::fs::File::open(&f).unwrap()));
    let o = run(c);
    assert_eq!(rc(&o), 8, "{}", se(&o));
    assert_eq!(se(&o), SAME_AS_IN);
    assert_eq!(std::fs::read_to_string(&f).unwrap(), format!("{T}\n"));
}

/// MD-12 (b): `md descriptor <md1> --from-mk1-file /dev/fd/3 --out c.txt 3<c.txt` refuses and keeps c.txt.
#[test]
fn md12b_from_mk1_file_dev_fd_onto_out_is_refused_and_the_input_survives() {
    use std::os::fd::AsRawFd;
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("c.txt");
    let body = format!("{MK1_C1}\n{MK1_C2}\n");
    std::fs::write(&f, &body).unwrap();
    let input = std::fs::File::open(&f).unwrap();
    let raw = input.as_raw_fd();
    let mut c = in_dir(
        d.path(),
        &[
            "descriptor",
            "md1pqqgqpsqw3qj3kpgceney",
            "--from-mk1-file",
            "/dev/fd/3",
            "--network",
            "signet",
            "--emit",
            "md1",
            "--out",
            "c.txt",
        ],
    );
    unsafe {
        c.pre_exec(move || {
            // dup2 onto itself keeps FD_CLOEXEC, so clear the flag when raw is already 3.
            let r = if raw == 3 {
                libc::fcntl(3, libc::F_SETFD, 0)
            } else {
                libc::dup2(raw, 3)
            };
            if r < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let o = run(c);
    drop(input);
    assert_eq!(rc(&o), 8, "{}", se(&o));
    assert_eq!(se(&o), SAME_AS_MK1);
    assert_eq!(std::fs::read_to_string(&f).unwrap(), body);
}

/// MD-12 (c): `md encode --json --out /dev/stdout > f.txt` refuses; the file holds nothing from md.
#[test]
fn md12c_json_out_dev_stdout_onto_a_redirect_is_refused() {
    let d = tempfile::tempdir().unwrap();
    let f = d.path().join("f.txt");
    let redirect = std::fs::File::create(&f).unwrap();
    let mut c = in_dir(d.path(), &["encode", T, "--json", "--out", "/dev/stdout"]);
    c.stdout(Stdio::from(redirect));
    let o = run(c);
    assert_eq!(rc(&o), 8, "{}", se(&o));
    assert_eq!(se(&o), SAME_AS_STDOUT);
    assert_eq!(std::fs::read_to_string(&f).unwrap(), "");
}

#[cfg(unix)]
#[path = "common/same_file.rs"]
mod same_file;
#[cfg(unix)]
use same_file::{SAME_AS_IN, SAME_AS_MK1, SAME_AS_STDOUT};

/// A name that ends in `/` or `/.` names a directory: the open fails, and no file is made under the
/// name without that end.
#[test]
fn an_out_name_ending_in_a_slash_writes_no_file() {
    for name in ["new/", "new/."] {
        let d = tempfile::tempdir().unwrap();
        let o = run(in_dir(d.path(), &["encode", T, "--out", name]));
        assert_eq!(rc(&o), 32, "{name}: {}", se(&o));
        assert!(
            se(&o).contains("md: cannot write the output: the --out file: "),
            "{name}: {}",
            se(&o)
        );
        assert_eq!(so(&o), "", "{name}");
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 0, "{name}");
    }
}
