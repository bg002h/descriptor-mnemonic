# FIX_md_deadcode_g3: hide `md encode --force-long-code`; deprecate `render_codex32_grouped`

Small-fix track. Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-01. Repo descriptor-mnemonic, branch
`fix/md-deadcode-g3`, cut from `origin/main` a4dbd413 (the default branch is `main`). Items: dead-code sweep rows
md-2, md-2g and md-11 (coordinator `handoffs/dead-code-sweep-handoff-1201.md:76`, `:153`, `:85`; group 3 in the
recommendations table `:190`). Crates: `md-cli` (md-2) and `md-codec` (md-11). No wire change, no output change on
any run that succeeds.

Rulings (coordinator brief `briefs/author-fix-dc-md-1201.md`, quoted):

> - md-2: `md encode --force-long-code` is visible and only refuses ("Removed in v0.12.0"). Ruling: hide it from help
>   and gui-schema (keep the refusal for old scripts, same exit and text), then drop it from the GUI form (md-2g,
>   mnemonic-gui src/schema/md.rs) after the md release that hides it.
> - md-11: `render_codex32_grouped` still emits hyphen grouping that every CLI refuses and carries no `#[deprecated]`.
>   Ruling: deprecate it (`#[deprecated]` with a note naming the replacement, if one exists) and fix the technical
>   manual example that shows hyphen grouping.

Toolchain: `export PATH=$HOME/.cargo/bin:$PATH`; cargo 1.85.0 (`rust-toolchain.toml`); `--locked`;
`CARGO_BUILD_JOBS=6`; nextest `--build-jobs 6 -j 6`; never `--release`. Test data: the key-less template
`wpkh(@0/<0;1>/*)` and its card `md1yqpqqxqq8xtwhw4xwn4qh`; no seed, no key, no secret.

## 1. Both findings still hold at a4dbd413

- md-2: `crates/md-cli/src/main.rs:180-183`@a4dbd413 declares the flag with a plain `#[arg(long)]` (no `hide`), doc
  comment "Removed in v0.12.0; now a hard error. md1 is regular-code-only (payloads over 400 bits are chunked)."
  `main.rs:1043`@a4dbd413 and `crates/md-cli/src/cmd/encode.rs:89-97`@a4dbd413 refuse it with `CliError::Usage`
  (exit 64) before `--in` is read. Rows R1 and R2 below show it in `md encode --help` and in `md gui-schema` today.
- md-2 precondition (X-1, md#81): `md gui-schema` now omits every hidden arg and every hidden verb.
  `crates/md-cli/src/cmd/gui_schema.rs:84-88`@a4dbd413 (`if arg.is_hide_set() { continue; }`, commit b7ca13b0
  "md-cli: gui-schema skips hidden args (is_hide_set), as ms-cli's does", merged by #81 78b31b91) and `:66-70` for
  verbs. So `hide = true` on the arg removes it from `--help`, from `gen-man` (clap_mangen skips hidden args;
  `cmd/gen_man.rs:52` skips hidden verbs) and from `gui-schema`, with no gui-schema code change.
- md-11: `crates/md-codec/src/encode.rs:345-352`@a4dbd413 `pub fn render_codex32_grouped` returns
  `render_grouped(s, group_size, '-')`, with no `#[deprecated]`. Its doc comment still calls it retained public API
  "documented in the technical manual". The replacement exists: `render_grouped(s, group_size, separator)`
  (`encode.rs:322-335`@a4dbd413), which `md encode --group-size` already uses (`crates/md-cli/src/cmd/encode.rs:695`@a4dbd413).

### 1.1 Who calls `render_codex32_grouped` (md-11)

`git grep -n render_codex32_grouped origin/<default>` in each repo:

| repo | default @ sha | callers |
|---|---|---|
| descriptor-mnemonic | `main`@a4dbd413 | only its own unit tests: `crates/md-codec/src/encode.rs:367`, `:372`, `:389`, `:390` (tests `render_groups_at_4`, `render_zero_group_size_no_grouping`, `render_codex32_grouped_still_hyphens`). md-cli does not call it. |
| mnemonic-toolkit | `master`@70d5e587 | no code. Docs only: `docs/technical-manual/src/50-rust-api/51-md-codec-api.md:195`, `:199-203` (section 3.4) and `docs/technical-manual/src/60-back-matter/62-index-table.md:414`. `CHANGELOG.md:2265` records that the toolkit stopped calling it. |
| mnemonic-key | `main`@e46c2089 | none. `vendor/md-codec/src/encode.rs:164-203` is a vendored copy of the definition and its tests, not a caller. |
| mnemonic-engrave | `master`@f3b39800 | none |
| mnemonic-gui | `master`@9e611a2a | none |
| mnemonic-refugium | `master`@867c561 | No consumer calls. The vendored definition, examples and tests are in `vendor/md-codec/src/encode.rs:322–379`. |

The deprecation therefore warns nowhere outside md-codec's own tests (section 5), and `clippy -D warnings` in the
other repos is unaffected. mk's vendored copy picks the attribute up at its next re-vendor; it has no caller there.

## 2. Spec delta (md repo, this PR)

### 2.1 md-2: `--force-long-code` is hidden

D1 `crates/md-cli/src/main.rs:182`: `#[arg(long)]` -> `#[arg(long, hide = true)]`. The doc comment at `:180-181`
stays (it is now read only by a maintainer). Nothing else in md-cli changes: the refusal at `cmd/encode.rs:91-97`
keeps its text and exit code.

Holder-visible effects (rows R1-R4 pin each):

- `md encode --help` loses these two lines (and `md encode -h` its one-line form):
  ```text
        --force-long-code
            Removed in v0.12.0; now a hard error. md1 is regular-code-only (payloads over 400 bits are chunked)
  ```
  (`--help` lines 55-56 of 0.22.1's output, measured; `-h` prints them as one line, line 21:
  `      --force-long-code          Removed in v0.12.0; now a hard error. md1 is regular-code-only (payloads over 400 bits are chunked)`).
- `md gui-schema`: the `md encode` flag object `{"choices":null,"kind":"boolean","name":"--force-long-code","required":false}` (measured, md 0.22.1 at a4dbd413) is gone; nothing else in the JSON changes.
- `md gen-man`'s `md-encode.1` page loses the flag (probe-measured: 0 matches for `force-long` after D1, `--force-chunked` still present).
- Unchanged: `md encode --force-long-code ...` and every argument order with it still prints
  `md: the long BCH code was removed in v0.12.0; md1 is regular-code-only (payloads >400 bits are chunked)` on stderr, nothing on stdout, exit 64, judged before `--in` is read.

D2 `CHANGELOG.md`, in `## md-cli [Unreleased]` `### Changed` (`:9`), a new last bullet:

> - **`md encode --force-long-code` is hidden.** The flag has only refused since v0.12.0 (md1 is regular-code-only);
>   it no longer appears in `md encode --help`, `gen-man` or `gui-schema`. A script that still passes it gets the
>   same refusal and exit 64 as before. Flag change: the toolkit manual and the mnemonic-gui md schema mirror follow.

### 2.2 md-11: `render_codex32_grouped` is deprecated

D3 `crates/md-codec/src/encode.rs:345-350`, old:

```text
/// Render a codex32 string with optional N-char HYPHEN grouping for
/// transcription aid (spec §10.2). `group_size = 0` returns the input unchanged.
/// Back-compat wrapper over `render_grouped` (hyphen separator). Retained as
/// public API (documented in the technical manual); new callers use
/// `render_grouped` with an explicit separator.
pub fn render_codex32_grouped(s: &str, group_size: usize) -> String {
```

new:

````text
/// Render a codex32 string with optional N-char HYPHEN grouping for
/// transcription aid (spec §10.2). `group_size = 0` returns the input unchanged.
/// Back-compat wrapper over `render_grouped` (hyphen separator).
///
/// Deprecated: display grouping is whitespace-only across the constellation
/// (every CLI's `--separator` refuses `hyphen`), so a hyphen-grouped card is
/// one no tool prints. Use `render_grouped(s, group_size, ' ')`.
///
/// ```
/// #[allow(deprecated)]
/// let g = md_codec::encode::render_codex32_grouped("md1yqpqqxqq8xtwhw4xwn4qh", 4);
/// assert_eq!(g, "md1y-qpqq-xqq8-xtwh-w4xw-n4qh");
/// ```
///
/// Calling it is a `deprecated` warning:
///
/// ```compile_fail
/// #![deny(deprecated)]
/// let _ = md_codec::encode::render_codex32_grouped("md1yqpqqxqq8xtwhw4xwn4qh", 4);
/// ```
#[deprecated(
    note = "display grouping is whitespace-only across the constellation; use render_grouped(s, group_size, ' ')"
)]
pub fn render_codex32_grouped(s: &str, group_size: usize) -> String {
````

The function body is unchanged. The two doc-tests are rows R5 and R6. They differ only in the lint level, so the
`compile_fail` one cannot pass for any reason other than the deprecation (R6 proves the same call compiles when the
lint is allowed).

D4 `CHANGELOG.md`: a new section `## md-codec [Unreleased]` inserted directly above `## md-cli [0.22.1] — 2026-11-30`
(`:30`), so the two unreleased sections sit together at the top:

> ## md-codec [Unreleased]
>
> ### Deprecated
>
> - **`encode::render_codex32_grouped`** is deprecated. It renders hyphen grouping, and display grouping is
>   whitespace-only across the constellation, so no tool prints that form. Use `render_grouped(s, group_size, ' ')`.
>   Behaviour is unchanged; callers get a `deprecated` warning.

## 3. Lockstep in other repos

### 3.1 When the GUI can drop `--force-long-code` (md-2g)

mnemonic-gui pins md-cli 0.22.1 (`pinned-upstream.toml` `[md]`, `src/schema/md.rs:1281` `pinned_version: "md 0.22.1"`,
at 9e611a2a; the toolkit v0.109.0 repin in progress moves it to whatever md-cli that toolkit ships). `tests/schema_mirror.rs`
asserts set-equality between the GUI schema's flags and the pinned binary's `md gui-schema` flags
(`schema_mirror.rs:1-6`, `:95-96`@9e611a2a). So:

- While pinned to md-cli 0.22.1 (or any md-cli before this PR's release) the GUI must keep `--force-long-code`
  (the pinned gui-schema lists it).
- In the PR that moves `[md]` to the first md-cli release carrying D1, the GUI drops it (the pinned gui-schema no
  longer lists it). That PR is the GUI's md repin PR.
- Dropping it never makes the GUI send a refused flag; keeping it until then sends it only if the holder ticks the
  box, and every md since v0.12.0 refuses that with exit 64 either way.

### 3.2 mnemonic-gui (PR: the md repin PR, after the md-cli release that carries D1)

At 9e611a2a:

- G1 `src/schema/md.rs:195-204`: delete the whole `FlagSchema { name: "--force-long-code", ... },` block (10 lines,
  from `    FlagSchema {` at `:195` through `    },` at `:204`; its help is "Force the long BCH code even when the
  regular code suffices.").
- G2 `src/schema/md.rs:77` comment: `//            [--force-chunked] [--force-long-code] [--policy-id-fingerprint]` ->
  `//            [--force-chunked] [--policy-id-fingerprint]`.
- G3 the repin itself (`pinned-upstream.toml` `[md].tag`, `src/schema/md.rs:1281`) is that PR's own change.
- No `src/persistence.rs` rename row: a saved form carrying `--force-long-code` loses the key the same way any
  removed flag does in that repo (DECIDED, section 10).

### 3.3 Toolkit CLI manual (mnemonic-toolkit PR, lands with this md PR)

`docs/manual/src/40-cli-reference/42-md.md:39`@70d5e587. The lint runs against the pinned md: its forward check
(`docs/manual/tests/lint.sh:284-286`) needs every flag in the pinned `md encode --help` to appear somewhere in the
section, and its reverse check (`:290-338`) fails a flag-table row (`| \`--flag\``) whose flag the pinned binary does
not define. Moving the flag out of the table into a sentence passes both before and after the md repin, so this edit
needs no unreleased marker and can land with the md PR.

- T1 `42-md.md:39`: delete the row
  ``| `--force-long-code` | force the long BCH code even when the regular suffices. md no longer has that mode, so the flag is refused with exit 64, judged from the command line before any input is read (even when `--in` names a missing file) |``
- T2 after the blank line that ends the table (`:45`), insert the paragraph below and then one blank line, so the file reads last table row, blank line, paragraph, blank line, `### Worked example` (a paragraph touching the table fails markdownlint MD055/MD056):
  ``Hidden: `--force-long-code` (removed in v0.12.0) is refused with exit 64, judged from the command line before any input is read (even when `--in` names a missing file). md-cli after 0.22.1 no longer lists it in `md encode --help`.``
- T3 `docs/manual/src/60-appendices/65-bch-codex-primer.md:85-88`@70d5e587, old:
  ``size; no user flag is needed. (`md encode --force-long-code` is``
  ``accepted on the binary as a forward-compat scaffold but is a``
  ``documented no-op since v0.12.0; long-code mode for md1``
  ``was dropped on the codec side.)``
  new:
  ``size; no user flag is needed. (`md encode --force-long-code` is``
  ``refused with exit 64: md1 dropped its long code in md-codec``
  ``v0.12.0.)``
  (The old text says the flag is a no-op; it has refused since the F-A3 change, `CHANGELOG.md:1724`@a4dbd413.)
- T4 `docs/technical-manual/src/10-foundations/13-codex32-and-bch.md:112`@70d5e587, the sentence
  ``The `md` CLI retains `--force-long-code` as a no-op flag for backward-compat in pipelines that pass it; the flag has no effect at v0.30+.``
  -> ``The `md` CLI refuses `--force-long-code` with exit 64.`` (true for every md since the F-A3 change, so it can land before the md release)
  (Same stale no-op claim.)

### 3.4 Toolkit technical manual (md-11; same toolkit PR as 3.3)

`docs/technical-manual/src/50-rust-api/51-md-codec-api.md`@70d5e587:

- M1 `:195` row, old:
  ``| `render_codex32_grouped`\index{render\_codex32\_grouped} | `fn render_codex32_grouped(s: &str, group_size: usize) -> String` | hyphen-grouped rendering for human display; `group_size = 0` returns input unchanged | `encode.rs::render_codex32_grouped` |``
  new (two rows, `render_grouped` first):
  ``| `render_grouped`\index{render\_grouped} | `fn render_grouped(s: &str, group_size: usize, separator: char) -> String` | insert `separator` after every `group_size` characters, single line; `group_size = 0` returns input unchanged. Display grouping is whitespace-only, so pass `' '` | `encode.rs::render_grouped` |``
  ``| `render_codex32_grouped`\index{render\_codex32\_grouped} | `fn render_codex32_grouped(s: &str, group_size: usize) -> String` | **deprecated from md-codec 0.49.1**: hyphen-grouped rendering, a form no tool prints; use `render_grouped(s, group_size, ' ')` | `encode.rs::render_codex32_grouped` |``
- M2 `:199-202`, old:
  ```text
  use md_codec::{Descriptor, encode_md1_string};
  use md_codec::encode::render_codex32_grouped;
  let card: String = encode_md1_string(&d)?;
  let grouped = render_codex32_grouped(&card, 4); // "md1y-qpqq-xqq8-xtwh-w4xw-n4qh"
  ```
  new:
  ```text
  use md_codec::{Descriptor, encode_md1_string};
  use md_codec::encode::render_grouped;
  let card: String = encode_md1_string(&d)?;
  let grouped = render_grouped(&card, 4, ' '); // "md1y qpqq xqq8 xtwh w4xw n4qh"
  ```
  The new comment string is measured by row R7.
- M3 `docs/technical-manual/src/60-back-matter/62-index-table.md:415`, old:
  ``| `render_grouped` | [mnemonic-toolkit Rust API](#mnemonic-toolkit-rust-api) |``
  new:
  ``| `render_grouped` | [md-codec Rust API](#md-codec-rust-api), [mnemonic-toolkit Rust API](#mnemonic-toolkit-rust-api) |``
  (M1 adds a second `\index{render\_grouped}` marker; the index is bidirectional, `62-index-table.md:3`.)

### 3.5 Toolkit GUI manual (mnemonic-toolkit PR that bumps the GUI pin to the release carrying 3.2)

`docs/manual-gui/` at 70d5e587. It documents the pinned GUI form, so it moves with the GUI pin, not with md.

- U1 `src/50-md/53-encode.md:33`: delete
  ``- [`--force-long-code`](#md-encode-force-long-code) — force the long BCH code even when regular suffices``
- U2 `src/50-md/53-encode.md:196-206`: delete the section from `` ## `--force-long-code` {#md-encode-force-long-code} ``
  (`:196`) through the blank line after "the regular code is now used unconditionally." (`:206`), so `:195` (blank)
  is followed by `` ## `--policy-id-fingerprint` ``.
- U3 `src/90-appendices/92-flag-index.md:158`: delete ``[`--force-long-code`](#md-encode-force-long-code) ·``
- U4 Regenerate `tests/expected_gui_schema_inventory.json` with the GUI inventory extractor. Verify that the only removal is the md-encode object
  `{ "kind": "Boolean", "name": "--force-long-code", "repeating": false, "variants": [] },` (six lines, `{` at
  `:198` through `},` at `:203`). Not `:453` (that is mk encode's `--force-long-code`, item mk-1).
- U5 `transcripts/gui/md-encode.gui:12` (and `figures/gui/md-encode.png`): regenerated by
  `docs/manual-gui/tests/verify-examples-gui.sh` with the pinned GUI, never hand-typed. The expected result is line
  12 (`  --force-long-code        checkbox  -> [ ] off`) gone and every other line byte-identical.

Until that pin bump, U2's existing text ("No-op ... accepted ... has no effect") stays wrong for the pinned GUI
(the pinned md refuses it). Fixing that sentence is outside this item; it is filed in section 8.

## 4. TRACE rows

New file `crates/md-cli/tests/cli_encode_force_long_code_hidden.rs`, one `#[test]` per row R1-R4 named exactly as the
"test" column; `md` = `assert_cmd::Command::cargo_bin("md")`, helper shape as `cli_repair_hidden.rs:19-30`. R5 and R6
are the two doc-tests of D3 on `md_codec::encode::render_codex32_grouped`; a doc-test has no function name, so the
"test" column gives the item and the block's fence tag (DECIDED, section 10). R7 is a doc-test-free probe of the M2
comment string, run once by the author (it is toolkit manual text, not an md test).

| row | test | command | a4dbd413 (RED, measured) | fixed (GREEN, probe-measured) |
|---|---|---|---|---|
| R1 (a) | `encode_help_omits_force_long_code` | `md encode --help` and `md encode -h` | exit 0; `--help` stdout line 55 is `      --force-long-code`; the help omission assertion fails (`--help: Encode a wallet policy into MD backup string(s)` ...) | exit 0; neither stdout contains `--force-long-code` |
| R2 (b) | `gui_schema_omits_force_long_code` | `md gui-schema`, parse JSON, the `encode` subcommand's `flags[].name` | exit 0; encode flags list `"--force-chunked", "--group-size", "--separator", "--force-long-code", ...`; the schema omission assertion fails | exit 0; no flag named `--force-long-code` in `encode`; `--force-chunked` and `--policy-id-fingerprint` still present |
| R3 (c) | `force_long_code_still_refused` | `md encode 'wpkh(@0/<0;1>/*)' --force-long-code` | exit 64, stdout empty, stderr `md: the long BCH code was removed in v0.12.0; md1 is regular-code-only (payloads >400 bits are chunked)` + newline; test PASSES (guard) | same as RED (passes before and after; it pins the ruling "same exit and text") |
| R4 (c) | `force_long_code_refused_before_in_is_read` | `md encode --in /nonexistent/md-dc-g3/missing.txt --force-long-code` | exit 64, stdout empty, same stderr; test PASSES (guard) | same as RED |
| R5 (d) | doc-test `encode::render_codex32_grouped`, `compile_fail` block | `cargo test --locked -p md-codec --doc render_codex32_grouped` | FAILED: `encode::render_codex32_grouped (line 361) - compile fail ... FAILED`, "Test compiled successfully, but it's marked `compile_fail`." | passes: the call is a `deprecated` error under `#![deny(deprecated)]` |
| R6 (d) | doc-test `encode::render_codex32_grouped`, plain block | same command | ok (`encode::render_codex32_grouped (line 353) ... ok`) | passes (`"md1y-qpqq-xqq8-xtwh-w4xw-n4qh"`) |
| R7 | (manual probe for M2) | `render_grouped("md1yqpqqxqq8xtwhw4xwn4qh", 4, ' ')` | n/a | `"md1y qpqq xqq8 xtwh w4xw n4qh"` (measured by a throwaway unit test `probe_r7_m2_string` in `render_tests`, not committed) |

R3 and R4 are guards, not RED rows: the ruling keeps their output, so they pass on a4dbd413 by design. R3 asserts
exit 64, empty stdout and stderr exactly `md: the long BCH code was removed in v0.12.0; md1 is regular-code-only (payloads >400 bits are chunked)\n` (byte-for-byte, one line). R4 asserts exit 64 and
the same stderr (not exit 32, the missing-file code). R6 is a guard too (it passes on a4dbd413); it exists so that R5 cannot pass on an unrelated compile error. R2 carries
`#[cfg(feature = "json")]`, as `cmd_gui_schema.rs:7` does (it parses with `serde_json`, an optional dependency behind
the default `json` feature).

GREEN probe (author, 2026-12-01): D1, D3 and the three `#[allow(deprecated)]` applied to a4dbd413 uncommitted, then
reverted. `cargo nextest run --locked -p md-cli -p md-codec -E 'binary(cli_encode_force_long_code_hidden) |
binary(cmd_encode) | binary(exit_codes) | binary(cmd_gui_schema) | test(render)'`: 88 passed, 0 failed.
`cargo test --locked -p md-codec --doc render_codex32_grouped`: 2 passed (`(line 361) - compile fail ... ok`,
`(line 353) ... ok`). `cargo clippy --locked -p md-codec -p md-cli --all-targets --all-features -- -D warnings`: exit
0, no warning. This is not the gate (section 7).

## 5. Tests that change

- New: `crates/md-cli/tests/cli_encode_force_long_code_hidden.rs` (R1-R4).
- New: the two doc-tests of D3 (R5, R6).
- `crates/md-codec/src/encode.rs` `mod render_tests` (`:362-391`): the three tests that call the deprecated function
  (`render_groups_at_4`, `render_zero_group_size_no_grouping`, `render_codex32_grouped_still_hyphens`) each gain
  `#[allow(deprecated)]` under `#[test]`, so `cargo clippy --all-targets -- -D warnings` stays clean. Their
  assertions are unchanged (the behaviour is kept).
- Unchanged and still passing: `crates/md-cli/tests/cmd_encode.rs:225-247` `encode_force_long_code_hard_errors` and
  `:250-258`, `crates/md-cli/tests/exit_codes.rs:109-110` (the flag is hidden, not removed).
- `crates/md-cli/tests/cmd_gui_schema.rs`: no change needed (it does not name the flag).

## 6. Build order

1. RED commit: the new test file (R1-R4) and the D3 doc-tests with the doc comment change but WITHOUT the
   `#[deprecated]` attribute. R1, R2 and R5 fail as in section 4; R3, R4, R6 pass.
2. GREEN commit: D1, the `#[deprecated]` attribute, the three `#[allow(deprecated)]`, D2 and D4.
3. Gate (section 7), then the toolkit PR (3.3 and 3.4) opened beside the md PR.

## 7. Gate

Use the full workflow in `.github/workflows/ci.yml` as the gate. Include `test-nightly` on a schedule or a full manual run,
`freebsd-compile-gate` and `musl-check`. Check the separate `.github/workflows/fuzz-smoke.yml` build and the
smoke results from a schedule or full manual run.
For local Rust checks export `RUSTFLAGS="-D warnings"`. Run `bash ci/docs-only.test.sh`,
`sha256sum --check --strict ci/shared-ci.sha256`, `bash ci/code-docs-check.test.sh` and
`bash ci/code-docs-check.sh` from the repository root before Clippy.

Rust checks in revision a4dbd413 include `cargo nextest run --workspace --all-targets
--all-features --no-fail-fast` (`:65`), `cargo test --workspace --doc --all-features` (`:68`, runs R5 and R6),
`cargo clippy --workspace --all-targets --all-features -- -D warnings` (`:143`), the `--no-default-features` builds
(`:146-152`), the display-grouping checksum (`:173`), `cargo fmt --all --check` (`:178`), `cargo doc --workspace
--no-deps --document-private-items --all-features` (`:203`). Run once to a file, grep it. Toolkit PR: the manual job
(`docs/manual/tests/lint.sh`, including flag-coverage) and the technical-manual lint (index bidirectional check).

## 8. Proposed FOLLOWUPS lines (not appended in this PR; direct-push after merge)

Two lines, each for its own repo's `design/FOLLOWUPS.md`, direct-pushed after this PR merges:

- mnemonic-gui:
  `- [md-2g-gui-drop-force-long-code] status=open grade=M kind=ux owner=none filed=2026-12-01 src=descriptor-mnemonic/design/FIX_md_deadcode_g3.md#3.2 repo=gui :: The md encode form still offers --force-long-code (src/schema/md.rs:195-204, help "Force the long BCH code even when the regular code suffices."); every md since v0.12.0 refuses it with exit 64. Drop it (G1, G2) in the md repin PR that pins the first md-cli release hiding the flag.`
- mnemonic-toolkit:
  `- [manual-gui-md-force-long-code-noop] status=open grade=M kind=docs owner=none filed=2026-12-01 src=descriptor-mnemonic/design/FIX_md_deadcode_g3.md#3.5 repo=tk :: docs/manual-gui/src/50-md/53-encode.md:196-206 says md encode --force-long-code is accepted and has no effect; the pinned md 0.22.1 refuses it with exit 64. Delete the section and its links (U1-U5) in the GUI pin bump that carries md-2g.`

## 9. Review class

A (holder-facing text), by judgement. `review-class.sh` reads mnemonic-refugium paths only, so for this repo it
files `crates/md-cli/src/main.rs` and `crates/md-codec/src/encode.rs` under C (other production code) and the tests,
CHANGELOG and this document under D; the change removes a flag from `md encode --help` and `md gui-schema` and
changes the toolkit manuals, which is class A, so the class is raised to A (never lowered). Not B: no funds path, no
encode/decode or wire change (the refusal path and `render_codex32_grouped`'s output are unchanged).

## 10. DECIDED (choices beyond the ruling)

- The deprecation note text: "display grouping is whitespace-only across the constellation; use render_grouped(s,
  group_size, ' ')". Reason: it repeats the constellation's existing wording (mk-cli `crates/mk-cli/src/format.rs:64-65`
  @e46c2089 "display grouping is whitespace-only across the constellation") and names the replacement call.
- No `since = "..."` on `#[deprecated]`. Reason: the version is fixed at release time, and a wrong guess is worse
  than none.
- R5/R6 are doc-tests, not a trybuild crate. Reason: md has no trybuild; CI already runs `cargo test --doc` (`ci.yml:68`).
- The toolkit CLI manual moves the flag into a "Hidden:" sentence below the table instead of deleting it. Reason: the
  lint's forward check needs it in the section while the pinned md lists it, and its reverse check fails a table row
  once the pinned md hides it; a sentence passes both, so no marker and no second edit at the repin.
- The technical manual example keeps group size 4 and only changes the separator. Reason: smallest change; the card
  string is the one in `42-md.md:50`.
- M1 adds a `render_grouped` row to the md-codec table. Reason: the replacement the example now calls must be in the
  table, and it was missing.
- md-codec CHANGELOG section placed above `## md-cli [0.22.1]`. Reason: unreleased sections at the top, beside
  `## md-cli [Unreleased]`.
- GUI: no persistence rename row for the dropped flag. Reason: it has no successor flag; a rename row maps an old
  name to a new one.
- R5 and R6 are named by item and fence tag (`encode::render_codex32_grouped`, `compile_fail` / plain), not by a
  function name. Reason: a doc-test has none; rustdoc reports them as `encode::render_codex32_grouped (line N)`.
- New test file name `cli_encode_force_long_code_hidden.rs`. Reason: follows `cli_repair_hidden.rs` (the previous
  hide).
- CHANGELOG wording (D2, D4) and the toolkit manual sentences (T2-T4, M1-M2) as written above. Reason: each states only
  what rows R1-R7 measure.
- R3 and R4 assert the whole stderr byte-for-byte (the existing `cmd_encode.rs:226` test checks a substring). Reason:
  the ruling is "same exit and text".
