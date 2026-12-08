# Plan: md echo scrub (design/SPEC_v0_15_cli.md R1-R10)

Author: Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-12-08. Slim plan (step order, RED rows with expected output,
spec-sentence to row map, tests that change, a committed gate). Track: full. Repo: descriptor-mnemonic (md).
Spec: `design/SPEC_v0_15_cli.md` "No argument or file text in an error" (R1-R10) at 3748ecf7, reviewed (3 rounds, 2
architect folds). Rows and fixed column: `design/SPEC_md_echo/red.sh`, `expected.txt`. Brian's rulings (80-bit bound,
key-split fix now, S1 edge-space is another repo's) are settled; this plan re-opens none of them.

TRACE rows: the Rule cell and its plan legs are binding. There are no plan legs: every case the spec decides has a spec
row, a named test or a plan row (p1-p10 below); a case with no decided output would be a STOP.

## Builder input

`architect-md-keysplit-1208/md-echo-proto-r4.patch` in the coordinator repo (sha256
acb0bd572ba6ac1bdef4c23f63761b900fc660cc0be74b670302f23c444d0f63; 20 files under `crates/md-cli/`, +1758/-130).
Gate stage `patch` checks the sha256. The builder applies it in two parts (below); it does not rewrite it and adds
no behaviour the spec does not state. The patch carries no `ci/` or `design/` file: the `ci/docs-only-paths.txt`
rule of R8 is already on this branch (and so are the rules for this plan's files).

## Test seams

No fakes. Every row runs the real `md` binary (the spec rows through `red.sh`, the plan rows through
`design/PLAN_md_echo/rows.sh`, the integration tests through `tests/no_argv_echo.rs`'s own runner); nothing reaches a
network, node or the user's home. The scrub reads `std::env::args_os()` and the process-wide list of lines that
`no_echo::read_path` and `read_stdin` record; it reads no environment variable (gate stage `scan`, row g1).

## Step order

Setup (once): in a new worktree, `git switch --no-track -c fix/md-echo-scrub origin/main`, then
`git cherry-pick origin/main..origin/design/md-echo-1208`; copy `design/SPEC_v0_15_cli.md` R1-R10,
`design/SPEC_md_echo/`, `design/PLAN_md_echo*`, `scripts/spec-md-echo-gate.sh`, `scripts/plan-md-echo-gate.sh` and the
`ci/docs-only-paths.txt` rules from `design/md-echo-1208` (that cherry-pick; its commits are `[skip ci]`; they touch `design/`, `scripts/` and `ci/` only). Cargo: `C/briefs/cargo-env-standard-1124.md`; `--locked`; `cargo nextest run`; never `--release`.

1. **RED commit: the tests.** `git apply --include='crates/md-cli/tests/*' /scratch/code/shibboleth/refugium-coordinator/coordinator/agent-reports/architect-md-keysplit-1208/md-echo-proto-r4.patch` (9 files: the 8 changed
   files of "Tests that change" plus the new `tests/no_argv_echo.rs`). Run
   `cargo nextest run --locked -p md-cli --no-fail-fast`: it must FAIL (seen on base 2026-12-08: 1248 tests run, 1191
   passed, 57 failed, 3 skipped; failures in `bh1119_md_out_names_input` (32), `bh1119_md_out_writes` (10),
   `cc1205_md_render_seat` (2), `cli_channels` (1), `cli_compose_preset` (3), `cli_compose_scheme_alias` (1),
   `cmd_decompose` (1), `r3_verify_against` (3) and `no_argv_echo` (4)). Run the spec rows on the base binary: `bash
   scripts/spec-md-echo-gate.sh rows` must FAIL, 38 of the 47 rows differing from `expected.txt`; `bash scripts/plan-md-echo-gate.sh
   prows` must FAIL (p1-p10 on base print the old texts). Commit it locally (the PR runs CI, so the RED
   commit is pushed only together with the GREEN commit).
2. **GREEN commit: the source and the CHANGELOG entry (Decisions below).** `git apply --exclude='crates/md-cli/tests/*' /scratch/code/shibboleth/refugium-coordinator/coordinator/agent-reports/architect-md-keysplit-1208/md-echo-proto-r4.patch` (11 files: `build.rs`,
   `src/clap_text.rs`, `src/no_echo.rs` (new, with its 9 unit tests), `src/main.rs`, `src/cmd/{descriptor,gen_man,mod,
   repair,vectors}.rs`, `src/decompose/mod.rs`, `src/seat/mod.rs`). `src/main.rs` declares the new modules. The unit
   tests live in `no_echo.rs`, so their RED is "the module does not exist" (they cannot compile on base); the rows of
   step 1 are the RED of the same behaviour. All nextest tests pass (the architect's count on this patch: 2038).
3. **Gate.** `bash scripts/plan-md-echo-gate.sh all` exits 0 (stages: patch, map, build, tests, prows, docs, spec,
   mutant). `spec` runs `scripts/spec-md-echo-gate.sh all`, which is the repo CI set (nextest, doctests, clippy
   -D warnings, fmt, no-default-features, rustdoc, grouping and shared-ci shas, docs-only checks).
4. **Review hand-off** (the R10 Review class, run by the reviewers, not the builder): `probe.py`, `analyze2.py` and
   `leakprobe.py` (expects `leaks=0`) on the build and on the no-scrub build.
5. **Builder's report** lists the four md FOLLOWUPS lines of R10 (below), unchanged, for a direct push after the PR
   merges (the PR adds none: Brian 2026-11-20). `md-file-content-echo` closes at the build sha.
6. **WORDING_REVIEW rows** (R10; not in the PR): the builder's report lists, verbatim, the MDE-W1, W2, W3 and W5 rows
   of `/scratch/cache/arch-tools-clapecho/logs/wording-rows.md` lines 17-21 with R10's two changes (W2 adds the
   `--from-mk1-file` bad-line text of R2; W5 adds "and every line md read from a file or standard input; words of any
   script; a hidden span widens over the shared run") and the new MDE-W6 row of R10, for a direct push to
   mnemonic-refugium `design/WORDING_REVIEW.md` after the md PR merges (`coordinator/scripts/direct-push.sh`).

### Toolkit companion change (`mnemonic-toolkit`, a separate PR on `origin/master`; not gated by the md gate)

- **T1.** In `docs/manual/src/40-cli-reference/42-md.md` (lines verified on `origin/master` 5e8ce546), three exact
  replacements, each old string occurring once:
  (827) old `prints `md: cannot write the output: <FILE>: <error>` followed by `. <FILE> is unchanged.` or `. Nothing was written.` when md can see that is so, and exits 32, and an existing file is left unchanged.`
  new `prints `md: cannot write the output: the --out file: <error>` followed by `. It is unchanged.` or `. Nothing was written.` when md can see that is so, and exits 32, and an existing file is left unchanged. An error names a file by its flag and never prints the text of an argument or of a file it read: text it shares with one becomes `(not echoed)` (`md: template parse error: miniscript parse failed: unrecognized name '(not echoed)'`).`
  (829) old `It names both and exits 8 (`md: --out tpl.txt is the same file as --in tpl.txt (the same path,`
  new `It names both flags and exits 8 (`md: the --out file is the same file as the --in file (the same path,`
  (232) old `stderr ends `md: --out FILE was not written: the composition is NOT spend-equal to --verify-against.``
  new `stderr ends `md: the --out file was not written: the composition is NOT spend-equal to --verify-against.``
- **T2.** No new manual line. A grep of `docs/manual` on 5e8ce546 for `is unchanged`, `(it starts`, `no md1 strings`,
  `was not written`, `is the same file as`, `no BIP-388 template`, `mkdir "` finds md quotes only at 232, 827 and 829.
- Gate for T1-T3: `make -C docs/manual anchor-check` and `markdownlint-cli2` on the file, plus the toolkit's `manual`
  CI job (`make -C docs/manual audit`, whose `verify-examples` replays transcripts against the pinned md: the change
  lands after the md PR merges and the toolkit pin moves, or the transcripts that quote the old text move with it).
  Closes `tk-manual-clapecho-lockstep` (owed-to-build) in its GREEN commit.

## RED rows (expected output)

Spec rows a1-a18, c1, c2, d1-d9, k1-k6, f1-f10, g1 (47 rows; the R7 table is the row text, its "fixed" cell and
`design/SPEC_md_echo/expected.txt` the expected output, its "mutant caught" cell the wrong implementation each row
catches). State on base: every row whose "base" cell differs from "fixed" is RED (38 of 47: a1-a7, a9, a9b, a10, a12-a15, a17, c1,
c2, d1, d2, d4-d9, k1-k6, f1-f5, f9, g1); the keep rows (a8, a11, a16, a18, d3, f6-f8, f10) pass on base and must stay green,
and catch an over-scrub. The gate stage `rows` (via `spec`) diffs all 47.

Unit rows (all in `crates/md-cli/src/no_echo.rs`, run once each, exact names, count 9; mutants in R7 "Unit rows"):
`a_quoted_fragment_is_not_echoed_and_vocabulary_is_kept`, `a_phrase_split_across_arguments_is_not_echoed`,
`separators_and_non_english_phrases_are_not_echoed`, `numeric_phrases_are_not_echoed`,
`a_key_among_a_secrets_numbers_does_not_split_them`, `public_numbers_are_kept`, `a_joined_quote_is_not_echoed`,
`a_glued_key_prefix_is_not_a_key`, `a_phrase_in_any_case_is_not_echoed`.

Integration rows (`crates/md-cli/tests/no_argv_echo.rs`, exact names, count 4; RED on base, seen):
`phrase_shaped_arguments_are_never_printed_back_in_any_slot`, `no_argument_md_rejects_is_printed_back`,
`an_error_names_the_position_or_the_flag_and_never_the_text`, `every_file_and_stdin_read_goes_through_no_echo` (mutant: a
reader that bypasses `no_echo`; seen RED on base listing `decompose/mod.rs` and `cmd/mod.rs`).

Plan rows p1-p10 (`design/PLAN_md_echo/rows.sh`, expected `design/PLAN_md_echo/expected.txt`; they pin the R2 and R3 texts
that no spec row and no test of the patch pins; the expected text is the R2/R3 sentence, rc as listed):

| row | command | fixed (stderr; rc) | mutant caught |
|---|---|---|---|
| p1 | `md vectors --out notdir/x` (notdir is a file) | `md: cannot create the output directory: Not a directory (os error 20)`; 32 | the old `mkdir "<dir>"` text, the dir quoted |
| p2 | `md gen-man --out notdir/x` | `md: cannot create the --out directory: Not a directory (os error 20)`; 32 | the dir quoted |
| p3 | `md encode --in t.txt`, t.txt empty | `md: the --in file holds no BIP-388 template (it is empty or blank)`; 2 | the path as typed in the label |
| p4 | `md decompose --in t.txt`, t.txt one comment line | `md: the --in file holds no descriptor (it is empty, blank, or all comments). An EMPTY file is what a FAILED upstream command leaves behind — check the command that wrote it.`; 2 | the path kept, or the rest of the sentence changed |
| p5 | `md decode --in t.txt`, t.txt empty | `md: the --in file holds no md1 strings. An EMPTY file is what a FAILED upstream command leaves behind -- check the command that wrote it.`; 2 | "<FILE>" or the path in the label |
| p6 | `md descriptor <C> --from-mk1-file t.txt`, t.txt empty | `md: seating refused: the --from-mk1-file file holds no mk1 strings.`; 2 | the path kept |
| p7 | `md descriptor <C> --from-mk1-file nofile.txt` | `md: the --from-mk1-file file: No such file or directory (os error 2)`; 32 | the path kept in the label |
| p8 | `md encode <T> --separator hyphen` | R3 retired-name text, `at position 4 (not echoed)`; 64 | the value quoted |
| p9 | `md encode <T> --separator zqhunter2` | R3 unknown-value text, `at position 4 (not echoed)`; 64 | the value quoted |
| p10 | `md encode --in t.txt`, t.txt two blank lines | as p3; 2 | blank and empty told apart wrongly |

Each plan row's precondition is met and violated: p3 and p10 (empty and blank) against `f8` (a non-empty template
file reads, and its parse text is scrubbed), p4 against `f2`, p6 against `f4` and `f5` (a non-empty bad file).

## Tests that change (all are in the builder input; the rule is "rewrite in the RED commit, step 1")

| file | change | rule |
|---|---|---|
| `bh1119_md_out_names_input.rs` | X1-X3 texts, `--out <path> is the same file as …` becomes R2 | rewrite, RED commit |
| `bh1119_md_out_writes.rs` | `<FILE>: <error>` / `<FILE> is unchanged.` become R2 | rewrite, RED commit |
| `cc1205_md_render_seat.rs` | the NOT-spend-equal `--out` text | rewrite, RED commit |
| `cli_channels.rs` | "a usage error naming the path" names the flag | rewrite, RED commit |
| `cli_compose_preset.rs` | `` older=xu `` becomes `` `(not echoed)` `` (a short argument word is compared) | rewrite, RED commit |
| `cli_compose_scheme_alias.rs` | the scheme refusals' echoed value | rewrite, RED commit |
| `cmd_decompose.rs` | the rewritten refusal names the file and `-` | rewrite, RED commit |
| `r3_verify_against.rs` | the `--verify-against <arg>:` texts become `--verify-against: … the path given …` | rewrite, RED commit |
| `seating_vectors.rs` | unchanged: line 488's `chunk-set id abcde` stays visible; line 612 asserts only `is not an mk1 string` | none; run by `spec` (`ci`) |
| `tests/no_argv_echo.rs` | new (4 rows) | new, RED commit |

No golden is re-blessed and no test is deleted. Existing tests that pin the changed texts are exactly those in the
patch's `tests/` hunks (found by the architect's gate, ALL PASSED).

## Spec sentence to row map

`design/PLAN_md_echo/coverage.tsv` (quote, section, row or owner). Gate stage `map` checks that every quote occurs in
the spec, every row token is a spec row id (a1-g1), a plan row (p1-p10) or a name in this plan, and every spec row and
plan row is used. The map is a sample of the normative sentences by section, not every sentence of R4 (its 9 steps
are covered by the spec rows and unit rows by name); a sentence with no row is a defect, so a reviewer adds a line.

## Decisions this plan makes (the spec is silent; none is a product text)

- RED/GREEN split: tests first (step 1), source second (step 2); the unit tests ride with the new module (see step 2).
- The R2/R3 texts the patch's tests do not pin are pinned by plan rows p1-p10, run by the gate, not by `cargo nextest`.
  They are not added to the PR's test files: the spec's own rows live in the same form (`red.sh` plus `expected.txt`).
- `CHANGELOG.md` (coordinator ruling 2026-12-08: md keeps a CHANGELOG; R8 names none): the GREEN commit (step 2) makes
  two edits, verbatim. (a) Line 14, old `It prints `md: --out FILE was not written: the composition is NOT spend-equal to
  --verify-against.` and exits 1`, new `It prints `md: the --out file was not written: the composition is NOT spend-equal
  to --verify-against.` and exits 1`. (b) Under `## md-cli [Unreleased]` / `### Security`, a new first bullet:
  `- **md no longer prints the text of an argument, or of a file or standard input it read, in an error** (a recovery phrase, passphrase or seed fragment put in the wrong place reached stderr). A clap error says `at position <i> (not echoed)` instead of quoting the value; a file is named by its flag (`the --in file`, `the --out file`, `the --from-mk1-file file`, `the --verify-against file`), never by its path; the `--separator` reasons and the `--from-mk1-file` bad-line refusal no longer quote what was typed or read; any other text an error shares with an argument or with a line md read becomes `(not echoed)`. Exit codes, standard output and a written `--out` file do not change (MDE-W1..W5, md-file-content-echo; design/SPEC_v0_15_cli.md R1-R5).`

## Gate and what it does not cover

`bash scripts/plan-md-echo-gate.sh patch|map|tests|prows|docs|spec|mutant|all`: no stage or an unknown stage exits 2;
`all` prints each stage. It does NOT cover: the toolkit manual lockstep (T1-T3, own gate above), the WORDING_REVIEW
rows, the scrub's false-hide and false-keep counts and the leak probe, the per-test mutants of the unit rows (the
architect ran them; only the no-scrub mutant is re-run), non-Linux legs, the vendor-freshness gate, and the RED of
the unit tests (the module is new).
