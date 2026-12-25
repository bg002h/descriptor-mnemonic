# FIX_in_dash_stdin: `md` reads stdin on `--in -`, `--from-mk1-file -` and `--verify-against -` (§6j J1)

Small-fix track. Repo descriptor-mnemonic, branch `fix/in-dash-stdin-1208` from main `8e172e21`
(after md#97, the echo scrub; texts below are measured there). Crate `md-cli`
only. No new flag, verb or exit code; no wire change.
Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-08.

Sources that bind:
- Brian 2026-12-08 (coordinator `memory/in-dash-is-stdin-1208.md`): `-` is stdin for every input-file flag in
  every tool; a file literally named `-` is `./-`.
- mnemonic-engrave `design/SPEC_constellation_cli_uniformity.md` §6j **J1** at `54ec8838` (branch
  `design/me-stdio-6j-1208`), including its per-tool rulings for md: "a flag that takes a file or a literal tests
  `-` before anything else (`md --verify-against`, …); `-` is never "the same file" as an output (J8), so `md
  encode --in - --out -` runs". Deviation-table row 3 of coordinator `agent-reports/architect-stdio-contract-1208.md`
  §B ("md, decode, decompose, encode, `--in -`, rc 32").
- Input: coordinator `agent-reports/recon-in-dash-stdin-1208.md` (md rows, §2, FIX-md).

Scope boundary: J1 only. J2 (`md --from-mk1-file - --verify-against -` refused with exit 64; deviation row 10),
J3, J4, J6 (`--out -`) and J9 go to the later `design/FIX_stdio_contract.md`. §2 D5 says what a second stdin reader
does meanwhile.

Toolchain: `$HOME/.cargo/bin` first in PATH, the `rust-toolchain.toml` pin, `--locked`, `cargo nextest run`,
never `--release`.

**No STOP is open.**

## 1. The defect (measured at 8e172e21)

`--in` is read by `crate::no_echo::read_path` in `cmd/mod.rs:61` `read_md1_inputs` (decode, verify, inspect,
bytecode, repair), `cmd/mod.rs:86` `read_template_file` (encode) and `decompose/mod.rs:148` `read_descriptor_file`
(decompose); `--from-mk1-file` in `seat/mod.rs:252` `read_mk1_file` (descriptor, address). Each `-` exits 32 with
`md: the --in file: No such file or directory (os error 2)` / `md: the --from-mk1-file file: …` (R1-R9, R11, R13, R14).
`md descriptor --verify-against -` (`cmd/descriptor.rs:356` `resolve_verify_against`): `Path::new("-").is_file()`
is false, so `-` is decoded as a literal md1 string: exit 2, `md: --verify-against: no file exists at the path
given, so the value was read as a literal md1 string, which did not decode: …` (R10, R15). The positional `-` already reads
stdin on decode, verify, inspect, bytecode, repair and decompose.

## 2. The rule (decided here; every point is in a RED row)

D1. `--in -` (exactly `-`) on decode, verify, inspect, bytecode and repair reads stdin through
    `read_md1_strings` as the positional `-` does: same texts, same exits (R1-R5); empty stdin: `md: expected at
    least one md1 string (positional or via stdin with '-')`, exit 2 (R11). `--in` and positional strings stay
    clap-exclusive, so `--in - -` is refused by clap as today. Any other value, `./-` included, is a path (R12).
D2. `md decompose --in -` is `read_descriptor_stdin` (the positional `-`'s reader, `decompose/mod.rs:171`); same
    texts (R7, R13).
D3. `md encode --in -` reads the template from stdin with the file rules (trimmed; one template). It reads through
    `crate::no_echo::read_stdin()`, never `std::io::stdin()` directly, so a parse error that quotes the template is scrubbed (S-1). Empty or blank:
    `md: --in -: no BIP-388 template on stdin (it is empty or blank)`, exit 2 (R14; new text). A read failure is
    named `stdin read` as `read_md1_strings` names it.
D4. `--from-mk1-file -` (descriptor, address) reads stdin with the file's line rules (blank and `#` lines
    skipped, any other non-mk1 line refused) (R8, R9, R17), through `crate::no_echo::read_stdin()`.
    For `-`, every `read_mk1_file` text names `--from-mk1-file -` where a file names `the --from-mk1-file file`: a read failure
    `md: --from-mk1-file -: <error>` (exit 32), a bad line `md: seating refused: --from-mk1-file -: line <n> is not an mk1 string (it
    does not start with mk1). Blank lines and `#` comments are skipped; anything else is refused rather than ignored.` (exit 2);
    the empty-input
    text becomes, for `-` only, `md: seating refused: --from-mk1-file -: no mk1 strings on stdin.`
    (still `CliError::Seat`, exit 2) (R16).
D5. `--verify-against -` tests `-` before `is_file` and reads stdin through D1's reader (R10). A decode failure
    says `md: --verify-against -: read from stdin (`-` is stdin), but its content did not decode: <e>`, exit 2
    (R15; new text; the two existing branch texts are unchanged for every other value). Empty stdin: D1's empty
    text, exit 2. With `--from-mk1-file -` as well, stdin is read by whichever reads first and the other finds it
    empty and refuses with its own empty-input text (exit 2); no empty read becomes a value. J2 replaces that with
    the exit-64 refusal.
D6. Output-is-input checks (`refuse_output_names_input`, `cmd/mod.rs:312`): `InputName::path(flag, p)` with `p ==
    "-"` is `InputName::stdin()` (`Endpoint::Stdin`, label `standard input`), so `-` never matches an `--out FILE`
    by path (§6j J1/J8). `main.rs:1256-1260` tests `v == "-"` before `is_file` and pushes `InputName::stdin()`.
D7. Help: one sentence added to ten doc comments (§3.2).

## 3. Changes

### 3.1 Code

- `crates/md-cli/src/cmd/mod.rs` `read_md1_inputs`: `Some(p)` with `p == Path::new("-")` returns
  `read_md1_strings(&["-".to_string()])` (D1, D5).
- `crates/md-cli/src/cmd/mod.rs` `read_template_file`: `-` reads stdin (D3).
- `crates/md-cli/src/cmd/mod.rs` `InputName::path`: `-` -> `InputName::stdin()` (D6).
- `crates/md-cli/src/decompose/mod.rs` `read_descriptor_file`: `-` -> `read_descriptor_stdin()` (D2). The R7 doc
  comment at `:166` ("**R7 — `-` on the positional, `≡ --in /dev/stdin`.**") -> "**R7 — `-` on the positional or
  `--in -`, `≡ --in /dev/stdin`.**".
- `crates/md-cli/src/seat/mod.rs` `read_mk1_file`: `-` reads stdin (D4).
- `crates/md-cli/src/cmd/descriptor.rs` `resolve_verify_against`: a third branch for `arg == "-"`, tested first
  (D5); the doc comment's "`is_file` is checked once and the same boolean labels the eventual error" gains "(`-`
  is tested before it and labels its own error)".
- `crates/md-cli/src/main.rs:1256-1260`: D6.

### 3.2 Help text (`--help`; W1 = " `-` reads stdin; a file named `-` is `./-`.")

| where | old (exact) | new |
|---|---|---|
| `main.rs:216` (decode `--in`) | `/// re-ingests.` (once in main.rs) | `/// re-ingests. `-` reads stdin; a file named `-` is `./-`.` |
| `main.rs:229`, `:265`, `:278` (verify, inspect, bytecode `--in`; three identical lines) | `/// Read md1 strings from FILE, one per line (SPEC §6b).` | `/// Read md1 strings from FILE, one per line (SPEC §6b). `-` reads stdin; a file named `-` is `./-`.` |
| `cmd/repair.rs:55` | `/// re-ingests.` | `/// re-ingests. `-` reads stdin; a file named `-` is `./-`.` |
| `main.rs:119` (encode `--in`) | `/// The file holds one template; surrounding whitespace is trimmed.` | `/// The file holds one template; surrounding whitespace is trimmed. `-` reads stdin; a file named `-` is `./-`.` |
| `main.rs:517`, `:777` (descriptor, address `--from-mk1-file`; two identical lines) | `/// than ignored. Combines with --from-mk1.` | `/// than ignored. Combines with --from-mk1. `-` reads stdin; a file named `-` is `./-`.` |
| `main.rs:613` (`--verify-against`) | `/// and why.` (once in main.rs; it ends the first paragraph) | `/// and why. `-` reads stdin; a file named `-` is `./-`.` |
| `main.rs:867` (decompose `--in`) | `/// guidance, not a parse error.` | `/// guidance, not a parse error. `-` reads stdin; a file named `-` is `./-`.` |

`md gui-schema` carries no help text (measured: 0 matches), so the mnemonic-gui md mirror is unchanged; no flag
is added or renamed (md `CLAUDE.md`'s GUI-mirror rule is for flag changes).

### 3.3 Spec delta (`design/SPEC_mdcli_mini.md`)

- R3, old (matches once) "`--verify-against` is admissible on every `md descriptor`
  input mode that composes a descriptor." -> new "`--verify-against` is admissible on every `md descriptor`
  input mode that composes a descriptor. `--verify-against -` reads the md1 strings from stdin; `-` is tested
  before the file test, so a file named `-` is `./-` (§6j J1)."
- R7, old (matches once) "The positional accepts `-`
  (≡ `--in /dev/stdin`)," -> new "The positional accepts `-`, and so does `--in`
  (≡ `--in /dev/stdin`; §6j J1),".

### 3.4 CHANGELOG (`CHANGELOG.md`, `## md-cli [Unreleased]`, `### Fixed`)

"- **`-` reads stdin on every input-file flag** (§6j J1): `--in -` on decode, verify, inspect, bytecode, repair,
encode and decompose, `--from-mk1-file -` on descriptor and address, and `md descriptor --verify-against -`. They
used to open a file named `-` (exit 32), or read `-` as a literal md1 string. A file named `-` is `./-`."

## 4. Holder-visible changes

| command | today | after |
|---|---|---|
| `md {decode,verify,inspect,bytecode,repair,decompose} --in -` | exit 32, `md: the --in file: No such file or directory (os error 2)` | as the positional `-` |
| `md encode --in -` | exit 32 | reads the template from stdin; empty: new D3 text, exit 2 |
| `md {descriptor,address} --from-mk1-file -` | exit 32 | reads the cards from stdin; empty: `md: seating refused: --from-mk1-file -: no mk1 strings on stdin.`, exit 2 |
| `md descriptor --verify-against -` | exit 2, "read as a literal md1 string" | reads stdin; decode failure: new D5 text, exit 2 |
| `--help` (ten help sites) | §3.2 old | §3.2 new |

## 5. RED rows

Run under `bash -c` in a fresh empty directory with the base binaries (`cargo build --locked --bins` at 8e172e21)
first on PATH (runner: coordinator-side `/scratch/cache/fix-in-dash-1208/run-rows.sh`; rows: the committed
`design/FIX_in_dash_stdin.rows.tsv`, exact bytes). Fixtures, all public: md1 `md1yqpqqxqq8xtwhw4xwn4qh`
(`md encode 'wpkh(@0/<0;1>/*)' --group-size 0`); template `wpkh(@0/<0;1>/*)`; a descriptor over the BIP-32 test
vector 1 master xpub; two mk1 lines minted by `mk encode --xpub <BIP-39 all-zero phrase's m/84'/0'/0' xpub>
--origin-fingerprint 73c5da0a --origin-path "m/84'/0'/0'" --from-md1 md1yqpqqxqq8xtwhw4xwn4qh` (address 0 is
`bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu`, the BIP-84 test vector). An `O` row is today's positional or file
form; its R row equals it after the fix (stdout, stderr, exit).

| row | command | RED (today) | GREEN |
|---|---|---|---|
| R1 | `printf '%s\n' <md1> \| md decode --in -` | exit 32 | = O1 |
| R2 | `… \| md inspect --in -` | exit 32 | = O2 |
| R3 | `… \| md bytecode --in -` | exit 32 | = O3 |
| R4 | `… \| md repair --in -` | exit 32 | = O4 |
| R5 | `… \| md verify --template '<t>' --in -` | exit 32 | = O5 (`OK`) |
| R6 | `printf '%s\n' '<t>' \| md encode --in - --group-size 0` | exit 32 | = O6 (`--in t.txt`; stdout the md1) |
| R7 | `printf '%s\n' '<descriptor>' \| md decompose --in -` | exit 32 | = O7 |
| R8 | `printf '%s\n' <mk1> <mk1> \| md descriptor <md1> --from-mk1-file -` | exit 32 | = O8 (`--from-mk1-file c.txt`) |
| R9 | `… \| md address <md1> --from-mk1-file -` | exit 32 | = O9 |
| R10 | `… md descriptor <md1> --from-mk1-file c.txt --verify-against -` (md1 on stdin) | exit 2, literal-md1 text | = O10 (exit 1, `md: --verify-against: NOT spend-equal — the VALUES half differs. …`) |
| R11 | `md decode --in - < /dev/null` | exit 32 | = O11 (exit 2) |
| R12 | `… > ./-; md decode --in ./-` | exit 0 (pin) | unchanged |
| R13 | `md decompose --in - < /dev/null` | exit 32 | = O13 (exit 2, `md: -: no descriptor on stdin …`) |
| R14 | `md encode --in - < /dev/null` | exit 32 | exit 2, `md: --in -: no BIP-388 template on stdin (it is empty or blank)` |
| R15 | `printf 'zz\n' \| md descriptor <md1> --from-mk1-file c.txt --verify-against -` | exit 2, literal-md1 text | exit 2, `md: --verify-against -: read from stdin (`-` is stdin), but its content did not decode: codex32 decode error: string does not start with HRP md1` |
| R16 | `md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file - < /dev/null` | exit 32, `md: the --from-mk1-file file: No such file or directory (os error 2)` | exit 2, `md: seating refused: --from-mk1-file -: no mk1 strings on stdin.` |
| R17 | `printf 'zz\n' \| md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file -` | exit 32 | exit 2, `md: seating refused: --from-mk1-file -: line 1 is not an mk1 string (it does not start with mk1). Blank lines and `#` comments are skipped; anything else is refused rather than ignored.` |
| R18 | `printf '%s\n' 'wsh(and_v(v:pk(@0/<0;1>/*),abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about(@1/<0;1>/*)))' \| md encode --in - 2>&1 \| grep -c 'abandon about'` | prints 0 (exit 32 path) | prints 0 (scrubbed: `unrecognized name '(not echoed)'`) |

RED rows run: 18 R rows plus 13 O rows (31), as printed, on 8e172e21. Output in the appendix (the four
`coordinators for this descriptor` advisory lines of O8/O10 are in it).

## 6. Tests

New file `crates/md-cli/tests/in_dash_stdin.rs`, one test per row, named exactly: `in_dash_r1_decode_reads_stdin`,
`in_dash_r2_inspect_reads_stdin`, `in_dash_r3_bytecode_reads_stdin`, `in_dash_r4_repair_reads_stdin`,
`in_dash_r5_verify_reads_stdin`, `in_dash_r6_encode_reads_template_from_stdin`,
`in_dash_r7_decompose_reads_stdin`, `in_dash_r8_descriptor_from_mk1_file_reads_stdin`,
`in_dash_r9_address_from_mk1_file_reads_stdin`, `in_dash_r10_verify_against_reads_stdin`,
`in_dash_r11_empty_stdin_text`, `in_dash_r12_dot_slash_dash_is_a_file`, `in_dash_r13_decompose_empty_stdin_text`,
`in_dash_r14_encode_empty_stdin_text`, `in_dash_r15_verify_against_stdin_decode_failure_text`, `in_dash_r16_from_mk1_file_empty_stdin_text`, `in_dash_r17_from_mk1_file_stdin_bad_line_text`, `in_dash_r18_encode_stdin_parse_error_is_scrubbed`. Plus
a unit test in a new module at the end of `crates/md-cli/src/cmd/mod.rs` (md-cli has no lib target, so `tests/` cannot reach it):
`#[cfg(test)] mod in_dash_tests { use super::InputName; #[test] fn in_dash_d6_dash_input_is_stdin_endpoint() { let i =
InputName::path("--in", std::path::Path::new("-")); assert!(matches!(i.endpoint, mnemonic_io_lib::write::Endpoint::Stdin));
assert_eq!(i.label, "standard input"); let f = InputName::path("--in", std::path::Path::new("./-")); assert!(matches!(f.endpoint,
mnemonic_io_lib::write::Endpoint::Path(_))); } }`.
Tests that change: none found pinning `-` as a path or as a literal (`grep -rn '"--verify-against", "-"\|"--in",
"-"\|"--from-mk1-file", "-"' crates/md-cli/tests`: 0 lines).

## 7. Manual lockstep

`docs/manual/src/40-cli-reference/42-md.md` belongs to the toolkit FIX doc (mnemonic-toolkit
`design/FIX_in_dash_stdin.md` §M-md).

## 8. Records

WORDING_REVIEW (to log): W1 the shared help sentence; W3 `--in -: no BIP-388 template on stdin (it is empty or
blank)`; W4 `seating refused: --from-mk1-file -: no mk1 strings on stdin.`; W5 `--verify-against -: read from stdin (`-` is stdin),
but its content did not decode: <e>`.

FOLLOWUPS: none new.

SECRET: one, md-in-dash-d3-stdin-no-echo (graded I, S-1): D3 and D4 read stdin through `crate::no_echo::read_stdin()`; a raw
stdin read would echo a 12-word phrase pasted into a template, which md#97 scrubs on the file path. Closed by D3, D4 and R18.
Otherwise none (md1, mk1 and descriptors here are public; every `-` failed closed).

## 9. Gate

The repo's full CI on the GREEN head (fmt, clippy, nextest `--locked`, the three-OS matrix, docs and mutation
jobs), plus the 18 rows re-run on the GREEN binary.

## Appendix: RED run at 8e172e21 (verbatim runner output; each stream capped at 12 lines)

```
### R1
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | md decode --in -
exit=32
--- stdout
--- stderr
md: the --in file: No such file or directory (os error 2)
### O1
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | md decode -
exit=0
--- stdout
wpkh(@0/<0;1>/*)
--- stderr
note: key origins carried by this card (not shown in the template):
  @0: m
note: stdout is a keyless descriptor template (no keys)
### R2
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | md inspect --in -
exit=32
--- stdout
--- stderr
md: the --in file: No such file or directory (os error 2)
### O2
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | md inspect -
exit=0
--- stdout
template: wpkh(@0/<0;1>/*)
n: 1
wallet-policy-mode: false
md1-encoding-id: 6386e83f114dc65da7afe37052228760
wallet-descriptor-template-id: 45775d4d6561625de6efadaad70a1e9b
origins:
  @0: m
wallet-policy-id: 3ace1082550f64756b7ad166c0787cb2
wallet-policy-id-fingerprint: 0x3ace1082
--- stderr
note: stdout is a keyless descriptor template (no keys)
### R3
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | md bytecode --in -
exit=32
--- stdout
--- stderr
md: the --in file: No such file or directory (os error 2)
### O3
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | md bytecode -
exit=0
--- stdout
payload-bits: 36
payload-bytes: 5
hex: 2002001800
--- stderr
note: stdout is a keyless descriptor template (no keys)
### R4
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | md repair --in -
exit=32
--- stdout
--- stderr
md: the --in file: No such file or directory (os error 2)
note: `md repair` is deprecated and will be removed in a later release; use `mnemonic repair`, which takes the same md1 strings and exits the same way.
### O4
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | md repair -
exit=0
--- stdout
md1yqpqqxqq8xtwhw4xwn4qh
--- stderr
note: stdout is a keyless descriptor template (no keys)
note: `md repair` is deprecated and will be removed in a later release; use `mnemonic repair`, which takes the same md1 strings and exits the same way.
### R5
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | md verify --template 'wpkh(@0/<0;1>/*)' --in -
exit=32
--- stdout
--- stderr
md: the --in file: No such file or directory (os error 2)
### O5
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | md verify --template 'wpkh(@0/<0;1>/*)' -
exit=0
--- stdout
OK
--- stderr
### R6
$ printf '%s\n' 'wpkh(@0/<0;1>/*)' | md encode --in - --group-size 0
exit=32
--- stdout
--- stderr
md: the --in file: No such file or directory (os error 2)
### O6
$ printf '%s\n' 'wpkh(@0/<0;1>/*)' > t.txt; md encode --in t.txt --group-size 0
exit=0
--- stdout
md1yqpqqxqq8xtwhw4xwn4qh
--- stderr
note: stdout is a keyless descriptor template (no keys)
### R7
$ printf '%s\n' 'wpkh(xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8/<0;1>/*)' | md decompose --in -
exit=32
--- stdout
--- stderr
md: the --in file: No such file or directory (os error 2)
### O7
$ printf '%s\n' 'wpkh(xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8/<0;1>/*)' | md decompose -
exit=0
--- stdout
# template — `md encode <TEMPLATE>` / `md descriptor --template`
wpkh(@0/<0;1>/*)
# keys — BIP-380 origin notation, one record per line (`mk encode --keys`)
# @0 states no origin — NOT mk-mintable; `mk encode --keys` refuses this record.
xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8
# fingerprints — per-slot flags for `md encode` / `md descriptor`
--- stderr
note: 1 key(s) state NO origin in this descriptor — @0 (xpub661MyMwAqRbc…). They are emitted as bare key lines and are EXCLUDED from the mk-mintable set: an mk1 card binds a key to the origin it was derived at by design, and `mk encode --keys` refuses a record that is not `[fingerprint/path]xpub`. The template and descriptor emissions are unaffected; `--emit commands` refuses.
### R8
$ printf '%s\n' mk1qpqns3pqqsq52a6af4eutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qkeqmdaqv4gxj2wu mk1qpqns3pp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nvzwz8qpqu9p8uylelrd5 | md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file -
exit=32
--- stdout
--- stderr
md: the --from-mk1-file file: No such file or directory (os error 2)
### O8
$ printf '%s\n' mk1qpqns3pqqsq52a6af4eutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qkeqmdaqv4gxj2wu mk1qpqns3pp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nvzwz8qpqu9p8uylelrd5 > c.txt; md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt
exit=0
--- stdout
wpkh([73c5da0a/84'/0'/0']xpub6BemYiVNp19ZzsXfZEitq3w1XJmqRCJcSbxPVjjkZEbmdd445fc9CJ9qiRzFf5MLa3KsF6tb8rWoVUfQW489vNiYJUAYvfiaDBP3Tq1adUC/<0;1>/*)#j8a2anzg
--- stderr
note: coordinators for this descriptor, multipath form (verified versions only; newer: unmeasured):
  Liana 8.0-15.0: refuses (legacy wrapper)
  Nunchuk 2.1.1: unproven (not measured for this policy)
  Bitcoin Core 24.2-28.4: refuses (the <0;1> multipath spelling (use --chain 0 and --chain 1))
  Bitcoin Core 29.4-31.1: unproven (not measured for this policy)
note: composed wallet id 1c0170fe · policy shape id 45775d4d
note: 1 card(s) SHAPE-CONFIRMED — stub matches this policy's shape, not this composed wallet; a card minted for a different wallet of the same shape would look identical here: 04e11
note: address 0 (chain 0, index 0) is bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu — compare against your wallet software before trusting.
note: stdout is watch-only — public keys only, cannot spend
### R9
$ printf '%s\n' mk1qpqns3pqqsq52a6af4eutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qkeqmdaqv4gxj2wu mk1qpqns3pp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nvzwz8qpqu9p8uylelrd5 | md address md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file -
exit=32
--- stdout
--- stderr
md: the --from-mk1-file file: No such file or directory (os error 2)
### O9
$ printf '%s\n' mk1qpqns3pqqsq52a6af4eutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qkeqmdaqv4gxj2wu mk1qpqns3pp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nvzwz8qpqu9p8uylelrd5 > c.txt; md address md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt
exit=0
--- stdout
bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu
--- stderr
note: network mainnet (--network, default mainnet): an md1 card does not record its network
note: composed wallet id 1c0170fe · policy shape id 45775d4d
note: 1 card(s) SHAPE-CONFIRMED — stub matches this policy's shape, not this composed wallet; a card minted for a different wallet of the same shape would look identical here: 04e11
note: address 0 (chain 0, index 0) is bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu — compare against your wallet software before trusting.
note: stdout is watch-only — public keys only, cannot spend
### R10
$ printf '%s\n' mk1qpqns3pqqsq52a6af4eutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qkeqmdaqv4gxj2wu mk1qpqns3pp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nvzwz8qpqu9p8uylelrd5 > c.txt; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt --verify-against -
exit=2
--- stdout
--- stderr
md: --verify-against: no file exists at the path given, so the value was read as a literal md1 string, which did not decode: codex32 decode error: string does not start with HRP md1
### O10
$ printf '%s\n' mk1qpqns3pqqsq52a6af4eutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qkeqmdaqv4gxj2wu mk1qpqns3pp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nvzwz8qpqu9p8uylelrd5 > c.txt; md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt --verify-against md1yqpqqxqq8xtwhw4xwn4qh
exit=1
--- stdout
wpkh([73c5da0a/84'/0'/0']xpub6BemYiVNp19ZzsXfZEitq3w1XJmqRCJcSbxPVjjkZEbmdd445fc9CJ9qiRzFf5MLa3KsF6tb8rWoVUfQW489vNiYJUAYvfiaDBP3Tq1adUC/<0;1>/*)#j8a2anzg
--- stderr
md: --verify-against: NOT spend-equal — the VALUES half differs. Origin metadata (fingerprints, key origins, path declaration) is excluded from this comparison: it is seating/signing guidance, not script content.
note: coordinators for this descriptor, multipath form (verified versions only; newer: unmeasured):
  Liana 8.0-15.0: refuses (legacy wrapper)
  Nunchuk 2.1.1: unproven (not measured for this policy)
  Bitcoin Core 24.2-28.4: refuses (the <0;1> multipath spelling (use --chain 0 and --chain 1))
  Bitcoin Core 29.4-31.1: unproven (not measured for this policy)
note: composed wallet id 1c0170fe · policy shape id 45775d4d
note: 1 card(s) SHAPE-CONFIRMED — stub matches this policy's shape, not this composed wallet; a card minted for a different wallet of the same shape would look identical here: 04e11
note: address 0 (chain 0, index 0) is bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu — compare against your wallet software before trusting.
note: stdout is watch-only — public keys only, cannot spend
### R11
$ md decode --in - < /dev/null
exit=32
--- stdout
--- stderr
md: the --in file: No such file or directory (os error 2)
### O11
$ md decode - < /dev/null
exit=2
--- stdout
--- stderr
md: expected at least one md1 string (positional or via stdin with '-')
### R12
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > ./-; md decode --in ./-
exit=0
--- stdout
wpkh(@0/<0;1>/*)
--- stderr
note: key origins carried by this card (not shown in the template):
  @0: m
note: stdout is a keyless descriptor template (no keys)
### R13
$ md decompose --in - < /dev/null
exit=32
--- stdout
--- stderr
md: the --in file: No such file or directory (os error 2)
### O13
$ md decompose - < /dev/null
exit=2
--- stdout
--- stderr
md: -: no descriptor on stdin (it is empty, blank, or all comments). An EMPTY stream is what a FAILED upstream command leaves behind — check the command that wrote it.
### R14
$ md encode --in - < /dev/null
exit=32
--- stdout
--- stderr
md: the --in file: No such file or directory (os error 2)
### R15
$ printf '%s\n' mk1qpqns3pqqsq52a6af4eutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qkeqmdaqv4gxj2wu mk1qpqns3pp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nvzwz8qpqu9p8uylelrd5 > c.txt; printf 'zz\n' | md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt --verify-against -
exit=2
--- stdout
--- stderr
md: --verify-against: no file exists at the path given, so the value was read as a literal md1 string, which did not decode: codex32 decode error: string does not start with HRP md1
### O15
$ printf '%s\n' mk1qpqns3pqqsq52a6af4eutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qkeqmdaqv4gxj2wu mk1qpqns3pp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nvzwz8qpqu9p8uylelrd5 > c.txt; md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt --verify-against zz
exit=2
--- stdout
--- stderr
md: --verify-against: no file exists at the path given, so the value was read as a literal md1 string, which did not decode: codex32 decode error: string does not start with HRP md1
### R16
$ md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file - < /dev/null
exit=32
--- stdout
--- stderr
md: the --from-mk1-file file: No such file or directory (os error 2)
### R17
$ printf 'zz\n' | md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file -
exit=32
--- stdout
--- stderr
md: the --from-mk1-file file: No such file or directory (os error 2)
### R18
$ printf '%s\n' 'wsh(and_v(v:pk(@0/<0;1>/*),abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about(@1/<0;1>/*)))' | md encode --in - 2>&1 | grep -c 'abandon about'
exit=1
--- stdout
0
--- stderr
```
