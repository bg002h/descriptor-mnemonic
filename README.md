# Mnemonic Descriptor (MD)

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Every version published so far is an early build, including
> those that GitHub or this page calls a release. Backward compatibility is not
> guaranteed: a later build may change commands, file formats and card formats,
> and may not read what an earlier one made. Nor is it guaranteed that the
> software and its downloads stay available.

> **Note**: This crate was renamed from `wdm-codec` (HRP `wdm`) to `md-codec` (HRP `md`) in v0.3.0. See [`MIGRATION.md`](./MIGRATION.md#v02x--v030) for upgrade guidance and [`CHANGELOG.md`](./CHANGELOG.md) for the v0.3.0 entry. The repository URL is unchanged.

> **Status: Pre-Draft, AI + reference implementation, awaiting human review.**
> This specification was produced by an AI assistant in collaboration with
> the author, and is shipped alongside a working reference implementation
> split across two Rust crates (`MIT OR Unlicense`): the codec library at
> [`crates/md-codec/`](crates/md-codec/) and the `md` CLI at
> [`crates/md-cli/`](crates/md-cli/), with committed test vectors for the
> current wire format, `md1` version 1 (`design/VERSIONS.md`). The spec and impl have
> not yet been reviewed end-to-end by a human or by the broader bitcoin
> community. Tag values, header layout, HRP, and structural decisions
> remain subject to change pending that review. Treat as a working sketch
> with concrete artifacts, not a finalized spec.

A specification for backing up bitcoin wallet policies on durable media
(paper, steel) in a form that is compact, hand-transcribable, and
strongly error-correcting.

MD is to **wallet structure** what BIP 39 is to **seed entropy**: a
canonical engravable backup format. Where a 24-word BIP 39 phrase
restores a wallet's keys, an MD string restores a wallet's spending
policy — the miniscript template, the derivation paths and, on a card
made with keys, the cosigners' extended public keys.

> **Scope note (v0.6+):** MD is *neutral* on hardware-signer compatibility.
> An MD-encoded backup is structurally well-formed if and only if the
> policy parses under BIP 388 + BIP 379; whether the policy is signable
> on a particular hardware signer is a separate concern handled by
> wallet software (above MD) and by signer firmware (below MD). The
> responsibility chain is: wallet software constructs a signer-compatible
> policy → MD encodes it losslessly → user recovers → recovery wallet
> pairs with matching signer to spend. **You are responsible for
> ensuring your policy is signable on your target signer.** See the
> BIP draft §"Signer compatibility (informational)" for the full
> framing.

## What this repository contains

```
.
├── bip/
│   ├── README.md                                  ← BIP draft index
│   └── bip-mnemonic-descriptor.mediawiki          ← the formal BIP draft
├── crates/
│   ├── md-codec/                                  ← Rust reference codec library (v0.16+: library-only)
│   ├── md-cli/                                    ← `md` CLI binary (v0.1+; ships the binary extracted from md-codec 0.15.x)
│   └── xtask/                                     ← maintainer tasks (coordinator verdict table generation)
├── design/
│   ├── POLICY_BACKUP.md   ← design rationale, decisions log, open items
│   ├── PRIOR_ART.md       ← survey of related encoding schemes
│   ├── CORPUS.md          ← reference miniscript test corpus
│   ├── FOLLOWUPS.md       ← deferred items + closure log
│   └── agent-reports/     ← per-phase Opus review reports
├── docs/                  ← JSON schema and reproducible-build verification
├── scripts/               ← repo scripts (catalog: scripts/README.md)
├── LICENSE
├── UNLICENSE
└── README.md
```

## Where to start reading

- **For format users / implementers:** `bip/bip-mnemonic-descriptor.mediawiki` is the canonical spec.
- **For the codec library:** [`crates/md-codec/README.md`](crates/md-codec/README.md) — quickstart and library API.
- **For the `md` CLI:** [`crates/md-cli/README.md`](crates/md-cli/README.md) — install instructions, subcommand reference, network selection.
- **For why the spec is the way it is:** `design/POLICY_BACKUP.md` documents the design decisions and tradeoffs in detail.
- **For comparison with existing formats:** `design/PRIOR_ART.md`.
- **For what real miniscripts look like under MD encoding:** `design/CORPUS.md` and the locked test vectors at `crates/md-codec/tests/vectors/` (per-shape `{template, phrase.txt, bytes.hex, descriptor.json}` quadruples; manifest is `MANIFEST` in `crates/md-codec/src/test_vectors.rs`).

## Man pages

`md` ships man pages generated from its own clap definition — the same source as `--help` — so they cannot drift from the binary. Three ways to install them:

1. **Automatic (default).** The [constellation installer](https://github.com/bg002h/mnemonic-toolkit) installs them alongside the binary into `~/.local/share/man/man1` — no sudo, no system files:

   ```sh
   sh -c "$(curl -fsSL https://raw.githubusercontent.com/bg002h/mnemonic-toolkit/master/scripts/install.sh)"
   ```

   Then `man md` works (and `man md-<subcommand>` for each subcommand). Pass `--no-man` to skip, or `--man-dir <dir>` to relocate.

2. **By hand.** If you installed the binary directly (`cargo install`), emit them yourself:

   ```sh
   md gen-man --out ~/.local/share/man/man1
   ```

3. **Download.** Each release attaches a `md-man.tar.gz` asset — extract it into your manpath.

If `man md` can't find them (older `man-db`, or macOS/BSD `man` that doesn't auto-read `~/.local/share/man`): `man -M ~/.local/share/man md`.

## What MD is for

Bitcoin wallets that use arbitrary miniscript spending policies — multisig, timelocks, decaying conditions, inheritance schemes — must back up the policy structure separately from the seed. The seed alone is insufficient to recover funds because the wallet doesn't know what spending conditions to enforce.

Existing approaches (JSON exports, Liana `.bed` files, Coldcard multisig configs, Bytewords/UR) all have shortcomings for the durable-storage case: they're too verbose for engraving, lack strong error correction, depend on digital infrastructure, or don't cover arbitrary miniscript.

MD addresses this with:

- **Codex32-derived encoding** (BIP 93 BCH error correction; bech32 alphabet)
- **Compact bytecode** for BIP 380 descriptors and BIP 388 wallet policies (extending `descriptor-codec`)
- **Multi-string chunking** for up to 64 chunks per card. Keep every chunk together for recovery.
- **Substitution correction** for up to four symbols per chunk with `mnemonic repair`. A partial set still needs the missing chunks. Check the recovered policy and addresses against an independent record.

## What's covered in v0

The current scope (the BIP draft's §"Top-level descriptor scope" is normative):

- Top-level `wpkh()`, `wsh()`, `sh(wpkh())`, `sh(wsh())` and `tr()` (key-path only or with a script tree) are the primary shapes; `pkh()` and legacy `sh()` forms are decoded too, so any card a user engraved can be read back (the encoder warns on legacy P2SH).
- Shared paths (all `@i` placeholders on one derivation path) **and per-`@N` divergent paths** (one path per placeholder, in placeholder-index order) — v0.10+
- A keyless Template Card (the policy only), or a keyed card that carries the cosigners' xpubs, fingerprints and origins in its TLV section (`md encode --key`, the "K" form below). A key can also travel on its own `mk1` card (the sibling `mnemonic-key` format) and be seated onto a keyless card (the "S" form below).

This covers single-key wallets, all common multisig configurations (including those where each cosigner derives from a distinct BIP 48 account), decaying multisig, simple inheritance, and timelock-based recovery — the Liana wallet templates and typical Coldcard self-custody setups. **Not covered: a Liana wallet with one and the same signer in the everyday path and in the recovery path**, which is how an ordinary single-signer Liana wallet can be set up. `md` refuses it, because a template of this format names each key once; keep Liana's own backup of such a wallet.

The standalone Xpub Card the early drafts planned is the job of `mk1` now. Per-`@N` divergent paths shipped in v0.10 (`Tag::OriginPaths`); the current wire format is **`md1` version 1** (`design/VERSIONS.md`). v0.30 was a clean break from v0.x (see `design/SPEC_v0_30_wire_format.md`, [`CHANGELOG.md`](CHANGELOG.md), and [`MIGRATION.md`](MIGRATION.md)). v0.32 (2026-05-11) replaced the v0.14-era 5-shape address-derivation allow-list with a generic AST → `miniscript::Descriptor` converter, covering every BIP-388-parseable shape.

## Moving between wallet forms

The same wallet lives in four forms, and `md` converts between them rather than treating each as a dead end:

- **D** — a concrete descriptor (keys and origins inline);
- **T** — a BIP-388 template plus per-slot keys and origins as flags;
- **S** — the split backup: a keyless `md1` policy card plus one `mk1` key card per slot, each distributable on its own;
- **K** — a single keyed `md1` card carrying template and keys together.

```sh
md descriptor <keyless md1 phrases…> --from-mk1 <mk1…>          # S → descriptor
md address    <keyless md1 phrases…> --from-mk1 <mk1…>          # S → addresses
md decompose  "<descriptor>" --emit commands                    # D → the mint commands for BOTH routes (K, and S)
md descriptor --template "<template>" --key "@0=[fp/path]xpub…" # T → descriptor
```

Seating an `mk1` card onto a keyless card is the funds-shaped step: a keyless card names its slots by **origin**, not by order, and a wrong seat reconstructs a *different wallet* rather than failing. A key card can name its wallet by its **tie** (four bytes made from its keys and its scripts): `md` compares the wallet the keys make with the wallet the cards name, refuses when no card names it (`--accept-tie-mismatch` goes on), and lets the tie choose when more than one order fits. When a card names another wallet, or no card names one, `md` warns and shows the first two addresses. Without a tie to choose by, `md` seats only when every possible assignment composes the same wallet, and otherwise refuses, naming the cards, the slots and the remedies — including `--seat '@i=<chunk-set-id>'` to decide one slot by hand. If two or more DIFFERENT key cards were minted sharing one stamped chunk-set id — a mint defect, an attack, or a deliberate choice — `md` auto-separates them (each card's own integrity check verifies it) and seats them, with a note naming the possibilities neutrally; `--seat` then binds one specific carrier with `@i=<chunk-set-id>#<k>`, using the `#<k>` ordinal a collided card's own label carries. Genuinely ambiguous separations refuse rather than guess. Keyed (compact, monolithic) and split (distributable custody) are peers, and the converter recommends neither. Moving BETWEEN those two is not something it does today: `md decompose` reaches either from a descriptor, but S → K is blocked (a card composes depth-0 xpubs, `md encode --key` admits only depth 3/4 — filed) and K → S is a declared non-goal.

Which conversions work today is the "in \ out" matrix, kept byte-identical in four homes — [`design/BRAINSTORM_wallet_form_converter.md`](design/BRAINSTORM_wallet_form_converter.md), [`design/SPEC_wallet_form_converter.md`](design/SPEC_wallet_form_converter.md), [`design/IMPLEMENTATION_PLAN_wallet_form_converter.md`](design/IMPLEMENTATION_PLAN_wallet_form_converter.md) and `crates/md-cli/src/seat/mod.rs`, machine-checked by `scripts/matrix-identity-check.sh` — the spec is the normative copy. The flags are in [`CHANGELOG.md`](CHANGELOG.md).

## Status

This specification is in **Pre-Draft, AI + reference implementation, awaiting human review** status. The structure of the spec is in place and a reference implementation ships at [`crates/md-codec/`](crates/md-codec/) with its tests run in CI (`cargo nextest run --locked`). Independent human review of both the spec and the impl is the remaining gate. Open spec questions are tracked in `design/POLICY_BACKUP.md` §8; deferred work is tracked in [`design/FOLLOWUPS.md`](design/FOLLOWUPS.md).

The Rust reference implementation implements the current scope:

- Full encode → bytecode → chunking → codex32 → BCH-checksummed string round-trip.
- Decode pipeline.
- Unit + integration tests across the workspace, including corpus round-trips, negative conformance vectors, hand-AST defensive coverage, and BCH encode, decode and error-correction tests (`crates/md-codec/tests/bch_*.rs`).
- `md1` version 1 (`design/VERSIONS.md`) wire-format test vectors locked in `crates/md-codec/tests/vectors/` (per-shape quadruples; manifest `MANIFEST` in `crates/md-codec/src/test_vectors.rs`).
- `Descriptor::derive_address` (v0.32+, feature `derive`, default-on) covers every BIP-388-parseable shape via the generic AST → `miniscript::Descriptor` converter at `crates/md-codec/src/to_miniscript.rs`.
- An `md` CLI (in [`crates/md-cli/`](crates/md-cli/)) — `encode`, `decode`, `verify`, `inspect`, `bytecode`, `address`, `descriptor`, `decompose`, `compose`, `shape-key`, `repair`, `vectors`, `gui-schema`, `gen-man` (the full table is [`crates/md-cli/README.md`](crates/md-cli/README.md)) — plus `compile` and an `encode --from-policy` mode (behind the opt-in `cli-compiler` feature) wrapping rust-miniscript's policy compiler.
- No signer-subset validator ships here: signer compatibility is the wallet's and the signer's concern (BIP draft §"Signer compatibility (informational)").

The `Draft` status (the first formal BIP 2 status) will be claimed only after the spec has been reviewed by at least one human contributor end-to-end.

The next development steps are tracked in `design/POLICY_BACKUP.md` §10:

1. ~~Reference implementation (Rust)~~ — done; see `crates/md-codec/`.
2. ~~Concrete test vectors for the corpus~~ — done; locked in `crates/md-codec/tests/vectors/`.
3. Implementation experience to refine the spec
4. Submission to bitcoin-dev for community review
5. Formal BIP submission

## Verifying your download

The release `md-<version>-x86_64-linux-musl.tar.gz` and `…-aarch64-linux-musl.tar.gz`
binaries are **reproducible** — bit-for-bit rebuildable from source. Each release
attaches `SHA256SUMS.x86_64`, `SHA256SUMS.aarch64`, and `PROVENANCE.<arch>.txt`.

**Integrity** (did my download arrive intact?):

```sh
sha256sum -c SHA256SUMS.x86_64      # or SHA256SUMS.aarch64
```

**Origin** (did the project publish these checksums?): from the first release built by the signing
workflows on, every checksum file is signed with
[minisign](https://jedisct1.github.io/minisign/) by the m-format constellation's
release key (key id `EF2B8D34D8409754`, shared by every constellation repo):

```text
RWRUl0DYNI0r72HYC0ou+T/7pHEf0km3a8RWHwqGwZmIEMWtiSd4k0B5
```

| your download | checksum file | its signature |
|---|---|---|
| Linux x86_64 / aarch64, static musl (`md-<ver>-<arch>-linux-musl.tar.gz`) | `SHA256SUMS.x86_64` / `SHA256SUMS.aarch64` | `SHA256SUMS.x86_64.minisig` / `SHA256SUMS.aarch64.minisig` |
| Linux x86_64 / arm64, glibc (`md-<ver>-linux-amd64.tar.gz`, `…-linux-arm64.tar.gz`) | `SHA256SUMS.portable` | `SHA256SUMS.portable.minisig` |
| macOS amd64 / arm64, Windows amd64 | `SHA256SUMS.portable` | `SHA256SUMS.portable.minisig` |

Verify the signature first, then the checksum it vouches for:

```sh
minisign -Vm SHA256SUMS.x86_64 -P RWRUl0DYNI0r72HYC0ou+T/7pHEf0km3a8RWHwqGwZmIEMWtiSd4k0B5
sha256sum -c SHA256SUMS.x86_64 --ignore-missing
```

**Look at the version too.** `minisign` prints a line
`Trusted comment: md descriptor-mnemonic-md-cli-v<ver> <checksum file>`. Check
that `<ver>` is the release you meant to download. Every signed release uses the
same key, so an older one offered in its place passes both commands. If the line
names another version, or none, do not use the files.

(Swap in the checksum file for your platform from the table. On macOS, where
`sha256sum` is usually absent, use `shasum -a 256 -c <file> --ignore-missing`.) A signature
proves who published the checksums; the checksum alone proves only that the
download is intact. Releases from before signing began have no `.minisig`.
The toolkit's `scripts/install.sh` runs these two commands for you when `minisign` is
installed.

**Provenance** (was it really built from this source — no hidden changes?):
independently rebuild and confirm you get the *same* hash. See
[`docs/verify-reproducibility.md`](docs/verify-reproducibility.md) for the exact
steps — in brief: `git checkout` the release commit (from `PROVENANCE.<arch>.txt`),
`docker pull ghcr.io/bg002h/repro-musl-descriptor-mnemonic@sha256:<digest>` (the
pinned, public build image), rebuild offline, and compare to `SHA256SUMS.<arch>`.
A match proves the published binary came from this source.

**Scope:** the static-musl Linux **x86_64** and **aarch64** `md` binaries.
(gnu, macOS/Windows, and the GUI are not yet reproducible.) Note: a local
`cargo install` / `install.sh` build is *not* bit-for-bit reproducible — the
guarantee is for the published container-built release tarballs.

## License

The specification text in this repository and the reference implementation
in `crates/md-codec/` and `crates/md-cli/` are dual-licensed, at your option,
under either the [MIT License](LICENSE) or the [Unlicense](UNLICENSE)
public-domain dedication — SPDX `MIT OR Unlicense`.

## Contact

bg002h · `bcg@pm.me`

## Related work

- [BIP 388 — Wallet Policies for Descriptor Wallets](https://github.com/bitcoin/bips/blob/master/bip-0388.mediawiki)
- [BIP 93 — codex32](https://github.com/bitcoin/bips/blob/master/bip-0093.mediawiki)
- [BIP 380 — Output Descriptors](https://github.com/bitcoin/bips/blob/master/bip-0380.mediawiki)
- [Pieter Wuille's miniscript reference](https://bitcoin.sipa.be/miniscript/)
- [`descriptor-codec` (Josh Doman)](https://github.com/joshdoman/descriptor-codec)
- [Liana wallet (Wizardsardine)](https://github.com/wizardsardine/liana)
