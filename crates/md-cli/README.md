# md-cli

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Every version published so far is an early build, including
> those that GitHub or this page calls a release. Backward compatibility is not
> guaranteed: a later build may change commands, file formats and card formats,
> and may not read what an earlier one made. Nor is it guaranteed that the
> software and its downloads stay available.

`md` — command-line interface for the **Mnemonic Descriptor (MD)** format.
Encode, decode, verify, and inspect engravable backups of [BIP 388 wallet
policies][bip388].

The codec library lives in the sibling [`md-codec`](../md-codec/) crate;
md-cli is a thin CLI on top of it. The `md` binary's source moved out of
md-codec into this crate at md-codec v0.16.0 / md-cli v0.1.0 (split was
wire-format-neutral). The current wire format is `md1` version 1
(`design/VERSIONS.md`), which came with md-codec v0.30 and was a clean break
from v0.x — see [`MIGRATION.md`](../../MIGRATION.md) and
`design/SPEC_v0_30_wire_format.md`.

[bip388]: https://github.com/bitcoin/bips/blob/master/bip-0388.mediawiki

`md` keeps `encode`, `decode` and the md1-only verbs `bytecode`, `compile`, `compose`, `shape-key`, `descriptor` and `decompose`. Verbs that several formats share belong to the toolkit (`mnemonic`). `repair` moves first: `md repair` is planned for removal, and `mnemonic repair <md1 strings>` repairs md1 strings today. `inspect`, `verify` and `address` are candidates to move later. `vectors`, `gui-schema` and `gen-man` describe `md` itself and stay. Full table: [Which tool owns which verb](https://github.com/bg002h/mnemonic-toolkit/blob/master/docs/manual/src/50-comparing/51-format-decision.md#which-tool-owns-which-verb).

## Install

In-repo, from a checkout of this repository. `--locked` takes the dependencies
that were tested, not newer ones:

```sh
cargo install --locked --path crates/md-cli
```

**Do not `cargo install md-cli` from crates.io:** the newest release there
is 0.13.0, many releases behind this crate, and cargo installs it without a
warning. The [constellation installer](https://github.com/bg002h/mnemonic-toolkit)
installs the current release binary instead.

This produces an `md` binary in `~/.cargo/bin/`. To enable the policy
compiler subcommand (`md compile`, `md encode --from-policy`):

```sh
cargo install --locked --path crates/md-cli --features cli-compiler
```

To build without the JSON output paths (smaller dep set):

```sh
cargo install --locked --path crates/md-cli --no-default-features
```

## Subcommands

| Subcommand | Purpose |
|---|---|
| `md encode <TEMPLATE>` | Encode a BIP 388 wallet policy template into one or more MD backup strings. |
| `md decode <STRING>...` | Decode one or more MD strings back to the template. |
| `md verify <STRING>... --template <T>` | Re-encode the template and assert it matches the strings. Exit 0 on match, 1 on mismatch, 2 when an input is invalid. |
| `md inspect <STRING>...` | Pretty-print everything the codec sees: template, identity hashes, the wallet's tie when the card holds every key, TLV blocks. |
| `md bytecode <STRING>...` | Annotated dump of the raw payload bytes. |
| `md address <STRING>...` (or `--template <T> --key @i=<XPUB>`, or keyless md1 phrases + `--from-mk1`/`--from-mk1-file`/`--seat`) | Derive bitcoin addresses from a wallet-policy-mode descriptor. `--key` also takes the origin-notated `@i=[fp/path]XPUB` form. `--chain N` / `--change`, `--index N`, `--count K`, `--network mainnet\|testnet\|signet\|regtest`, `--json`. With key cards, `--accept-tie-mismatch` goes on when no card names the wallet the keys make. |
| `md descriptor <STRING>...` (same three input modes as `md address`) | Emit the CONCRETE output descriptor with its BIP-380 checksum — the string a coordinator asks for. Multipath `<0;1>` by default; `--chain N` / `--change` collapses it. `--json`. |
| `md decompose <DESCRIPTOR>` | Read a concrete descriptor back into md's forms. `--emit template\|keys\|fingerprints\|descriptor\|commands\|all` (default `all`), `--in FILE`. |
| `md compose --wrapper <W> (--spend-path <SPEC>... \| --scheme <NAME[,...]>)` | Lower an ordered list of spend paths, or one of six named wallet schemes, under `tr`/`wsh`/`sh-wsh`/`sh` into a keyed wallet-policy template with default origins (`--path`, the old spelling of `--spend-path`, and `--preset`, the old spelling of `--scheme`, are still accepted). `--json` for the machine-readable form (with the scheme's parameters, under the key `preset`). `--unspendable liana\|nums` (`tr` only; omitted = `nums`, byte-identical to earlier releases) picks the unspendable internal key when no path supplies a real one: `liana` is Liana's own derived key, which Liana needs to import the wallet. Prints a coordinator verdict on stderr (Liana, Nunchuk, Bitcoin Core, verified versions only); when every coordinator refuses, compose refuses and names `--md-only`. |
| `md shape-key (<MD1>... \| --descriptor <MULTIPATH-DESCRIPTOR>)` | Print the policy's shape key, the coordinator-independent summary the verdict table is keyed by. |
| `md vectors [--out DIR]` | Regenerate the project's deterministic test-vector corpus (maintainer tool). |
| `md repair <STRING>...` | BCH error-correct one or more md1 strings (up to 4 substitution errors per chunk via `BCH(93,80,8)` `t=4` capacity). Atomic per-chunk semantics per plan §1 D28: ANY chunk failing capacity aborts the whole call. Exits 0 when nothing needed correcting, 16 for a correction verified by reassembly (or by it later, for an incomplete set), 20 for a single string's correction (no second check), 22 when a corrected string or set still does not decode, and 2 on unrepairable input or a chunk set with a repeated, stray or extra chunk; see the exit table below. `--json` emits a `RepairJson` envelope byte-matching `mnemonic repair --json`. Takes chunked-form and single-string md1 alike (single strings since md-codec v0.35.0). |
| `md compile <EXPR> --context tap\|segwitv0 [--unspendable-key <KEY>]` | Compile a sub-Miniscript-Policy expression into a BIP 388 template. Requires `cli-compiler` feature. `--unspendable-key` is a tap-context-only fallback hint; defaults to BIP-341 NUMS H-point when omitted. |

### Compile examples

A bare `@N` in the policy compiles to BIP 388's canonical `@N/<0;1>/*`, so the
printed template mints as it stands; an `@N` that already has a tail keeps it.
An `older` that would wait no time is refused, as `md encode` refuses it. One
that waits less than its number (BIP-68 reads the low 16 bits, and bit 22 for
the unit) compiles with a warning, and `md encode` refuses to make a card of it.

```text
# Single-key tap (key-path-only):
md compile 'pk(@0)' --context tap
# → tr(@0/<0;1>/*)

# Inheritance / timelock pattern (extract wins; @0 is internal key,
# the timelocked branch becomes the script-path leaf):
md compile 'or(pk(@0),and(pk(@1),older(144)))' --context tap
# → tr(@0/<0;1>/*,and_v(v:pk(@1/<0;1>/*),older(144)))

# 2-of-3 hardware-wallet multisig (auto-NUMS internal key —
# script-path-only spending via multi_a):
md compile 'thresh(2,pk(@0),pk(@1),pk(@2))' --context tap
# → tr(50929b74...ce803ac0,multi_a(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*))

# Force script-path-only with explicit NUMS (rare; for
# extractable-key policies the auto-NUMS default already kicks in
# only when extraction fails, so explicit NUMS is identity for
# extractable policies):
md compile 'and(pk(@0),pk(@1))' --context tap \
    --unspendable-key 50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0
# → tr(50929b74...ce803ac0,and_v(v:pk(@0/<0;1>/*),pk(@1/<0;1>/*)))

# Segwitv0 wsh (policy `thresh` compiles to miniscript `multi`):
md compile 'thresh(2,pk(@0),pk(@1),pk(@2))' --context segwitv0
# → wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*))
```

`encode`, `decode`, `inspect`, `bytecode`, `address`, `descriptor`, `compose`,
`repair` and `compile` accept `--json` for structured output (schema versioned as `md-cli/2`). `verify`
reports match/mismatch via exit code (0 = match, 1 = mismatch). The `--help`
of `encode`, `decode`, `address`, `descriptor`, `decompose` and
`repair` shows a worked example.

A key given with `--key` stands at the END of the path written after its
placeholder: `md` derives nothing along that path. A key that stands higher, for
example an account key with `/0` or `/1` before the `/*`, is refused by every
verb. Give the key that stands at the path, or leave the steps below it out.

### Exit status

`md` follows the constellation's exit codes (mnemonic-engrave
`design/SPEC_constellation_exit_codes.md`), and `md --help` ends with the same
legend: 0 = done, every check passed; 64 = a bad command line, nothing ran;
101 = an internal error; otherwise the sum (1 to 63) of 1 a check said no
(`verify` MISMATCH, `descriptor --verify-against` NOT spend-equal), 2 an
input is invalid (a card that does not decode, a bad key or template, empty
input), 4 verify before trusting (a partial decode; a single-string repair),
8 refused (a key of the other network, a shape that needs `--experimental`
or `--md-only`, an output that is one of the inputs), 16 a correction was
applied (`repair`), 32 a file or stdout failed, or this build lacks a
feature the command needs.

A stdout that cannot take the output adds 32 to the verb's code. A stdout
closed at start (`md … >&-`) is detected on Linux, Android, macOS, iOS and the
BSDs. On Windows and other platforms the closed stream is not seen: the
output is lost and the verb's own code is returned (0 for a clean run).

### Network selection

When a key’s recorded coin type conflicts with the selected network, md
refuses with exit 8. Check the origin and intended network first.
`--accept-coin-type-mismatch` permits this mismatch and prints a warning.
It does not change the path or override a key-version mismatch.

`md encode`, `md verify`, `md address`, `md descriptor` and `md decompose`
accept `--network mainnet|testnet|signet|regtest` (default `mainnet`).
An md1 card does not record its network. Select the intended network when
rendering descriptors or addresses. Text output names the network on stderr.

Named origin paths (`--path bip44`, `bip48`, `bip49`, `bip84`, `bip86`) select
coin type `0'` on mainnet and `1'` on testnet, signet and regtest. A name fits
one script and is refused on another: `bip44` `pkh`, `bip49` `sh(wpkh)`, `bip84`
`wpkh`, `bip86` `tr` with one key, `bip48` `wsh` (`2'`) and `sh(wsh)` (`1'`).
None of them is for `sh(multi)` or for `tr` with a script. A literal
path keeps its original coin type. For older off-mainnet backups created with
a named path, inspect the recorded origin and verify with that exact literal
path. For example, a prior signet `bip84` card may require `--path "m/84'/0'/0'"`.

### Paths nobody gave

`md` cannot tell from a key which path it was derived at. When a key is given
without one, `md encode` records the standard path of the script type and
`md verify` compares against it; both say so on stderr. `md compose` writes
mainnet's standard paths into its template and says so. A card without keys
that states no path records none: `md encode` names the standard one, and
`md inspect` and `md decode` print it in words, not as `m`. With `--json` the
same is in `filled_origins` or `unstated_origins`. Check the named path against
the one your key was derived at.

`md encode` and `md verify` take `--path` as one path for every key: it
replaces the paths a template states, and each replacement is named on stderr.
Where a key states a path, or keys were derived at different paths, write each
key's path after its placeholder in the template instead.

### `md repair` — BCH error correction (v0.6.0)

```sh
# Single-chunk: corroded engraving (one or two letters illegible).
md repair md1q...
# stdout (text form):
#   # Repair report
#   #   md1 chunk 0: 1 correction at position 17: 'z' -> 'q'
#   md1q...   # corrected chunk on the last line

# Multi-chunk: variadic positional accepts every chunk of a chunked
# encoding in a single call.
md repair md1q... md1q... md1q...

# JSON envelope (cross-CLI parser reuse: the D27 `RepairJson` shape of
# `mnemonic repair --json` / `ms repair --json` / `mk repair --json`):
md repair --json md1q...

# Stdin (one chunk per line):
printf '%s\n%s\n' "$BAD_C0" "$BAD_C1" | md repair -
```

| Exit | Meaning |
|---|---|
| `0` | nothing to correct; inputs echoed unchanged (a complete card, or an incomplete chunk set whose chunks are all clean). |
| `16` | REPAIRED: a correction was applied and is verified by reassembly (a chunk set's content id), or will be when the rest of an incomplete set is reassembled. An incomplete set, or one chunk of a larger set, is corrected chunk by chunk and printed. |
| `20` | REPAIRED + UNVERIFIED (16 + 4): a correction to a single string that is not chunked; nothing checks it a second time, so verify the card before trusting it. |
| `22` | REPAIRED + UNVERIFIED + INVALID (16 + 4 + 2): a corrected string, or set, that this release does not read (stderr names the version and the accepted set). The corrected string is printed. |
| `2` | INVALID, nothing printed: ANY chunk exceeding BCH `t=4` capacity aborts the whole call (plan §1 D28; the failing chunk index is named on stderr), and so do a wrong HRP, a clean string that does not decode, a complete set that does not reassemble, a chunk set with a repeated, stray or extra chunk, and strings of an unread version that needed no correction. |
| `32` | IO: an input file that cannot be read, or stdout that cannot take the output (added to the code above). |
| `64` | a bad command line. |

JSON envelope schema (`schema_version: "1"`, `kind: "md1"`):

```json
{
  "schema_version": "1",
  "kind": "md1",
  "corrected_chunks": ["md1q..."],
  "repairs": [
    {
      "chunk_index": 0,
      "original_chunk": "md1q...",
      "corrected_chunk": "md1q...",
      "corrected_positions": [{"position": 17, "was": "z", "now": "q"}]
    }
  ]
}
```

Two fields are added only when they apply, after `kind` and before
`corrected_chunks`; a complete card's 0, 16 and 20 envelopes do not carry
them:

- `"not_a_card": {"kind": "<md-codec error>", "message": "..."}` at exit 22:
  why the corrected string is not a card (the name and shape `ms repair
  --json` uses).
- `"incomplete": true` for an incomplete chunk set or a lone chunk (exit 0
  or 16): the corrections are verified only when the rest of the set is
  reassembled.

On a failure (exit 2, 32 or 64) `md repair --json` prints nothing on stdout;
the error is on stderr.

`md repair` is the per-codec sibling of toolkit's `mnemonic repair`
(see `mnemonic-toolkit/docs/manual/src/40-cli-reference/41-mnemonic.md`
`## mnemonic repair`). It wraps `md_codec::decode_with_correction` from
md-codec v0.34.0+ and shares the D27 `RepairJson` envelope schema with the
other three CLIs (cross-CLI parser reuse); the two fields above are md's and
ms's additions to it.

`md repair` takes chunked-form md1 and non-chunked single-string md1 alike
(single strings since md-codec v0.35.0). A single string has no second
check, so its correction exits 20 and should be verified before use.

## Cargo features

| Feature | Default? | Purpose |
|---|---|---|
| `json` | yes | Enable `--json` output paths; pulls in `serde` + `serde_json`. |
| `cli-compiler` | no | Enable `md compile` and `md encode --from-policy` (pulls `miniscript/compiler`). |

## License

Dual-licensed, at your option, under the MIT License or the Unlicense
(SPDX `MIT OR Unlicense`) — see [`../../LICENSE`](../../LICENSE) and
[`../../UNLICENSE`](../../UNLICENSE).
