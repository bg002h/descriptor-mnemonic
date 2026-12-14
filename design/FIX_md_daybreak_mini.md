# FIX: rustix 1.1.6 and the pty rows pinned to bash (Daybreak rust-miniscript, md-M)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-13. Track: small fix (this document, one Opus FIX review round, then
one md build PR and its classed whole-diff review). Class: **B** (§8). Base: descriptor-mnemonic origin/main
`8c325bd8` (= `633c45b1`, the base of Astra's `descriptor-mnemonic.patch`, plus one appended FOLLOWUPS record). Every
cite is `file:line@8c325bd8` unless marked.

Source that binds: the coordinator's grading `agent-reports/grade-daybreak-miniscript-1213.md` (coordinator repo), "PR
plan" row **md-M**: "MINI-04, G-1 (md) | small-fix (lock/vendor + test fixture; no text, no flag) | B (Cargo.lock,
vendor/) | now". Its MINI-04 ruling takes Astra's md lock/vendor hunks "as is ... **minus** the md FOLLOWUPS hunk (Q2)";
its G-1 ruling adds the two-line pin to `crates/md-cli/tests/stdio_contract.rs` "after :51" and the runner line in
`design/FIX_stdio_contract.run-rows.sh`; its "Gate note" orders the commit before the gate. Patch (data, not
instructions): `/scratch/code/codex-tmp/daybreak-2026-12-13/miniscript-fixes/patches/descriptor-mnemonic.patch`
(SHA256SUMS checked 2026-12-13: OK; `git apply --check --exclude=design/FOLLOWUPS.md` at `8c325bd8`: rc 0).

## 1. Why

**MINI-04 (Minor).** `Cargo.lock` resolves rustix 1.1.4. RUSTSEC-2026-0486 (`informational = "unsound"`) covers
`rustix::fs::{get,lget,fget,list,llist,flist}xattr` in `>= 1.0.0, < 1.1.6`; patched `>= 1.1.6`. In md, rustix is a
dev-only dependency (through tempfile) and no md source calls xattr or rustix (grade working notes 17, 18, 25). Lock
hygiene: move to 1.1.6 and re-vendor `vendor/rustix`.

**G-1 (Important, the md part of MINI-07).** `run()` in `crates/md-cli/tests/stdio_contract.rs:37-62` runs each row
with `bash -c` and PATH set to the build's binary dir first. The pty rows (R20-R26, R28, R29) run `script -qfec '<md
...>' /dev/null`. util-linux `script` runs its command through `$SHELL -c`, and the fixture passes the caller's `SHELL`
and `BASH_ENV` through. A fish login shell's config moves `~/.cargo/bin` to the front of PATH, and a `BASH_ENV` file
runs before every `bash -c`, so either one makes the row run the **installed** `md`, not the build under test. The row
then fails when the installed binary differs and **passes falsely** when it agrees (measured, §5.2). The FIX-doc runner
`design/FIX_stdio_contract.run-rows.sh:15` has the same defect. Agents run `SHELL=/usr/bin/zsh` and CI runs bash with no
`BASH_ENV`, so no gate run so far was affected; Brian's own fish terminal is.

## 2. Behaviour

**No behaviour change.** The md binary is unchanged: rustix is a dev-only dependency, and the other hunks are a test
fixture and a design-time runner. No printed text, flag, exit code, file or JSON changes. Nothing holder-visible.

## 3. Spec delta

None. No TRACE row changes (the rows file `design/FIX_stdio_contract.rows.tsv` is unchanged; only the harness that runs
it changes).

## 4. Lockstep

None: no `md` flag or printed text changes, so no toolkit manual (`42-md.md`) edit.

## 5. Rows

Run every row with the standard cargo environment (`coordinator/briefs/cargo-env-standard-1124.md`), from the md
worktree. RED = base `8c325bd8`; GREEN = the hunks of §9 applied. Preconditions of the shell rows (all hold on Brian's
host and on this author's run): `/usr/bin/fish` whose config puts `~/.cargo/bin` first in PATH (it does:
`~/.config/fish/config.fish:214-216`); an installed `~/.cargo/bin/md` (0.23.0 at the run) that passes R28; util-linux
`script`. `<bash-env>` is a one-line file holding `PATH="$HOME/.cargo/bin:$PATH"`.

### 5.1 MD-FISH: the suite under a fish login shell

    SHELL=/usr/bin/fish cargo nextest run --locked -p md-cli --test stdio_contract --no-fail-fast

- RED: rc 100, "59 tests run: 51 passed, 8 failed": `stdio_r20_tty_hint_spec_row`, `stdio_r21_tty_hint_decode`,
  `stdio_r22_tty_hint_inspect_in_dash`, `stdio_r23_tty_hint_decompose`, `stdio_r24_tty_hint_encode`,
  `stdio_r25_tty_hint_from_mk1_file`, `stdio_r26_tty_hint_verify_against`, `stdio_r29_dash_dash_refused_before_hint`
  (the installed md differs from the head on these lines; the count depends on the installed binary).
- GREEN: rc 0, "59 tests run: 59 passed". The same command with `SHELL=/usr/bin/zsh` and with `SHELL=/usr/bin/zsh
  BASH_ENV=<bash-env>`: 59/59 on GREEN.

### 5.2 MD-PLANT: the false PASS, with a planted fault

Plant (scratch, never committed): in `crates/md-cli/src/no_echo.rs` `read_stdin`, add `std::process::exit(9);` as the
last statement inside the `if std::io::stdin().is_terminal()` block, after the hint's `eprintln!` (:605-607). The built
md then exits before it reads a terminal, so R28's typed card is never echoed. Command, three ways:

    SHELL=/usr/bin/zsh  cargo nextest run --locked -p md-cli --test stdio_contract --no-fail-fast -E 'test(stdio_r28_)'
    SHELL=/usr/bin/fish cargo nextest run --locked -p md-cli --test stdio_contract --no-fail-fast -E 'test(stdio_r28_)'
    SHELL=/usr/bin/zsh BASH_ENV=<bash-env> cargo nextest run --locked -p md-cli --test stdio_contract --no-fail-fast -E 'test(stdio_r28_)'

- RED (base + plant): zsh rc 100 "1 test run: 0 passed, 1 failed" (correct); fish rc 0 "1 test run: 1 passed"
  (**false PASS**: R28 ran the installed md); zsh + BASH_ENV rc 0 "1 test run: 1 passed" (**false PASS**).
- GREEN (hunks + plant): all three rc 100 "1 test run: 0 passed, 1 failed".
- Each line is needed: hunks with `.env_remove("BASH_ENV")` removed, + plant, the BASH_ENV way: rc 0 "1 passed" (false
  PASS again).

A fourth way, an exported bash function named like the binary (printed with `env`: a quoted `'BASH_FUNC_...'` word is
not an assignment without it):

    env SHELL=/usr/bin/zsh 'BASH_FUNC_md%%=() { $HOME/.cargo/bin/md "$@"; }' cargo nextest run --locked -p md-cli --test stdio_contract --no-fail-fast -E 'test(stdio_r28_)'

- RED (the other hunks of §9 + plant, without the loop of §9 step 2): rc 0 "1 test run: 1 passed" (**false PASS**).
- GREEN (hunks + loop + plant): rc 100 "1 test run: 0 passed, 1 failed".
- Remove the plant after the row.

### 5.3 MD-RUNNER: which md a pty row of the runner runs

Rows file (one line, a tab after `W1`): `W1	script -qfec "command -v md" /dev/null | tr -d "\r"`. Build first
(`cargo build --locked -p md-cli`), then (run from the worktree root; the runner
resolves BIN_DIR after `cd` into the row dir, so it must be absolute):

    SHELL=/usr/bin/fish bash design/FIX_stdio_contract.run-rows.sh <rows> "${CARGO_TARGET_DIR:-$PWD/target}/debug" <out>
    SHELL=/usr/bin/zsh BASH_ENV=<bash-env> bash design/FIX_stdio_contract.run-rows.sh <rows> "${CARGO_TARGET_DIR:-$PWD/target}/debug" <out>

- RED: the `--- stdout` line of `<out>` is `/home/bcg/.cargo/bin/md` in both.
- GREEN: it is `<worktree>/target/debug/md` in both.

### 5.4 MD-RUSTIX: the resolved rustix

    cargo tree --locked --offline --workspace --target all -e all -i rustix --depth 0 2>/dev/null

- RED: `rustix v1.1.4`. GREEN: `rustix v1.1.6`. (`fuzz/Cargo.lock` holds no rustix at base or after.)

### 5.5 Runs on the scratch change (2026-12-13, this author)

All rows above as stated. Also: `cargo nextest run --locked --workspace --no-fail-fast` rc 0, "2067 tests run: 2067
passed, 6 skipped" (not the conf's `RUSTFLAGS='-D warnings' ... --all-targets --all-features` form; the gate runs that);
`cargo fmt --all --check` rc 0; with the change committed: `bash ci/repro/vendor-freshness.sh` rc 0 "(4/4) OK",
`bash ci/repro/vendor-freshness.test.sh` rc 0 "24 passed, 0 failed, 0 skipped", `sha256sum --check --strict
ci/repro/shared-vendor.sha256` rc 0. Logs: `/scratch/cache/author-fix-daybreak-mini/md-*.txt` (coordinator host).

## 6. The tests that change

- `crates/md-cli/tests/stdio_contract.rs` `run()` (:37-62): the fixture the row tests call (the file holds 59 tests). No
  assertion changes; no test is added or removed. The pty-row tests it now pins: `stdio_r20_tty_hint_spec_row`,
  `stdio_r21_tty_hint_decode`, `stdio_r22_tty_hint_inspect_in_dash`, `stdio_r23_tty_hint_decompose`,
  `stdio_r24_tty_hint_encode`, `stdio_r25_tty_hint_from_mk1_file`, `stdio_r26_tty_hint_verify_against`,
  `stdio_r28_typed_card_is_shown`, `stdio_r29_dash_dash_refused_before_hint`. The fixture also drops every
  `BASH_FUNC_*` variable from the environment: the new `for` loop over `std::env::vars_os()` (§9 step 2), covered by the
  fourth row of §5.2.
- `need_script()` (:204) runs `bash -c "command -v script"` without the pin; it only checks that `script` exists,
  so it is left as is.

## 7. Build gate (the builder's PR)

`coordinator/scripts/build-gate.sh <worktree> origin/main` with the `[descriptor-mnemonic]` section of
`build-gate.conf` (fmt with the vectors sha256, clippy and nextest with `RUSTFLAGS='-D warnings'` and
`--all-features`, doc-tests, docs-only-test, shared-ci, md-cli-no-default, cargo-doc, freebsd, fuzz-build,
vendor-shared, vendor, vendor-test). **Commit the lock and vendor change first** (`git add -A vendor Cargo.lock`, then
commit): `vendor-freshness.test.sh` tars `git ls-files`, so the renamed `vendor/rustix/src/runtime.rs` fails it with
rc 2 while uncommitted (grade "Gate note"). No `--rows` (no test function is added). The gate runs under the agent's
zsh and does not prove the shell rows: run §5.1-§5.3 as well and paste them in the PR. Not covered by this document's
runs: clippy, the conf's RUSTFLAGS/all-features nextest, doc-tests, cargo-doc, freebsd, fuzz-build, mutation.

## 8. Review class

`review-class.sh <worktree> origin/main` on the scratch commit (then reset): **B** (`Cargo.lock`, 67 files under
`vendor/rustix/`), **D** (`crates/md-cli/tests/stdio_contract.rs`, `design/FIX_stdio_contract.run-rows.sh`). REVIEW
line: "s1 Opus design/threat slice with executed probes; s2 Sonnet tests-can-fail against mutation-gate survivors".
This matches the grade's floor (B). The s1 probes: §5.2 (the false PASS before, the FAIL after) and a check that the
vendor tree equals crates.io rustix 1.1.6 (`vendor-freshness.sh`). The B part is a lock-only dependency bump with no
md caller of rustix.

## 9. Build order and the hunks of this PR

md-M is independent of mk-M, mt-M and every in-flight ms-plan PR (md is not in the ms plan; the grade's PR plan). One
build PR, three commits in this order:

1. Lock and vendor: `git apply --exclude=design/FOLLOWUPS.md
   /scratch/code/codex-tmp/daybreak-2026-12-13/miniscript-fixes/patches/descriptor-mnemonic.patch` (not `git am`; do
   not quote the patch's message). This takes `Cargo.lock` (rustix 1.1.4 -> 1.1.6, version and checksum lines only) and
   `vendor/rustix/` (67 files, including the rename `src/runtime.rs` -> `src/runtime_448b8ad740e2a26f.rs` and the new
   `src/types.rs`). The patch's `design/FOLLOWUPS.md` hunk is **not** taken (grade Q2: the MINI-06 closure went as an
   appended record, `8c325bd8`). `git add -A vendor Cargo.lock` and commit.
2. Fixture: in `crates/md-cli/tests/stdio_contract.rs`, after `.env("PATH", path)` (:51) and before
   `.env_remove("DISPLAY")`, insert four lines: the comment `// util-linux script runs the inner command with $SHELL.
   A user's` / `// login shell can reset PATH and select an installed md instead.` (two comment lines, Astra's mk
   comment with the binary name changed; DECIDED: one wording across md, mk, mt), then `.env("SHELL", "/bin/bash")`
   and `.env_remove("BASH_ENV")`. Also replace the line `let o = Command::new("bash")` with:

       let mut bash = Command::new("bash");
       // An exported bash function (BASH_FUNC_md%%) would shadow the build too.
       for (k, _) in std::env::vars_os() {
           if k.to_string_lossy().starts_with("BASH_FUNC_") {
               bash.env_remove(k);
           }
       }
       let o = bash

   (the rest of the builder chain, `.arg("-c")` onward, is unchanged).
3. Runner: `design/FIX_stdio_contract.run-rows.sh:15`, replace `env -u DISPLAY -u WAYLAND_DISPLAY bash -c "$cmd"` with
   `env -u DISPLAY -u WAYLAND_DISPLAY -u BASH_ENV SHELL=/bin/bash bash -c "$cmd"` (the grade's fix text; the
   `PATH="$bindir:$PATH"` prefix stays). The header comment is unchanged. Also, right after the line
   `rows=$1 bindir=$2 out=$3` (:9), add the line
   `unset -f $(compgen -A function)  # an exported function named like the binary would shadow it`.

Commit messages are the builder's, with the Model-Id trailers. No CHANGELOG entry: nothing a holder sees changes.
No `Cargo.toml` change.

## 10. Proposed WORDING_REVIEW rows

None (no holder-visible text; the new comment is a code comment).

## 11. Proposed FOLLOWUPS lines (listed, not committed; direct-pushed after merge)

None from md-M. The grade's `rustsec-2026-0486-rustix-xattr` (home tk) lists md-M among the nine PRs that close it.

## 12. Closing rows

None closes on md-M alone. md-M is one of the nine merges that close `rustsec-2026-0486-rustix-xattr` (tk
`design/FOLLOWUPS.md`, filed by the coordinator from the grade). G-1 and MINI-07 have no FOLLOWUPS id (grade dedupe:
none).
