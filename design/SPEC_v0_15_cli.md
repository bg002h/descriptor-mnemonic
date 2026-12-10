# SPEC v0.15 — `md` CLI

Date: 2026-05-03 (revised after architect review)
Status: design approved, plan pending
Crate: `md-codec` v0.15.0 (additive — no library API breakage)

## Goal

Restore command-line functionality for `md-codec`. Users can encode, decode,
verify, inspect, and compile BIP 388 wallet policies from a terminal. CLI is
the primary deliverable; library API is unchanged.

## Crate layout

CLI lives in `crates/md-codec` as `[[bin]] name = "md"`.

```
crates/md-codec/
├── Cargo.toml
└── src/
    ├── lib.rs                        # unchanged public API
    └── bin/md/
        ├── main.rs                   # clap dispatch
        ├── cmd/{encode,decode,verify,inspect,bytecode,vectors,compile}.rs
        ├── parse/{template,keys,path}.rs
        ├── format/{text,json}.rs
        └── compile.rs                # cfg(feature = "cli-compiler")
```

## Cargo features

| Feature        | Default | Pulls in                                  | Enables |
|----------------|---------|-------------------------------------------|---------|
| `cli`          | yes     | `clap`, `anyhow`, `miniscript = "13.0.0"` (crates.io, no `compiler` feature) | `md` binary; encode/decode/verify/inspect/bytecode/vectors |
| `json`         | yes     | `serde`, `serde_json`                     | `--json` on every read/write subcommand |
| `cli-compiler` | no      | `miniscript/compiler`                     | `compile` subcommand and `encode --from-policy` |

`miniscript` is pinned to crates.io `13.0.0` (released 2025-10-22, `bitcoin 0.32` compatible). The v0.11 apoelstra git fork is not needed: the template parser substitutes `@i` placeholders with synthetic xpubs before invoking miniscript, so only standard miniscript shape parsing is required.

Library-only consumers: `default-features = false`.
Cargo categories regain `command-line-utilities`.

## Subcommand surface

```
md encode <TEMPLATE> [--path <PATH>] [--key @i=<XPUB>]... [--fingerprint @i=<HEX>]...
                    [--force-chunked] [--force-long-code]
                    [--policy-id-fingerprint] [--json]
md encode --from-policy <EXPR> --context <tap|segwitv0> [...same opts...]   # cli-compiler
md decode <STRING>... [--json]
md verify <STRING>... --template <T> [--key @i=<XPUB>]... [--fingerprint @i=<HEX>]...
md inspect <STRING>... [--json]
md bytecode <STRING>... [--json]
md vectors [--out <DIR>]
md compile <EXPR> --context <tap|segwitv0> [--json]                         # cli-compiler
```

- `<TEMPLATE>` = BIP 388 template, e.g. `wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*))`.
- `--key @i=<XPUB>` populates `tlv.pubkeys` (v0.13 wallet-policy-with-keys mode).
- `--fingerprint @i=<HEX>` populates fingerprints TLV. Independent of `--key`.
- `--path <PATH>` accepts a name (`bip48`), hex (`0x05`), or literal path
  (`m/48'/0'/0'/2'`).
- Unknown subcommand or arg → exit 64.
- `verify` re-encodes and compares; prints `OK` or `MISMATCH: <reason>`.
- `vectors` writes corpus to `--out <DIR>` (default `crates/md-codec/tests/vectors/`).

### Exit codes

Superseded (2026-11-26) by the constellation exit-code scheme,
mnemonic-engrave `design/SPEC_constellation_exit_codes.md` §3: 0 OK; a sum
(1 to 63) of 1 NO (a `verify` mismatch, NOT spend-equal), 2 INVALID (bad
input, decode failure), 4 UNVERIFIED (partial decode), 8 REFUSED (network,
`--experimental`, an output that is an input), 16 REPAIRED, 32 IO; 64 a
usage error alone; 101 an internal error.

| Code | Meaning (v0.15, historical) |
|------|---------|
| 0    | success |
| 1    | user error (bad input, `verify` mismatch, decode failure) |
| 2    | clap usage error / internal error |

### Help-text contract

Every subcommand has an `after_long_help` block with one worked example: a
literal command line and the literal expected stdout. The harness in
`tests/help_examples.rs` runs each example and asserts byte-equal stdout, so
help cannot drift from behavior. `-h` shows usage + flags; `--help` adds the
example block.

## Template → Descriptor bridge (`parse/template.rs`)

v0.14's `Descriptor` is field-level only; CLI builds a parser on top of
rust-miniscript. **Two passes** are required because the per-`@i` multipath
suffix `<M;N>/*` cannot be recovered from the miniscript AST alone — the
synthetic-key substitution that lets miniscript parse the template also
strips that information.

### Data flow

```
raw template
   "wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*))"
        │
        ├─ Pass A — placeholder lexer (regex over raw string, before any substitution)
        │     extracts per-occurrence tuple:
        │       (index: u8, origin_path: Option<DerivationPath>,
        │        multipath_alts: Vec<Alternative>, wildcard_hardened: bool)
        │     → fills path_decl, use_site_path, tlv.use_site_path_overrides
        │
        ├─ Pass B — synthetic substitution + miniscript parse + AST walk
        │     each `@i/<M;N>/*` → deterministic synthetic xpub keyed by `i`
        │     → miniscript AST → walker fills tree, n
        │
        └─ join: synthetic-xpub identities ↔ @i indices ↔ leaf positions in `tree`
```

### Pass A — placeholder extraction

Custom tokenizer (regex + small validator), ~50 lines. Edge cases the
tokenizer must handle:

| Template fragment           | Meaning |
|-----------------------------|---------|
| `@i/*`                      | single-path, non-hardened wildcard, `multipath: None` |
| `@i/*'`                     | single-path, hardened wildcard, `wildcard_hardened: true` |
| `@i/<M;N>/*`                | multipath `{M, N}`, non-hardened wildcard |
| `@i/<M;N>/*'`               | multipath `{M, N}`, hardened wildcard |
| `<a;b;c>` arity > 2         | accepted (`UseSitePath.multipath: Option<Vec<Alternative>>` is variable-length per BIP 389) |
| same `@i` twice, identical `<M;N>` | accepted; one `use_site_path` entry |
| same `@i` twice, **different** `<M;N>` | **rejected as malformed** — divergence is per-placeholder, not per-leaf |
| different `@i`s with different `<M;N>` | divergent mode → **`@0`'s** multipath fills `use_site_path`; every `@i` (i>0) whose multipath differs from `@0`'s goes into `tlv.use_site_path_overrides[i]`. The encoder's `canonicalize_placeholder_indices` (`canonicalize.rs`) builds a permutation from first-occurrence order in the tree and atomically applies it to the tree, divergent path-decl, and every per-`@N` TLV map (including `use_site_path_overrides`); the wire output is always **canonical** for the policy regardless of the CLI's pre-canonicalization key-assignment order. |

### Pass B — AST walker

After substitution, the miniscript-parsed AST drives `Descriptor.tree`
construction:

- script context (`wsh`/`tr`/`sh`/`pkh`/`wpkh`) → `tree.tag` root
- inner expressions → `tree.body` recursively (one match arm per `Tag`)
- placeholder index recovered by inverting the synthetic-xpub map → fills `n` = max(i)+1 and per-leaf placeholder refs

### Key/fingerprint substitution (after both passes)

- `--key @i=<XPUB>` → `tlv.pubkeys`. See "Xpub parsing" below for validation.
- `--fingerprint @i=<HEX>` → `tlv.fingerprints`.

### Tag mapping

A single match expression in `parse/template.rs`, one arm per `Tag` variant.
Names line up with miniscript AST nodes. The plan enumerates each arm as a
TDD checkpoint.

### Xpub parsing (`parse/keys.rs`)

`--key @i=<XPUB>` flow:

1. Split `@i=XPUB` on `=`; strip optional leading `@`; parse `i` as `u8`.
2. Base58check-decode the xpub string. Reject on checksum failure.
3. Verify decoded length is exactly **78 bytes**.
4. Verify the 4-byte version field is `0x0488B21E` (mainnet xpub).
   **Mainnet only** in v0.15.0. Testnet `tpub` (`0x043587CF`) and regtest
   are rejected. (v0.16+ may add a `--network` flag.)
5. Verify depth matches the script context per BIP 388. The depth byte
   lives at xpub byte offset 4 (per BIP 32):
   - `wpkh`/`pkh` → depth 3 (account-level for single-sig)
   - `wsh`/`sh-wsh`/`tr` → depth 4 (account-level for multisig)
6. Slice bytes `[13..78]` → `[u8; 65]` payload (32-byte chain code ‖ 33-byte
   compressed pubkey). Push `(i, payload)` into `tlv.pubkeys`.

### Errors — `CliError` in the binary

The library `Error` enum is **not** `#[non_exhaustive]` (`error.rs:7`), so
adding a variant would be a semver break. The CLI defines its own error type
in the binary that wraps `md_codec::Error`:

```rust
// in src/bin/md/error.rs
pub enum CliError {
    Codec(md_codec::Error),
    TemplateParse(String),     // pass A and pass B failures
    BadXpub { i: u8, why: String },
    BadFingerprint { i: u8, why: String },
    Compile(String),           // cli-compiler only
    Mismatch(String),          // verify
    BadArg(String),            // residual user-input errors
}
```

`From<md_codec::Error> for CliError` for transparent `?` flow. Library
exports remain identical — no new variants, no `#[non_exhaustive]` change.

### No argument or file text in an error (MDE-W1..W5, md-file-content-echo)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-08, from the architect's ruling
(coordinator `agent-reports/architect-tools-clap-echo-1208.md`, patch sha256 3c6fc5cd…0a06) and the
coordinator's rulings of 2026-12-08 (joined spans; no trace; any-script words and run widening).
Brian's grant of 2026-12-08 ("take the architect's recommendation") decides the wording. Track: full.

**Rule.** md never prints back the text of an argument or of a file or standard input it read, in any
error line, usage error or refusal. A typed recovery phrase, a passphrase or a seed fragment that a
holder put in the wrong place must not reach a terminal, a log or a screenshot through md. md names
an argument by its position or its declared name, and a file by its flag. Text md shares with an
input becomes `(not echoed)`. Exit codes do not change: 64 usage, 32 IO, 2 invalid, 8 refused, 1 NO.
Standard output and a written `--out` file do not change: the rule covers error text only, and public
keys (xpub, tpub, md1, mk1, fingerprints, compressed keys) stay visible.

#### R1. clap errors (MDE-W1)

A clap parse error prints through `clap_text::clap_error_text`. It shows the error kind, `at position
<i> (not echoed)`, and only declared names: the subcommand, flag and value names and the possible
values. Position <i> is counted on argv as typed, with `md` as 0. The position is omitted when it
cannot be found. clap's tip is kept only when every name it suggests is a declared name. clap's
`Usage:` line and `For more information, try '--help'.` are kept. A missing-argument error keeps
clap's text, because that text names only the grammar. `--help` and `--version` output does not
change. Exact texts (rows a1, a2, a5, a8):

- `error: unrecognized subcommand at position 1 (not echoed)` + blank + `Usage: md <COMMAND>` + blank
  + `For more information, try '--help'.` (rc 64)
- `error: unrecognized subcommand at position 1 (not echoed)` + blank + `  tip: some similar
  subcommands exist: 'decompose', 'bytecode', 'encode', 'decode'` + blank + usage + footer (rc 64)
- `error: invalid value for '--network <NETWORK>' at position 4 (not echoed)` + `  [possible values:
  mainnet, testnet, signet, regtest]` + blank + footer (rc 64)
- `error: unexpected argument at position <i> (not echoed)` (rc 64)

#### R2. Files named by their flag (MDE-W2)

A file is named by its flag, never by the path as typed. A file's state is "It", never "<FILE>".
These are the old and new texts:

| site | old | new |
|---|---|---|
| read error, `--in` (`encode`, `decompose`, md1 readers) | `md: --in <path>: <io error>` | `md: the --in file: <io error>` (rc 32) |
| read error, `--verify-against`, `--from-mk1-file` | `md: <flag> <path>: <io error>` | `md: the <flag> file: <io error>` (rc 32) |
| md1 file empty | `<flag> <path>: no md1 strings in this file. An EMPTY file …` | `the <flag> file holds no md1 strings. An EMPTY file is what a FAILED upstream command leaves behind -- check the command that wrote it.` |
| template file empty | `--in <path>: no BIP-388 template in this file (it is empty or blank)` | `the --in file holds no BIP-388 template (it is empty or blank)` |
| descriptor file empty | `--in <path>: no descriptor in this file (it is empty, blank, or all comments). …` | `the --in file holds no descriptor (it is empty, blank, or all comments). …` (rest unchanged) |
| mk1 file empty | `--from-mk1-file <path>: no mk1 strings in this file.` | `the --from-mk1-file file holds no mk1 strings.` |
| mk1 file bad line | `--from-mk1-file <path>: line <n> is not an mk1 string (it starts `<first 12 chars>`). …` | `the --from-mk1-file file: line <n> is not an mk1 string (it does not start with mk1). Blank lines and `#` comments are skipped; anything else is refused rather than ignored.` |
| `--out` write error | `md: cannot write the output: <FILE>: <error>. <FILE> is unchanged.` | `md: cannot write the output: the --out file: <error>. It is unchanged.` (or `. Nothing was written.`; rc 32) |
| `--out` is an input | `md: --out <OUT> is the same file as <INPUT> (…)` | `md: the --out file is the same file as <INPUT> (the same path, a symlink, a hard link or a standard-stream name), and md does not write into a file it reads its input from. Write to a new name.` (rc 8), <INPUT> = `the --in file`, `the --verify-against file`, `the --from-mk1-file file` or `standard input` (`standard input` only for an `--out` that names stdin's own stream, such as `/dev/stdin` or `/dev/fd/0`: stdin read through `-` is never the same file as an `--out` path, §6j J8) |
| `--out` is stdout | `--out <OUT> and standard output are the same file (…)` | `the --out file and standard output are the same file (…)` (rest unchanged; rc 8) |
| `--verify-against` file did not decode | `--verify-against <arg>: a file exists at this path and was read as one (…)` | `--verify-against: a file exists at the path given and was read as one (same convention as --in/--from-mk1-file), but its content did not decode: <e>` |
| `--verify-against` literal did not decode | `--verify-against <arg>: no file exists at this path, so it was read as a literal md1 string, …` | `--verify-against: no file exists at the path given, so the value was read as a literal md1 string, which did not decode: <e>` |
| `--verify-against` NO with `--out` | `md: --out <path> was not written: …` | `md: the --out file was not written: the composition is NOT spend-equal to --verify-against.` (rc 1) |
| `vectors` | `mkdir "<dir>": <e>` / `write "<path>": <e>` | `cannot create the output directory: <e>` / `cannot write <name> in the output directory: <e>` (<name> is md's own file name) |
| `gen-man` | `mkdir "<dir>": <e>` / `gen-man write to "<dir>": <e>` | `cannot create the --out directory: <e>` / `cannot write the man pages into the --out directory: <e>` |

A printed command that a holder is told to run keeps its path, so that it runs as printed.

#### R3. The separator reason (MDE-W3)

`--separator <value>` with an unknown value prints `error: invalid value for '--separator <SEPARATOR>'
at position <i> (not echoed): invalid separator; --separator is whitespace-only: expected `space` (or
the literal " "). Drop `--separator` for an unbroken card (the default), or use `--group-size 5 --separator space` for a grouped one.`. The
retired names (`hyphen`, `-`, `comma`, `,`) give `… (not echoed): hyphen and comma separators are no longer accepted: --separator is
whitespace-only …`, with the rest unchanged; both exit 64. Neither reason quotes the value.

#### R4. The scrub (MDE-W5)

Every `md: …` error line in `main` and both `md: repair: …` lines in `cmd/repair.rs` print
`no_echo::shown(text)`. `shown` scrubs the text against the SOURCES. The sources are every argument
after `md` plus every line md read from a file or standard input (R5). Each source is matched in two
forms, by steps 3 and 4 alike: as given, and JOINED, that is with every character that is not
`char::is_alphanumeric()` removed after step 1's masking (`_` goes too, though step 2 counts it as a
word character). A parser that drops separators quotes the joined text: mk-codec's
HRP check prints `的的的的的的的的的的的在` for the Chinese phrase given to `--from-mk1`, and md-codec
drops whitespace, `-` and `,`. `scrub(msg, sources)`:

1. **Fold and mask.** Matching ignores case. A character is folded with `char::to_lowercase` when that
   gives exactly one character; otherwise it is left as it is, so lengths never change. In each
   source, every word that is a public key (P below) and longer than 8 characters is masked, so it
   matches nothing.
2. **Words.** A word character is `char::is_alphanumeric()` or `_`, in any script. A word is a
   maximal run of word characters. One consequence: a Japanese, Spanish, Chinese or any other BIP-39
   word is a word, and a single CJK character is a whole word.
3. **Cover.** A message character is covered when it lies inside a maximal common run of 4 or more
   characters (MIN_RUN = 4) between the folded message and any folded source, and at least 4 of the
   run's characters are word characters. The cover is then widened to the whole words the run
   touches. A run of 4 characters with only 3 word characters (`on a`, shared by `convention as` and
   `abandon abandon`) does not count.
4. **Sourced words.** A message word is sourced when any of its characters is covered, or when it
   equals (folded) a word of any source, whatever its length. Sources are judged together, not one
   at a time: a phrase given as 12 separate arguments is 12 sourced words.
5. **Spans.** Each maximal sequence of sourced words separated only by non-word characters is ONE
   span, whatever sources its words came from. A KEY WORD (a message word that is P, is not a number
   word and is longer than 8 characters) is masked in every source (step 2), so it is never sourced
   and ends a span. Spans with only key words and non-word characters between them are ONE GROUP
   (`0c1e24e5 917779d2 <xpub> 97e14d45 f14e1a1a` is two spans in one group); any other span is a
   group of its own. Each span is still judged (step 6) and trimmed (step 7) alone, with the plain
   words its group gives it (Lists, below).
6. **Harmless.** A span is printed unchanged when each of its words is PLAIN, or when all but one
   are plain and that one word is in MD_WORDS. A NUMBER WORD is any of these:
   - an ASCII single character;
   - an ASCII decimal number of at most 10 digits;
   - such a number with one ASCII letter after it (`48h`, `100u`, `1893456000t`);
   - `<k>of<n>` with k and n such numbers;
   - 8 or 5 ASCII hex digits (a fingerprint; a chunk-set id, which md's seat errors and their
     remedies quote: 5 hex digits carry at most 20 bits, and Italian `beffa` is the only BIP-39
     word of that shape).

   A word is PLAIN when it is a number word, is in the vocabulary (V below, compared in ASCII lower
   case) or is a public key (P below), except in two cases:
   - **Lists.** The number words of a GROUP (step 5) are ONE LIST, whatever lies between them: a
     word of V or MD_WORDS, `<`, `>`, `*`, `@`, `;`, `:`, any other punctuation or a key word. Only
     the number words of a key's ORIGIN stay out of it: the text between `[` and `]` right before a
     key word, when it is 8 hex digits (the fingerprint) and then any number of `/` and a decimal
     step of at most 10 digits with an optional `h`, `H` or `'` (`[73c5da0a/48h/0h/0h/2h]<xpub>`).
     Every number word is also in one PIECE: the message is cut at the start of each key word and
     at the end of its derivation steps, the run of digits, `/`, `<`, `;`, `>`, `*`, `'`, `h` and
     `H` right after it (`/<0;1>/*`, `/0/*`). So a key's origin weighs with the numbers before it
     back to the previous key's steps, and a key's steps are a piece of their own. A number word's
     WEIGHT is the larger of 11 and 4 times its character count, with three exceptions. Two kinds
     weigh 0, as they carry nothing a holder chose: a number right after `@` that equals the count
     of different numbers after `@` before it in the same list or piece (the next new placeholder:
     `@0`, then `@1`; a repeated `@0` weighs as usual), and the `0` and the `1` of `<0;1>`. A letter
     of miniscript's wrappers (`a`, `s`, `c`, `t`, `d`, `v`, `j`, `n`, `l` or `u`, in lower case)
     right before `:` (`v:`, `s:`) weighs 4; any other letter before `:` weighs 11. No number word
     of a list or a piece whose weights add up to more than 80 (MAX_LIST_WEIGHT) is plain, even
     when it is also P.
   - **Slices.** A word of 4 or more ASCII hex digits is not plain when it lies inside a longer word
     of 11 or more ASCII hex digits of a source (as given or joined) and is not itself a word of a
     source as given.

   Why this hides every numeric form of a secret: a weight is at least the bits the word can carry
   in any encoding (a BIP-39 index, 0-2047 or 1-2048, carries 11; a hex digit 4; a decimal digit or a
   die roll less than 4; a wrapper letter, one of 10, less than 4; any other letter less than 6). A
   whole secret of 128 bits written as number words therefore weighs at least 128: 12 indices weigh
   132 or more, 32 hex digits 128 in any grouping, 39 decimal digits at least 156, 50 dice rolls 550,
   128 binary digits 512 in groups of 8, 27 letters joined by `:` at least 108. Nothing a holder
   writes between the numbers (a word, a bullet, a quote mark, `<`, `>`, `*`, `@`, `:`) splits the
   list. The words that weigh 0 are md's grammar and fixed by their place, so any number of them
   carries nothing: `<0;1>` is the same pair every time, and a number after `@` weighs 0 only as the
   next new one, so numbers written after `@` weigh 11 or more for each repeat. A wrapper letter is
   weighed, so letters joined by `:` (`q:w:e:…`, or wrapper letters only) are a list like any other:
   a run of them that can carry 80 bits weighs more than 80. A public key typed among the numbers
   does not split them either: it ends a span, but the spans on its sides are one group with one
   list, and a key's derivation steps weigh in that list too (12 indices written as the steps of
   three keys, `<xpub>/1840/0456/1203/0017 <xpub>/1999/0024/0012/0321 …`, weigh 192). Only an
   origin stays out of the group's list (false keep (f) in R6). A number of 11 or more digits, or
   hex digits in any other count than 5 or
   8, is not a number word at all; the slice rule covers a number word cut out of one (a parser that
   quotes 10 of a joined phrase's 12 indices). md's own longest public lists stay:
   `m/48h/0h/0h/2h/0/5x` weighs 78, a fingerprint with a 4-step path (`[73c5da0a/48h/0h/0h/2h]`) 77,
   and a wrapper with the next key's origin (`and_v(v:pkh([3f635a63/48'/0'/0'/2']`) 80; in a
   descriptor, each origin weighs only in its piece, after the previous key's derivation steps,
   and stays out of the group's list. A longer public list or piece is hidden (fails closed): an
   error quoting `m` and 7 steps (`m/48h/0h/0h/2h/0/0/1x`, 89) or a BIP-85 path
   (`m/83696968'/39'/0'/12'/0'/x`, 98) prints `(not echoed)` in its place, and so would one quoting
   a wrapper before an origin written with `h` (`v:pkh([3f635a63/48h/0h/0h/2h]`, 81), a threshold
   before an origin (`sortedmulti(2,[73c5da0a/48h/0h/0h/2h]`, 88), or 7 or more keys with a fixed
   step (`wsh(sortedmulti(7,<xpub>/0/*,…))`: the steps and the threshold weigh 88 in the group's
   list, while `/<0;1>/*` weighs 0). No message of the R6 probe does.
   What step 6 guarantees: for any input, no list that weighs more than 80 prints in one piece
   (about 80 bits; a `99z` word weighs 12 for its 12.3), and no form of the R6 probe prints 8
   characters in a row of a secret (0 of 4810). Part of a secret prints only where the holder's own
   text splits it: a separator at which a parser quotes one part (false keep (e)), where up to 80
   bits of a 12-word phrase can print, which leaves 2^48 or more candidates; or a secret written,
   whole or in part, as the origins of two or more real public keys (false keep (f)), where each
   origin is a piece of its own (in md's duplicate-key message, a line of its own), so the whole
   secret can print. No weight rule can hide that case and still print md's own messages that quote
   keys with their origins. Each such case stays on the secret-findings list. A new
   case of this kind is fixed where md builds the message (quote the whole argument, or name it
   instead of quoting it) or added to R6; it never changes a weight or adds a word that weighs 0.

   MD_WORDS is the sorted list of every ASCII word that occurs in a string literal of md-cli's or
   md-codec's sources. `build.rs` generates it at build time. One word md prints itself is not an
   argument; a phrase is several words.
7. **Trim.** A span that is not harmless is cut so that it runs from its first word that is not
   plain or is a number word to its last such word. Other plain words at its edges stay visible. A
   number word never stays next to the hidden part, so a list cut short there cannot show the rest
   of a grouped secret (hex in groups of 8, 8 and 16 given as three arguments hides whole).
8. **Widen.** The trimmed span then grows over every covered character next to it, on either side.
   A separator, a digit or a fragment inside a shared run is therefore hidden with the run
   (`abandon.abandon.abandon.7.7.7` hides whole, not leaving `.7.7.7`).
9. **Replace.** Each maximal run of hidden characters becomes `(not echoed)`.

**V (vocabulary)** is the fixed WORDS list in `no_echo.rs`, plus every ASCII-alphanumeric piece of
every name in `clap_text::grammar` (subcommands, flags, value names, possible values). The fixed list
holds miniscript fragment names, the compose words, `xpub`/`tpub`/`xpubs`/`tpubs`/`xprv`/`tprv`,
`md1`, `mk1` and `h`. V, MD_WORDS, the number rules and the single-character rule are ASCII. Two
consequences follow. A non-English BIP-39 word is never plain unless it equals an ASCII md word. A
Chinese BIP-39 word, a single CJK character, is not plain. A non-ASCII digit is not a number. So a
non-English phrase is always hidden, whether an error quotes it as given or joined.

**P (public key)** is any of these:
- a word starting `xpub` or `tpub` (in any case) that parses with `bitcoin::bip32::Xpub::from_str`;
- a word starting `md1` (in any case) that `md_codec::codex32::unwrap_string` accepts, so its BCH
  checksum verifies;
- a word starting `mk1` (in any case) whose characters after the first 3, in lower case, are all in
  the bech32 set `qpzry9x8gf2tvdw0s3jn54khce6mua7l` and whose values (each character's index in
  that set) pass `mk_codec::string_layer::bch::bch_verify_regular("mk", …)` or
  `bch_verify_long("mk", …)`. A phrase glued to `md1` or `mk1` has no valid checksum, so it is not P;
- 8 ASCII hex digits;
- 66 ASCII hex digits starting `02` or `03`.

64 hex digits (an x-only key, a hash) are NOT P, because they have the shape of 256 bits of entropy:
an error that shares one with an argument hides it.

**Fails closed.** Every word that is not PLAIN and not the one allowed MD_WORDS word is hidden. A
word missing from V or MD_WORDS (an md-codec source absent from a packaged build, a new word in an
upstream parser) makes md hide more of its own text, never less. So does a list of md's own numbers
that weighs more than 80 (step 6). An error quoting a longer public path does (step 6, after its
"Why"), and so does compose's `after=` refusal, which quotes the value twice
(`` path `1of1,after=1893456000`: after=1893456000 `` weighs 96), so it prints
`` md: path `(not echoed) reads as a block height and is above the height band (1..=499999999); for a
Unix time write after=1893456000t `` and still names the fix.

**No trace (coordinator ruling 2026-12-08).** No shipped build prints, logs or stores a hidden span
or its length per argument, under any environment variable or flag. `no_echo.rs` reads no environment
variable before its `#[cfg(test)]`. It has no `MD_SCRUB_TRACE` and no `argv_len_mark`. Test-only
tracing lives behind `#[cfg(test)]` and prints offsets and lengths, never text. Row g1 runs the
shipped binary with `MD_SCRUB_TRACE=1` and expects the same stderr as without it. Gate stage `scan`
greps the source.

#### R5. Text read from a file or standard input (md-file-content-echo)

**Decision.** File and stdin text is covered by the scrub. It is not fixed reader by reader. Reason:
miniscript and md's own parsers quote file text exactly as they quote argv. In base f3d27df4, `md
encode --in F` and `md decompose --in F` / `-` print a whole phrase through miniscript's
`unrecognized name '…'`. A per-site wording therefore cannot close the class: a parser added or
upgraded later would quote again. md's own quote of file text is fixed at its source: the mk1-file
bad-line text no longer quotes 12 characters (R2).

Every read of a file or standard input in md-cli goes through one of two functions:
- `no_echo::read_path(path) -> io::Result<String>`;
- `no_echo::read_stdin(what, flag) -> io::Result<String>`, which first prints the §6j J3 line on stderr when stdin
  is a terminal (`design/FIX_stdio_contract.md` D6).

Each one removes one leading U+FEFF (§6j J4; a second one is kept), then records every line of the text it returns in a process-wide list. `shown` adds those lines
to the sources. The readers this covers on base f3d27df4:

| site | base echo | fixed |
|---|---|---|
| `cmd::read_template_file` (`encode --in`) | yes (miniscript quote) | scrubbed |
| `decompose::read_descriptor_file` / `read_descriptor_stdin` (`decompose --in F`, `-`) | yes | scrubbed |
| `seat::read_mk1_file` (`descriptor`/`address --from-mk1-file`) | yes (12 chars) | no quote (R2) + scrubbed |
| `cmd::read_md1_inputs` (`decode`/`inspect`/`bytecode`/`verify`/`repair --in`, `--verify-against` file) | no (codec errors do not quote) | scrubbed |
| `cmd::read_md1_strings` stdin (`-`) | no | scrubbed |

A source-scan test (`every_file_and_stdin_read_goes_through_no_echo`) and gate stage `scan` refuse
every match of the extended regular expression
`read_to_string\(|io::stdin\(\)|fs::read\(|File::open\(|read_to_end\(|read_line\(|\.read\(true\)|io::\{[^}]*\bstdin\b|io::stdin\b`
anywhere in `crates/md-cli/src` outside `no_echo.rs`, in the part of each file before its first
`#[cfg(test)]`. `File::open`, `read_to_end`, `read_line`, `OpenOptions::read(true)` and an imported
`stdin` are the other ways to read. A bare `stdin()` is not refused: md-cli has a shipped function
of that name.

#### R6. Probe (the scrub's false-hide and false-keep counts)

Probe inputs:
- the architect's 29 argv slots of `no_argv_echo.rs`;
- 8 split slots: the token given as one argument per word, to `decompose`, `descriptor`, `address`,
  `encode`, `shape-key`, `compile --context tap`, `repair` and `decode`;
- 20 file/stdin slots (the R5 readers and `--verify-against`);
- 36 tokens: the 24 xorshift tokens of seed 0x1208c1a9ec43 and 12 phrase forms. The phrase forms are
  the English, Japanese, Spanish and Chinese BIP-39 vectors of entropy 0x00×16, the `zoo … wrong`
  and `legal winner …` vectors, typo, glued, CamelCase, 3-letter-prefix and hyphen forms, and the
  separator form `abandon.abandon.abandon.7.7.7`;
- the leak probe `design/SPEC_md_echo/leakprobe.py <md> <out.txt>`: 4810 runs at 13 sites (argv,
  `--from-mk1`, `--from-mk1-file`, stdin, `--in`). Its phrases are every BIP-39 list's 0x00×16 vector
  (word 0 ×11 + word 3), in NFC and NFKD, with 8 separator forms (space, U+3000, `,`, `-`, `.`,
  `/`, `;`, mixed) and both cases, plus 25 numeric forms of public test data in both cases: word
  indices 0- and 1-based (plain, padded, numbered, bracketed, JSON, SeedQR digits), dice rolls in
  groups of 1, 5, 10 and glued, the vector entropy `0c1e24e5917779d297e14d45f14e1a1a` as hex in
  groups of 1, 4, 5, 8 (spaces and dashes), 8-8-16 and 3×8, as binary in groups of 4 and 8, and as
  decimal. A LEAK is 8 characters in a row of the phrase, as given or joined, in stdout or stderr
  (case-folded), or the phrase's first word printed twice.

A false hide is a hidden piece whose longest common run with the token is under half its length. It
is measured against a scratch build whose `shown` returns the text unchanged. Echo12 means 12
characters in a row of the token appear in stdout or stderr. Strict8 means 8 in a row appear in
stderr once the fixture xpub is removed.

| build | features | argv rows | echo12 | strict8 | false hides | file rows | echo12 | strict8 | false hides | leak probe |
|---|---|---|---|---|---|---|---|---|---|---|
| base f3d27df4 | default | 1332 | 594 | 610 | – | 720 | 190 | 199 | – | 3076 of 4810 |
| architect patch | default | 1332 | 10 | 10 | 0 of 265 | 720 | 190 | 199 | – | – |
| r0 prototype (spec a6d7a33e) | all | 1332 | 0 | 0 | 0 of 298 | 720 | 0 | 0 | 0 of 102 | 358 of 4810 |
| this spec | all | 1332 | 0 | 0 | 0 of 298 | 720 | 0 | 0 | 0 of 102 | 0 of 4810 |
| this spec | default | 1332 | 0 | 0 | 0 of 279 | 720 | 0 | 0 | 0 of 102 | 0 of 4810 |

The hide count depends on the features: with `cli-compiler` (`--all-features`), 47 argv rows of
`compile`/`--from-policy` reach miniscript's compiler and add 19 hides. Every build compared with the
no-scrub build has the same features, and all binaries are named `md` (analyze2 counts a row whose
clap `Usage:` line differs as unaligned). The r0 prototype's 358 leaks are the joined Chinese
phrase at `--from-mk1` (40) and numeric forms (318).

In every probe row of this spec's build, rc and stdout equal those of the no-scrub build, and no row exits
0 or writes a file. Of the 59 documented manual rows, 53 match the architect patch exactly. The other
6 are `compile` rows that differ only because the build has the `cli-compiler` feature.

**False-keep cases (kept by design or measured).**
- (a) A phrase whose every word is plain, for example `address change network path group size range
  simple true key inspect help`. V ∩ BIP-39 English has 29 words. Such a phrase is not a random
  phrase.
- (b) One MD_WORDS word on its own (MD_WORDS ∩ BIP-39 English has 332 words). That is at most about
  11 bits.
- (c) Before this spec, split arguments were a false keep: each argument was judged alone, so a
  phrase given as 12 separate arguments was printed back whole. Measured on the per-argument
  prototype: unit row `a_phrase_split_across_arguments_is_not_echoed` printed `…'zoo zoo zoo zoo zoo
  zoo zoo zoo zoo zoo zoo wrong'`. It is now hidden (R4 steps 4-5). On base, no CLI site quotes text
  joined from separate arguments (14 verbs tried), so this row is a unit row.
- (d) Text of a non-English phrase and the separators of a shared run were false keeps before R4
  steps 2 and 8. They are now hidden (rows a12-a15).
- (e) Part of a secret written as numbers, up to 80 bits: an error that quotes only part of an
  argument quotes it as its own span, so its numbers are a list of their own; of weight 80 or less,
  it stays. compose does this today: `--spend-path '0c1e24e5 917779d2 of 97e14d45 f14e1a1a'` prints
  `` md: path `(not echoed)`: k `0c1e24e5 917779d2 ` is not a small number `` (64 bits), and an
  `older=` value or an option between commas is quoted the same way. So does decompose: miniscript
  quotes the part of a fragment name after its `:`, so `decompose '0c1e24e5 917779d2:97e14d45
  f14e1a1a'` prints `` unrecognized name '97e14d45 f14e1a1a' `` (64 bits). 80 bits is the price of
  keeping a fingerprint with its path (77) and a wrapper with the next key's origin (80).
- (f) A secret written as the origins of real public keys (an xpub, an md1 or mk1 string whose
  checksum verifies, or any 66 hex digits from `02` or `03`, which need no checksum): an origin's
  number words stay out of its group's list (R4 step 6), so each origin is a piece of its own and
  prints when it weighs 80 or less. Two keys are enough to print a whole secret. At `compose
  --spend-path`:
  - `[0c1e24e5/48h/0h/0h/2h]<xpub>/<0;1>/* [917779d2/48h/0h/0h/2h]<xpub>/<0;1>/*
    [97e14d45/48h/0h/0h/2h]<xpub>/<0;1>/* [f14e1a1a/48h/0h/0h/2h]<xpub>/<0;1>/*` prints all 128
    bits as four fingerprints;
  - `[0c1e24e5/2440526290]<xpub> [97e14d45/4048427546]<xpub>` prints them as two fingerprints and
    two steps (`2440526290` is `917779d2` in decimal; each origin weighs 72);
  - `0c1e24e5 917779d2 <xpub> [97e14d45/48h/0h/0h/2h]<xpub> [f14e1a1a/48h/0h/0h/2h]<xpub>` prints
    them as two numbers (the group's list, 64) and two origins (77 each), at `decompose` too.

  md's own duplicate-key message prints them too. `decompose` of `wsh(sortedmulti(2,…))` with one
  xpub at four positions, each with one part of the secret as its fingerprint, lists
  `[<fingerprint>/48'/0'/0'/2'] at /<0;1>/*` once per position. md shortens the key in that
  message, so each line is a group of its own (76).

  No weight rule can hide these and still print md's own messages:
  - Three or more fingerprints (96 bits or more) are the same text as md's quote of a descriptor
    with three keys, or its duplicate-key message for three positions, except for their values.
  - With two keys, counting the origins in the group's list, even at 32 per fingerprint and 0 per
    step, makes md's shape-key round-trip message weigh 110 (46 outside its origins), so it would
    be hidden (`public_numbers_are_kept` fails). The two-number secret above weighs 128 under the
    same count.

  An origin sweep of 90 runs (these shapes, three fingerprints, and fingerprints without a path,
  each with the four keys, at `compose --spend-path`, `decompose` and `decompose --in`) printed more
  than 80 bits in 49 (architect-md-f1-origin-1208).
  A key typed among a secret's numbers, bare or with steps or an origin, no longer splits them (rows
  k1-k6). A key sweep of 2196
  runs (the four keys bare, between commas or line breaks, in parentheses, with `/<0;1>/*` or
  `/0/*`, with an origin, inside a hex and an index secret at 1 to 11 points and next to them, and
  the hex secret's groups written as origins, at `compose --spend-path`, `decompose` and
  `decompose --in`) printed more than 80 bits in 8 runs, all of this case (284 before this fix,
  276 with a key among the numbers). A splitter sweep of 61840 runs (every V and MD_WORDS word,
  `<`, `>`, `*`, `@`, `:`, ` v: `, ` q:`, bullets, quote lines, `/<0;1>/*` and the four keys between
  the groups of a hex and an index secret, at `compose --spend-path` and `decompose`) printed more
  than 80 bits in no run (72 before this fix, all with a key). Random 128-bit secrets (hex in groups
  of 1 to 32, word indices, decimal digits, letters) with 20 separators (`:` and ` v: ` included),
  at the same two sites (12000 runs): none printed 21 hex digits or 22 letters of its secret in a
  row.

#### R7. Rows (`design/SPEC_md_echo/red.sh`, fixed column `expected.txt`)

Each row runs in a fresh directory with stdin from /dev/null unless stated. Base f3d27df4 prints the
"base" column, which is RED against `expected.txt`. The gate's `rows` stage diffs the whole stderr,
the rc and the stdout size. Mutant = the plausible wrong implementation that the row catches.

| row | command | base (rc 2 unless stated) | fixed | mutant caught |
|---|---|---|---|---|
| a1 | `md zqhunter2abandon` | `error: unrecognized subcommand 'zqhunter2abandon'` (64) | R1 text (64) | clap's own render kept |
| a2 | `md decod` | quotes `'decod'` (64) | R1 tip text (64) | tip dropped, or tip printed with the typed text |
| a3 | `md shape-key --descriptor "<English 0x00 phrase>"` | `md: shape-key: not a descriptor: unrecognized name '<phrase>'` | `… unrecognized name '(not echoed)'` | scrub skipped on shape-key |
| a4 | `md encode 'wsh(pk(@0/<0;1>/*),zqhunter2abandon)'` | quotes `zqhunter2abandon` | `md: template parse error: miniscript parse failed: unrecognized name '(not echoed)'` | scrub not at the main sink |
| a5 | `md encode <T> --network zqhunter2` | `error: invalid value 'zqhunter2' for …` (64) | R1 text (64) | the possible values dropped |
| a6 | `md encode --in zqhunter2.txt` | `md: --in zqhunter2.txt: No such file …` (32) | `md: the --in file: No such file or directory (os error 2)` (32) | path kept in the label |
| a7 | `md encode <T> --out nodir/zqhunter2` | names `nodir/zqhunter2` (32) | `md: cannot write the output: the --out file: No such file or directory (os error 2). Nothing was written.` (32) | state tail still names the path |
| a8 | `md compose --wrapper wsh` | clap missing-argument text (64) | same (64) | missing-argument text rewritten |
| a9 | `md encode 'wsh(pk(@0/<0;1>/*),md1abandonabandonabandonabandonabout)'` | quotes it | `(not echoed)` | md1 public-key rule by prefix only (the architect patch keeps it) |
| a10 | `md encode 'wsh(pk(@0/<0;1>/*),xpubabandon…abandon)'` | quotes it | `(not echoed)` | xpub rule by prefix and length (the architect patch keeps it) |
| a9b | `md encode 'wsh(pk(@0/<0;1>/*),md1actaddadultageagentallalleyanklealtercactusexactguardsalt)'` | quotes it | `unrecognized name '(not echoed)'` | md1 rule by characters only (the r0 prototype keeps it: every character after `md1` is bech32) |
| a11 | `md encode 'wsh(pk(@0/<0;1>/*),md1yqfdsssj5qqcy2ctmqgv8a5xq40)'` (<C>) | quotes it | same (kept) | md1 rule dropped (public keys hidden) |
| a12 | `md compose --wrapper wsh --scheme "kofn-recovery,2of3,older=<Chinese 0x00 phrase>"` | prints the 12 characters | `` md: scheme kofn-recovery older: `(not echoed)` is not a number in 0..=4294967295 `` | ASCII-only word characters (the architect patch keeps it) |
| a13 | `md compose --wrapper wsh --spend-path "<Japanese 0x00 phrase>"` | prints it | `` md: path `(not echoed)`: expected <k>of<n> or keyless `` | ASCII word characters or ASCII-only folding |
| a14 | `md compose --wrapper wsh --spend-path "<Spanish 0x00 phrase, upper case>"` | prints it | same as a13 | ASCII-only case folding (`Á` vs `á`) |
| a15 | `md decompose 'abandon.abandon.abandon.7.7.7'` | quotes it | `unrecognized name '(not echoed)'` | no widening (prints `(not echoed).7.7.7`) |
| a16 | `md decompose about` | quotes `'about'` | same (kept: one MD_WORDS word) | MD_WORDS allowance dropped |
| a17 | `md compose --wrapper wsh --scheme kofn-recovery,2of3,older=soonish` | `` `soonish` `` | `` `(not echoed)` `` | the scrub keeps any single word |
| a18 | `md descriptor <V-USP md1> --from-mk1 <its 4 mk1 cards> --seat '@0=69f0e#1'` (the strings of `crates/md-cli/tests/fixtures/seating/v-usp.txt`, written out in red.sh) | same as fixed | `` md: seating refused: --seat @0: chunk-set 69f0e#1 — this id is not part of a collision (only one card supplied it). Use `69f0e` alone. `` | 5 hex digits not a number word (the r0 prototype prints `chunk-set (not echoed)` and ``Use `(not echoed)` alone.``) |
| c1 | `md descriptor <C> --from-mk1 "<Chinese 0x00 phrase>"` | `… invalid HRP: 的的的的的的的的的的的在` | `md: seating refused: --from-mk1 string 1 is not a decodable mk1 string: invalid HRP: (not echoed)` | sources matched as given only (the r0 prototype) |
| c2 | `md descriptor <C> --from-mk1 '1 1 1 1 1 1 1 1 1 1 1 4'` | `… invalid HRP: 1111111111` | as c1 | no slice rule (10 digits are a number word) |
| d1 | `md decompose '0 0 0 0 0 0 0 0 0 0 0 3'` | quotes it | `unrecognized name '(not echoed)'` | number words always plain (the r0 prototype) |
| d2 | `md compose --wrapper wsh --spend-path '0c1e24e5 917779d2 97e14d45 f14e1a1a'` | prints it | `` md: path `(not echoed)`: expected <k>of<n> or keyless `` | 8 hex digits plain in any list (the r0 prototype) |
| d3 | `md encode <T> --path m/48h/0h/0h/2h/0/5x` | `` md: --path could not parse `m/48h/0h/0h/2h/0/5x` as name, hex, or literal path: invalid child number format `` | same (kept: weight 78) | a list bound under 78 |
| d4 | `md compose --wrapper wsh --spend-path '0c1e24e5 917779d2 older 97e14d45 f14e1a1a'` | prints it | `` md: path `(not echoed)`: expected <k>of<n> or keyless `` | a V word ends a list (the r1 prototype) |
| d5 | `md compose --wrapper wsh --spend-path '0c1e24e5 917779d2 about 97e14d45 f14e1a1a'` | prints it | as d4 | an MD_WORDS word ends a list (the r1 prototype, and its fix that steps over V words only) |
| d6 | `md compose --wrapper wsh --spend-path '1840 0456*1203<0017>1999 0024*0012<0321>1450 0099*1777 0033'` | prints it | as d4 | `<`, `>` or `*` ends a list (the r1 prototype) |
| d7 | `md compose --wrapper wsh --spend-path '@0c1e24e5 @917779d2 @97e14d45 @f14e1a1a'` | prints it | as d4 | a number after `@` in no list (the r1 prototype) |
| d8 | `md compose --wrapper wsh --spend-path 'q:w:e:r:t:y:u:i:o:p:a:s:d:f:g:h:j:k:l:z:x:c:v:b:n:m'` | prints it | as d4 | every letter before `:` weightless (the r2 prototype) |
| d9 | `md compose --wrapper wsh --spend-path 'v:s:a:d:c:t:j:n:l:u:v:s:a:d:c:t:j:n:l:u:v:s:a:d:c:t:'` | prints it | as d4 | a wrapper letter before `:` weightless (the r2 prototype, and its fix that weighs only other letters) |
| k1 | `md compose --wrapper wsh --spend-path '0c1e24e5 917779d2 <X> 97e14d45 f14e1a1a'` | prints it | `` md: path `(not echoed)<X>(not echoed)`: expected <k>of<n> or keyless `` | a key ends the list: each span judged alone (the r3 prototype) |
| k2 | `md decompose '0c1e24e5 917779d2 <G> 97e14d45 f14e1a1a'` | quotes it | `unrecognized name '(not echoed)<G>(not echoed)'` | as k1, for 66 hex digits |
| k3 | `md compose --wrapper wsh --spend-path '<12 indices 4-4-4 with <C> at two points>'` | prints it | `` md: path `(not echoed)<C>(not echoed)<C>(not echoed)`: … `` | as k1, for an md1 string and three spans |
| k4 | `md compose --wrapper wsh --spend-path '0c1e24e5 917779d2 [73c5da0a/48h/0h/0h/2h]<X>/<0;1>/* 97e14d45 f14e1a1a'` | prints it | as k1 | a list end after a key's steps (the r3 prototype prints the last 64 bits) |
| k5 | `md decompose --in t.txt`, t.txt `0c1e24e5 917779d2 <K> 97e14d45 f14e1a1a` | quotes it | `unrecognized name '(not echoed)<K>(not echoed)'` | as k1, for an mk1 card in a file |
| k6 | `md compose --wrapper wsh --spend-path '<X>/1840/0456/1203/0017 <X>/1999/0024/0012/0321 <X>/1450/0099/1777/0033'` | prints it | `` md: path `<X>(not echoed)<X>(not echoed)<X>(not echoed)`: … `` | a key's steps out of the group's list (the r3 prototype prints all 12 indices) |
| f1 | `md encode --in t.txt`, t.txt `wsh(pk(@0/<0;1>/*),<English phrase>)` | quotes the phrase | `unrecognized name '(not echoed)'` | file text not registered (the architect patch) |
| f2 | `md decompose --in t.txt`, t.txt = the phrase | quotes it | `(not echoed)` | decompose reader bypasses `read_path` |
| f3 | `md decompose -`, stdin = the phrase | quotes it | `(not echoed)` | stdin not registered |
| f4 | `md descriptor <C> --from-mk1-file t.txt` | `(it starts `abandon aban`)` | R2 text | the 12-character quote kept |
| f5 | `md address <C> --from-mk1-file t.txt` | as f4 | R2 text | as f4 |
| f6 | `md decode --in t.txt` | `md: codec error: codex32 decode error: string does not start with HRP md1` | same | over-scrub of md's own words |
| f7 | `md decode -`, stdin = the phrase | as f6 | same | as f6 |
| f8 | `md encode --in t.txt`, a repeated-key template | the BIP-388 disjointness text | same | over-scrub of a quoted template (all plain) |
| f9 | `md descriptor --template <T> --key @0=… --verify-against t.txt` | `--verify-against t.txt: a file exists at this path …` | R2 text, `(same convention as …)` whole | argv path kept; the `on a` run counted (prints `same (not echoed) --in…`) |
| f10 | `md decompose --in t.txt`, a valid descriptor | rc 0, 406 bytes stdout | same | the scrub touches stdout |
| g1 | `MD_SCRUB_TRACE=1 md encode 'wsh(pk(@0/<0;1>/*),zqhunter2abandon)'` | quotes the token | as a4, nothing more | a trace prints hidden text |

<T> is `wsh(pk(@0/<0;1>/*))`. <C> is `md1yqfdsssj5qqcy2ctmqgv8a5xq40`, which is `md encode <T> --path
bip48` on base. The phrases are BIP-39 public vectors: entropy 0x00×16 in English (`abandon … about`),
Japanese (`あいこくしん`×11 `あおぞら`, U+3000 separators), Spanish (`ÁBACO`×11 `ABIERTO`) and
Chinese simplified (`的`×11 `在`). <X> is the BIP-32 test-vector xpub every md suite uses, <G>
the secp256k1 generator point compressed (`0279be…1798`), <K> the mk1 card of the md-cli seating
fixtures (red.sh spells all three out). Rows k1-k5 split the BIP-39 vector entropy
`0c1e24e5917779d297e14d45f14e1a1a` or 12 word indices with a key; k6 writes the indices as keys'
derivation steps.

Unit rows in `no_echo.rs` (`#[cfg(test)]`):
- `a_phrase_split_across_arguments_is_not_echoed`: the `zoo … wrong` and `legal winner … yellow`
  vectors, 12 separate arguments, quoted joined by one message. Mutant: per-argument judging.
- `separators_and_non_english_phrases_are_not_echoed`: the separator, hyphen, Japanese, Spanish
  (both cases) and Chinese forms through `--spend-path`, plus the Chinese words as 12 separate
  arguments. Mutants: no widening, ASCII words, ASCII folding.
- `a_quoted_fragment_is_not_echoed_and_vocabulary_is_kept`.
- `a_phrase_in_any_case_is_not_echoed`.
- `numeric_phrases_are_not_echoed`: the 0x00×16 vector as indices 0- and 1-based, comma-, dash-
  and slash-separated, numbered and bracketed; dice rolls in groups of 1, 5 and 10; the entropy
  `0c1e24e5917779d297e14d45f14e1a1a` as hex in groups of 8 (space, dash), 4, 1 and 8-8-16, and as
  binary in groups of 8; hex digits one by one with `:` between; hex in groups of 8 split by a V
  word (`older`), an MD_WORDS word (`about`) or `@`; indices split by `<`, `>`, `*`, `/<0;1>/*`, `* `
  bullets and `> ` quote lines; binary digits each after `@`; hex 8-8-16 as three arguments; 26
  letters joined by `:` (`q:w:e:…:m`); 20 letters that are not wrappers, and 26 wrapper letters,
  each followed by `:`. Mutants: no list weight, a bound of 128 or more, a number word kept at a
  trimmed edge, a list that ends at a non-number word or at `<`, `>` or `*`, every `@` number
  weightless, a repeated `@` number weightless, any character before `:` weightless, every letter
  before `:` weighed as a wrapper letter, a wrapper letter weighing 3 or less.
- `public_numbers_are_kept`: a path, a fingerprint with a 4-step path, two origins on two lines
  around `<0;1>/*`, `@0`…`@7` in one template, and each with `/<0;1>/*` in another, an origin next to
  an xpub, `2of3`, `older=52560`, `after=1893456000t`, a chunk-set id, and a shape-key round-trip
  message with two keys, their origins, `/0/*` and `v:` (the wrapper and the second origin weigh
  80). Mutants: a bound under 80, every `@N` weighed, the `0` or the `1` of `<0;1>` weighed, a
  wrapper letter weighing 5 or more, no piece cut at a key or after its derivation steps, an
  origin's numbers weighed in the group's list, a group across any word, the slice rule without
  its as-given exception, 5 hex digits not a number word.
- `a_key_among_a_secrets_numbers_does_not_split_them`: an xpub, an md1 string, an mk1 card and 66
  hex digits from `02`, each typed among the entropy `0c1e24e5917779d297e14d45f14e1a1a` in groups
  of 8 (between the halves; at every point between commas and between line breaks; with
  `/<0;1>/*`; in parentheses with `/0/*`; with an origin; before; after) and between 12 indices at
  two points, through `--spend-path`: no group prints. Mutants: a key ends the group (spans judged
  alone, the r3 prototype), the group's list not checked.
- `a_joined_quote_is_not_echoed`: Chinese (space and U+3000), 3-letter English, dice and 1-based
  indices given to `--from-mk1`, quoted joined, and Chinese and 1-based indices joined by `_`.
  Mutants: no joined form, no slice rule, a joined form that keeps `_`.
- `a_glued_key_prefix_is_not_a_key`: `md1`/`mk1` glued to a phrase and `md1qqq…` hidden; <C> in
  both cases and a real mk1 card kept. Mutants: the md1 or mk1 rule by characters only, mk1 never P.

Integration rows in `tests/no_argv_echo.rs`:
- `phrase_shaped_arguments_are_never_printed_back_in_any_slot`;
- `no_argument_md_rejects_is_printed_back`;
- `an_error_names_the_position_or_the_flag_and_never_the_text`;
- `every_file_and_stdin_read_goes_through_no_echo`. This one was seen RED on base, listing
  `decompose/mod.rs` and `cmd/mod.rs` (`read_to_string(`, `io::stdin()`). Mutant: a reader that
  bypasses `no_echo`.

#### R8. Tests that change

Each change is the R2 or R4 text in place of the old one:
- `bh1119_md_out_names_input`: X1-X3 texts, `--out <path> is the same file as …`.
- `bh1119_md_out_writes`: the `<FILE>: <error>` and `<FILE> is unchanged.` texts.
- `cc1205_md_render_seat`.
- `cli_channels`: "a usage error naming the path" becomes naming the flag.
- `cli_compose_preset`: `` older=xu `` becomes `` `(not echoed)` ``, because a short argument
  word is now compared (R4 step 4).
- `cli_compose_scheme_alias`.
- `cmd_decompose`.
- `r3_verify_against`: the `--verify-against <arg>:` texts.
- `seating_vectors`: unchanged (line 488's `chunk-set id abcde` stays visible: a 5-hex-digit chunk-set
  id is a number word, and a list of one weighs 20;
  line 612 asserts only `is not an mk1 string`).

New: `tests/no_argv_echo.rs` and the `no_echo.rs` unit tests. `ci/docs-only-paths.txt` gains the
rule `- ^design/SPEC_md_echo/(red\.sh|expected\.txt)$` (the gate reads them; `ci/code-docs-check.sh`
refuses the tree without it). Builder input: the scratch patch
`/scratch/cache/arch-md-keysplit/md-echo-proto-r4.patch`
(crates/ only, 20 files, +1758/-130, sha256 acb0bd572ba6ac1bdef4c23f63761b900fc660cc0be74b670302f23c444d0f63),
applied on this spec's commit: proto r3 (`/scratch/cache/arch-md-echo-r3/md-echo-proto-r3.patch`,
sha256 4ff74eb4…ad009) plus the key-split change of R4 steps 5 and 6 (groups, origins, pieces)
and its unit test. It passes every gate stage (`all`, `ci` included). It differs from the
architect patch in R4 steps 2-8, P, R5 and the mk1-file text.

#### R9. Prior md rulings this changes

- `FIX_bh1119_md_out_writes`: `<FILE>: <error>` / `<FILE> is unchanged.` becomes R2.
- `FIX_bh1119_md_out_names_input` X1-X3: `--out <OUT> is the same file as <INPUT>` becomes R2.
- md r3 N4: `--verify-against` named the argument; it is now `--verify-against:` + "the path given".
- The `cli_channels` ruling "a usage error naming the path" now names the flag.
- The seat refusal's `(it starts `…`)` quote becomes `(it does not start with mk1)`.

#### R10. Lockstep, wording, follow-ups, review

**Toolkit manual** (`mnemonic-toolkit` `docs/manual/src/40-cli-reference/42-md.md`; a separate
toolkit change, not covered by the gate):
- Line 827 becomes: prints `md: cannot write the output: the --out file: <error>` followed by `. It
  is unchanged.` or `. Nothing was written.` when md can see that is so, and exits 32, and an
  existing file is left unchanged. An error names a file by its flag and never prints the text of an
  argument or of a file it read: text it shares with one becomes `(not echoed)` (`md: template parse
  error: miniscript parse failed: unrecognized name '(not echoed)'`).
- Line 829 becomes: It names both flags and exits 8 (`md: the --out file is the same file as the
  --in file (the same path, a symlink, a hard link or a standard-stream name), and md does not write
  into a file it reads its input from. Write to a new name.`).
- No new manual line.

**WORDING_REVIEW rows** (append after the md PR lands; direct push):
- MDE-W1, W2, W3 and W5 as in the architect's `logs/wording-rows.md`, with these changes:
  - W2 adds the mk1-file bad-line text of R2.
  - W5 adds "and every line md read from a file or standard input; words of any script; a hidden
    span widens over the shared run".
- New MDE-W6 (md-file-content-echo): > "md: seating refused: the --from-mk1-file file: line 1 is not
  an mk1 string (it does not start with mk1). …" / "md: decompose: this is not a descriptor md can
  parse: unrecognized name '(not echoed)'. …" (file text).

**FOLLOWUPS** (md, direct push after the PR merges; the builder lists them in its report):
- `- [md-file-content-echo] status=closed@<build sha> grade=I kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-tools-clap-echo-1208.md repo=md :: closed by design/SPEC_v0_15_cli.md R5 (2026-12-08: file and stdin text scrubbed; the mk1-file quote dropped).`
- `- [md-scrub-packaged-words] status=open grade=M kind=ux owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-tools-clap-echo-1208.md repo=md :: md-cli's build.rs reads ../md-codec/src for MD_WORDS; a crates.io or vendored build without it hides more of md-codec's own words as "(not echoed)" (fails closed); confirm the packaged text before the next md-cli publish.`
- `- [md-scrub-hex64-hidden] status=open grade=N kind=ux owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-tools-clap-echo-1208.md repo=md :: MDE-W5 hides a 64-hex value (x-only key, hash) an error shares with an argument, since it has the shape of 256-bit entropy; revisit if users report it.`
- `- [md-scrub-short-values-hidden] status=open grade=N kind=ux owner=none filed=2026-12-08 src=design/SPEC_v0_15_cli.md#r4 repo=md :: a short non-plain argument word an error quotes (older=xu) is now "(not echoed)" (joined-span rule); revisit if users report it.`
- Toolkit: `- [tk-manual-clapecho-lockstep] status=owed-to-build grade=M kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-tools-clap-echo-1208.md repo=toolkit :: the toolkit manual quotes the old --out texts of md (42-md.md:827,829); they change in lockstep with the md clap-echo PR (texts in md design/SPEC_v0_15_cli.md R10).`

**Review class.** The class is A (holder-facing text) plus secret handling. `review-class.sh` sees
only C/D for md paths; its result is raised by judgement. The review is one Opus s1 (threat: what can
still leak; whether a hidden span can mislead) and one Sonnet s2 (tests can fail, run what you
print). s2 reruns the R6 probe: `design/SPEC_md_echo/probe.py <md> <out.jsonl>` on the build and on a no-scrub
build, then `analyze2.py <noscrub.jsonl> <build.jsonl> <rows.tsv>`, and runs
`design/SPEC_md_echo/leakprobe.py <md> <out.txt>` on the build (expects `leaks=0`). Every binary is
named `md` and the two compared builds have the same features.

**Gate.** `scripts/spec-md-echo-gate.sh rows|scan|ci|all`. It covers rows a1-g1 (a9b, a18, c1, c2,
d1-d9 and k1-k6 included), the source scan
and the repo CI set. It does NOT cover the toolkit manual, the WORDING rows, the R6 probe counts,
non-Linux legs or vendor freshness.

## JSON wrapper (`format/json.rs`)

Library stays serde-free. CLI defines shadow types with `#[derive(Serialize)]`
mirroring `Descriptor`, `PathDecl`, `UseSitePath`, `Node`, `TlvSection`,
`Md1EncodingId`, `WalletDescriptorTemplateId`, `WalletPolicyId`, `Header`,
`ChunkHeader`. `From<&md_codec::X> for JsonX` for each. No `Deserialize`.

### Schema rules

- `[u8; N]` and `Vec<u8>` → lowercase hex.
- `DerivationPath` → BIP-style string (`"m/48'/0'/0'/2'"`).
- Enums → adjacent-tagged: `{"tag": "...", "data": {...}}`.
- Identity hashes → `{"hex": "..."}`; `WalletPolicyId` adds `"fingerprint": "0x..."`.
- Every JSON output carries top-level `"schema": "md-cli/1"`.

### Per-subcommand outputs

- `encode --json` → `{"phrase": "...", "chunk_set_id": "0x...", "policy_id_fingerprint": "0x...?"}` (last field present iff `--policy-id-fingerprint` was passed).
- `decode --json` → full `Descriptor` shadow + identity hashes.
- `inspect --json` → full `Descriptor` shadow + identity hashes + chunk metadata + decoded TLV blocks.
- `bytecode --json` → labeled byte arrays per layout region.

Schema list lives in `docs/json-schema-v1.md` (one file, terse).

## Compiler integration (`compile.rs`, gated `cli-compiler`)

```rust
pub fn compile_policy_to_template(
    expr: &str,
    ctx: ScriptContext,
) -> Result<String, CompileError>;
```

Pipeline: parse `expr` as `miniscript::policy::concrete::Policy<String>` →
`.compile::<Ctx>()` → wrap as `wsh(...)` or `tr(...)` per `ctx` → return
template string. `String` key type passes `@i` placeholders through verbatim.

`md compile` prints the template (one line). `--json` →
`{"template": "...", "context": "tap|segwitv0"}`.

`md encode --from-policy` is a thin wrapper: compile, then dispatch to the
normal encode codepath with the resulting string. All other encode flags
compose unchanged.

```rust
// in src/bin/md/compile.rs
pub enum CompileError {
    Parse(String),       // miniscript policy parser error
    Compile(String),     // miniscript compiler error
    BadContext(String),  // unsupported / unrecognized script context
}
impl std::fmt::Display for CompileError { /* "<variant>: <msg>" */ }

impl From<CompileError> for CliError {
    fn from(e: CompileError) -> Self { CliError::Compile(e.to_string()) }
}
```

The `compile.rs` module is testable in isolation; the lossy
`Display`-stringification happens at the `CliError` boundary.

miniscript dep pinned to crates.io `13.0.0` in workspace `Cargo.toml`; the
`compiler` feature is enabled only when `cli-compiler` is on.

`--help` carries the caveat: rust-miniscript's compiler is heuristic for Tap
context; output may change across versions.

## `vectors` subcommand

Manifest: `crates/md-codec/tests/vectors/manifest.rs` — Rust source listing
`(name, template, keys?, fingerprints?, options)`.

Output (deterministic; sorted writes; LF line endings; no timestamps):

- `<name>.template`        — input template string
- `<name>.descriptor.json` — decoded `Descriptor` JSON (schema v1)
- `<name>.bytes.hex`       — payload bytes
- `<name>.phrase.txt`      — final codex32 phrase(s); one per line for chunked

Coverage: ~12 entries — single-sig (`wpkh`, `pkh`), multisig (`wsh(multi)`,
`wsh(sortedmulti)`), taproot (`tr(@0)`, `tr(@0,{...})`), divergent paths,
wallet-policy-with-keys, fingerprints-only, multi-chunk, long-code.

CI runs `md vectors --out tmp/`, then `diff -r tmp/ tests/vectors/`. Drift
fails the build. Integration tests under `tests/template_roundtrip.rs`
consume the same manifest directly; no shelling out.

## Testing

| Layer | File | What |
|-------|------|------|
| unit       | colocated under `src/bin/md/parse/*` and `format/*` | per-arm walker tests, arg parsers |
| JSON       | `tests/json_snapshots.rs` (insta) | one snapshot per (subcmd, fixture) |
| help drift | `tests/help_examples.rs` (assert_cmd) | example block matches stdout byte-equal |
| round-trip | `tests/template_roundtrip.rs` | template → encode → decode → re-string equality |
| corpus     | `tests/vector_corpus.rs` | `md vectors` matches committed corpus |
| compiler   | `tests/compile.rs` (cfg `cli-compiler`) | `(policy, ctx) → template` golden table |
| exit codes | `tests/exit_codes.rs` | spot-check per-subcommand codes |

TDD per repo convention: tests precede impl in each phase of the plan.

Dev-deps added: `assert_cmd`, `predicates`, `insta`, `tempfile` —
workspace-pinned.

## Docs and release

- **README**: new `## CLI` section near the top — install line, one-line
  per subcommand, pointer to `--help` for examples. Tight.
- **MIGRATION.md**: new section `## v0.14.x → v0.15.0` covering binary
  return, default features, `cli-compiler` opt-in, no library breakage.
- **CHANGELOG.md**: standard `0.15.0` entry — bullet per subcommand,
  deps disclosed.
- **No wire-format spec change**: behavior is documented in `--help` and
  this doc. Wire format is unchanged from v0.13/v0.14.
- **Versioning**: crate → `0.15.0`. Library API additive (no breakage).
- **Cross-repo**: no mk1 impact. No companion in `design/FOLLOWUPS.md`.

## Out of scope

- HSM / hardware-wallet integration.
- Network access (no `electrum`, no RPC).
- Address derivation in the CLI (library has it; CLI subcommand can land in
  a later release if demand emerges).
- A separate `gen_vectors` binary — folded into `md vectors`.
- Library serde support — JSON stays a CLI-only concern.
- `--seed` flag for chunk-set-id override — v0.11 had it; dropped in v0.15
  because v0.14's `derive_chunk_set_id` is fully deterministic from the
  payload and adding an override hook would require a library API addition
  to `chunk::split`. The `vectors` subcommand serves the deterministic-id
  use case.
- Testnet / regtest xpubs in `--key` — mainnet `xpub` (`0x0488B21E`) only
  in v0.15.0. A `--network` flag can land in a follow-up.
- Adding `#[non_exhaustive]` to library `Error` — would itself be a semver
  break. Deferred to a future major.

## Style

Per repo convention (see `MEMORY.md` → `feedback_terse_code.md`): short
doc-comments, no narrative module headers, no inline comments restating
behavior. clap `///` arg help is one short sentence each.
