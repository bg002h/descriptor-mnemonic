use crate::error::CliError;
use md_codec::encode::strip_display_separators;

/// Strip mstring display separators (SPEC §3.2) from each md1 input string so a
/// grouped or unbroken card both re-ingest. The render verbs resolve a lone
/// stdin dash, a file name and several strings in one argument in dispatch
/// (`card::strings_of_args`) before this.
pub fn strip_md1_inputs(strings: &[String]) -> Vec<String> {
    strings
        .iter()
        .map(|s| strip_display_separators(s))
        .collect()
}

/// Read a list of md1 strings: positional `args` minus a leading `"-"`,
/// which means "read one string per line from stdin." `"-"` may appear
/// as any positional value but is processed once across the list.
/// Mirrors mk-cli's `read_mk1_strings` helper (cross-CLI parity).
///
/// **P3 §6b — hoisted here from `cmd::repair` and made `pub`.** It had one
/// caller and `md repair` was the only verb that could read stdin; `decode`,
/// `verify`, `inspect` and `bytecode` each took `-` as a LITERAL positional and
/// failed with `string does not start with HRP md1`. This is the shape `mk`
/// already has at `mk-cli`'s `cmd/mod.rs::read_mk1_strings`, which this
/// function's doc comment already claimed parity with while sitting in a
/// different module with a fifth of the reach.
///
/// It strips display separators **per line** before deciding a line is empty,
/// which is what lets a grouped md1 string be pasted
/// straight back in. The shared crate's `records::split_record_stream` filters
/// on `trim().is_empty()` and returns the line unchanged, so it does not do
/// this — which is why P3 declines it and extends this instead.
/// P3 §6b — the md1 intake for the reading verbs, across all three channels.
///
/// `--in FILE` reads the tool's OWN input material: md1 strings, one per line.
/// It goes through the SAME per-line strip as `-` does, so a grouped
/// md1 string re-ingests from a file exactly as it does from a
/// pipe.
///
/// `--in` and the positional are declared mutually exclusive in clap, so this
/// function never has to invent a precedence rule.
///
/// `flag` names the ACTUAL flag the caller is reading a file for in every
/// message this function renders (review r1 M3) — every reading verb's own
/// `--in`, but also `md descriptor --verify-against FILE`
/// (`resolve_verify_against`), which reuses this same file-reading
/// convention without owning a `--in` of its own. Before M3 this hardcoded
/// `"--in"`, so `--verify-against` on an empty file told the operator about
/// a flag they never passed.
pub fn read_md1_inputs(
    args: &[String],
    in_file: Option<&std::path::Path>,
    flag: &str,
) -> Result<Vec<String>, CliError> {
    let Some(path) = in_file else {
        return read_md1_strings(args, "--in");
    };
    // `-` is stdin (§6j J1), tested before anything else; a file named `-` is `./-`.
    if path == std::path::Path::new("-") {
        return read_md1_strings(&["-".to_string()], "--in");
    }
    // The FLAG is named in the refusal, never the path as typed (MDE-W2): a
    // bare "No such file or directory" is the one message an operator cannot
    // act on, and a path is argv, which md does not print back.
    let buf = crate::no_echo::read_path(path)
        .map_err(|e| CliError::read_failure(format_args!("the {flag} file"), &e))?;
    let out: Vec<String> = buf.lines().flat_map(card::strings_in).collect();
    if out.is_empty() {
        return Err(CliError::Input(format!(
            "the {flag} file holds no md1 strings. An EMPTY file is what a FAILED \
             upstream command leaves behind -- check the command that wrote it."
        )));
    }
    Ok(out)
}

/// P3 §6b — read a BIP-388 template from `--in FILE` on `md encode`.
///
/// "Own input material" is not a formality (§6b): `encode`'s input is a
/// TEMPLATE, and the reading verbs' input is md1 strings. A single `--in` that
/// meant both would be a filename implying a different artifact, which is what
/// made an earlier acceptance criterion unsatisfiable.
pub fn read_template_file(path: &std::path::Path) -> Result<String, CliError> {
    if path == std::path::Path::new("-") {
        // `-` is stdin (§6j J1); through `no_echo` so a parse error that quotes
        // the template is scrubbed.
        let buf = crate::no_echo::read_stdin("the BIP-388 template", "--in")
            .map_err(|e| CliError::read_failure(format_args!("stdin read"), &e))?;
        let t = buf.trim();
        if t.is_empty() {
            return Err(CliError::Input(
                "--in -: no BIP-388 template on stdin (it is empty or blank)".to_string(),
            ));
        }
        return Ok(t.to_string());
    }
    let buf = crate::no_echo::read_path(path)
        .map_err(|e| CliError::read_failure(format_args!("the --in file"), &e))?;
    let t = buf.trim();
    if t.is_empty() {
        return Err(CliError::Input(
            "the --in file holds no BIP-388 template (it is empty or blank)".to_string(),
        ));
    }
    Ok(t.to_string())
}

/// P3 §6b — write the artifact to `--out FILE`, created **0600**.
///
/// Through the shared crate's `write_private`, never `std::fs::write`: F-244.
/// `write` has no root re-export in `mnemonic-io-lib`, so the path is
/// module-qualified; the unqualified form is an `E0425`.
///
/// `--out` OVERWRITES (operator ruling 2026-08-26), and `write_private` sets
/// the mode a SECOND time on the open file because `OpenOptions::mode()` binds
/// on create only -- an existing 0644 target would otherwise stay 0644, which
/// is the case a re-run actually hits.
///
/// mnemonic-io-lib writes a temporary beside FILE and renames it over FILE, so a
/// failed write leaves an existing FILE unchanged. A write error exits 32 with
/// `md: cannot write the output: the --out file: <error>` plus a state sentence only when a second
/// look at FILE confirms it (bh-md-C4, R2); a standard-stream name says nothing about the disk.
pub fn write_artifact(path: &std::path::Path, body: &str) -> Result<(), CliError> {
    let stdio = names_standard_stream(path);
    let before = if stdio { Snap::Other } else { Snap::take(path) };
    // D13: an existing regular file is replaced. A stream alias is never
    // noticed (`stdio_alias_of` is None for a regular file under /dev/shm).
    #[cfg(unix)]
    let alias = {
        let fd = stdio_alias_of(path);
        if fd == Some(1) && crate::out::stdout_was_closed() {
            return Err(CliError::Io(
                "cannot write the output: the --out file is standard output, and standard output \
                 is closed. Nothing was written."
                    .into(),
            ));
        }
        fd.is_some()
    };
    #[cfg(not(unix))]
    let alias = false;
    let replaces = !alias && std::fs::metadata(path).is_ok_and(|m| m.is_file());
    match mnemonic_io_lib::write::write_private(path, body.as_bytes()) {
        Ok(()) => {
            if replaces {
                // Printed directly: a success line, and J9 lets it carry the
                // path; `shown` would scrub the typed path.
                match shell_word(path) {
                    Some(w) => eprintln!("md: replaced {w}"),
                    None => eprintln!("md: replaced the --out file"),
                }
            }
            Ok(())
        }
        Err(e) => {
            // R2 (T6): one line, exit 32. The state sentence is said only when a
            // second look confirms it; a standard-stream alias is written into
            // the open stream, so nothing is said about the disk.
            let after = if stdio { Snap::Other } else { Snap::take(path) };
            let tail = state_tail("It", &before, &after);
            Err(CliError::Io(format!(
                "cannot write the output: the --out file: {e}{tail}"
            )))
        }
    }
}

/// One shell word for a path printed in a line (§6h; the same rule as me's
/// `shell_word`). `None` is the placeholder: a path that is not UTF-8, or holds
/// a control, direction mark, line separator or backslash, is hidden so the line never
/// names a different file. A leading `-` gets `./`. A path made only of
/// `A-Z a-z 0-9 _ . / , : @ + -` prints as is; anything else is single-quoted,
/// each `'` written `'\''`. An empty path is quoted too, so it stays one word.
pub fn shell_word(path: &std::path::Path) -> Option<String> {
    let s = path.to_str()?;
    if s.chars().any(|c| {
        c.is_control()
            || matches!(c, '\\' | '\u{061c}' | '\u{200e}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    }) {
        return None;
    }
    let s = if s.starts_with('-') {
        format!("./{s}")
    } else {
        s.to_string()
    };
    let plain = |c: char| c.is_ascii_alphanumeric() || "_./,:@+-".contains(c);
    Some(if !s.is_empty() && s.chars().all(plain) {
        s
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    })
}

/// The place word for the `n`th positional (1-based): `first` to `tenth`, then
/// the numeral with its English suffix (`11th`, `12th`, `13th`, `21st`, `22nd`,
/// `23rd`, `101st`, `111th`).
pub fn ordinal(n: usize) -> String {
    const WORDS: [&str; 10] = [
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
        "tenth",
    ];
    if (1..=10).contains(&n) {
        return WORDS[n - 1].to_string();
    }
    let suffix = match (n % 100, n % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// §6j J2 for md's positional readers (FIX_stdio_contract D1, D2): two or more
/// positional values exactly `-` are refused, exit 64, before anything is read.
/// The two places are named by their order among the positional values.
pub fn refuse_two_dashes(args: &[String]) -> Result<(), CliError> {
    let mut dashes = args
        .iter()
        .enumerate()
        .filter(|(_, a)| a.as_str() == "-")
        .map(|(i, _)| i + 1);
    if let (Some(a), Some(b)) = (dashes.next(), dashes.next()) {
        return Err(CliError::Usage(format!(
            "the {} positional and the {} positional both read stdin, and stdin can be read once. Give `-` once.",
            ordinal(a),
            ordinal(b)
        )));
    }
    Ok(())
}

/// One input of a verb, for [`refuse_output_names_input`]: where it is read from,
/// and the label the refusal prints for it (`the --in file`, `standard input`);
/// a path is named by its flag, never as typed (MDE-W2).
pub struct InputName<'a> {
    endpoint: mnemonic_io_lib::write::Endpoint<'a>,
    label: String,
}

impl<'a> InputName<'a> {
    /// An input named by a flag and a path (`--in`, `--from-mk1-file`,
    /// `--verify-against`), the path named by its flag.
    pub fn path(flag: &str, p: &'a std::path::Path) -> Self {
        // `-` is stdin, never "the same file" as an output (§6j J1/J8).
        if p == std::path::Path::new("-") {
            return InputName::stdin();
        }
        InputName {
            endpoint: mnemonic_io_lib::write::Endpoint::Path(p),
            label: format!("the {flag} file"),
        }
    }

    /// Standard input.
    pub fn stdin() -> Self {
        InputName {
            endpoint: mnemonic_io_lib::write::Endpoint::Stdin,
            label: "standard input".to_string(),
        }
    }

    /// `--in PATH` when given, else standard input when the positional
    /// strings include `-` (what `read_md1_strings` reads), else none.
    pub fn in_or_stdin(
        in_file: Option<&'a std::path::Path>,
        strings: &[String],
    ) -> Vec<InputName<'a>> {
        match in_file {
            Some(p) => vec![InputName::path("--in", p)],
            None if strings.iter().any(|s| s == "-") => vec![InputName::stdin()],
            None => Vec::new(),
        }
    }
}

// The three functions below are a copy, kept line-for-line, of the private
// `spelled_alias`, `stdio_alias_of` and `alias_fd` in the vendored
// mnemonic-io-lib (`vendor/mnemonic-io-lib/src/write.rs`, lines 517-597). md
// uses them only to decide whether `--out` is a stream alias. Drop the copy when
// io-lib exports them (FOLLOWUPS io-lib-stdio-alias-identity).

/// The descriptor `p` names: as given, or as its canonical parent joined with
/// its name (`/dev/./stdout`, or `d/1` with `d` -> `/dev/fd`).
#[cfg(unix)]
fn spelled_alias(p: &std::path::Path) -> Option<i32> {
    use std::path::Path;
    if let Some(n) = alias_fd(p) {
        return Some(n);
    }
    let dir = match p.parent() {
        Some(d) if !d.as_os_str().is_empty() => d,
        _ => Path::new("."),
    };
    // The name itself must exist: `/dev/fd/1/.` has file_name `1` but is
    // ENOTDIR to the kernel.
    std::fs::symlink_metadata(p).ok()?;
    alias_fd(&std::fs::canonicalize(dir).ok()?.join(p.file_name()?))
}

/// The descriptor `path` reaches: itself, or a hop of its last component's
/// symlink chain (at most 40 hops).
#[cfg(unix)]
fn stdio_alias_of(path: &std::path::Path) -> Option<i32> {
    let mut p = path.to_path_buf();
    for _ in 0..=40 {
        if let Some(n) = spelled_alias(&p) {
            return Some(n);
        }
        if !std::fs::symlink_metadata(&p).ok()?.file_type().is_symlink() {
            return None;
        }
        let link = std::fs::read_link(&p).ok()?;
        p = if link.is_absolute() {
            link
        } else {
            p.parent()?.join(link)
        };
    }
    None
}

/// The descriptor of THIS process `p` names as spelled: 0, 1, 2 for
/// `/dev/stdin|stdout|stderr`; N for `/dev/fd/N` and `/proc/W/fd/N`, W = `self`,
/// `thread-self`, this pid, `self/task/T` or `<this pid>/task/T`. N and T are
/// digits, and the name must exist, so a closed N, another process's thread T
/// or `/dev/fd/01` is `None`. So is every other path.
#[cfg(unix)]
fn alias_fd(p: &std::path::Path) -> Option<i32> {
    use std::path::Path;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let s = p.to_str()?;
    match s {
        "/dev/stdin" => return Some(0),
        "/dev/stdout" => return Some(1),
        "/dev/stderr" => return Some(2),
        _ => {}
    }
    let n = match s.strip_prefix("/dev/fd/") {
        Some(n) => n,
        None => {
            let (who, n) = s.strip_prefix("/proc/")?.rsplit_once("/fd/")?;
            let who = match who.split_once("/task/") {
                Some((w, t)) if digits(t) && w != "thread-self" => w,
                Some(_) => return None,
                None => who,
            };
            // This process's pid as THIS /proc numbers it: getpid() differs in a
            // pid namespace that kept its parent's /proc.
            let me = std::fs::read_link("/proc/self").ok()?;
            if who != "self" && who != "thread-self" && Path::new(who) != me {
                return None;
            }
            n
        }
    };
    if !digits(n) {
        return None;
    }
    let fd = n.parse().ok()?;
    std::fs::symlink_metadata(p).ok()?;
    Some(fd)
}

/// `(dev, ino)` of the open file behind descriptor `fd`, through a duplicate;
/// `None` when `fd` is closed or is not a regular file.
#[cfg(unix)]
fn fd_dev_ino(fd: i32) -> Option<(u64, u64)> {
    use std::os::fd::{FromRawFd, OwnedFd};
    use std::os::unix::fs::MetadataExt;
    // SAFETY: fcntl(F_DUPFD_CLOEXEC) takes no pointer; a bad fd returns -1.
    let dup = unsafe { libc::fcntl(fd, libc::F_DUPFD_CLOEXEC, 0) };
    if dup < 0 {
        return None;
    }
    // SAFETY: `dup` is a fresh descriptor this function owns.
    let owned = unsafe { OwnedFd::from_raw_fd(dup) };
    let m = std::fs::File::from(owned).metadata().ok()?;
    m.is_file().then(|| (m.dev(), m.ino()))
}

// Handle either side being a redirected descriptor. The path of a macOS
// stream device is not the identity of the file open behind it.
fn same_destination(
    out: mnemonic_io_lib::write::Endpoint<'_>,
    inputs: &[mnemonic_io_lib::write::Endpoint<'_>],
) -> Option<usize> {
    #[cfg(not(unix))]
    {
        mnemonic_io_lib::write::same_file(out, inputs)
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        fn file(e: mnemonic_io_lib::write::Endpoint<'_>) -> Option<(u64, u64)> {
            match e {
                mnemonic_io_lib::write::Endpoint::Path(p) => {
                    if let Some(fd) = stdio_alias_of(p) {
                        return fd_dev_ino(fd);
                    }
                    let m = std::fs::metadata(p).ok()?;
                    m.is_file().then(|| (m.dev(), m.ino()))
                }
                mnemonic_io_lib::write::Endpoint::Stdin => fd_dev_ino(0),
                mnemonic_io_lib::write::Endpoint::Stdout => fd_dev_ino(1),
            }
        }
        let alias = |e| matches!(e, mnemonic_io_lib::write::Endpoint::Path(p) if stdio_alias_of(p).is_some());
        inputs.iter().position(|&input| {
            if alias(out) || alias(input) {
                file(out).is_some_and(|id| file(input) == Some(id))
            } else {
                mnemonic_io_lib::write::same_file(out, &[input]).is_some()
            }
        })
    }
}

/// FIX_bh1119_md_out_names_input S1-S4: refuse, before anything is read or
/// printed, a run whose output is one of its own inputs.
///
/// `stdout` is true when the verb will write on standard output; `out` is the
/// `--out FILE`; `json_out` is true for `md encode` with both `--json` and
/// `--out` (X3: stdout and FILE one file). Identity is the shared crate's
/// `same_file` (symlinks followed, hard links equal, pipes and terminals never
/// match). The checks run in order X2 (stdout), X1 (`--out`), X3; the first
/// match refuses with exit 8 (REFUSED: a different destination waives it)
/// and names the first matching input.
pub fn refuse_output_names_input(
    stdout: bool,
    out: Option<&std::path::Path>,
    json_out: bool,
    inputs: &[InputName<'_>],
) -> Result<(), CliError> {
    let eps: Vec<mnemonic_io_lib::write::Endpoint<'_>> =
        inputs.iter().map(|i| i.endpoint).collect();
    if stdout {
        if let Some(i) = same_destination(mnemonic_io_lib::write::Endpoint::Stdout, &eps) {
            return Err(CliError::Refused(format!(
                "standard output is the same file as {}, so the output would go into the file md reads its input from. A > redirect empties that file before md starts, so check that it still holds what you expect. Write to a new name.",
                inputs[i].label
            )));
        }
    }
    if let Some(o) = out {
        // A stream alias (`/dev/stdout`, `/dev/fd/N`, ...) is decided by the open
        // descriptor only, never by a path `stat` (which on macOS is not the
        // redirected file); any other `--out` is compared by path.
        //
        // D12 (§6j J8): `-` is never the same file as an `--out` path, so the
        // path comparison leaves out every stdin input; only the stream-alias
        // branch can name stdin.
        let by_path = || {
            let idx: Vec<usize> = (0..eps.len())
                .filter(|&i| !matches!(eps[i], mnemonic_io_lib::write::Endpoint::Stdin))
                .collect();
            let sub: Vec<mnemonic_io_lib::write::Endpoint<'_>> =
                idx.iter().map(|&i| eps[i]).collect();
            same_destination(mnemonic_io_lib::write::Endpoint::Path(o), &sub).map(|j| idx[j])
        };
        #[cfg(unix)]
        let hit = if stdio_alias_of(o).is_some() {
            same_destination(mnemonic_io_lib::write::Endpoint::Path(o), &eps)
        } else {
            by_path()
        };
        #[cfg(not(unix))]
        let hit = by_path();
        if let Some(i) = hit {
            return Err(CliError::Refused(format!(
                "the --out file is the same file as {} (the same path, a symlink, a hard link or a standard-stream name), and md does not write into a file it reads its input from. Write to a new name.",
                inputs[i].label
            )));
        }
        if json_out
            && same_destination(
                mnemonic_io_lib::write::Endpoint::Stdout,
                &[mnemonic_io_lib::write::Endpoint::Path(o)],
            )
            .is_some()
        {
            return Err(CliError::Refused(
                "the --out file and standard output are the same file (the same path, a symlink or a hard link), so what md prints on stdout would go into the file it writes. A > redirect empties that file before md starts, so check that it still holds what you expect. Write to a new name."
                    .to_string(),
            ));
        }
    }
    Ok(())
}

/// The state sentence (with its leading `. `) when the two looks at FILE agree, else empty.
fn state_tail(f: &str, before: &Snap, after: &Snap) -> String {
    match (before, after) {
        (Snap::Regular(a), Snap::Regular(b)) if a == b => format!(". {f} is unchanged."),
        (Snap::Absent, Snap::Absent) => ". Nothing was written.".to_string(),
        _ => String::new(),
    }
}

/// What `std::fs::metadata` (symlinks followed) says about an `--out` FILE.
enum Snap {
    /// A regular file: (dev, ino, len, mtime seconds, mtime nanoseconds).
    #[cfg_attr(not(unix), allow(dead_code))]
    Regular((u64, u64, u64, i64, i64)),
    /// NotFound, including a dangling symlink.
    Absent,
    Other,
}

impl Snap {
    fn take(path: &std::path::Path) -> Snap {
        match std::fs::metadata(path) {
            #[cfg(unix)]
            Ok(m) if m.is_file() => {
                use std::os::unix::fs::MetadataExt;
                Snap::Regular((m.dev(), m.ino(), m.len(), m.mtime(), m.mtime_nsec()))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Snap::Absent,
            _ => Snap::Other,
        }
    }
}

/// True when FILE names a standard stream: its typed path, or a hop of its
/// symlink chain, or that path's or hop's canonical parent joined with its
/// name, starts with `/dev/` or `/proc/`.
fn names_standard_stream(path: &std::path::Path) -> bool {
    fn hit(p: &std::path::Path) -> bool {
        let s = p.to_string_lossy();
        s.starts_with("/dev/") || s.starts_with("/proc/")
    }
    // The typed name, or its canonical parent joined with its name.
    fn spelled(p: &std::path::Path) -> bool {
        if hit(p) {
            return true;
        }
        let Some(name) = p.file_name() else {
            return false;
        };
        let parent = match p.parent() {
            Some(d) if !d.as_os_str().is_empty() => d,
            _ => std::path::Path::new("."),
        };
        std::fs::canonicalize(parent).is_ok_and(|c| hit(&c.join(name)))
    }
    let mut cur = path.to_path_buf();
    // A bounded walk: every hop is tested as spelled, and a symlink loop ends the chain.
    for _ in 0..=40 {
        if spelled(&cur) {
            return true;
        }
        match std::fs::read_link(&cur) {
            Ok(t) => {
                cur = if t.is_absolute() {
                    t
                } else {
                    cur.parent().unwrap_or(std::path::Path::new("")).join(t)
                };
            }
            Err(_) => break,
        }
    }
    false
}

pub fn read_md1_strings(args: &[String], flag: &str) -> Result<Vec<String>, CliError> {
    // D1: two `-` are refused before anything is read.
    refuse_two_dashes(args)?;
    let mut out = Vec::with_capacity(args.len());
    let mut consumed_stdin = false;
    for a in args {
        if a == "-" && !consumed_stdin {
            consumed_stdin = true;
            let buf = crate::no_echo::read_stdin("the md1 strings, one per line,", flag)
                .map_err(|e| CliError::read_failure(format_args!("stdin read"), &e))?;
            // mstring display-grouping (SPEC §3.2): strip separators so a
            // grouped or unbroken card both re-ingest. (repair OUTPUT stays
            // unbroken — no grouping flags on `md repair`.)
            out.extend(buf.lines().flat_map(card::strings_in));
        } else if a == "-" {
            // Unreachable: `refuse_two_dashes` refused a second `-` above.
        } else {
            out.extend(card::strings_of_args(std::slice::from_ref(a), flag)?);
        }
    }
    if out.is_empty() {
        return Err(CliError::Input(
            "expected at least one md1 string (positional or via stdin with '-')".into(),
        ));
    }
    Ok(out)
}

pub mod address;
pub mod build;
pub mod bytecode;
pub(crate) mod card;
#[cfg(feature = "cli-compiler")]
pub mod compile;
pub mod compose;
pub mod decode;
pub mod decompose;
pub mod descriptor;
pub mod encode;
pub mod gen_man;
#[cfg(feature = "json")]
pub mod gui_schema;
pub mod inspect;
pub mod partial;
pub mod repair;
pub mod shape_key;
pub mod vectors;
pub mod verdict;
pub mod verify;

#[cfg(test)]
mod state_tail_tests {
    use super::{Snap, state_tail};

    const SAME: (u64, u64, u64, i64, i64) = (1, 2, 3, 4, 5);

    fn reg(x: (u64, u64, u64, i64, i64)) -> Snap {
        Snap::Regular(x)
    }

    #[test]
    fn regular_same_is_unchanged() {
        assert_eq!(state_tail("F", &reg(SAME), &reg(SAME)), ". F is unchanged.");
    }

    #[test]
    fn regular_with_any_field_differing_says_nothing() {
        for x in [
            (9, 2, 3, 4, 5),
            (1, 9, 3, 4, 5),
            (1, 2, 9, 4, 5),
            (1, 2, 3, 9, 5),
            (1, 2, 3, 4, 9),
        ] {
            assert_eq!(state_tail("F", &reg(SAME), &reg(x)), "", "{x:?}");
        }
    }

    #[test]
    fn absent_twice_says_nothing_was_written() {
        assert_eq!(
            state_tail("F", &Snap::Absent, &Snap::Absent),
            ". Nothing was written."
        );
    }

    #[test]
    fn other_combinations_say_nothing() {
        assert_eq!(state_tail("F", &Snap::Absent, &reg(SAME)), "");
        assert_eq!(state_tail("F", &reg(SAME), &Snap::Absent), "");
        assert_eq!(state_tail("F", &Snap::Other, &Snap::Other), "");
        assert_eq!(state_tail("F", &Snap::Other, &Snap::Absent), "");
        assert_eq!(state_tail("F", &reg(SAME), &Snap::Other), "");
    }

    /// Real files: `Snap::take` must see each of ino, len, mtime seconds and mtime nanoseconds
    /// (the other three fields held equal), so a field dropped from the snapshot fails here.
    #[cfg(unix)]
    mod real_files {
        use super::{Snap, state_tail};
        use std::time::{Duration, UNIX_EPOCH};

        fn set(p: &std::path::Path, body: &str, t: Duration) {
            std::fs::write(p, body).unwrap();
            let f = std::fs::OpenOptions::new().write(true).open(p).unwrap();
            f.set_modified(UNIX_EPOCH + t).unwrap();
        }

        /// Snapshot, change the one file in place (same ino) or replace it, snapshot again.
        fn tail(before: &Snap, p: &std::path::Path) -> String {
            state_tail("F", before, &Snap::take(p))
        }

        #[test]
        fn take_sees_ino_len_mtime_sec_and_nsec() {
            let d = tempfile::tempdir().unwrap();
            let t = Duration::new(1_000_000, 500);
            let a = d.path().join("a");
            set(&a, "abc", t);
            let snap = Snap::take(&a);
            assert_eq!(tail(&snap, &a), ". F is unchanged.");
            // len only
            set(&a, "abcd", t);
            assert_eq!(tail(&snap, &a), "", "len");
            // mtime seconds only
            set(&a, "abc", Duration::new(1_000_001, 500));
            assert_eq!(tail(&snap, &a), "", "mtime sec");
            // mtime nanoseconds only
            set(&a, "abc", Duration::new(1_000_000, 501));
            assert_eq!(tail(&snap, &a), "", "mtime nsec");
            // ino only: a second file with the same len and mtime, renamed over a
            set(&a, "abc", t);
            let b = d.path().join("b");
            set(&b, "abc", t);
            std::fs::rename(&b, &a).unwrap();
            assert_eq!(tail(&snap, &a), "", "ino");
        }
    }
}

#[cfg(test)]
mod in_dash_tests {
    use super::InputName;

    #[test]
    fn in_dash_d6_dash_input_is_stdin_endpoint() {
        let i = InputName::path("--in", std::path::Path::new("-"));
        assert!(matches!(
            i.endpoint,
            mnemonic_io_lib::write::Endpoint::Stdin
        ));
        assert_eq!(i.label, "standard input");
        let f = InputName::path("--in", std::path::Path::new("./-"));
        assert!(matches!(
            f.endpoint,
            mnemonic_io_lib::write::Endpoint::Path(_)
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::{ordinal, shell_word};
    use std::path::Path;

    #[test]
    fn proc_names_are_streams_even_without_procfs() {
        assert!(super::names_standard_stream(Path::new("/proc/self/fd/1")));
        assert!(!super::names_standard_stream(Path::new(
            "/proc-data/report"
        )));
    }

    #[test]
    fn shell_word_quotes_and_prefixes() {
        assert_eq!(shell_word(Path::new("r.txt")).as_deref(), Some("r.txt"));
        assert_eq!(shell_word(Path::new("-r.txt")).as_deref(), Some("./-r.txt"));
        assert_eq!(
            shell_word(Path::new("a b.txt")).as_deref(),
            Some("'a b.txt'")
        );
        assert_eq!(shell_word(Path::new("it's")).as_deref(), Some("'it'\\''s'"));
    }

    #[test]
    fn shell_word_placeholder_for_unprintable_paths() {
        for p in [
            "r\tx",
            "r\nx",
            "r\u{1b}x",
            "r\u{7f}x",
            "r\\x",
            "r\u{9b}x",
            "r\u{061c}x",
            "r\u{200e}x",
            "r\u{2028}x",
            "r\u{202e}x",
            "r\u{2068}x",
        ] {
            assert_eq!(shell_word(Path::new(p)), None, "{p:?}");
        }
    }

    #[test]
    fn stdin_ordinals() {
        for (n, w) in [
            (1, "first"),
            (10, "tenth"),
            (11, "11th"),
            (12, "12th"),
            (13, "13th"),
            (21, "21st"),
            (22, "22nd"),
            (23, "23rd"),
            (101, "101st"),
            (111, "111th"),
        ] {
            assert_eq!(ordinal(n), w, "{n}");
        }
    }
}
