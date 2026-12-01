# FIX_md_compose_spend_path: `md compose --path` becomes `--spend-path` (`--path` kept as a hidden alias)

Small-fix track. Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-01. Repo descriptor-mnemonic, branch
`fix/md-compose-spend-path`, cut from `origin/main` c300c7fa (the default branch is `main`, not `master`). Crate
`md-cli` only: no md-codec change, no wire change, no output change. Lockstep: the toolkit manual, the GUI manual and
the mnemonic-gui md schema (section 3).

Ruling (coordinator `memory/brian-pr-rulings-1129.md:114`, quoted):

> - md-8: `md compose --path` (a SPEND path) -> `--spend-path`, `--path` kept as a hidden alias; toolkit manual + GUI
> form in lockstep. `--unspendable KIND` (compose) and `--unspendable-key KEY` (encode/compile) stay: different values.

Item row: coordinator `handoffs/dead-code-sweep-handoff-1201.md:82` (md-8) and its correction at `:211`.

Toolchain: `export PATH=$HOME/.cargo/bin:$PATH`; cargo 1.85.0 (`rust-toolchain.toml`); `--locked`;
`CARGO_BUILD_JOBS=6`; nextest `--build-jobs 6 -j 6`; never `--release`. Test data: key-less templates only
(`2of3`, `1of1,older=100`); no seed, no key, no secret.

## 1. Why

`--path` is the ORIGIN path (master to key) on `md encode`, `verify`, `descriptor` and `address`
(`CLI-Consistency-2026-11-25.md:48`@c300c7fa, row md-3). On `md compose` the same spelling names one SPEND path
(`crates/md-cli/src/main.rs:309-315`@c300c7fa: "One spend path in listed order: ..."). The flag is renamed so the
spelling says what it takes. Nothing a compose run prints on success changes, and every existing `--path` command
keeps working byte for byte.

### 1.1 The planned `--origin-path` rename must skip compose

CLI-consistency item md-3 (`CLI-Consistency-2026-11-25.md:48` and `:280-284`@c300c7fa) plans to rename md's ORIGIN
`--path` (encode, verify, descriptor, address) to `--origin-path`, keeping `--path` as an alias. `md compose`'s flag
is a spend path, not an origin path: after this FIX its name is `--spend-path`, and its hidden `--path` alias belongs
to compose alone. The md-3 implementation must not rename, re-alias or remove compose's `--spend-path` or its `--path`
alias, and must not add `--origin-path` to compose. Spec delta D7 (section 2) writes this into the md-3 row.

## 2. Spec delta (md repo, this PR)

Every line number is at c300c7fa.

**D1 `crates/md-cli/src/main.rs:314`** (the clap attribute):

- old: `#[arg(long = "path", value_name = "PATH", action = clap::ArgAction::Append)]`
- new: `#[arg(long = "spend-path", alias = "path", value_name = "SPEND_PATH", action = clap::ArgAction::Append)]`

with a comment line directly above the attribute, after the doc comment:
`// `--path` is the old spelling, kept as a hidden alias (the origin path is `--path` on every other md verb).`
The field keeps its name `paths` (the clap id `paths` in the `path_source` ArgGroup at `main.rs:305` is unchanged).
The doc comment at `main.rs:309-313` is unchanged.

**D2 `crates/md-cli/src/main.rs:318`** (the `--scheme` doc comment):

- old: `` /// `kofn-recovery,2of3,older=26280`. Mutually exclusive with --path. ``
- new: `` /// `kofn-recovery,2of3,older=26280`. Mutually exclusive with --spend-path. ``

**D3 `crates/md-cli/src/cmd/compose.rs:380`** (the printed refusal):

- old: ``"{ctx} {k}: `{v}` is --path's {meaning} spelling, which schemes cannot express -- use --path with `{k}={v}` instead"``
- new: ``"{ctx} {k}: `{v}` is --spend-path's {meaning} spelling, which schemes cannot express -- use --spend-path with `{k}={v}` instead"``

**D4 `crates/md-cli/src/cmd/compose.rs:398`** (the printed refusal):

- old: ``"{ctx}: {k}={v} reads as a block height and is above the height band (1..=499999999); schemes cannot express a Unix time -- use --path with `after={v}t` instead"``
- new: the same with `use --spend-path with` in place of `use --path with`.

Comments in `compose.rs` that name compose's flag (`:50`, `:182`, `:316`, `:362-364`, `:388-391`, `:721`, `:742`)
say `--spend-path` instead of `--path`. Not holder-visible.

**Texts that change through clap (no source line; they follow D1).** Measured on a local probe of D1-D4 (section 4):

| text | c300c7fa | after |
|---|---|---|
| compose usage line | `Usage: md compose [OPTIONS] --wrapper <WRAPPER> <--path <PATH>\|--scheme <SCHEME>>` | `Usage: md compose [OPTIONS] --wrapper <WRAPPER> <--spend-path <SPEND_PATH>\|--scheme <SCHEME>>` |
| help option line | `      --path <PATH>         One spend path in listed order: ...` | `      --spend-path <SPEND_PATH>  One spend path in listed order: ...` (every option's help column moves right by 7) |
| conflict with `--scheme` (either spelling) | `error: the argument '--path <PATH>' cannot be used with '--scheme <SCHEME>'` | `error: the argument '--spend-path <SPEND_PATH>' cannot be used with '--scheme <SCHEME>'` |
| neither given | `  <--path <PATH>\|--scheme <SCHEME>>` | `  <--spend-path <SPEND_PATH>\|--scheme <SCHEME>>` |
| `md gui-schema`, compose flag 2 | `{"choices": null, "kind": "text", "name": "--path", "required": false}` | the same with `"name": "--spend-path"` |

Exit codes are unchanged (64 for the clap refusals, 2 for D3/D4).

**D5 `crates/md-cli/README.md:56`** (first cell and the parenthesis):

- old: ``| `md compose --wrapper <W> (--path <SPEC>... \| --scheme <NAME[,...]>)` | Lower an ordered list of spend paths, ... into a keyed wallet-policy template with default origins (`--preset`, the old spelling of `--scheme`, is still accepted). ...``
- new: ``| `md compose --wrapper <W> (--spend-path <SPEC>... \| --scheme <NAME[,...]>)` | Lower an ordered list of spend paths, ... into a keyed wallet-policy template with default origins (`--path`, the old spelling of `--spend-path`, and `--preset`, the old spelling of `--scheme`, are still accepted). ...``

(The `...` parts are unchanged.)

**D6 `CHANGELOG.md`**, under `## md-cli [Unreleased]` / `### Changed` (`CHANGELOG.md:7-9`), a new first bullet:

> - **`md compose --path` is now `--spend-path` (naming ruling md-8, 2026-12-01).** The flag takes one spend path,
>   while `--path` on `encode`, `verify`, `descriptor` and `address` is an origin path. The grammar, values, order,
>   output and exit codes are unchanged, and `--path` is still accepted as a hidden alias (absent from `--help`), so
>   existing scripts keep working. Everything compose prints that names the flag now says `--spend-path` (the help,
>   the usage line, clap's `--spend-path`/`--scheme` conflict, and `... is --spend-path's `u` ... spelling ... -- use
>   --spend-path with ...`); `md gui-schema` names it `--spend-path`. Flag change: the toolkit manual and the
>   mnemonic-gui md schema mirror follow.

**D7 `CLI-Consistency-2026-11-25.md:48`** (row md-3, "proposed" cell):

- old: `| `--origin-path` (keep `--path` as alias); keep the three rules, but say in one shared sentence which one each verb uses |`
- new: `| `--origin-path` (keep `--path` as alias); keep the three rules, but say in one shared sentence which one each verb uses. Not `md compose`: its spend-path flag is `--spend-path` with its own hidden `--path` alias (FIX_md_compose_spend_path, ruling md-8) and is not renamed or re-aliased |`

## 3. Lockstep in other repos

### 3.1 The GUI keeps sending `--path` until the repin

Yes: mnemonic-gui keeps `--path` in its compose form until the PR that moves its `[md].tag` to the first md-cli
release carrying `--spend-path`, and makes the change in that PR. Reasons, checked at mnemonic-gui ad48009:

- `pinned-upstream.toml` `[md] tag = "descriptor-mnemonic-md-cli-v0.22.1"` and `src/schema/md.rs:1281`
  `pinned_version: "md 0.22.1"`. md 0.22.1 refuses `--spend-path` (row R1, exit 64).
- `tests/schema_mirror.rs` asserts set-equality between the schema's flag names and the pinned binary's
  `md gui-schema` (or `--help`) flag names (`schema_mirror.rs:4-5, 91-110`). So the old name is required while pinned
  to 0.22.1, and the new name is required from the repin on. md's hidden alias makes the old name work against the
  new md too, so the order cannot break a run.

### 3.2 mnemonic-gui (PR: the md repin PR, after the md-cli release that carries D1)

At ad48009:

- G1 `pinned-upstream.toml` `[md].tag` and `src/schema/md.rs:1281` `pinned_version`: the new release (the repin).
- G2 `src/schema/md.rs:783`: `name: "--path",` -> `name: "--spend-path",` (in `COMPOSE_FLAGS`; its `help` is unchanged).
- G3 `src/schema/md.rs:801`: `` e.g. `kofn-recovery,2of3,older=26280`. Mutually exclusive with --path.", `` -> the
  same with `--spend-path.`.
- G4 `src/schema/md.rs:762` comment: `` // input. `--wrapper` is clap-required; `--path` (repeating, ORDER MEANINGFUL) ``
  -> `` // input. `--wrapper` is clap-required; `--spend-path` (repeating, ORDER MEANINGFUL; `--path` before the md-8 rename, now a hidden alias) ``
  (rewrap as needed).
- G5 `src/form/conditional.rs:1156-1170` (`md_compose`): every `"--path"` -> `"--spend-path"`, and the doc comment's
  `` `--path` (repeating) `` -> `` `--spend-path` (repeating) ``. Not `:571-586` (that is `mnemonic convert`'s origin
  `--path`).
- G6 `src/persistence.rs:494`: add a row after `("md:compose", "--preset", "--scheme"),`:
  `("md:compose", "--path", "--spend-path"),`. In the doc comment `:479-486`, after
  `` `md compose --preset` → `--scheme`; `` insert `` `md compose --path` → `--spend-path` (ruling md-8); ``, and
  `The 2026-11-26 flag renames` -> `The flag renames (2026-11-26, and md-8)`. A saved compose form with two or more
  `--path` rows moves every row, in order (`rename_legacy_flag_keys` renames every matching entry in place).

### 3.3 Toolkit CLI manual (mnemonic-toolkit PR, lands with the md PR)

`docs/manual/src/40-cli-reference/42-md.md` at 6617d38c. The lint runs against the PINNED md (0.22.1, `manual.yml`),
so the new row carries the unreleased marker (`docs/manual/tests/lint.sh:109-120`), and the row still names `--path`
so the forward check (`lint.sh:260`: every flag of the pinned `md compose --help`, here `--path`, must appear in the section) passes.

- T1 and T4 are NOT changed in this PR: the synopsis and the example keep `--path`, the hidden alias, which runs on md
  0.22.1 and on every later md. Both move to `--spend-path` in the toolkit's md repin PR, together with dropping the T2
  marker (the lint fails a stale marker):
  T1 `:519` `(--path <PATH>... | --scheme <SCHEME>)` -> `(--spend-path <SPEND_PATH>... | --scheme <SCHEME>)`;
  T4 `:560` `--path 2of2 --path keyless,...` -> `--spend-path 2of2 --spend-path keyless,...`.
- T2 `:528` old first cell `` `--path <PATH>` `` -> `` `--spend-path <SPEND_PATH>` ``; the purpose cell keeps its text
  and ends, after ``Mutually exclusive with `--scheme` ``, with: ``. `--path`, the old spelling, is still accepted as a
  hidden alias; it is not the origin path `--path` of `md encode`, `verify`, `descriptor` and `address`
  (unreleased: md-cli after 0.22.1: --spend-path)``.
- T3 `:529` ``Mutually exclusive with `--path`.`` -> ``Mutually exclusive with `--spend-path`.``

### 3.4 Toolkit GUI manual (mnemonic-toolkit PR that bumps the GUI pin to the release carrying 3.2)

At 6617d38c (`docs/manual-gui/`). It documents the pinned GUI form, so it moves with the GUI pin, not with md.

- `src/50-md/5C-compose.md`: `:17`, `:32`, `:90` `` [`--path`](#md-compose-path) `` -> `` [`--spend-path`](#md-compose-spend-path) ``;
  `:33` `(XOR with `--path`)` -> `(XOR with `--spend-path`)`; `:72` `` ## `--path` {#md-compose-path} `` ->
  `` ## `--spend-path` {#md-compose-spend-path} ``; `:76` `(`--path 2of3 --path 1of1,older=26280`)` ->
  `(`--spend-path 2of3 --spend-path 1of1,older=26280`)`; `:83` ``prints a ready-made `--path keyless,<kind>=<digest>` line.``
  -> ``prints a ready-made `--path keyless,<kind>=<digest>` line (`--path` is the old spelling of `--spend-path`,
  still accepted).``; `:21-22` ``error: the argument '--path <PATH>' cannot be used with '--scheme <PRESET>'`` ->
  ``error: the argument '--spend-path <SPEND_PATH>' cannot be used with '--scheme <SCHEME>'``; `:148` ``Add a `--path` row``
  -> ``Add a `--spend-path` row``; `:152` `argv: md compose --wrapper wsh --path 2of3` -> `argv: md compose --wrapper wsh --spend-path 2of3`;
  `:174` ``Neither `--path` nor `--scheme` `` and `:175` ``Both `--path` and `--scheme` `` -> `--spend-path`.
- `src/60-ms/6c-hashlock.md:225` ``The `for md compose:` line is the [`md compose --path`](#md-compose-path)`` ->
  ``The `for md compose:` line is the [`md compose --spend-path`](#md-compose-spend-path)`` and `:226`
  `term to paste.` -> `term to paste (it spells the flag `--path`, the old spelling md still accepts).` The `:219`
  transcript is ms output and is unchanged.
- `src/90-appendices/92-flag-index.md:209`: remove `` [`--path`](#md-compose-path) · `` and insert
  `` [`--spend-path`](#md-compose-spend-path) · `` after the `` [`--scheme`](#md-compose-scheme) · `` line.
- `transcripts/gui/md-compose.gui:3` and `figures/gui/md-compose.png`: regenerated by
  `docs/manual-gui/tests/verify-examples-gui.sh` with the pinned GUI, never hand-typed.

### 3.5 Not changed (printed by other tools; the alias keeps them valid)

- ms: `crates/ms-cli/src/cmd/hashlock.rs:585`@de97a03 prints `for md compose:  --wrapper wsh --path <your other paths> --path keyless,...`.
- ms: `crates/ms-cli/src/cmd/hashlock.rs:273`@de97a03 prints `md compose --path '...,<kind>=<digest>'` (the digest-looking-phrase refusal, quoted in toolkit `43-ms.md:417`).
- me: `crates/me-cli/src/main.rs:4330`@cb1b0fae prints `md compose --path '...,<kind>=<digest>'`; `demo/sh2/` uses it too.
- The composer spec (`mnemonic-engrave/design/SPEC_wallet_policy_composer.md`@cb1b0fae) does not name `--path`.

Each stays on `--path` (section 8 files them).

## 4. TRACE rows

New file `crates/md-cli/tests/cli_compose_spend_path_alias.rs`, one `#[test]` per row named exactly as the "test"
column; `md` = `Command::cargo_bin("md")`, same helper shape as `cli_compose_scheme_alias.rs`. "Same" = byte-identical
stdout and stderr and the same exit code.

| row | test | command | c300c7fa (RED, measured) | fixed (probe-measured) |
|---|---|---|---|---|
| R1 (a) | `spend_path_is_accepted` | `md compose --wrapper wsh --spend-path 2of3`, and `--spend-path=2of3` | exit 64, `error: unexpected argument '--spend-path' found` | exit 0, stdout `wsh(sortedmulti(2,@0/48'/0'/0'/2'/<0;1>/*,@1/48'/0'/1'/2'/<0;1>/*,@2/48'/0'/2'/2'/<0;1>/*))` |
| R2 (b) | `path_alias_is_byte_identical_to_spend_path` | each of `--path X`, `--path=X`, `--spend-path=X` vs `--spend-path X`, for: (i) `--wrapper wsh`, X=`2of3`; (ii) `--wrapper tr --json`, two paths `2of3` then `1of1,older=26280`; (iii) `--wrapper wsh`, X=`frob` (exit 2); (iv) `--wrapper wsh`, X=`keyless,sha256=<64 hex>` without `--experimental` (refusal); (v) X=`2of3` plus `--scheme plain-multisig,2of3` (exit 64) | fails: the `--spend-path` reference run exits 64 | same in every case |
| R3 (b) | `mixed_spellings_keep_command_line_order` | `md compose --wrapper wsh --path 2of3 --spend-path 1of1,older=100` vs `--spend-path 2of3 --spend-path 1of1,older=100`; and `--spend-path 1of1,older=100 --path 2of3` vs `--spend-path 1of1,older=100 --spend-path 2of3` | fails: exit 64 | same; first stdout `wsh(or_d(multi(2,...),and_v(v:pkh(@3/...),older(100))))`, second `wsh(or_i(and_v(v:pkh(@0/...),older(100)),multi(2,...)))` |
| R4 (c) | `compose_help_shows_spend_path_and_not_path` | `md compose -h` and `md compose --help` | exit 0 but stdout has `--path <PATH>` and no `--spend-path` | exit 0; stdout contains `--spend-path <SPEND_PATH>`, `Mutually exclusive with --spend-path` and the usage line of section 2, and does not contain `--path` |
| R5 (d) | `compose_refusals_name_the_spend_path_flag` | (1) `--wrapper wsh --scheme simple-timelocked-inheritance,older=100u`; (2) `--wrapper wsh --scheme decaying-multisig,2of2,1of1,older1=100,older2=200,after=1893456000`; (3) `--wrapper wsh --path 2of3 --scheme plain-multisig,2of3` and the same with `--spend-path`; (4) `--wrapper wsh` | (1) exit 2, `` md: scheme simple-timelocked-inheritance older: `100u` is --path's `u` (older in 512-second units) spelling, which schemes cannot express -- use --path with `older=100u` instead ``; (2) exit 2, `` ... -- use --path with `after=1893456000t` instead ``; (3) exit 64, `error: the argument '--path <PATH>' cannot be used with '--scheme <SCHEME>'`; (4) exit 64, `  <--path <PATH>\|--scheme <SCHEME>>` | (1) exit 2, `` md: scheme simple-timelocked-inheritance older: `100u` is --spend-path's `u` (older in 512-second units) spelling, which schemes cannot express -- use --spend-path with `older=100u` instead ``; (2) exit 2, `` md: scheme decaying-multisig: after=1893456000 reads as a block height and is above the height band (1..=499999999); schemes cannot express a Unix time -- use --spend-path with `after=1893456000t` instead ``; (3) both exit 64, `error: the argument '--spend-path <SPEND_PATH>' cannot be used with '--scheme <SCHEME>'`; (4) exit 64, `  <--spend-path <SPEND_PATH>\|--scheme <SCHEME>>`; no stderr contains `--path` |
| R6 | `gui_schema_names_spend_path_for_compose` | `md gui-schema`, the `compose` subcommand's flag names | `['--wrapper', '--path', '--scheme', '--experimental', '--json', '--unspendable', '--md-only']` | `['--wrapper', '--spend-path', '--scheme', '--experimental', '--json', '--unspendable', '--md-only']` |

How each cell was measured (author, 2026-12-01): RED cells by `target/debug/md` built at c300c7fa
(`cargo build --locked -p md-cli --bin md`), run as the shell commands above. "Fixed" cells by a throwaway local probe
of D1-D4 on the same tree (built, run, then reverted with `git checkout`; not committed): R1 stdout above; R2 (i) and
(ii) `cmp`-identical; R3 both outputs above; R4 help printed with no `--path`; R5 all texts above; R6 list above.
R2 (iii)-(v) and every `=` form were not probed and are the builder's to measure.

## 5. Tests that change

- `crates/md-cli/tests/cli_compose_preset.rs:235`, `:248`, `:557`: the expected strings take `--spend-path's` and
  `use --spend-path with` (D3, D4).
- New `crates/md-cli/tests/cli_compose_spend_path_alias.rs` (rows R1-R6).
- Unchanged on purpose: the 18 md-cli test files that run `compose ... --path` (`grep -rln '"--path"'
  crates/md-cli/tests | xargs grep -l compose`); they now exercise the alias. `cli_compose_scheme_alias.rs:91-101`
  passes `--path` with `--preset` and asserts `'--scheme <SCHEME>'`, which the new conflict text still contains
  (probe R5 (3)).
- mnemonic-gui (with 3.2): `tests/part_b_forms.rs:69, 144, 149, 150, 158, 166, 425` `--path` -> `--spend-path`
  (`:158` asserts `--spend-path 2of3 --spend-path 1of1,older=100`; not `:83`, the `md descriptor` origin `--path`); `tests/persistence.rs:641` count 8 -> 9 and the
  comment `:619-625` gains `md compose --path` → `--spend-path`; new test `legacy_compose_path_rows_all_move_in_order`
  (a saved `md:compose` form with `--path`=`2of3` then `--path`=`1of1,older=100` loads as two `--spend-path` entries in
  that order).

## 6. Build order

1. RED commit: rows R1-R6 only. `cargo nextest run --locked --build-jobs 6 -j 6 -p md-cli --test
   cli_compose_spend_path_alias` fails R1-R6 for the reasons in section 4.
2. GREEN commit: D1-D7 and the three `cli_compose_preset.rs` expectations. The same run passes, then the gate.
3. Toolkit CLI-manual PR (3.3) opened beside the md PR. GUI PR (3.2) and GUI-manual PR (3.4) after the md release.

## 7. Gate

`build-gate.sh <worktree> origin/main --no-mutation` on the GREEN head (coordinator `scripts/build-gate.sh`, section
`[descriptor-mnemonic]`), captured once to a file. Not covered: the toolkit manual lint with T1-T4 (run in the toolkit
PR; this author did not run it), the GUI repo, and the WORDING_REVIEW rows for D3, D4 and the help line (direct-push
after merge).

## 8. Proposed FOLLOWUPS lines (not appended in this PR; direct-push after merge)

- `- [compose-spend-path-mirrors-owed] status=open grade=M kind=docs owner=none filed=2026-12-01 src=design/FIX_md_compose_spend_path.md#3 repo=md :: md compose --spend-path (md-8): the mnemonic-gui form still sends --path until its md repin (FIX section 3.2, with a persistence rename row), the toolkit CLI manual carries an unreleased marker to drop at its md repin (3.3), and the GUI manual moves with the GUI pin (3.4).`
- `- [ms-hashlock-compose-line-spend-path] status=open grade=N kind=ux owner=none filed=2026-12-01 src=descriptor-mnemonic/design/FIX_md_compose_spend_path.md#3.5 refs=compose-spend-path-mirrors-owed repo=ms :: crates/ms-cli/src/cmd/hashlock.rs:273 prints "md compose --path '...,<kind>=<digest>'" and crates/ms-cli/src/cmd/hashlock.rs:585 prints "for md compose: ... --path ..." (md's hidden alias since md-8); switch to --spend-path once the md release carrying it is the installer floor.`
- `- [me-compose-remedy-spend-path] status=open grade=N kind=ux owner=none filed=2026-12-01 src=descriptor-mnemonic/design/FIX_md_compose_spend_path.md#3.5 refs=compose-spend-path-mirrors-owed repo=engrave :: crates/me-cli/src/main.rs:4330 and demo/sh2 print md compose --path (md's hidden alias since md-8); switch to --spend-path once the md release carrying it is the installer floor.`

## 9. Review class

The md change is class A (holder-facing text: help, usage, two refusal texts, `gui-schema`) over C (md-cli
production code). Not B: no output, key, path or wire value changes; R2 pins byte-identical output for the old
spelling. `review-class.sh` (mr path lists) on this FIX-only diff reports D; the class above is by judgement, upward.

## 10. DECIDED (choices beyond the ruling)

1. Value name `SPEND_PATH` (help, usage, clap errors). Reason: `PATH` is the ambiguity the ruling removes.
2. The alias is plain clap `alias` (hidden) and prints no deprecation note. Reason: precedent `--preset` (CHANGELOG
   `md-cli [Unreleased]` 2026-11-26 entry) and row R2's byte-identity.
3. Both spellings may be mixed in one command; values keep command-line order (R3). Reason: clap's alias is the same
   argument; refusing a mix would add a refusal the ruling does not ask for.
4. The `--spend-path` help text is unchanged (it already says "One spend path"); only `--scheme`'s cross-reference
   changes (D2).
5. D3/D4 name `--spend-path` in their remedies. Reason: brief row (d) and the `--preset` precedent.
6. The clap field and ArgGroup id stay `paths`. Reason: not holder-visible; smallest diff.
7. Existing md tests keep `--path` (they now cover the alias); only the three pinned texts change.
8. ms, me and the engrave demo keep printing `--path` (filed). Reason: the alias keeps them valid against every md
   version, and changing them now would break against md 0.22.1, which the installers still ship.
9. CLI manual note wording (T2) names no version or date for the old spelling, and states it is not the origin
   `--path`. GUI manual anchor becomes `#md-compose-spend-path`, all four links updated.
10. GUI persistence gets a rename row (G6). Reason: precedent `--preset` row; without it a saved compose form loses its
    rows silently.
11. D7 writes the md-3 exception into the CLI-consistency row itself, so the md-3 implementer sees it where they work.
