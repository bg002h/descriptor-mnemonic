# FIX_stdio_contract: md stdio contract (§6j J2, J3, J4, J6, J8)

Small-fix track. Repo descriptor-mnemonic, branch `fix/stdio-contract-md-1209` from main `25cb1b74` (md-cli 0.23.0,
after md#97 and md#98). Crate `md-cli`. No new flag, verb or exit code; no wire change; no codec change.
Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-09.

Sources that bind:
- mnemonic-engrave `design/SPEC_constellation_cli_uniformity.md` §6j (the script contract, `### 6j` at line 1444)
  at master `79bda83a` (the §6j text last changed at `506fdbdb`), and §6h for path quoting. Rules used: J2, J3,
  J4, J6, J8. The reference for §6h quoting is me's `shell_word` (`crates/me-cli/src/main.rs:2104` at `79bda83a`).
- Coordinator `agent-reports/architect-stdio-contract-1208.md` §D item 3 (md) and its §B rows 10, 14, 21, 28,
  35, 37, 42; its §C item 3 (md): "The encode same-file check must not match `-` (stdin is never "the same file"
  as `--out`)".
- Precedents (same contract): mnemonic-secret `design/FIX_stdio_contract.md` (ms#72) and mnemonic-engrave
  `design/FIX_stdio_contract.md`; their structure and rows runner are followed here.

**Scope.** J2 two `-` (architect row 10); J6 `--out -` (row 28); J4 BOM (row 21); J3 terminal hint (row 14);
J8 in==out and the replace notice (row 35) for md's two file writers (`md encode --out`, `md descriptor --emit md1
--out`). **Dropped, already fixed on main** (measured on `25cb1b74`; output in §1): row 37 (J9 path printing) and
row 42 (the `md decompose` echo), both closed by md#97 (`8462208a`). **Out of scope:** anything that needs
`--passphrase-exact` or a passphrase-ask remedy (md reads no passphrase; J4's passphrase clauses and J12 do not
reach md); J10 (no row names md); J4's joined-lines notice (row 26 names ms only; md's record readers take one
record per line and `encode`/`decompose` do not join lines, so the notice's "(its lines are joined)" would be
false here; see the FOLLOWUPS line `md-encode-stdin-multiline-unnamed`); `gen-man --out DIR` and `vectors --out
DIR` (J6 and J8 name `--out FILE`; R54 pins `gen-man`).

**Ruling (Brian, 2026-12-09, verbatim):** "A user must be able to see a seed they type anywhere and everywhere.
Otherwise they will make a mistake." md reads no seed, but the rule holds for every typed input here: no md read
turns echo off, and this fix adds no discard on any read (R28 pins that a typed md1 is shown).

## 1. The defect (measured at 25cb1b74)

Rows refer to §5; full output in the appendix.

- **J2.** `md decode - - < m.txt` exits 0 and reads stdin once, silently dropping the second `-`; so do `verify`,
  `inspect`, `bytecode` and `repair` (R1-R5). With a literal first, `md decode "$M" - -` fails at 2 with `md:
  codec error: wire-format version mismatch: got 2; accepted versions: 4, 8` (R6: the second `-` adds nothing; the
  md1 from argv and the same md1 from stdin are taken as one two-string set). `md descriptor <md1> --from-mk1-file - --verify-against - < c.txt` exits 2 `md: expected
  at least one md1 string (positional or via stdin with '-')` after the mk1 read has emptied stdin (R7).
  `md decompose - -` exits 2 "decompose takes ONE descriptor and 2 were supplied" (R8).
- **J3.** Every stdin read at a terminal waits with no line: `md decode -`, `md inspect --in -`, `md decompose
  -`, `md encode --in -`, `md descriptor --from-mk1-file -`, `md descriptor --verify-against -` (R20-R26: 0).
- **J4.** One leading UTF-8 BOM fails every text reader at 2: md1 on stdin and in `--in` (R30, R31: `md: codec
  error: codex32 decode error: string does not start with HRP md1`), the template (R32, R33: `invalid character
  '﻿' (position 0)`), the descriptor (R34, R35), the mk1 file and stdin (R36, R37: `line 1 is not an mk1
  string`), and `--verify-against -` (R38: "did not decode"). CRLF and blank lines already work (R40).
- **J6.** `--out -` writes a 0600 file named `-` on `md encode` (R50, with `--json` R51, with `--in -` R53) and
  `md descriptor --emit md1` (R52); stdout is empty.
- **J8.** Replacing an existing `--out` file prints nothing (R60, R61, R63-R68). `md encode --in - --out t.txt <
  t.txt` is refused, exit 8, `md: the --out file is the same file as standard input (…)` (R70), where §6j J8 says
  `-` is never the same file as an output. The in==out refusals already hold (R69, R73).

Re-measured and dropped (ruling 1 of the brief):
- Row 37: `md decode --in /nonexistent` exits 32 with `md: the --in file: No such file or directory (os error 2)`;
  `md decode --in /nonexistent 2>&1 | grep -c /nonexistent` prints 0. The same form holds for `encode`,
  `decompose` and `verify --in`, `--from-mk1-file` (`descriptor`, `address`) and `encode --out`.
- Row 42: with `p.txt` holding the BIP-39 phrase `abandon` x11 `about`, `md decompose --in p.txt` exits 2 with
  `md: decompose: this is not a descriptor md can parse: unrecognized name '(not echoed)'. …`; `md decompose --in
  p.txt 2>&1 | grep -c abandon` prints 0.
- Secret rows (the printed tests are the rows of `design/SPEC_md_echo/red.sh`): `bash design/SPEC_md_echo/red.sh
  target/debug/md <dir>` on `25cb1b74` prints output identical to `design/SPEC_md_echo/expected.txt` (empty
  diff). `md-clap-error-argv-echo-class` (rows a1-a7: every argv token is `(not echoed)`, e.g. a1 exit 64 `error:
  unrecognized subcommand at position 1 (not echoed)`), `specmdecho-i1-md1-glued-kept` (a9) and
  `specmdecho-i2-xpub-glued-kept` (a10) (both exit 2 `md: template parse error: miniscript parse failed:
  unrecognized name '(not echoed)'`) are closed on main.

## 2. The rule (decided here; every point is in a RED row)

`<J2>` below is `md: <A> and <B> both read stdin, and stdin can be read once. Give `-` to one of them and a file
to the other.`, the §6j J2 text with `<tool>` = `md`. It is used only for the `--from-mk1-file` / `--verify-against`
pair (D3), where both places take a file.

`<J2p>` is ``md: <A> and <B> both read stdin, and stdin can be read once. Give `-` once.`` It is used for md's
positional pairs (D1, D2). Coordinator ruling (2026-12-09; wording provisional, W1): an md positional is an md1
string or a descriptor, never a file name, and `--in FILE` conflicts with the positionals in clap, so §6j J2's
remedy "Give `-` to one of them and a file to the other." cannot be followed there (measured at 25cb1b74:
`md decode - m.txt < m.txt` exits 2, `m.txt` is taken as an md1 string; `md decode --in m.txt -` exits 64 with
clap's conflict). The remedy `md decode - < m.txt` exits 0 (R12).

### J2 two `-`

D1. In the md1 readers (`decode`, `verify`, `inspect`, `bytecode`, `repair`), when two or more of the positional
    values are exactly `-`, md refuses with exit 64 (USAGE) and `<J2p>` on stderr, nothing on stdout, before
    anything is read (R1-R5). <A> and <B> name the first two `-` by their place among the positional values:
    `the first positional`, `the second positional`, … (R1: `md: the first positional and the second positional
    both read stdin, …`; R6: `md decode "$M" - -` gives `the second positional and the third positional`). The
    ordinal words are `first` to `tenth`, then the numeral with its English suffix (`11th`, `12th`, `13th`,
    `21st`, `22nd`, `23rd`, `101st`, `111th`). A single `-` reads stdin as today (R9); that is the remedy the text names (R12). Narrowing
    of §6j J1 (W6): `md decode --in - -` (and `verify`, `inspect`, `bytecode`; `repair` and `decompose` name `[MD1_STRINGS]...` and `[DESCRIPTORS]...`) keeps clap's exit-64 text `error: the argument '--in
    <FILE>' cannot be used with '[STRINGS]...'`, not `<J2p>`, because clap's conflict between `--in` and a
    positional comes first, as for any `--in X` with a positional; exit and timing (before any read) match J2,
    the text does not. No code change (R13, pin).
D2. `md decompose` with two or more positional values exactly `-` is refused the same way (R8: `the first
    positional and the second positional`). `md decompose D -` (one `-` beside a descriptor) is unchanged.
D3. `md descriptor --from-mk1-file - --verify-against -` is refused with `md: --from-mk1-file and --verify-against
    both read stdin, …` and exit 64, before any read (R7). `--verify-against -` alone, with the mk1 cards in a file,
    reads stdin as today (R10). (`md address` has no `--verify-against`; `md descriptor`'s and `md address`'s
    positional `-` is not a stdin reader today, see the FOLLOWUPS line `md-descriptor-dash-positional-101`.)
D4. Order: the same-file guard (`refuse_output_names_input`) runs first, as today, then the J2 check, then any
    read. So `md decode - - < m.txt >> m.txt` keeps today's X2 refusal, exit 8, and `m.txt` is unchanged (R11).
D5. The text is printed through `main`'s error path (`md: ` + `no_echo::shown`), like every `CliError::Usage`.
    It holds only flag names, ordinals and `-`.

### J3 terminal hint

D6. A read of stdin whose stdin is a terminal first prints one stderr line, then reads (no refusal, exit
    unchanged): `md: reading <what> from stdin — end with Ctrl-D. (Or give it with <flag> FILE.)`:

    | read | <what> | <flag> | rows |
    |---|---|---|---|
    | md1 strings: `decode`, `verify`, `inspect`, `bytecode`, `repair` (positional `-` or `--in -`) | `the md1 strings, one per line,` | `--in` | R20, R21, R22 |
    | `md descriptor --verify-against -` | `the md1 strings, one per line,` | `--verify-against` | R26 |
    | `--from-mk1-file -` (`descriptor`, `address`) | `the mk1 strings, one per line,` | `--from-mk1-file` | R25 |
    | `md encode --in -` | `the BIP-388 template` | `--in` | R24 |
    | `md decompose -` and `--in -` | `the descriptor` | `--in` | R23 |

    Every md stdin read has a file flag, so no line ends after `Ctrl-D.`. The line is printed directly on stderr,
    not through `shown` (it holds no input). Off a terminal nothing is printed (R27). What is typed is shown: the
    terminal is not touched (R28, the brief's ruling 3). A J2 refusal comes before any hint (R29: the one line is
    `<J2p>`).
D7. Where: `no_echo::read_stdin` takes the <what> and the <flag> and prints the line when
    `std::io::stdin().is_terminal()`, before its read; every stdin read already goes through it (the source scan
    `every_file_and_stdin_read_goes_through_no_echo` keeps `io::stdin()` inside `no_echo.rs`).
    `cmd::read_md1_strings` gains the <flag> parameter (`--in` from `read_md1_inputs`, `--verify-against` from
    `descriptor::resolve_verify_against`).

### J4 BOM

D8. `no_echo::read_path` and `no_echo::read_stdin` remove one leading U+FEFF from the text they read, before they
    remember it for `shown` and return it. The BOM is removed in place on the read buffer (for example
    `String::drain(..3)` or `replace_range`), so no second copy of the text is made (as ms's D8; the text may be a
    phrase given by mistake, and md has no zeroizing buffer). So every file and stdin reader accepts a BOM-led input and prints
    exactly what the same input without the BOM prints (R30 = O30, …, R37 = O37; R38's first stderr line = O38's).
    A second BOM is kept and fails as today (R39). A BOM in an argument is not removed (R41: exit 2, as today).
    CRLF and blank lines are unchanged (R40). No notice is printed for a removed BOM.

### J6 `--out -`

D9. On `md encode` and `md descriptor`, an `--out` whose value is exactly the one byte `-` is "no `--out`": the
    dispatch maps it to `None` before the same-file guard, so stdout, every stderr line and the exit code are
    those of the same command without `--out` (R50 = O50, R52 = O52, R53 = O53), and no file is written.
D10. `md encode --json --out -` is refused with exit 64 (USAGE) and `md: --out - and --json both write to stdout;
    give --out FILE, or leave out --out.` on stderr, nothing on stdout, no file, before anything is read (R51).
    (`md descriptor --emit` already conflicts with `--json` in clap.) It is checked first in the encode arm.
D11. `./-` is the file named `-` (R55, pin). `md descriptor --out -` without `--emit` keeps clap's 64 (R56, pin).
    `gen-man --out -` keeps writing a directory named `-` (R54, pin: DIR, not FILE).

### J8 same file, replace notice

D12. `-` is never the same file as an `--out` path: in `refuse_output_names_input`'s X1 check (`--out`), the
    path-identity comparison (`same_file(Endpoint::Path(out), …)`) leaves out every `Endpoint::Stdin` input. So
    `md encode --in - --out t.txt < t.txt` reads the template, replaces `t.txt` with the card, prints D13's line and
    exits 0 (R70). This reverses today's exit-8 refusal for that command, as §6j J8 ("`-` is never the same file
    as an output") and the architect's §C item 3 rule. Kept: the stream-alias branch (an `--out` that names a
    standard stream, `/dev/stdin` or `/dev/fd/0`, against stdin) still refuses with exit 8 and today's text (R74,
    pin); X2 (a redirected stdout that is stdin's file) is unchanged; a path-named input that is the `--out` file
    still refuses (R69, R73, pins). The same holds for a path that names stdin: `--in /dev/stdin` is
    `Endpoint::Path`, compared as today, so `md encode --in /dev/stdin --out t.txt < t.txt` keeps exit 8 (`the --in
    file`) while `--in -` replaces `t.txt` (R76, pin). This is a logged narrowing (W10): SPEC_mdcli_mini.md calls `-`
    "≡ `--in /dev/stdin`", and for the same-file check the two now differ; the mechanism decides it.
D13. Replace notice. When the `--out` path names an existing regular file before the write
    (`std::fs::metadata(path)` is a file, so a symlink to a regular file counts; checked only when the path is not
    a stream alias, that is `stdio_alias_of(path)` is `None`, the test `write_private` uses, so a regular file under
    `/dev/shm` or `/proc/self/cwd` is replaced and noticed like any other: R75) and `write_private` succeeds, `cmd::write_artifact` prints one stderr
    line right after the write, before every line printed after that point: `md: replaced <path>`, exit
    unchanged. <path> is the path as given, quoted as §6h quotes a path (a new `shell_word` in md-cli, the same
    rule as me's): a path that is not UTF-8 or holds an ASCII control character or a backslash becomes the
    placeholder; a path that begins with `-` gets `./` in front; a path made only of `A-Z a-z 0-9 _ . / , : @ + -`
    is printed as it is; any other is single-quoted, each `'` written `'\''`. Where `shell_word` gives the
    placeholder the line is `md: replaced the --out file`. Rows: `md: replaced r.txt` (R60, R61), `md: replaced
    'a b.txt'` (R63), `md: replaced ./-r.txt` (R64), `md: replaced the --out file` (R65, a tab in the name), `md:
    replaced l.txt` for a symlink, named as given (R66). The line is printed directly on stderr, not through
    `shown`: it is a success line, and J9 lets a success line carry the path; `shown` would scrub the typed path.
D14. Where it falls: on `md encode` it is the first stderr line after the write (R61: before `note: stdout is a
    keyless descriptor template (no keys)`), with `--json` too (R68); on `md descriptor --emit md1 --out` it follows
    `chunk-set-id: 0x…`, which is printed before the write today, and precedes every note (R67); on `md encode` of
    a chunked card the `chunk-set-id:` line and the `--experimental` advisory are likewise printed before the write,
    so the replace line follows them (W5). The line can only
    be said once the write has succeeded, and no line printed before the write moves. No line when the file did not
    exist (R62), when the write fails (R71: exit 32, today's text), or for a standard-stream name (R72).
D15. The mode and atomicity of the write do not change (`write_private`: 0600, temporary file then rename).

## 3. Changes

### 3.1 Code (`crates/md-cli/src`, lines at 25cb1b74)

- `no_echo.rs`: `read_stdin` (588) takes `(what: &str, flag: &str)` and prints D6's line when stdin is a
  terminal (D7); `read_path` (581) and `read_stdin` remove one leading U+FEFF before `remember` (D8).
- `cmd/mod.rs`: `read_md1_strings` (461) gains the <flag> parameter, refuses two `-` (D1) before its loop, and
  passes <what>/<flag> to `read_stdin`; `read_md1_inputs` (50) passes `--in`; `read_template_file` (89, stdin at 93)
  passes D6's template <what>; `write_artifact` (129) prints D13's line; a new `shell_word(path) -> Option<String>`
  (or the builder's equivalent) with unit tests; `refuse_output_names_input` (332) leaves stdin out of the X1
  path comparison (D12), keeping the `stream_alias_input` branch.
- `cmd/descriptor.rs`: `resolve_verify_against` (357) passes `--verify-against` to `read_md1_strings`.
- `cmd/decompose.rs`: `run` (36) refuses two or more `-` (D2) before the lone-`-` arm (45).
  `decompose/mod.rs`: `read_descriptor_stdin` (174) passes D6's descriptor <what> and `--in`.
- `seat/mod.rs`: `read_mk1_file` (251) passes D6's mk1 <what> and `--from-mk1-file`.
- `main.rs`: the encode arm (1029) checks D10 first, then maps `--out -` to `None` (D9) before the guard (1049);
  the descriptor arm (1240) maps `--out -` to `None` before its guard (1276) and checks D3 right after the guard.

### 3.2 Help text (`md encode --help`, `md descriptor --help`; lines at 25cb1b74)

- `main.rs:134`, old line `        /// --in file, or, with --json, when stdout is FILE.` -> new lines (one sentence
  group, clap joins them as today):
  ``        /// --in file, or, with --json, when stdout is FILE; stdin read through `--in -` counts``
  ``        /// only when FILE names stdin's own stream (`/dev/stdin`, `/dev/fd/0`). Replacing an``
  ``        /// existing file prints `md: replaced FILE` on stderr. `--out -` is stdout (with --json``
  ``        /// it is refused, exit 64); a file named `-` is `./-`.``
- `main.rs:588`, old line ``        /// --from-mk1-file or --verify-against file. Only meaningful with `--emit`` -> new
  lines:
  ``        /// --from-mk1-file or --verify-against file. Replacing an existing file prints``
  ``        /// `md: replaced FILE` on stderr. `--out -` is stdout; a file named `-` is `./-`. Only``
  ``        /// meaningful with `--emit``
  (the next line, `` md1` -- `requires = "emit"` refuses it structurally rather than ``, is unchanged).

Each new line keeps the old line's indent of 8 spaces before `///`. clap prints each doc comment as one paragraph
and drops its final period, as today. No golden pins these help
texts (`grep -rln 'when stdout is FILE' crates/md-cli/tests` is empty).

### 3.3 Spec delta (each old text matches once in its file, counted with `grep -c -F` at 25cb1b74)

md's specs hold no `--out` contract sentence (the `--out` contract lives in `--help` and the manual, §7), so the
delta is the reader functions, the same-file table and the two `-` sentences:
- `design/SPEC_v0_15_cli.md`, old "- `no_echo::read_stdin() -> io::Result<String>`." -> new "-
  `no_echo::read_stdin(what, flag) -> io::Result<String>`, which first prints the §6j J3 line on stderr when stdin
  is a terminal (`design/FIX_stdio_contract.md` D6)."
- `design/SPEC_v0_15_cli.md`, old "Each one records every line of the text it returns in a process-wide list." ->
  new "Each one removes one leading U+FEFF (§6j J4; a second one is kept), then records every line of the text it
  returns in a process-wide list."
- `design/SPEC_v0_15_cli.md`, old "`the --from-mk1-file file` or `standard input` |" -> new "`the --from-mk1-file
  file` or `standard input` (`standard input` only for an `--out` that names stdin's own stream, such as
  `/dev/stdin` or `/dev/fd/0`: stdin read through `-` is never the same file as an `--out` path, §6j J8) |"
- `design/SPEC_mdcli_mini.md`, old "before the file test, so a file named `-` is `./-` (§6j J1)." -> new "before
  the file test, so a file named `-` is `./-` (§6j J1). With `--from-mk1-file -` as well it is refused before
  anything is read, exit 64 (§6j J2)."
- `design/SPEC_mdcli_mini.md`, old "(≡ `--in /dev/stdin`; §6j J1), and the not-a-descriptor refusal names `--in`"
  -> new "(≡ `--in /dev/stdin`; §6j J1; a second `-` positional is refused, exit 64, §6j J2), and the
  not-a-descriptor refusal names `--in`"

### 3.4 CHANGELOG (`CHANGELOG.md`, `## md-cli [Unreleased]`, `### Fixed`, a new first item)

"- **stdin and `--out` follow the constellation script contract** (§6j J2, J3, J4, J6, J8). Two `-` in one
command (`md decode - -`, `md decompose - -`, `md descriptor --from-mk1-file - --verify-against -`) are refused,
exit 64, where stdin was read once or the run failed at 2. A read from stdin at a terminal first prints one line
naming what it reads, for example `md: reading the md1 strings, one per line, from stdin — end with Ctrl-D. (Or
give it with --in FILE.)`; what is typed stays visible. One leading UTF-8 byte-order mark is removed from a file
or stdin (it failed at 2). `--out -` is stdout on `md encode` and `md descriptor --emit md1` (it wrote a file named
`-`), and `md encode --json --out -` is refused, exit 64. Replacing an existing `--out` file prints `md: replaced
<FILE>` on stderr. `md encode --in - --out F < F` now replaces F (it was refused, exit 8): stdin is never the same
file as an `--out` path."

## 4. Holder-visible changes

| case | today (25cb1b74) | after |
|---|---|---|
| two `-` positionals (md1 readers, `decompose`) | exit 0, stdin read once (R1-R5); exit 2 (R6, R8) | exit 64, `<J2p>` with the two ordinals (D1, D2) |
| `descriptor --from-mk1-file - --verify-against -` | exit 2, `expected at least one md1 string …` | exit 64, `md: --from-mk1-file and --verify-against both read stdin, …` (D3) |
| stdin at a terminal | silent wait | one stderr line `md: reading <what> from stdin — end with Ctrl-D. (Or give it with <flag> FILE.)` (D6) |
| one leading BOM in a file or stdin | exit 2 | read as without it (D8) |
| `--out -` (`encode`, `descriptor --emit md1`) | exit 0, a 0600 file `./-`, stdout empty | stdout, no file (D9) |
| `encode --json --out -` | exit 0, JSON on stdout and a file `./-` | exit 64, `md: --out - and --json both write to stdout; give --out FILE, or leave out --out.` (D10) |
| `--out` replaces an existing file | silent | stderr `md: replaced <path>` (§6h quoted) or `md: replaced the --out file` (D13) |
| `encode --in - --out F < F` | exit 8, `md: the --out file is the same file as standard input (…)` | exit 0, F replaced, `md: replaced F` (D12) |
| `encode --out` / `descriptor --out` help | as at 25cb1b74 | §3.2 |

Exit codes: 64 is new for D1, D2, D3, D10; 8 -> 0 for D12's command; 2 -> 0 for D8's inputs. No other exit
changes.

## 5. RED rows

Each row runs under `bash -c` in a fresh empty directory, stdin `/dev/null`, with the base binary (`cargo build
--locked -p md-cli` at 25cb1b74, `md 0.23.0`) first on PATH. Runner:
`ROWTMP=/scratch/cache/tmp/<your dir>/rows bash design/FIX_stdio_contract.run-rows.sh
design/FIX_stdio_contract.rows.tsv "$PWD/target/debug" <OUT>` (me's runner, the rows file on fd 3, with the
tool name in its comment changed); rows: `design/FIX_stdio_contract.rows.tsv` (committed here; id TAB command).
R0 prints which binary ran. An `O` row is the oracle: today's output that its R row must equal after the fix
(stdout, stderr and exit, byte for byte). A pin passes today and must still pass. The pty rows (R20-R26, R28,
R29) make their own terminal with util-linux `script(1)` under `timeout`. Fixtures (public test data, signet):
`M` = `md1yqpqqxqq8xtwhw4xwn4qh` (`md encode 'wpkh(@0/<0;1>/*)'`); `C1`, `C2` = the two mk1 strings of `mk encode
--xpub <K> --origin-fingerprint 73c5da0a --origin-path m/84h/1h/0h --from-md1 M`, <K> the account key m/84'/1'/0'
of the BIP-39 test phrase `abandon` x11 `about` on test networks; `D` = that key's `wpkh(…/<0;1>/*)`
descriptor. `<J2>` and `<J2p>` are §2's texts.

| row | what | today (appendix) | GREEN |
|---|---|---|---|
| R1 | `md decode - - < m.txt` | exit 0, `wpkh(@0/<0;1>/*)` | exit 64, stdout empty, stderr `<J2p>` with `the first positional` / `the second positional` |
| R2 | `md verify --template … - - < m.txt` | exit 0, `OK` | as R1 |
| R3 | `md inspect - - < m.txt` | exit 0 | as R1 |
| R4 | `md bytecode - - < m.txt` | exit 0 | as R1 |
| R5 | `md repair - - < m.txt` | exit 0, the md1 | as R1, followed by the repair deprecation note |
| R6 | `md decode "$M" - - < m.txt` | exit 2, `md: codec error: wire-format version mismatch: …` | exit 64, `<J2p>` with `the second positional` / `the third positional` |
| R7 | `md descriptor M --from-mk1-file - --verify-against - < c.txt` | exit 2, `md: expected at least one md1 string …` | exit 64, stdout empty, stderr `md: --from-mk1-file and --verify-against both read stdin, and stdin can be read once. Give `-` to one of them and a file to the other.` |
| R8 | `md decompose - - < d.txt` | exit 2, `takes ONE descriptor and 2 were supplied …` | exit 64, `<J2p>` with `the first positional` / `the second positional` |
| R9 | `md decode - < m.txt` (pin) | exit 0 | unchanged |
| R10 | `--verify-against -` alone, cards in a file (pin) | prints 1 (`SPEND-EQUAL`) | unchanged |
| R11 | `md decode - - < m.txt >> m.txt` (pin, D4) | exit 8, X2 text, `m.txt` 1 line | unchanged |
| R12 | `md decode - < m.txt`, the remedy `<J2p>` names (pin) | exit 0, `remedy exit 0` | unchanged |
| R13 | `md decode --in - - < m.txt` (pin, D1's narrowing) | exit 64, stderr clap's `error: the argument '--in <FILE>' cannot be used with '[STRINGS]...'` | unchanged (not `<J2p>`) |
| R20 | §6j J3 test form, `md decode -` at a pty | 0 | 1 |
| R21 | `md decode -` at a pty, exact line | 0 | 1 (`… the md1 strings, one per line, … (Or give it with --in FILE.)`) |
| R22 | `md inspect --in -` at a pty | 0 | 1 |
| R23 | `md decompose -` at a pty | 0 | 1 (`… the descriptor …`) |
| R24 | `md encode --in -` at a pty | 0 | 1 (`… the BIP-388 template …`) |
| R25 | `md descriptor --from-mk1-file -` at a pty | 0 | 1 (`… the mk1 strings, one per line, … --from-mk1-file FILE.)`) |
| R26 | `md descriptor --verify-against -` at a pty | 0 | 1 (`… --verify-against FILE.)`) |
| R27 | `md decode - < /dev/null`, grep `from stdin` (pin) | 0 | 0 |
| R28 | typed md1 at a pty is shown (pin, ruling 3) | 1 | 1 |
| R29 | `md decode - -` at a pty | 0 | 1 (the `<J2p>` line only; no hint) |
| R30 | BOM + md1 on stdin, `md decode -` | exit 2 | = O30 |
| R31 | BOM + md1 + CRLF in `--in b.txt` | exit 2 | = O31 |
| R32 | BOM + template on stdin, `md encode --in -` | exit 2 | = O32 |
| R33 | BOM + template in `--in t.txt` | exit 2 | = O33 |
| R34 | BOM + descriptor on stdin, `md decompose -` | exit 2 | = O34 |
| R35 | BOM + descriptor in `--in d.txt` | exit 2 | = O35 |
| R36 | BOM + mk1 cards in `--from-mk1-file c.txt` | exit 2 | = O36 |
| R37 | BOM + mk1 cards on `--from-mk1-file -` | exit 2 | = O37 |
| R38 | BOM + keyed md1 on `--verify-against -` | `… did not decode …` | = O38 (`md: --verify-against: SPEND-EQUAL — …`) |
| R39 | two BOMs (pin) | exit 2, `does not start with HRP md1` | unchanged |
| R40 | CRLF and blank lines (pin) | exit 0 | unchanged |
| R41 | BOM in argv (pin) | exit 2 | unchanged |
| R50 | `md encode T --out -` | exit 0, stdout `a file ./- exists` | = O50 |
| R51 | `md encode T --json --out -` | exit 0, JSON and `a file ./- exists` | exit 64, stdout empty, stderr `md: --out - and --json both write to stdout; give --out FILE, or leave out --out.` |
| R52 | `md descriptor … --emit md1 --out -` | exit 0, `a file ./- exists` | = O52 |
| R53 | `md encode --in - --out - < t.txt` | exit 0, `a file ./- exists` | = O53 |
| R54 | `md gen-man --out -` (pin) | exit 0, `a directory ./- exists` | unchanged |
| R55 | `--out ./-` (pin) | exit 0, `a file ./- exists` | unchanged |
| R56 | `md descriptor M --out -` without `--emit` (pin) | exit 64, clap's `--emit <FORM>` error | unchanged |
| R60 | §6j J8 test form, `grep -c '^md: replaced r.txt$'` | 0 | 1 |
| R61 | `md encode T --out r.txt` over `old` | exit 0, stderr the note only | exit 0, stdout `md1yqpqqxqq8xtwhw4xwn4qh`, stderr `md: replaced r.txt` then `note: stdout is a keyless descriptor template (no keys)` |
| R62 | new file, `grep -c replaced` (pin) | 0 | 0 |
| R63 | `--out 'a b.txt'`, first stderr line | the note | `md: replaced 'a b.txt'` |
| R64 | `--out=-r.txt`, first stderr line | the note | `md: replaced ./-r.txt` |
| R65 | a tab in the name, first stderr line | the note | `md: replaced the --out file` |
| R66 | `--out l.txt`, `l.txt` a symlink | the note, `l.txt is still a link` | `md: replaced l.txt`, `l.txt is still a link` |
| R67 | `md descriptor … --emit md1 --out o.txt` over `old`, first two stderr lines | `chunk-set-id: 0xb3a1c`, `note: composed wallet id …` | `chunk-set-id: 0xb3a1c`, `md: replaced o.txt` |
| R68 | `md encode T --json --out r.txt` over `old` | exit 0, JSON + md1, stderr the note | stdout unchanged, stderr `md: replaced r.txt` then the note |
| R69 | `--in t.txt --out t.txt` (pin) | exit 8 | unchanged |
| R70 | `md encode --in - --out t.txt < t.txt` | exit 8, `… the same file as standard input …`, `t.txt` the template | exit 0, stdout `md1yqpqqxqq8xtwhw4xwn4qh` (`t.txt` now holds the card), stderr `md: replaced t.txt` then the note |
| R71 | `--out d`, a directory (pin) | exit 32, `md: cannot write the output: the --out file: Is a directory (os error 21)` | unchanged (no replace line) |
| R72 | `--out /dev/stdout` (pin) | exit 0, the md1 and the note | unchanged (no replace line) |
| R73 | `descriptor --from-mk1-file c.txt --out c.txt` (pin) | exit 8 | unchanged |
| R74 | `md encode --in - --out /dev/fd/0 < t.txt` (pin, D12) | exit 8, `… the same file as standard input …` | unchanged |
| R75 | `md encode T --out "$f"` over an existing regular file under `/dev/shm`, `grep -c '^md: replaced '` | 0 | 1 |
| R76 | `md encode --in /dev/stdin --out t.txt < t.txt` (pin, D12, W10) | exit 8, `… the same file as the --in file …`, `t.txt` the template | unchanged |

Counts: 72 rows (R0, 39 RED rows, 20 pins, 12 oracles), all run on the base binary (appendix).

## 6. Tests

New file `crates/md-cli/tests/stdio_contract.rs`, one test per R row, named `stdio_r<N>_<what>` exactly:
`stdio_r1_decode_dash_dash_refused`, `stdio_r2_verify_dash_dash_refused`, `stdio_r3_inspect_dash_dash_refused`,
`stdio_r4_bytecode_dash_dash_refused`, `stdio_r5_repair_dash_dash_refused`,
`stdio_r6_dash_places_counted_among_positionals`, `stdio_r7_from_mk1_file_and_verify_against_dash_refused`,
`stdio_r8_decompose_dash_dash_refused`, `stdio_r9_one_dash_still_reads_stdin`,
`stdio_r10_verify_against_dash_alone_reads_stdin`, `stdio_r11_same_file_guard_before_dash_dash`, `stdio_r12_remedy_single_dash_reads_stdin`,
`stdio_r13_in_dash_dash_keeps_clap_conflict`,
`stdio_r20_tty_hint_spec_row`, `stdio_r21_tty_hint_decode`, `stdio_r22_tty_hint_inspect_in_dash`,
`stdio_r23_tty_hint_decompose`, `stdio_r24_tty_hint_encode`, `stdio_r25_tty_hint_from_mk1_file`,
`stdio_r26_tty_hint_verify_against`, `stdio_r27_no_hint_off_a_terminal`, `stdio_r28_typed_card_is_shown`,
`stdio_r29_dash_dash_refused_before_hint`, `stdio_r30_bom_decode_stdin`, `stdio_r31_bom_decode_in_file_crlf`,
`stdio_r32_bom_encode_stdin`, `stdio_r33_bom_encode_in_file`, `stdio_r34_bom_decompose_stdin`,
`stdio_r35_bom_decompose_in_file`, `stdio_r36_bom_from_mk1_file`, `stdio_r37_bom_from_mk1_file_stdin`,
`stdio_r38_bom_verify_against_stdin`, `stdio_r39_second_bom_kept`, `stdio_r40_crlf_blank_lines_unchanged`,
`stdio_r41_bom_in_argv_not_removed`, `stdio_r50_out_dash_is_stdout_encode`, `stdio_r51_out_dash_with_json_refused`,
`stdio_r52_out_dash_is_stdout_descriptor`, `stdio_r53_out_dash_with_in_dash`,
`stdio_r54_gen_man_out_dash_is_a_directory`, `stdio_r55_dot_slash_dash_is_a_file`,
`stdio_r56_descriptor_out_still_requires_emit`, `stdio_r60_replaced_line_spec_row`,
`stdio_r61_replaced_line_encode`, `stdio_r62_no_replaced_line_for_a_new_file`,
`stdio_r63_replaced_path_single_quoted`, `stdio_r64_replaced_leading_dash_gets_dot_slash`,
`stdio_r65_replaced_unprintable_path_named_by_flag`, `stdio_r66_replaced_symlink_named_as_given`,
`stdio_r67_replaced_line_after_chunk_set_id`, `stdio_r68_replaced_line_with_json`,
`stdio_r69_in_equals_out_still_refused`, `stdio_r70_stdin_is_never_the_same_file`,
`stdio_r71_no_replaced_line_on_a_failed_write`, `stdio_r72_no_replaced_line_for_a_stream_name`,
`stdio_r73_descriptor_in_equals_out_still_refused`, `stdio_r74_stream_alias_of_stdin_still_refused`,
`stdio_r75_replaced_line_for_a_regular_file_under_dev_shm`, `stdio_r76_in_dev_stdin_same_file_still_refused`.
Each test runs its row's command as printed in the rows file, through `bash -c` in a fresh temporary directory,
with `env!("CARGO_BIN_EXE_md")`'s directory first on PATH, and asserts the GREEN column; each R test with an O row
runs the O form in the same test and asserts equal stdout, stderr and exit. The pty rows (R20-R26, R28, R29) are
`#[cfg(target_os = "linux")]` (util-linux `script -qfec`) and fail, not skip, when `script` is missing; the rows
that make a symlink or use `/dev/fd/0` or `/dev/stdin` (R66, R72, R74, R76) are `#[cfg(unix)]`, and R75 (`/dev/shm`) is `#[cfg(target_os = "linux")]`. Unit tests:
`no_echo::tests::bom_removed_once` (`"\u{feff}x"` -> `"x"`, `"\u{feff}\u{feff}x"` -> `"\u{feff}x"`, `"x"` -> `"x"`,
through the strip helper the builder names), `cmd::tests::shell_word_quotes_and_prefixes` (`r.txt`, `-r.txt` ->
`./-r.txt`, `a b.txt` -> `'a b.txt'`, `it's` -> `'it'\''s'`) and `cmd::tests::shell_word_placeholder_for_unprintable_paths`
(a tab, a newline, ESC, DEL and a backslash each give the placeholder), and `cmd::tests::stdin_ordinals`
(1 -> `first`, 10 -> `tenth`, 11 -> `11th`, 12 -> `12th`, 13 -> `13th`, 21 -> `21st`, 22 -> `22nd`, 23 -> `23rd`,
101 -> `101st`, 111 -> `111th`).

Tests that change (found by grep of `crates/md-cli/tests` and `src` for the old texts, for `--out` on an existing
file, for two `-`, and for `--in -` with `--out`):
- None is known. No test runs two `-` (`grep -rn '"-", "-"' crates/md-cli/tests` is empty), `--out -`, or `--in -`
  with `--out` on the input's file (the X1-with-stdin refusal R70 reverses has no test; the X2 stdin tests n18,
  n19 and n27 in `bh1119_md_out_names_input.rs` and the unit test `in_dash_d6_dash_input_is_stdin_endpoint` stay).
- The overwrite tests assert exit codes, contents and modes, not stderr: `cli_channels.rs` (the stale-contents test
  at 93-100 and the idempotent pair at 117-120), `single_print.rs:113-117` (a new file: its exact stderr stays),
  `n2_emit_md1.rs:621` (new files), `cc1205_md_render_seat.rs:497-499` (`contains`), `bh1119_md_out_writes.rs`
  (the `PRIOR` rows fail before the write and the `File too large` rows at it, so no replace line;
  `o5_symlink_out_replaces_target_keeps_link` asserts exit, link, contents and mode), `output_errors.rs:435` (a new
  file), and
  `cli_channels.rs::out_suppresses_nothing_on_stderr` (a new file, so no replace line). They stay.
- `exit_codes.rs:226` (`--in p --out p` is 8) stays.
The builder runs the full suite on GREEN and lists in its report any other test whose pinned stderr gains a D6 or
D13 line, with the diff of its expectation; none is known.

## 7. Manual lockstep

For a separate mnemonic-toolkit PR, `docs/manual/src/40-cli-reference/42-md.md` (lines at tk `d101d677`; each old
matches once). Lines 30 and 229 also correct a stale exit code: the same-file refusal is exit 8 (R69), not 2.
- line 30, old "The chunk-set id and advisories stay on stderr; refused (exit 2) when FILE is one of the inputs |"
  -> new "The chunk-set id and advisories stay on stderr. Replacing an existing file prints `md: replaced <FILE>`
  on stderr. `--out -` is stdout (with `--json` it is refused, exit 64); a file named `-` is `./-`. Refused (exit 8)
  when FILE is one of the inputs; stdin read through `--in -` counts only when FILE names stdin's own stream
  (`/dev/stdin`, `/dev/fd/0`) |"
- line 229, old "exactly as `md encode --out`; refused (exit 2) when FILE is one of the inputs |" -> new "exactly as
  `md encode --out`, the `md: replaced <FILE>` line and `--out -` (stdout) included; refused (exit 8) when FILE is
  one of the inputs |"
- line 829, old "(`--in`, `--from-mk1-file`, a `--verify-against` FILE, or stdin read through `-`)" -> new "(`--in`,
  `--from-mk1-file`, a `--verify-against` FILE, or, for a redirected stdout, stdin read through `-`; stdin read
  through `-` is never the same file as an `--out` path, so `md encode --in - --out F < F` replaces F, while an
  `--out` that names stdin's own stream, `/dev/stdin` or `/dev/fd/0`, is still refused)" (the reviewer's text,
  review-fixdoc-md-stdio-1209 I-2; it keeps stdin for the redirected-stdout refusal, X2, which holds: `md decode -
  < m.txt >> m.txt` exits 8)
- line 829, old "Pipes and terminals are never refused." -> new "Pipes and terminals are never refused. Replacing an
  existing file prints `md: replaced <FILE>` on stderr, the path as given and quoted for the shell (`md: replaced
  the --out file` when it cannot be printed).
(blank line; the next paragraph starts at column 0 in 42-md.md, not indented as a list continuation)
**Reading stdin.** `-` reads stdin once per command: two `-` (`md decode - -`, `md descriptor --from-mk1-file -
--verify-against -`) are refused before anything is read, exit 64 (``md: the first positional and the second
positional both read stdin, and stdin can be read once. Give `-` once.``; for the `--from-mk1-file` and
`--verify-against` pair the text ends ``Give `-` to one of them and a file to the other.``). At a
terminal md first prints one line on stderr naming what it reads, for example `md: reading the md1 strings, one
per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)`; what you type is shown. One leading
byte-order mark (U+FEFF) is removed from a file or from stdin; CRLF line ends and blank lines are accepted."

## 8. Records

WORDING_REVIEW (to log, all md): W1 `<J2>` with md's places (`the first positional` …, ordinal words to `tenth`,
then `11th` …; `--from-mk1-file and --verify-against`), and, by coordinator ruling 2026-12-09 (wording provisional,
review-fixdoc-md-stdio-1209 I-1), for md's positional pairs only (`decode`, `verify`, `inspect`, `bytecode`,
`repair`, `decompose`) the text ``md: the first positional and the second positional both read stdin, and stdin can
be read once. Give `-` once.`` (`<J2p>`), because an md positional is a string, not a file, so §6j J2's remedy "a file
to the other" cannot be followed there; the `--from-mk1-file` / `--verify-against` pair keeps the §6j text; W2 the D6 <what>
words (`the md1 strings, one per line,`, `the mk1 strings, one per line,`, `the BIP-388 template`, `the
descriptor`) and flags; W3 D10's text (§6j J6 with `md`); W4 D13 `md: replaced <path>` and its placeholder `md:
replaced the --out file`; W5 D14's placement after `chunk-set-id:` on `descriptor`, and on `md encode` after `chunk-set-id:` and the
`--experimental` advisory (lines printed before the write); W6 D4's order (the same-file guard before J2), and
D1's narrowing of §6j J1: `md decode --in - -` keeps clap's exit-64 conflict text (R13); W7 the §3.2 help sentences; W8 the §7 manual texts and the
exit 2 -> 8 correction; W9 the §3.4 CHANGELOG item; W10 D12's narrowing: `--in /dev/stdin --out F < F` keeps
exit 8 while `--in -` replaces F (R76).

FOLLOWUPS lines (listed for direct push to md `design/FOLLOWUPS.md` after merge; none in this PR):
- `- [md-decode-dash-dash-read-once] status=closed@<GREEN sha> grade=M kind=input owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=mk-md-decode-dash-twice-silent repo=md :: md decode/verify/inspect/bytecode/repair - - read stdin once at exit 0, decompose - - and descriptor --from-mk1-file - --verify-against - failed at 2; refused at 64 with the §6j J2 text (2026-12-09: fixed).`
- `- [md-silent-tty-wait] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=constellation-silent-tty-waits repo=md :: every md stdin read at a terminal prints the §6j J3 line; the constellation item stays open for the other tools (2026-12-09: fixed).`
- `- [md-decode-bom-refused] status=closed@<GREEN sha> grade=M kind=input owner=none filed=2026-12-08 src=design/FIX_stdio_contract.md repo=md :: one leading UTF-8 BOM is removed from every md file and stdin read (§6j J4) (2026-12-09: fixed).`
- `- [md-out-dash-is-file] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=constellation-out-dash-is-file repo=md :: md encode and md descriptor --emit md1 --out - is stdout, encode --json --out - refused at 64 (§6j J6); the constellation item stays open for the other tools (2026-12-09: fixed).`
- `- [md-out-replace-notice] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=constellation-out-replace-notice-unbuilt repo=md :: md prints md: replaced <path> when --out replaces a file, and stdin through - is never the same file as --out (§6j J8) (2026-12-09: fixed).`
- `- [md-manual-same-file-exit-2] status=open grade=M kind=docs owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md#7 repo=mnemonic-toolkit :: 42-md.md lines 30 and 229 say the --out same-file refusal is exit 2; md exits 8 (R69); the §7 lockstep texts fix it in the tk PR.`
- `- [md-descriptor-dash-positional-101] status=open grade=M kind=input owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=md :: md descriptor - --from-mk1-file c.txt < m.txt exits 101 (internal) with md: codec error: chunk set is empty; descriptor and address take - as a literal md1 (stripped to nothing as a separator), not stdin; md descriptor - alone exits 2 does not start with HRP md1.`
- `- [md-encode-stdin-multiline-unnamed] status=open grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=md :: md encode --in - with two template lines on stdin fails with a BIP-388 disjointness text, and a template wrapped over two lines with invalid character; §6j J4's one-record notice was left out of this fix (md does not join lines), so the holder is not told stdin held several lines.`
- `- [md-replace-notice-dev-shm-silent] status=open grade=M kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#m-1 repo=md :: D13 gates md: replaced on names_standard_stream, so replacing a regular file under /dev/shm or /proc/self/cwd is silent; gate on stdio_alias_of being None.`
- `- [md-out-help-stdin-never-counts] status=open grade=M kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#m-2 repo=md :: encode --out help and 42-md.md line 30 say stdin through - never counts, but --out /dev/stdin or /dev/fd/0 against --in - still refuses at 8.`
- `- [md-in-dev-stdin-same-file-unpinned] status=open grade=M kind=test owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#m-3 repo=md :: md encode --in /dev/stdin --out F < F stays exit 8 while --in - replaces F; state it in D12 and pin it.`
- `- [md-in-dash-dash-clap-text] status=open grade=M kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#m-4 repo=md :: md decode --in - - (named a J2 case in §6j J1) keeps clap's 64 conflict text, not the J2 text; log as a narrowing and pin.`
- `- [md-replace-notice-w5-encode] status=open grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#n-1 repo=md :: W5 names only descriptor; encode's chunk-set-id and --experimental advisory also print before md: replaced.`
- `- [md-manual-reading-stdin-indent] status=open grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#n-2 repo=mnemonic-toolkit :: FIX §7 Reading stdin paragraph is printed with list indentation; it starts at column 0 in 42-md.md.`
- `- [md-bom-strip-in-place] status=open grade=N kind=secret owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#secret repo=md :: strip the BOM in place on the read buffer so no second unzeroized copy of the text is made.`

SECRET lines:
SECRET none (no secret handling changes: md reads no seed or passphrase; D6 prints a fixed line and leaves the
terminal as it is, per the 2026-12-09 ruling; D8 removes one fixed character in place on the read buffer (no second copy of the text); D13 prints a path the holder typed,
on a success line only, as §6j J9 allows).

## 9. Gate

The repo's full gate on the GREEN head: coordinator `scripts/build-gate.sh` for `[descriptor-mnemonic]` (the
display-grouping vector checksum and `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets
--all-features -- -D warnings`; `cargo nextest run --locked --workspace --all-targets --all-features
--no-fail-fast`; the doc-tests, docs-only-test, shared-ci, md-cli-no-default, cargo-doc, freebsd, fuzz-build,
vendor-shared, vendor and vendor-test extras), or a `gate-receipt.sh check` exit 0 on that head; plus the 72 rows
re-run on the GREEN binary with `ROWTMP=/scratch/cache/tmp/<your dir>/rows bash
design/FIX_stdio_contract.run-rows.sh design/FIX_stdio_contract.rows.tsv "$PWD/target/debug" <OUT>`, each R row
matching its GREEN column (an R row with an O row equal to it byte for byte), pins unchanged.

## Appendix: RED run at 25cb1b74 (verbatim runner output; each stream capped at 12 lines)

### R0
$ command -v md; md --version
exit=0
--- stdout
/scratch/cache/fold-md-stdio-1209-base/target/debug/md
md 0.23.0
--- stderr
### R1
$ M=md1yqpqqxqq8xtwhw4xwn4qh; printf '%s\n' "$M" > m.txt; md decode - - < m.txt
exit=0
--- stdout
wpkh(@0/<0;1>/*)
--- stderr
note: key origins carried by this card (not shown in the template):
  @0: m
note: stdout is a keyless descriptor template (no keys)
### R2
$ M=md1yqpqqxqq8xtwhw4xwn4qh; printf '%s\n' "$M" > m.txt; md verify --template 'wpkh(@0/<0;1>/*)' - - < m.txt
exit=0
--- stdout
OK
--- stderr
### R3
$ M=md1yqpqqxqq8xtwhw4xwn4qh; printf '%s\n' "$M" > m.txt; md inspect - - < m.txt >/dev/null
exit=0
--- stdout
--- stderr
note: stdout is a keyless descriptor template (no keys)
### R4
$ M=md1yqpqqxqq8xtwhw4xwn4qh; printf '%s\n' "$M" > m.txt; md bytecode - - < m.txt >/dev/null
exit=0
--- stdout
--- stderr
note: stdout is a keyless descriptor template (no keys)
### R5
$ M=md1yqpqqxqq8xtwhw4xwn4qh; printf '%s\n' "$M" > m.txt; md repair - - < m.txt
exit=0
--- stdout
md1yqpqqxqq8xtwhw4xwn4qh
--- stderr
note: stdout is a keyless descriptor template (no keys)
note: `md repair` is deprecated and will be removed in a later release; use `mnemonic repair`, which takes the same md1 strings and exits the same way.
### R6
$ M=md1yqpqqxqq8xtwhw4xwn4qh; printf '%s\n' "$M" > m.txt; md decode "$M" - - < m.txt
exit=2
--- stdout
--- stderr
md: codec error: wire-format version mismatch: got 2; accepted versions: 4, 8
### R7
$ C1=mk1qpvlpnpqqsq52a6af4eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpmsxy8ykt3v3a2gaad; C2=mk1qpvlpnpp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysk3nux0vh63w4ulvfs3d7u; printf '%s\n' "$C1" "$C2" > c.txt; md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file - --verify-against - --network signet < c.txt
exit=2
--- stdout
--- stderr
md: expected at least one md1 string (positional or via stdin with '-')
### R8
$ D='wpkh([73c5da0a/84h/1h/0h]tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M/<0;1>/*)'; printf '%s\n' "$D" > d.txt; md decompose - - --network signet < d.txt
exit=2
--- stdout
--- stderr
md: decompose: decompose takes ONE descriptor and 2 were supplied. Bitcoin Core and several coordinators export a wallet as SEPARATE receive and change descriptors; if that is what these are, combine them into ONE multipath descriptor before decomposing — write `/<0;1>/*` where the receive descriptor has `/0/*` and the change descriptor has `/1/*` — and pass that single string. md will not guess which two descriptors belong to one wallet, because guessing wrong seats a change key on a receive slot.
### R9
$ M=md1yqpqqxqq8xtwhw4xwn4qh; printf '%s\n' "$M" > m.txt; md decode - < m.txt
exit=0
--- stdout
wpkh(@0/<0;1>/*)
--- stderr
note: key origins carried by this card (not shown in the template):
  @0: m
note: stdout is a keyless descriptor template (no keys)
### R10
$ C1=mk1qpvlpnpqqsq52a6af4eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpmsxy8ykt3v3a2gaad; C2=mk1qpvlpnpp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysk3nux0vh63w4ulvfs3d7u; printf '%s\n' "$C1" "$C2" > c.txt; md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt --network signet --emit md1 2>/dev/null > k.txt; md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt --verify-against - --network signet < k.txt 2>&1 >/dev/null | grep -c 'SPEND-EQUAL'
exit=0
--- stdout
1
--- stderr
### R11
$ M=md1yqpqqxqq8xtwhw4xwn4qh; printf '%s\n' "$M" > m.txt; md decode - - < m.txt >> m.txt; rc=$?; wc -l < m.txt; exit $rc
exit=8
--- stdout
1
--- stderr
md: standard output is the same file as standard input, so the output would go into the file md reads its input from. A > redirect empties that file before md starts, so check that it still holds what you expect. Write to a new name.
### R12
$ M=md1yqpqqxqq8xtwhw4xwn4qh; printf '%s\n' "$M" > m.txt; md decode - < m.txt 2>/dev/null; echo "remedy exit $?"
exit=0
--- stdout
wpkh(@0/<0;1>/*)
remedy exit 0
--- stderr
### R13
$ M=md1yqpqqxqq8xtwhw4xwn4qh; printf '%s\n' "$M" > m.txt; md decode --in - - < m.txt
exit=64
--- stdout
--- stderr
error: the argument '--in <FILE>' cannot be used with '[STRINGS]...'

Usage: md decode <STRINGS|--in <FILE>>

For more information, try '--help'.
### R20
$ sleep 4 | timeout 2 script -qfec 'md decode -' /dev/null | grep -c 'md: reading .* from stdin — end with Ctrl-D'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R21
$ sleep 4 | timeout 2 script -qfec 'md decode -' /dev/null | tr -d '\r' | grep -c -x -F 'md: reading the md1 strings, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R22
$ sleep 4 | timeout 2 script -qfec 'md inspect --in -' /dev/null | tr -d '\r' | grep -c -x -F 'md: reading the md1 strings, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R23
$ sleep 4 | timeout 2 script -qfec 'md decompose - --network signet' /dev/null | tr -d '\r' | grep -c -x -F 'md: reading the descriptor from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R24
$ sleep 4 | timeout 2 script -qfec 'md encode --in -' /dev/null | tr -d '\r' | grep -c -x -F 'md: reading the BIP-388 template from stdin — end with Ctrl-D. (Or give it with --in FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R25
$ sleep 4 | timeout 2 script -qfec 'md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file - --network signet' /dev/null | tr -d '\r' | grep -c -x -F 'md: reading the mk1 strings, one per line, from stdin — end with Ctrl-D. (Or give it with --from-mk1-file FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R26
$ C1=mk1qpvlpnpqqsq52a6af4eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpmsxy8ykt3v3a2gaad; C2=mk1qpvlpnpp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysk3nux0vh63w4ulvfs3d7u; printf '%s\n' "$C1" "$C2" > c.txt; sleep 4 | timeout 2 script -qfec 'md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt --verify-against - --network signet' /dev/null | tr -d '\r' | grep -c -x -F 'md: reading the md1 strings, one per line, from stdin — end with Ctrl-D. (Or give it with --verify-against FILE.)'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R27
$ md decode - < /dev/null 2>&1 | grep -c 'from stdin'
exit=1
--- stdout
0
--- stderr
### R28
$ (sleep 1; printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh; sleep 3) | timeout 3 script -qfec 'md decode -' /dev/null 2>/dev/null | grep -c md1yqpqqxqq8xtwhw4xwn4qh
exit=0
--- stdout
1
--- stderr
### R29
$ sleep 4 | timeout 2 script -qfec 'md decode - -' /dev/null | tr -d '\r' | grep -c -e 'from stdin — end with Ctrl-D' -e 'both read stdin'
exit=1
--- stdout
0
--- stderr

Session terminated, killing shell... ...killed.
### R30
$ printf '\xef\xbb\xbf%s\n' md1yqpqqxqq8xtwhw4xwn4qh | md decode -
exit=2
--- stdout
--- stderr
md: codec error: codex32 decode error: string does not start with HRP md1
### O30
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh | md decode -
exit=0
--- stdout
wpkh(@0/<0;1>/*)
--- stderr
note: key origins carried by this card (not shown in the template):
  @0: m
note: stdout is a keyless descriptor template (no keys)
### R31
$ printf '\xef\xbb\xbf%s\r\n' md1yqpqqxqq8xtwhw4xwn4qh > b.txt; md decode --in b.txt
exit=2
--- stdout
--- stderr
md: codec error: codex32 decode error: string does not start with HRP md1
### O31
$ printf '%s\n' md1yqpqqxqq8xtwhw4xwn4qh > b.txt; md decode --in b.txt
exit=0
--- stdout
wpkh(@0/<0;1>/*)
--- stderr
note: key origins carried by this card (not shown in the template):
  @0: m
note: stdout is a keyless descriptor template (no keys)
### R32
$ printf '\xef\xbb\xbf%s\n' 'wpkh(@0/<0;1>/*)' | md encode --in -
exit=2
--- stdout
--- stderr
md: template parse error: miniscript parse failed: invalid character '﻿' (position 0)
### O32
$ printf '%s\n' 'wpkh(@0/<0;1>/*)' | md encode --in -
exit=0
--- stdout
md1yqpqqxqq8xtwhw4xwn4qh
--- stderr
note: stdout is a keyless descriptor template (no keys)
### R33
$ printf '\xef\xbb\xbf%s\n' 'wpkh(@0/<0;1>/*)' > t.txt; md encode --in t.txt
exit=2
--- stdout
--- stderr
md: template parse error: miniscript parse failed: invalid character '﻿' (position 0)
### O33
$ printf '%s\n' 'wpkh(@0/<0;1>/*)' > t.txt; md encode --in t.txt
exit=0
--- stdout
md1yqpqqxqq8xtwhw4xwn4qh
--- stderr
note: stdout is a keyless descriptor template (no keys)
### R34
$ D='wpkh([73c5da0a/84h/1h/0h]tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M/<0;1>/*)'; printf '\xef\xbb\xbf%s\n' "$D" | md decompose - --network signet --emit keys
exit=2
--- stdout
--- stderr
md: decompose: this is not a descriptor md can parse: invalid character '﻿' (position 0). decompose takes ONE concrete output descriptor — real xpubs, with or without a `#checksum`, multipath (`<0;1>`) or fixed-path — on the positional, via --in FILE, or piped in with `-`. A BIP-388 TEMPLATE (with `@0`, `@1`, …) goes to `md encode`, not here.
### O34
$ D='wpkh([73c5da0a/84h/1h/0h]tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M/<0;1>/*)'; printf '%s\n' "$D" | md decompose - --network signet --emit keys
exit=0
--- stdout
[73c5da0a/84'/1'/0']tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M
--- stderr
### R35
$ D='wpkh([73c5da0a/84h/1h/0h]tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M/<0;1>/*)'; printf '\xef\xbb\xbf%s\n' "$D" > d.txt; md decompose --in d.txt --network signet --emit keys
exit=2
--- stdout
--- stderr
md: decompose: this is not a descriptor md can parse: invalid character '﻿' (position 0). decompose takes ONE concrete output descriptor — real xpubs, with or without a `#checksum`, multipath (`<0;1>`) or fixed-path — on the positional, via --in FILE, or piped in with `-`. A BIP-388 TEMPLATE (with `@0`, `@1`, …) goes to `md encode`, not here.
### O35
$ D='wpkh([73c5da0a/84h/1h/0h]tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M/<0;1>/*)'; printf '%s\n' "$D" > d.txt; md decompose --in d.txt --network signet --emit keys
exit=0
--- stdout
[73c5da0a/84'/1'/0']tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M
--- stderr
### R36
$ C1=mk1qpvlpnpqqsq52a6af4eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpmsxy8ykt3v3a2gaad; C2=mk1qpvlpnpp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysk3nux0vh63w4ulvfs3d7u; printf '\xef\xbb\xbf%s\n%s\n' "$C1" "$C2" > c.txt; md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt --network signet --emit md1
exit=2
--- stdout
--- stderr
md: seating refused: the --from-mk1-file file: line 1 is not an mk1 string (it does not start with mk1). Blank lines and `#` comments are skipped; anything else is refused rather than ignored.
### O36
$ C1=mk1qpvlpnpqqsq52a6af4eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpmsxy8ykt3v3a2gaad; C2=mk1qpvlpnpp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysk3nux0vh63w4ulvfs3d7u; printf '%s\n%s\n' "$C1" "$C2" > c.txt; md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt --network signet --emit md1
exit=0
--- stdout
md1fkwsupqpqpm6j8pqqxqqks883w6pg25zpu3ssr0mjvzcsa5rf5sfn48qvmn2cutt
md1fkwsupqtd4z93hpxnz95xjswxaumvyr8z37ccpccsrhz8ql03lv04y7x3v7nh0ze
md1fkwsupq3rrxlke80qvpuacg07005jcne0v3pr4fejqyqn63y95qcngq49s9nrnck
--- stderr
chunk-set-id: 0xb3a1c
note: composed wallet id 444be2c9 · policy shape id 45775d4d
note: 1 card(s) SHAPE-CONFIRMED — stub matches this policy's shape, not this composed wallet; a card minted for a different wallet of the same shape would look identical here: 67c33
note: address 0 (chain 0, index 0) is tb1q6rz28mcfaxtmd6v789l9rrlrusdprr9pqcpvkl — compare against your wallet software before trusting.
note: stdout is watch-only — public keys only, cannot spend
warning: this card will carry master-key fingerprints. A fingerprint identifies the seed behind a key and links the card to that seed's other wallets: anyone who reads the card learns it. Leave the fingerprints out if you do not need them to tell slots apart.
### R37
$ C1=mk1qpvlpnpqqsq52a6af4eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpmsxy8ykt3v3a2gaad; C2=mk1qpvlpnpp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysk3nux0vh63w4ulvfs3d7u; printf '\xef\xbb\xbf%s\n%s\n' "$C1" "$C2" | md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file - --network signet --emit md1
exit=2
--- stdout
--- stderr
md: seating refused: --from-mk1-file -: line 1 is not an mk1 string (it does not start with mk1). Blank lines and `#` comments are skipped; anything else is refused rather than ignored.
### O37
$ C1=mk1qpvlpnpqqsq52a6af4eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpmsxy8ykt3v3a2gaad; C2=mk1qpvlpnpp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysk3nux0vh63w4ulvfs3d7u; printf '%s\n%s\n' "$C1" "$C2" | md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file - --network signet --emit md1
exit=0
--- stdout
md1fkwsupqpqpm6j8pqqxqqks883w6pg25zpu3ssr0mjvzcsa5rf5sfn48qvmn2cutt
md1fkwsupqtd4z93hpxnz95xjswxaumvyr8z37ccpccsrhz8ql03lv04y7x3v7nh0ze
md1fkwsupq3rrxlke80qvpuacg07005jcne0v3pr4fejqyqn63y95qcngq49s9nrnck
--- stderr
chunk-set-id: 0xb3a1c
note: composed wallet id 444be2c9 · policy shape id 45775d4d
note: 1 card(s) SHAPE-CONFIRMED — stub matches this policy's shape, not this composed wallet; a card minted for a different wallet of the same shape would look identical here: 67c33
note: address 0 (chain 0, index 0) is tb1q6rz28mcfaxtmd6v789l9rrlrusdprr9pqcpvkl — compare against your wallet software before trusting.
note: stdout is watch-only — public keys only, cannot spend
warning: this card will carry master-key fingerprints. A fingerprint identifies the seed behind a key and links the card to that seed's other wallets: anyone who reads the card learns it. Leave the fingerprints out if you do not need them to tell slots apart.
### R38
$ C1=mk1qpvlpnpqqsq52a6af4eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpmsxy8ykt3v3a2gaad; C2=mk1qpvlpnpp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysk3nux0vh63w4ulvfs3d7u; printf '%s\n' "$C1" "$C2" > c.txt; md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt --network signet --emit md1 2>/dev/null > k.txt; { printf '\xef\xbb\xbf'; cat k.txt; } | md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt --verify-against - --network signet 2>&1 >/dev/null | head -n 1
exit=0
--- stdout
md: --verify-against -: read from stdin (`-` is stdin), but its content did not decode: codex32 decode error: string does not start with HRP md1
--- stderr
### O38
$ C1=mk1qpvlpnpqqsq52a6af4eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpmsxy8ykt3v3a2gaad; C2=mk1qpvlpnpp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysk3nux0vh63w4ulvfs3d7u; printf '%s\n' "$C1" "$C2" > c.txt; md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt --network signet --emit md1 2>/dev/null > k.txt; cat k.txt | md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt --verify-against - --network signet 2>&1 >/dev/null | head -n 1
exit=0
--- stdout
md: --verify-against: SPEND-EQUAL — same template structure, per-slot key values and per-slot use-site paths. Origin metadata (fingerprints, key origins, path declaration) is excluded from this comparison: it is seating/signing guidance, not script content.
--- stderr
### R39
$ printf '\xef\xbb\xbf\xef\xbb\xbf%s\n' md1yqpqqxqq8xtwhw4xwn4qh | md decode -
exit=2
--- stdout
--- stderr
md: codec error: codex32 decode error: string does not start with HRP md1
### R40
$ printf '\r\n%s\r\n\r\n' md1yqpqqxqq8xtwhw4xwn4qh | md decode -
exit=0
--- stdout
wpkh(@0/<0;1>/*)
--- stderr
note: key origins carried by this card (not shown in the template):
  @0: m
note: stdout is a keyless descriptor template (no keys)
### R41
$ md decode "$(printf '\xef\xbb\xbf')md1yqpqqxqq8xtwhw4xwn4qh"
exit=2
--- stdout
--- stderr
md: codec error: codex32 decode error: string does not start with HRP md1
### R50
$ md encode 'wpkh(@0/<0;1>/*)' --out -; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
a file ./- exists
--- stderr
note: stdout is a keyless descriptor template (no keys)
### O50
$ md encode 'wpkh(@0/<0;1>/*)'; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
md1yqpqqxqq8xtwhw4xwn4qh
--- stderr
note: stdout is a keyless descriptor template (no keys)
### R51
$ md encode 'wpkh(@0/<0;1>/*)' --json --out -; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
{
  "network": "mainnet",
  "phrase": "md1yqpqqxqq8xtwhw4xwn4qh",
  "schema": "md-cli/2"
}
a file ./- exists
--- stderr
note: stdout is a keyless descriptor template (no keys)
### R52
$ C1=mk1qpvlpnpqqsq52a6af4eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpmsxy8ykt3v3a2gaad; C2=mk1qpvlpnpp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysk3nux0vh63w4ulvfs3d7u; printf '%s\n' "$C1" "$C2" > c.txt; md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt --network signet --emit md1 --out -; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
a file ./- exists
--- stderr
chunk-set-id: 0xb3a1c
note: composed wallet id 444be2c9 · policy shape id 45775d4d
note: 1 card(s) SHAPE-CONFIRMED — stub matches this policy's shape, not this composed wallet; a card minted for a different wallet of the same shape would look identical here: 67c33
note: address 0 (chain 0, index 0) is tb1q6rz28mcfaxtmd6v789l9rrlrusdprr9pqcpvkl — compare against your wallet software before trusting.
note: stdout is watch-only — public keys only, cannot spend
warning: this card will carry master-key fingerprints. A fingerprint identifies the seed behind a key and links the card to that seed's other wallets: anyone who reads the card learns it. Leave the fingerprints out if you do not need them to tell slots apart.
### O52
$ C1=mk1qpvlpnpqqsq52a6af4eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpmsxy8ykt3v3a2gaad; C2=mk1qpvlpnpp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysk3nux0vh63w4ulvfs3d7u; printf '%s\n' "$C1" "$C2" > c.txt; md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt --network signet --emit md1; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
md1fkwsupqpqpm6j8pqqxqqks883w6pg25zpu3ssr0mjvzcsa5rf5sfn48qvmn2cutt
md1fkwsupqtd4z93hpxnz95xjswxaumvyr8z37ccpccsrhz8ql03lv04y7x3v7nh0ze
md1fkwsupq3rrxlke80qvpuacg07005jcne0v3pr4fejqyqn63y95qcngq49s9nrnck
--- stderr
chunk-set-id: 0xb3a1c
note: composed wallet id 444be2c9 · policy shape id 45775d4d
note: 1 card(s) SHAPE-CONFIRMED — stub matches this policy's shape, not this composed wallet; a card minted for a different wallet of the same shape would look identical here: 67c33
note: address 0 (chain 0, index 0) is tb1q6rz28mcfaxtmd6v789l9rrlrusdprr9pqcpvkl — compare against your wallet software before trusting.
note: stdout is watch-only — public keys only, cannot spend
warning: this card will carry master-key fingerprints. A fingerprint identifies the seed behind a key and links the card to that seed's other wallets: anyone who reads the card learns it. Leave the fingerprints out if you do not need them to tell slots apart.
### R53
$ printf '%s\n' 'wpkh(@0/<0;1>/*)' > t.txt; md encode --in - --out - < t.txt; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
a file ./- exists
--- stderr
note: stdout is a keyless descriptor template (no keys)
### O53
$ printf '%s\n' 'wpkh(@0/<0;1>/*)' > t.txt; md encode --in - < t.txt; rc=$?; test -e ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
md1yqpqqxqq8xtwhw4xwn4qh
--- stderr
note: stdout is a keyless descriptor template (no keys)
### R54
$ md gen-man --out - >/dev/null; rc=$?; test -d ./- && echo 'a directory ./- exists'; exit $rc
exit=0
--- stdout
a directory ./- exists
--- stderr
### R55
$ md encode 'wpkh(@0/<0;1>/*)' --out ./-; rc=$?; test -f ./- && echo 'a file ./- exists'; exit $rc
exit=0
--- stdout
a file ./- exists
--- stderr
note: stdout is a keyless descriptor template (no keys)
### R56
$ md descriptor md1yqpqqxqq8xtwhw4xwn4qh --out -
exit=64
--- stdout
--- stderr
error: the following required arguments were not provided:
  --emit <FORM>

Usage: md descriptor --emit <FORM> --out <FILE> <PHRASES|--template <TEMPLATE>|--from-mk1 <STRING>...>

For more information, try '--help'.
### R60
$ printf old > r.txt; md encode 'wpkh(@0/<0;1>/*)' --out r.txt 2>&1 >/dev/null | grep -c '^md: replaced r.txt$'
exit=1
--- stdout
0
--- stderr
### R61
$ printf old > r.txt; md encode 'wpkh(@0/<0;1>/*)' --out r.txt; rc=$?; cat r.txt; exit $rc
exit=0
--- stdout
md1yqpqqxqq8xtwhw4xwn4qh
--- stderr
note: stdout is a keyless descriptor template (no keys)
### R62
$ md encode 'wpkh(@0/<0;1>/*)' --out new.txt 2>&1 | grep -c replaced
exit=1
--- stdout
0
--- stderr
### R63
$ printf old > 'a b.txt'; md encode 'wpkh(@0/<0;1>/*)' --out 'a b.txt' 2>&1 >/dev/null | head -n 1
exit=0
--- stdout
note: stdout is a keyless descriptor template (no keys)
--- stderr
### R64
$ printf old > ./-r.txt; md encode 'wpkh(@0/<0;1>/*)' --out=-r.txt 2>&1 >/dev/null | head -n 1
exit=0
--- stdout
note: stdout is a keyless descriptor template (no keys)
--- stderr
### R65
$ f=$(printf 'r\tx.txt'); printf old > "$f"; md encode 'wpkh(@0/<0;1>/*)' --out "$f" 2>&1 >/dev/null | head -n 1
exit=0
--- stdout
note: stdout is a keyless descriptor template (no keys)
--- stderr
### R66
$ printf old > t.txt; ln -s t.txt l.txt; md encode 'wpkh(@0/<0;1>/*)' --out l.txt 2>&1 >/dev/null | head -n 1; test -L l.txt && echo 'l.txt is still a link'
exit=0
--- stdout
note: stdout is a keyless descriptor template (no keys)
l.txt is still a link
--- stderr
### R67
$ C1=mk1qpvlpnpqqsq52a6af4eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpmsxy8ykt3v3a2gaad; C2=mk1qpvlpnpp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysk3nux0vh63w4ulvfs3d7u; printf '%s\n' "$C1" "$C2" > c.txt; printf old > o.txt; md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt --network signet --emit md1 --out o.txt 2>&1 >/dev/null | head -n 2
exit=0
--- stdout
chunk-set-id: 0xb3a1c
note: composed wallet id 444be2c9 · policy shape id 45775d4d
--- stderr
### R68
$ printf old > r.txt; md encode 'wpkh(@0/<0;1>/*)' --json --out r.txt; rc=$?; cat r.txt; exit $rc
exit=0
--- stdout
{
  "network": "mainnet",
  "phrase": "md1yqpqqxqq8xtwhw4xwn4qh",
  "schema": "md-cli/2"
}
md1yqpqqxqq8xtwhw4xwn4qh
--- stderr
note: stdout is a keyless descriptor template (no keys)
### R69
$ printf '%s\n' 'wpkh(@0/<0;1>/*)' > t.txt; md encode --in t.txt --out t.txt; rc=$?; cat t.txt; exit $rc
exit=8
--- stdout
wpkh(@0/<0;1>/*)
--- stderr
md: the --out file is the same file as the --in file (the same path, a symlink, a hard link or a standard-stream name), and md does not write into a file it reads its input from. Write to a new name.
### R70
$ printf '%s\n' 'wpkh(@0/<0;1>/*)' > t.txt; md encode --in - --out t.txt < t.txt; rc=$?; cat t.txt; exit $rc
exit=8
--- stdout
wpkh(@0/<0;1>/*)
--- stderr
md: the --out file is the same file as standard input (the same path, a symlink, a hard link or a standard-stream name), and md does not write into a file it reads its input from. Write to a new name.
### R71
$ mkdir d; md encode 'wpkh(@0/<0;1>/*)' --out d
exit=32
--- stdout
--- stderr
md: cannot write the output: the --out file: Is a directory (os error 21)
### R72
$ md encode 'wpkh(@0/<0;1>/*)' --out /dev/stdout > s.txt 2> e.txt; rc=$?; cat s.txt e.txt; exit $rc
exit=0
--- stdout
md1yqpqqxqq8xtwhw4xwn4qh
note: stdout is a keyless descriptor template (no keys)
--- stderr
### R73
$ C1=mk1qpvlpnpqqsq52a6af4eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpmsxy8ykt3v3a2gaad; C2=mk1qpvlpnpp3c8mu0myvvm7myaups8nhpplea7jtz09ajyyw48xgqsz02ysk3nux0vh63w4ulvfs3d7u; printf '%s\n' "$C1" "$C2" > c.txt; md descriptor md1yqpqqxqq8xtwhw4xwn4qh --from-mk1-file c.txt --network signet --emit md1 --out c.txt; rc=$?; wc -l < c.txt; exit $rc
exit=8
--- stdout
2
--- stderr
md: the --out file is the same file as the --from-mk1-file file (the same path, a symlink, a hard link or a standard-stream name), and md does not write into a file it reads its input from. Write to a new name.
### R74
$ printf '%s\n' 'wpkh(@0/<0;1>/*)' > t.txt; md encode --in - --out /dev/fd/0 < t.txt; rc=$?; cat t.txt; exit $rc
exit=8
--- stdout
wpkh(@0/<0;1>/*)
--- stderr
md: the --out file is the same file as standard input (the same path, a symlink, a hard link or a standard-stream name), and md does not write into a file it reads its input from. Write to a new name.
### R75
$ f=$(mktemp /dev/shm/md-r.XXXXXX); md encode 'wpkh(@0/<0;1>/*)' --out "$f" 2>&1 >/dev/null | grep -c '^md: replaced '; rm -- "$f"
exit=0
--- stdout
0
--- stderr
### R76
$ printf '%s\n' 'wpkh(@0/<0;1>/*)' > t.txt; md encode --in /dev/stdin --out t.txt < t.txt; rc=$?; cat t.txt; exit $rc
exit=8
--- stdout
wpkh(@0/<0;1>/*)
--- stderr
md: the --out file is the same file as the --in file (the same path, a symlink, a hard link or a standard-stream name), and md does not write into a file it reads its input from. Write to a new name.
