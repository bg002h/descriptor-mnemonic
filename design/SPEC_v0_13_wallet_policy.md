# SPEC v0.13 — wallet-policy-with-keys mode

Status: design-approved 2026-04-30. Pre-implementation; superseded by an
implementation plan.

This spec extends md1 v0.11 with concrete wallet keys (BIP 388 wallet
policy), preserving v0.11's bit-aligned wire and forward-compat semantics.
Pre-brainstorm input: `design/PRE_BRAINSTORM_v0_13_wallet_policy.md`.

## 1 Goal and scope

Encode BIP 388 wallet *policies* (template + concrete keys + origin), not
just templates. Preserve enough information to find the next address and
sign all addresses, while letting users elide as much as possible to keep
engravings small. Per-`@N` granularity throughout; different placeholders
may sit at different specification levels.

Out of scope: address-derivation logic, hardware-wallet PSBT integration,
non-mainnet coin support beyond the explicit-origin path. None of these
require wire-format changes.

## 2 Design pillars (locked from pre-brainstorm and brainstorm)

1. Assumed `path-from-master` = BIP-canonical for the top-level wrapper.
2. 16-cell design space: `master_fp × path-from-master × pubkey × use-site`,
   each axis independently elidable per `@N`.
3. Coin = mainnet (0) only as assumed; otherwise origin must be explicit.
4. Account = 0 only as assumed; otherwise origin must be explicit.
5. Account key on the wire = 69 bytes (4 parent fingerprint + 32 chain code +
   33 compressed pubkey), so that the card gives back the signer's own xpub
   text. `00000000`: the parent fingerprint is not known. It enters no
   identity (§5). `depth` and `child_index` are implied by origin path;
   `version` is implied by the network.
6. Optimize the dominant case (cell 7 = `[fp/path]xpub/<0;1>/*`).
7. Wallet-policy-mode dispatch is TLV-presence-driven, not header-bit-driven.
8. Wire encoding uses orthogonal per-axis TLVs; no header expansion.
9. Non-canonical wrappers (`sh(sortedmulti)`, `tr(@N, TapTree)`) force
   explicit origin per `@N`.
10. WalletPolicyId is a canonical-expanded hash, stable across elision on
    path/use-site, presence-significant on fp/xpub.

## 3 Wire format

### 3.1 Header

Unchanged from v0.11. `version = 0` (pre-1.0; we don't enumerate
generations until the v1.0 stability commitment).

### 3.2 New TLV tags

| Tag | Code | Body |
|---|---|---|
| `UseSitePathOverrides` | 0x00 | sparse `(idx, alts)` list (existing, v0.11) |
| `Fingerprints` | 0x01 | sparse `(idx, 4-byte fp)` list (existing, v0.11) |
| `Pubkeys` | **0x06** | sparse `(idx, 69-byte account key)` list |
| `OriginPathOverrides` | **0x03 (new)** | sparse `(idx, OriginPath)` list |

Tag 0x02 is retired: v0.13 first gave it to `Pubkeys`, with 65 bytes a key and
no parent fingerprint. It is never allocated again, and a reader treats it as
any tag that it does not know. `OriginPathOverrides` takes the next tag (0x03).

Each TLV body is a length-prefixed concatenation of records (per v0.11's
LP4-ext TLV framing). Each record begins with a `key_index_width`-bit
`idx` (1–4 bits, derived from N per v0.11 convention) followed by the
axis-specific value. Records pack until the TLV's bit-length is exhausted;
the inner value type is self-delimiting (e.g., `OriginPath::read` returns
when its own framing terminates). Within each TLV, idx values MUST be
strictly ascending — matching v0.11's existing `OverrideOrderViolation`
discipline for `UseSitePathOverrides`.

**Strict body bounding (v0.13.1, audit follow-up L3):** decoders MUST
read each TLV body with the `BitReader`'s `bit_limit` tightened to
`body_start + bit_len`. Any read that would advance past `bit_len`
errors with `BitStreamTruncated` (or any of the per-record validity
errors); silently consuming trailing slack past the declared body length
is forbidden, since it would corrupt the outer reader's cursor when
parsing the next TLV. See §3.5 for the broader invariant.

- `Pubkeys` value: 69 bytes = 4 parent fingerprint || 32 chain code ||
  33 compressed pubkey.
- `OriginPathOverrides` value: v0.11 `OriginPath` / `PathComponent` types
  (self-delimiting). Variable-length, hardened-or-not flagged BIP 32 path
  components. Emitted *only* when the encoded origin differs from the
  BIP-canonical for the wrapper. A wpkh wallet at the canonical
  `m/84'/0'/0'` emits no entry; a wpkh wallet at `m/84'/0'/5'` (account 5)
  emits the full path.
- `Fingerprints` value: 4 raw bytes.

### 3.3 Mode dispatch

A wire is in **wallet-policy mode** iff the decoded `Pubkeys` TLV contains
at least one entry. The check is a post-TLV-decode predicate; no header
bit, no scan-ahead. Older v0.11 decoders reading v0.13 wire preserve the
`OriginPathOverrides` and `Pubkeys` TLVs as unknown blobs per v0.11 D6
forward-compat — they round-trip but cannot interpret.

### 3.4 Forward-compat

v0.11's D6 unknown-TLV-preservation property carries forward unchanged. A
v0.14+ decoder reading v0.13 wire keeps unknown TLVs verbatim and emits
them on re-encode. v0.13 decoders reading v0.11 wire see no `Pubkeys` TLV
and stay in template-only mode.

### 3.5 Invariants (Option A; tripwires for future versions)

The following invariants are load-bearing for v0.13 wallet-policy mode.
Future versions that change them MUST audit the listed call sites
together — they share assumptions.

- **`path_decl` always populated.** Every v0.13 wire carries a
  `path_decl` whose `paths` resolves to a (possibly empty-component)
  `OriginPath` for every `@N`. The encoder substitutes
  `canonical_origin(wrapper_shape).unwrap()` into `path_decl` for
  canonical wrappers when no per-`@N` user path is supplied; for
  non-canonical wrappers, the encoder requires user-supplied paths
  (rejected at encode time per §6.3). Consequently, decoders and
  hash-input builders do **not** consult `canonical_origin` for path
  resolution at hash time — they read `OriginPathOverrides[idx]` if
  present, else `path_decl.paths` resolved per the `divergent_paths`
  flag. Affected call sites: `expand_per_at_n` (encoder canonical-fill)
  and `compute_wallet_policy_id` (hash input). Any change that elides
  `path_decl` on the wire requires re-introducing `canonical_origin`
  lookups at both sites.

- **TLV body strict-bound.** Each TLV body's reader MUST run with the
  `BitReader`'s `bit_limit` tightened to `start + bit_len` for the
  duration of the body loop. This prevents a malformed wire from
  silently advancing the outer reader's cursor past the declared body
  boundary. The specific error variant raised on a malformed body
  depends on the slack-bit pattern (`OverrideOrderViolation`,
  `BitStreamTruncated`, `PlaceholderIndexOutOfRange`, etc.) — what's
  normative is that rejection happens. Decoders MUST NOT silently
  accept trailing slack inside a TLV body.

- **`presence_byte` reserved bits.** The `WalletPolicyId`
  canonical-record preimage's `presence_byte` reserves bits 2..7. v0.13
  encoders MUST mask reserved bits to 0; v0.13 has no wire-side
  canonical-record parser, so the rejection helper
  `validate_presence_byte` is unreachable on v0.13 wire today and
  exists for future canonical-record consumers.

## 4 Canonical-origin map

For elided origin paths, the codec computes the canonical origin from the
top-level wrapper.

| Wrapper shape | Canonical `path-from-master` |
|---|---|
| `pkh(@N)` (single-key) | `m/44'/0'/0'` |
| `wpkh(@N)` (single-key) | `m/84'/0'/0'` |
| `tr(@N)` (single-key, key-path only — no `TapTree` body) | `m/86'/0'/0'` |
| `wsh` wrapping bare `multi` or `sortedmulti` | `m/48'/0'/0'/2'` ¹ |
| `sh(wsh(...))` wrapping bare `multi` or `sortedmulti` | `m/48'/0'/0'/1'` ¹ |
| `sh(sortedmulti)` (legacy P2SH multi) | **none — must be explicit** |
| `tr(@N, TapTree)` (taproot with script tree) | **none — must be explicit** |
| Any other shape — bare `sh(@N)`, bare `wsh(@N)`, `wsh(<miniscript>)`, `sh(<miniscript>)`, etc. | **none — must be explicit** |

The codec exposes `canonical_origin(wrapper) -> Option<OriginPath>`. `None`
return means the encoder must emit `OriginPathOverrides` entries for all
`@N` in those wrappers; the decoder rejects wires that omit them.

Coin (BIP 32 second component) = `0' / mainnet`; account = `0'`. Any
deviation forces full explicit origin via `OriginPathOverrides`.

¹ BIP 48 path layout is `m/48'/coin'/account'/script_type'`. The trailing
component (`2'` for segwit-multi, `1'` for nested-segwit-multi) is the
script-type field; account = `0'` is the third component.

## 5 Identity hashes

Three identity hashes total, each rendered as a 12-word BIP 39 phrase via
the existing `Phrase::from_id_bytes`.

### 5.1 Md1EncodingId (existing v0.11)

`SHA-256(full_wire_bytes)[0..16]`. Wire-level. Sensitive to TLV ordering,
padding, and elision choices. Stable for a specific engraving.

### 5.2 WalletDescriptorTemplateId (existing v0.11)

Hashes use-site-path-decl + tree + `UseSitePathOverrides` TLV bits. Captures
template + use-site shape only; ignores keys and origin. (See v0.11
`identity::WalletDescriptorTemplateId` for the exact construction.)

### 5.3 WalletPolicyId (new, v0.13)

Canonical-expanded hash. Stable across elision on path/use-site axes;
presence-significant on fp/xpub axes.

**Hash input** is the deterministic byte serialization, in order:

```
canonical_template_tree_bytes
||
for idx in 0..n (each unique placeholder index, ascending):
    canonical_record_for_@idx
```

where `n` is the placeholder count derived from the tree (one record per
unique `@N`, regardless of how many AST positions reference it), and each
`canonical_record_for_@idx` is:

```
[ presence_byte(1 byte)
| path_bit_len(LP4-ext varint) | path_bits  (zero-padded to byte boundary)
| use_site_bit_len(LP4-ext varint) | use_site_bits  (zero-padded to byte boundary)
| fp_4_bytes_if_present
| xpub_65_bytes_if_present ]
```

`presence_byte` bit 0 = `fp_present`, bit 1 = `xpub_present`, bits 2..7
reserved. Encoders MUST set reserved bits to 0. The reserved-bit
"decoders MUST reject" clause (`Error::InvalidPresenceByte`) is
forward-looking: in v0.13 the canonical-record preimage is hash-internal
(no parser ever consumes it from a wire), so the decoder rejection is
unreachable. The variant is defined now and `#[allow(dead_code)]`-marked
so future versions (v0.14+) that surface canonical-record bytes —
e.g., for cross-implementation verification or a new TLV — inherit a
ready validator and avoid `WalletPolicyId` collisions when reserved
bits are reallocated.

**Construction is precise to forbid encoder divergence.** The
`canonical_record_for_@idx` is built as follows, in this exact order:

1. Allocate a fresh `BitWriter` for the record-bitstream.
2. Write `path_bit_len` (LP4-ext varint), then `path_bits`
   (`OriginPath::write` output) into the bitstream.
3. Write `use_site_bit_len` (LP4-ext varint), then `use_site_bits`
   (`UseSitePath::write` output) into the same bitstream.
4. Finalize the bitstream via `BitWriter::into_bytes()`, which
   zero-pads to a whole-byte boundary.
5. Concatenate: `[ presence_byte ][ bitstream_bytes ][ fp_bytes? ][ xpub_bytes? ]`.

`fp_bytes` and `xpub_bytes` are appended as raw bytes only when their
respective presence bit is set; omitted entirely otherwise (no length
prefix, no zero-padding). The single byte-boundary pad after step 4 is
the only padding in the record.

`canonical_template_tree_bytes` is constructed analogously: write the
placeholder-form template's tree (no concrete keys, no TLV section) via
`tree::write_node` into a fresh `BitWriter`, then `into_bytes()` to
zero-pad to a whole-byte boundary. The output includes the wrapper tag,
so wrapper context is part of the hash and policies on different
wrappers cannot collide on identical per-`@N` records.

`path_bit_len` / `use_site_bit_len` are LP4-ext varints in *bits* (not
bytes), counting only the bits of the value field that immediately
follows them.

`OriginPath::write` and `UseSitePath::write` are required to be functions
(one input value → one byte sequence). Per Option A (§3, path_decl
semantics), `path_decl` is always populated on the wire: encoders write
`canonical_origin(wrapper_shape).unwrap()` into `path_decl` for canonical
wrappers when the user supplies no per-`@N` path; non-canonical wrappers
must be supplied explicitly per §6.3. `compute_wallet_policy_id` then
reads `path_decl` (or `OriginPathOverrides[idx]` if present) at hash
time — `canonical_origin` itself is *not* consulted during
WalletPolicyId construction. Use-site path follows the same shape: the
descriptor's `use_site_path` field carries the standard multipath default
unless `UseSitePathOverrides[idx]` overrides it. Two encoders
implementing this spec produce byte-identical canonical-record bytes for
the same logical wallet.

Field omission rules:

- `fp_present = 0` ⟹ `fp_4_bytes_if_present` is **omitted entirely** (zero
  bytes contributed).
- `xpub_present = 0` ⟹ `xpub_65_bytes_if_present` is **omitted entirely**.
- `path_bits` and `use_site_bits` are always present in canonical form
  (see below).

The other
two axes (path, use-site) are always present in canonical form because
their elided cases have canonical defaults:

- Path elided ⟹ fill in `canonical_origin(wrapper)`. If the wrapper has no
  canonical, the original wire was forced explicit (§4), so a path is
  always present.
- Use-site elided ⟹ fill in `<0;1>/*` (`standard_multipath`).

**Hash output:** `SHA-256(canonical_input)[0..16]`.

**Property: stability across origin-elision.** A user who engraves with
assumed-BIP-84 origin and another who explicitly encodes `m/84'/0'/0'`
produce identical canonical records → identical WalletPolicyId.

**Property: presence-significance on fp/xpub.** A user with no master_fp
and no concrete xpub (template-only) produces a different WalletPolicyId
than a user with both — by design, since they describe genuinely different
levels of policy specification.

**Edge case — partial keys.** `@0` with fp+xpub and `@1` without
produces presence_bytes 0b11 and 0b00 respectively. WalletPolicyId is
distinct from both "all keys present" and "all keys absent" cases.

## 6 Validation rules

### 6.1 Placeholder ordering (BIP 388)

The encoder canonicalizes placeholder indices so `@i` first appears in
the tree before `@j` for `j > i`. The decoder validates the same;
violations → `Error::PlaceholderFirstOccurrenceOutOfOrder { expected_first: u8, got_first: u8 }` (inherited from v0.11; richer payload than the placeholder-spec name).

This applies to v0.11 wires too (it was implicit in template-only mode),
but is now explicit in the v0.13 spec because TLV-driven keys make
ordering a wire-format concern, not just a tree-shape concern.

### 6.2 Index range

Every `(idx, ...)` entry in any TLV must have `idx < N`, where N is the
placeholder count derived from the tree. Out-of-range entries →
`Error::PlaceholderIndexOutOfRange`.

### 6.3 Required explicit origin

A wrapper is "non-canonical" if `canonical_origin(wrapper_shape)` returns
`None`. The wrapper *shape* is the relevant input — not just the
top-level tag — because `tr` admits two shapes:

- `tr(@N)` (key-path only, no `TapTree` body) → canonical `m/86'/0'/0'`.
- `tr(@N, TapTree)` (script-path with `TapTree`) → no canonical, must be
  explicit.

For non-canonical shapes, if any `@N` has no `OriginPathOverrides` entry,
decode fails with `Error::MissingExplicitOrigin { idx: u8 }`. Single-key
wrappers without a BIP-canonical (e.g., bare `wsh(@N)` or `sh(@N)`) are
also non-canonical.

### 6.4 xpub validity

`Pubkeys` xpub bytes consist of a 32-byte chain code followed by a
33-byte compressed pubkey. The chain code is unvalidated (chain codes
are arbitrary 32-byte values per BIP 32). Only the 33-byte pubkey field
is checked: failure to decode as a valid secp256k1 point fails with
`Error::InvalidXpubBytes { idx: u8 }`.

### 6.5 Sparseness allowed

Sparse TLVs are valid: a v0.13 wire may have keys for some `@N` and not
others (cell 1/3/7 mixed). WalletPolicyId reflects the per-`@N`
specification level via presence_byte.

## 7 Decoder dispatch

The v0.13 decoder reads in this order:

1. Header per v0.11 §3.1 → `version=0`, `divergent_paths`, `n`,
   `key_index_width`.
2. Tree → `n` placeholders.
3. TLV section → populates per-axis sparse maps.
4. **Mode predicate**: wallet-policy mode = `!Pubkeys.is_empty()`.
5. Per-`@N` axis resolution: TLV entry if present; else BIP-canonical
   default for path/use-site; else absent for fp/xpub.
6. Validate (§6).
7. Compute identity hashes lazily (Md1EncodingId on raw wire bytes;
   template + policy IDs on canonicalized inputs).

## 8 Error variants

Additive variants on `Error`:

- `MissingExplicitOrigin { idx: u8 }`
- `PlaceholderIndexOutOfRange { idx: u8, n: u8 }`
- `InvalidXpubBytes { idx: u8 }`
- `PlaceholderFirstOccurrenceOutOfOrder { expected_first: u8, got_first: u8 }` (already shipped in v0.11; v0.13 inherits)
- `InvalidPresenceByte { reserved_bits: u8 }` (WalletPolicyId hash input
  validation only — never appears on the wire itself)

## 9 Test coverage (informative)

- Smoke: 1-of-1 cell-7 round trip; 2-of-3 cell-7 round trip; 1-of-1 cell-1
  (template-only) decoded by v0.13 decoder, treated as v0.11-equivalent.
- Canonicalization: encode `wpkh(@0)` with assumed origin, encode same with
  explicit `m/84'/0'/0'`, assert identical WalletPolicyId.
- Partial keys: 2-of-3 with `@0` cell-7, `@1` cell-1, `@2` cell-1 round
  trips; WalletPolicyId distinct from full cell-7 version.
- Forced explicit: encode `sh(sortedmulti(...))` with assumed origin →
  decoder error (`MissingExplicitOrigin`). Under Option A, the encoder
  accepts but the decoder validates as defense in depth (per §6.3).
- Cross-version: v0.11 decoder reads v0.13 wire, preserves `Pubkeys` and
  `OriginPathOverrides` as unknown blobs, round-trips back to identical
  bytes.
- BIP 388 ordering: decoder rejects wires with placeholder ordering
  violations.
- Divergent-paths × wallet-policy: a wpkh wallet with `divergent_paths=1`
  AND per-`@N` `OriginPathOverrides` round-trips, and its WalletPolicyId
  is stable when the same logical wallet is re-encoded with assumed paths
  where canonical (where applicable).
- Multi-chunk wallet-policy: a 2-of-3 cell-7 wallet (~5–7 codex32 chunks)
  splits, reassembles, and round-trips end-to-end; ChunkSetId is derived
  consistently across chunks.
- v0.11 forward-compat byte-exactness: re-encoding a v0.13 wire through a
  v0.11 decoder produces byte-identical output to the original wire.
- Bare-`wsh(@N)` / bare-`sh(@N)` forced explicit: encoder rejects
  attempts to elide origin for single-key non-canonical wrappers; decoder
  rejects wires without `OriginPathOverrides` for such wrappers.
- `tr` shape disambiguation: `tr(@N)` round-trips with assumed BIP 86
  origin; `tr(@N, TapTree)` requires explicit origin even with the same
  outer tag.

## 10 References

- BIP 32, 380, 386, 388, 389
- v0.11 SPEC (historical, with v0.12.1 hot-fix appendix): `design/SPEC_v0_11_wire_format.md`
- v0.11 BRAINSTORM: in-tree at `design/BRAINSTORM_v0_11_wire_format.md`
- Pre-brainstorm: `design/PRE_BRAINSTORM_v0_13_wallet_policy.md`
- Upstream miniscript blockers (gate downstream consumption if/when
  wallet-policy materializes through `miniscript::WalletPolicy`):
  - `rust-miniscript#935` — hash-terminal support
  - `rust-miniscript#936` — `template()` / `key_info()` accessors
  - `rust-miniscript#934` — `set_key_info` AST-vs-placeholder ordering
