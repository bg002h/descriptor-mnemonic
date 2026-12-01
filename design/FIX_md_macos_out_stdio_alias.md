# FIX_md_macos_out_stdio_alias: `--out /dev/stdout` onto an input is refused on macOS too ([md-n9-macos-dev-stdout], Important)

Small-fix track (W4, md-cli 0.22.1). Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-30.
Repo descriptor-mnemonic, branch `fix/md-macos-stdout-1130`, cut from `origin/main` e4b37cb1 (md-cli 0.22.0 release
prep, the tag whose macOS `release test` failed). Crate `md-cli` only; no md-codec change, no wire change, no new flag,
type, command or printed text. The vendored mnemonic-io-lib is not touched.

Ruling: Brian 2026-11-30 ~15:00 (coordinator `memory/brian-pr-rulings-1129.md`, last block, item 2): "macOS `--out
/dev/stdout` onto input (md n9): option B, refuse on macOS too (fd-based check of /dev/stdout, /dev/fd/1), small-fix
track, proven by macOS CI before the tag." The coordinator's brief for this document states the scope: `md encode --in
X --out /dev/stdout` with stdout redirected onto X, and `/dev/fd/1`, and any `/dev/fd/N` naming the input, is REFUSED
on macOS exactly as on Linux: the same text, the same exit 8, before any write. Source of the defect and of option B:
coordinator `agent-reports/triage-md-release-0220-1130.md` F2.

Toolchain: `export PATH=$HOME/.cargo/bin:$PATH`; cargo 1.85.0 (`rust-toolchain.toml`); `--locked`; every cargo call
with `CARGO_BUILD_JOBS=6`; nextest `-j 6`; never `--release`. Test data: the keyless template `TPL` =
`wpkh(@0/<0;1>/*)` and the files `Row::new()` already makes in `crates/md-cli/tests/bh1119_md_out_names_input.rs`
(`tpl.txt`, `K.txt`, `V.txt`, `card.txt`). No seed and no secret is used.

## 1. The defect (RED evidence)

`refuse_output_names_input` (`crates/md-cli/src/cmd/mod.rs:182-222`) runs X1 (`--out` names an input) as
`same_file(Endpoint::Path(o), inputs)` (`cmd/mod.rs:200-209`). io-lib identifies a path by `fs::metadata` (a path
`stat`, symlinks followed; `vendor/mnemonic-io-lib/src/write.rs:561-596` `path_identity`), and only a regular file
can match (`write.rs:639-647`).

- Linux: `/dev/stdout` -> `/proc/self/fd/1`, a magic link, so the path `stat` lands on the redirected file and X1
  refuses. Measured by the author on e4b37cb1 (`target/debug/md`, dev profile, each in a fresh directory with
  `tpl.txt` = TPL): every spelling in section 2 S2 exits 8 with the X1 line and leaves the input unchanged
  (section 4 lists each).
- macOS: `/dev/stdout` -> `fd/1` on devfs/fdesc; the path `stat` is not the redirected file, so `same_file` sees no
  regular file, X1 never matches and md runs: exit 0, the card appended into the input file. Measured by CI, not by
  the author: release run 46400225659, job 141784469905 `release test (macos-latest) (tag)`, step `cargo nextest run
  --locked --workspace --no-fail-fast`: `FAIL [0.032s] md-cli::bh1119_md_out_names_input
  n9_encode_out_dev_stdout_onto_in_refuses`, `panicked at crates/md-cli/tests/bh1119_md_out_names_input.rs:314:5`,
  `left: 0`, `right: 8`; summary `1922 tests run: 1921 passed, 1 failed, 6 skipped`. n10 and n11 (stdout itself
  redirected onto the input, no `--out`) pass there, because X2 uses `Endpoint::Stdout`, an `fstat` of a duplicate of
  descriptor 1 (`write.rs:598-626` `fd_identity`, `endpoint_identity`).

The shipped guarantee this breaks: `design/FIX_bh1119_md_out_names_input.md:33` ("the same through ... `--out
/dev/stdout >>tpl.txt`"), the X1 text's own "or a standard-stream name", and the toolkit manual paragraph
(`mnemonic-toolkit` `docs/manual/src/40-cli-reference/42-md.md:819`), which names no platform limit.

## 2. Spec delta (behaviour)

- **S1 (where).** Only check 2 (X1) of `refuse_output_names_input` changes (`cmd/mod.rs:200-209`), and only on
  `#[cfg(unix)]`. X2 (`cmd/mod.rs:190-199`) and X3 (`cmd/mod.rs:210-221`) are unchanged; non-Unix X1 is unchanged.
- **S2 (which `--out` values are a stream).** On Unix, `--out` OUT is a *stream alias* of descriptor N exactly when
  io-lib's writer would write it into descriptor N: the rules of the vendored io-lib's private `stdio_alias_of`
  (`vendor/mnemonic-io-lib/src/write.rs:174-193`) with its helpers `spelled_alias` (`:157-172`) and `alias_fd`
  (`:195-237`). That is: `/dev/stdin` (0), `/dev/stdout` (1), `/dev/stderr` (2), `/dev/fd/N`, and on Linux
  `/proc/self/fd/N` and the other `/proc/W/fd/N` forms `alias_fd` accepts; as typed, or as its canonical parent joined
  with its name (`/dev/./stdout`), or reached through the last component's symlink chain (at most 40 hops); N is ASCII
  digits and the name must exist (so a closed N, or `/dev/fd/01`, is not an alias). These functions are private in
  io-lib 0.1.3 (and in mnemonic-engrave origin/master 3b42e0ed, io-lib 0.1.4), so md-cli carries a copy, kept
  line-for-line with the vendored source, in `crates/md-cli/src/cmd/mod.rs` (builder names the functions; the copy's
  doc comment cites the vendored file and lines). md uses the copy only for this check.
- **S3 (identity of a stream alias).** When OUT is a stream alias of N, X1 compares the open file behind descriptor N,
  not the path: duplicate N (`libc::fcntl(N, libc::F_DUPFD_CLOEXEC, 0)`; a negative result means no match; md-cli
  already depends on `libc` and calls `libc::fcntl` in `src/out.rs:44`), wrap it as an `OwnedFd`, take
  `File::metadata()`; only a regular file has an identity, `(dev, ino)` from `std::os::unix::fs::MetadataExt`. Each
  input reduces as io-lib reduces it: `Endpoint::Path(p)` is `fs::metadata(p)` (symlinks followed), a regular file
  giving `(dev, ino)`, anything else (absent, not regular, an error) matching nothing; `Endpoint::Stdin` is the same
  duplicate-and-`fstat` of descriptor 0. The FIRST input in S3 order of `FIX_bh1119_md_out_names_input` with an equal
  `(dev, ino)` is named. A stream alias is decided ONLY by this descriptor comparison: it is never also run through
  `same_file(Endpoint::Path(o), ..)` (so Linux CI exercises the same code macOS runs; section 4 P1). An OUT that is not
  a stream alias keeps today's `same_file(Endpoint::Path(o), &eps)`.
- **S4 (the refusal).** A match returns the existing X1 error, `CliError::Refused`, built by the existing X1 `format!`
  at `cmd/mod.rs:204-208` (one call site, so the text cannot drift), with `<OUT>` = `o.display()` as typed and
  `<INPUT>` = the matched input's label. Printed by `main` as one stderr line, exit 8, before any input is read and
  before anything is written (the guard's place, `FIX_bh1119_md_out_names_input` S2, is unchanged).
- **S5 (verbs and `--out` paths covered).** `out` is `Some` at exactly two call sites, so the change reaches exactly
  these (grep `refuse_output_names_input`, e4b37cb1):
  - `md encode --out FILE` (`crates/md-cli/src/main.rs:129-130` the flag; `main.rs:1018-1022` the call), input
    `--in PATH`;
  - `md descriptor --out FILE` (`main.rs:584-585` the flag, `requires = "emit"`; `main.rs:1243-1247` the call),
    inputs `--from-mk1-file PATH` and an existing-file `--verify-against`.
  The other call sites pass `out = None` and are not affected: `decode` `main.rs:1098`, `verify` `:1116`, `inspect`
  `:1138`, `bytecode` `:1151`, `address` `:1303`, `decompose` `:1344`, `repair` `cmd/repair.rs:87`.
  `md vectors --out` (`main.rs:284-286`) and `md gen-man --out` write directories and never reach the guard
  (`FIX_bh1119_md_out_names_input` S2).
- **S6 (Linux).** On Linux every stream alias in S2 already refuses through the path `stat` (section 4 rows), and the
  descriptor `fstat` gives the same `(dev, ino)`, so no Linux outcome changes where `/proc` is mounted. Where `/proc` is
  not mounted (`/dev/stdout` dangles), a stream alias onto an input was not refused and now is; that is the intended
  behaviour, not a separate decision.
- **Not changed (filed, section 8):** X3 for a stream alias (`md encode --json --out /dev/stdout >F`: Linux refuses
  with X3, macOS does not; outside the ruling, which is about an input); an input spelled as a stream
  (`--in /dev/stdin <X --out X`, `--from-mk1-file /dev/fd/3`: S3 reduces inputs as io-lib does); the sibling CLIs mk,
  ms and mt (same io-lib `same_file`, same macOS limit); the shared fix in io-lib `path_identity`.

## 3. Texts (exact)

No new or changed holder text. The refusal is today's X1, byte-identical to Linux (measured, section 4):

`md: --out <OUT> is the same file as <INPUT> (the same path, a symlink, a hard link or a standard-stream name), and md does not write into a file it reads its input from. Write to a new name.`

- Help (`main.rs:127`, `:579`, "Refused (exit 8) when FILE is the ... file"): unchanged.
- Toolkit manual (`42-md.md`): grep of mnemonic-toolkit origin/master 8ccdb258 for `dev/stdout`, `dev/fd`,
  `standard-stream name` and `macOS` in `docs/manual/src/40-cli-reference/42-md.md` finds only `:819`, which states the
  refusal with no platform limit; the fix makes it true on macOS. No manual edit. No mnemonic-gui schema change (no
  flag change).
- **C1, CHANGELOG, PROPOSED (architect confirms), one bullet under `## md-cli [Unreleased]` / `### Fixed` (the
  0.22.1 release prep turns that heading into the 0.22.1 entry):**
  ``**macOS: `--out /dev/stdout` onto one of md's inputs is refused, as on Linux.** On macOS `md encode --in F --out /dev/stdout >>F` (and `/dev/fd/1`, `/dev/stderr`, any `/dev/fd/N` open on F, or a symlink to one of them; the same for `md descriptor --out` onto `--from-mk1-file` or `--verify-against`) appended the card to F at exit 0, because the path does not lead to the redirected file there. md now checks the open descriptor and refuses with the same message and exit 8 as on Linux, before reading or writing anything ([md-n9-macos-dev-stdout]).``
  C1 gets a `design/WORDING_REVIEW.md` row (direct-to-master record, after merge).

## 4. TRACE rows

All rows are in `crates/md-cli/tests/bh1119_md_out_names_input.rs`, one `#[test]` function per row named exactly as
the "test" column, each `#[cfg(unix)]` (Windows has no stream alias). n9 exists and does not change; n30-n34 and c8
are new, after n29 and c7. Rows that redirect a descriptor other than 1 run `sh -c '"$0" <args> N>>FILE' <md>` with
`current_dir` = the row dir, `env!("CARGO_BIN_EXE_md")` as `$0`, stdin null, stdout and stderr piped. `X1(o, i)` is the
existing `x1()` helper; "unchanged" = byte-identical to the file before the run.

| row | test | command (in the row dir) | Linux e4b37cb1 (measured) | macOS e4b37cb1 | fixed (both) |
|---|---|---|---|---|---|
| n9 | `n9_encode_out_dev_stdout_onto_in_refuses` | `md encode --in tpl.txt --out /dev/stdout >>tpl.txt` | rc 8, `X1(/dev/stdout, --in tpl.txt)`, unchanged | rc 0 (CI run 46400225659) | rc 8, `X1(/dev/stdout, --in tpl.txt)`, unchanged |
| n30 | `n30_encode_out_dev_fd_1_onto_in_refuses` | `md encode --in tpl.txt --out /dev/fd/1 >>tpl.txt` | rc 8, `X1(/dev/fd/1, --in tpl.txt)`, unchanged | rc 0 (predicted, as n9) | rc 8, `X1(/dev/fd/1, --in tpl.txt)`, unchanged |
| n31 | `n31_encode_out_dev_fd_3_onto_in_refuses` | `sh -c '"$0" encode --in tpl.txt --out /dev/fd/3 3>>tpl.txt' md` | rc 8, stderr `X1(/dev/fd/3, --in tpl.txt)`, stdout empty, unchanged | rc 0 (predicted) | rc 8, stderr `X1(/dev/fd/3, --in tpl.txt)`, stdout empty, unchanged |
| n32 | `n32_encode_out_dev_stderr_onto_in_refuses` | `sh -c '"$0" encode --in tpl.txt --out /dev/stderr 2>>tpl.txt' md` | rc 8, stdout and stderr empty, tpl.txt = before + `X1(/dev/stderr, --in tpl.txt)` (md's own stderr is the file) | rc 0 (predicted) | rc 8, stdout and stderr empty, tpl.txt = before + `X1(/dev/stderr, --in tpl.txt)` |
| n33 | `n33_encode_out_symlink_to_dev_stdout_onto_in_refuses` | `ln -s /dev/stdout so` (`std::os::unix::fs::symlink`); `md encode --in tpl.txt --out so >>tpl.txt` | rc 8, `X1(so, --in tpl.txt)`, unchanged | rc 0 (predicted) | rc 8, `X1(so, --in tpl.txt)`, unchanged |
| n34 | `n34_descriptor_out_dev_stdout_onto_mk1_file_refuses` | `md descriptor M --from-mk1-file K.txt --emit md1 --out /dev/stdout >>K.txt` | rc 8, `X1(/dev/stdout, --from-mk1-file K.txt)`, K.txt unchanged | rc 0 (predicted) | rc 8, `X1(/dev/stdout, --from-mk1-file K.txt)`, K.txt unchanged |
| c8 | `c8_encode_out_dev_stdout_other_file_writes` | `printf 'keep\n' >F`; `md encode --in tpl.txt --out /dev/stdout >>F` | rc 0, F = `keep\n` + the card line (`card.txt`), stderr = `note: stdout is a keyless descriptor template (no keys)\n`, tpl.txt unchanged | same | same |

The author ran every Linux cell on e4b37cb1 with `target/debug/md` (dev profile) as a shell command; the measured
stderr lines are byte-equal to the X1 text with that `<OUT>`, and `--verify-against V.txt --out /dev/fd/3 3>>V.txt`
(not a row; n31 covers descriptor 3) also refuses with `X1(/dev/fd/3, --verify-against V.txt)`. The macOS "predicted"
cells follow n9's mechanism (the same fdesc nodes); the builder records the measured value (step 2, section 6).

RED, where each row can fail:

- **macOS (the defect).** n9 as CI runs it: `cargo nextest run --workspace --all-targets --all-features
  --no-fail-fast` in `ci.yml` job `test-nightly` (`macos-latest`; `.github/workflows/ci.yml:71-80`, runs on
  `workflow_dispatch` with `full=true`), and `cargo nextest run --locked --workspace --no-fail-fast` in `release.yml`
  `release test (macos-latest)`. On the RED commit (tests only), `gh workflow run ci.yml --ref
  fix/md-macos-stdout-1130 -f full=true`: `cargo test (macos-latest)` FAILS on n9, n30, n31, n32, n33 and n34 (each
  `left: 0, right: 8` at its rc assertion) and on nothing else; c8 passes. GREEN commit, the same dispatch: every test
  passes on `macos-latest` and `windows-latest`.
- **Linux (the plant P1).** On Linux every row passes before and after the fix (S6), so the fix itself cannot be
  seen RED there. P1 shows the new descriptor check is the code that makes the Linux rows pass: on the GREEN code,
  make the stream-alias comparison of S3 return "no match" (keep the routing of S2, so a stream alias never reaches
  `same_file(Endpoint::Path(o), ..)`), build, run `cargo nextest run --locked -j 6 -p md-cli --test
  bh1119_md_out_names_input`: n9, n30, n31, n32, n33 and n34 FAIL (rc 0, not 8); c8 and every other row pass. Revert
  P1. (Reverting the whole fix instead leaves Linux green, because the path `stat` refuses on Linux: macOS CI is the
  proof of the fix, P1 is the proof that Linux CI runs its code.)

Spec sentence -> rows: S2 `/dev/stdout` n9, n34; `/dev/fd/1` n30; `/dev/fd/N` n31; `/dev/stderr` n32; symlink chain
n33; S3 a regular file that is not an input is not refused c8; S4 text and exit 8 every n row; S5 `encode` n9, n30-n33,
`descriptor` n34; S6 every row on Linux plus P1.

## 5. Tests that change

- `crates/md-cli/tests/bh1119_md_out_names_input.rs`: six new rows (n30-n34, c8). No existing test changes; n9 keeps
  `#[cfg(unix)]` and its body.
- `design/FIX_bh1119_md_out_names_input.md` is not edited (a shipped record); its section 7 "macOS ... legs" not-covered
  note is closed by this document for X1's stream aliases only.

## 6. Build order

1. RED commit: the six rows of section 4 only. Linux: `cargo nextest run --locked -j 6 -p md-cli --test
   bh1119_md_out_names_input` passes (S6). Push, then `gh workflow run ci.yml --ref fix/md-macos-stdout-1130 -f
   full=true`; record the macOS failures (expected: exactly n9, n30-n34).
2. GREEN commit: S1-S4 in `crates/md-cli/src/cmd/mod.rs`, C1 in `CHANGELOG.md`. Run P1 (section 4), record it, revert
   it. The same dispatch on the GREEN head: `cargo test (macos-latest)` and `cargo test (windows-latest)` green; record
   the macOS measured values of the "predicted" cells.
3. Before the md-cli 0.22.1 tag (the ruling's "proven by macOS CI before the tag"): `gh workflow run release.yml --ref
   <release branch> -f tag=` with `release test (macos-latest)` green (coordinator's release plan).

## 7. Gate

`build-gate.sh <worktree> origin/main --no-mutation` on the exact GREEN head (coordinator `scripts/build-gate.sh`,
section `[descriptor-mnemonic]`: fmt, clippy `-D warnings`, nextest workspace all-targets all-features, doc tests,
docs-only self-test, shared-ci and code-docs check, `--no-default-features` build, rustdoc `-D warnings`, FreeBSD
`cargo check`, fuzz build, vendor checks; exit 3 alone is a pass), plus the two macOS CI dispatches of section 6. Not
covered by the local gate: macOS and Windows (the CI dispatch covers them), the C1 WORDING_REVIEW row. The FreeBSD
`cargo check` covers the new `libc::fcntl` and `MetadataExt` calls on a third Unix. A whole-line `//` comment is the
only place new code may name a `design/` file (`ci/code-docs-check.sh`).

## 8. Proposed FOLLOWUPS lines (not appended in this PR; direct-push after merge)

- `[md-n9-macos-dev-stdout]` is filed with its closing line in the same push: the triage line
  (coordinator `agent-reports/triage-md-release-0220-1130.md`, "Proposed FOLLOWUPS lines") then a `closed@<GREEN sha>`
  line with the same id.
- `- [md-x3-stream-alias-macos] status=open grade=M kind=input owner=none filed=2026-11-30 src=design/FIX_md_macos_out_stdio_alias.md#2 refs=md-n9-macos-dev-stdout repo=md :: macOS: md encode --json --out /dev/stdout >F is not refused by X3 (Linux refuses: the path stat of /dev/stdout is F), because X3 still compares Endpoint::Path(--out); the output is the JSON and the card both in F, so whether to refuse there needs a ruling under expressive-output-permissive-input before any change.`
- `- [md-input-stream-alias-macos] status=open grade=M kind=input owner=none filed=2026-11-30 src=design/FIX_md_macos_out_stdio_alias.md#2 refs=md-n9-macos-dev-stdout repo=md :: macOS: an input spelled as a stream (md encode --in /dev/stdin --out X <X, --from-mk1-file /dev/fd/3 3<K with stdout or --out onto K) is not matched by X1 or X2, because io-lib reduces a Path input by path stat; Linux refuses these; the fix is the io-lib path_identity change (mnemonic-engrave io-lib-stdio-alias-identity).`
- `- [io-lib-stdio-alias-identity] status=open grade=I kind=input owner=none filed=2026-11-30 src=descriptor-mnemonic/design/FIX_md_macos_out_stdio_alias.md#8 refs=md-n9-macos-dev-stdout repo=engrave :: crates/mnemonic-io-lib/src/write.rs:567 path_identity stats a stream alias path (/dev/stdout, /dev/fd/N), which on macOS is not the open file, so same_file never matches it there; route stdio_alias_of(p) to fd_identity of that descriptor (one release, then a vendor refresh in md, mk, ms, mt, tk), after which md can drop its copy (FIX_md_macos_out_stdio_alias S2).`
- `- [mk-out-stream-alias-macos] status=open grade=I kind=input owner=none filed=2026-11-30 src=descriptor-mnemonic/design/FIX_md_macos_out_stdio_alias.md#8 refs=io-lib-stdio-alias-identity repo=mk :: macOS: mk encode --out /dev/stdout onto its own input (crates/mk-cli/src/cmd/encode.rs:635 same_file(Endpoint::Path(out))) is not refused, as md n9 was; untested (no n9-shaped row); fixed by io-lib-stdio-alias-identity or an md-style descriptor check.`
- `- [ms-out-stream-alias-macos] status=open grade=M kind=input owner=none filed=2026-11-30 src=descriptor-mnemonic/design/FIX_md_macos_out_stdio_alias.md#8 refs=io-lib-stdio-alias-identity repo=ms :: macOS: crates/ms-cli/src/out.rs:86 same_file(Endpoint::Path(path), [Stdout]) stats the --out path, so a stream-alias --out never matches stdout there; untested; fixed by io-lib-stdio-alias-identity.`
- `- [mt-out-stream-alias-macos] status=open grade=I kind=input owner=none filed=2026-11-30 src=descriptor-mnemonic/design/FIX_md_macos_out_stdio_alias.md#8 refs=io-lib-stdio-alias-identity repo=mt :: macOS: crates/mt-cli/src/validate.rs:2318 same_file(output, [input]) with a stream-alias output (/dev/stdout, /dev/fd/N) onto the input is not refused, as md n9 was; untested; fixed by io-lib-stdio-alias-identity.`

## 9. Author's choices inside the ruling (flag for review)

1. The set of stream names is io-lib's own alias set (S2), not only the two names in the ruling's parenthesis: the
   brief's "exactly as on Linux" and "any `/dev/fd/N`" cover `/dev/fd/2`, and Linux refuses `/dev/stderr`,
   `/dev/stdin`, `/dev/./stdout` and a symlink to `/dev/stdout` the same way (measured), so a narrower set would leave
   those spellings refused on Linux and not on macOS.
2. A stream alias is decided only by the descriptor (S3), never also by the path `stat`, so Linux CI runs the macOS
   code path (P1). Linux outcomes are unchanged where `/proc` is mounted (S6).
3. The alias rules are copied from the vendored io-lib (private there) rather than changing io-lib, because the ruling
   is md-only on the small-fix track and an io-lib change needs a release and five vendor refreshes (filed,
   `io-lib-stdio-alias-identity`).
4. X3 and input-side stream names are left as they are (filed); neither is "an output onto an input" through `--out`.
