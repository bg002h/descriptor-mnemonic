# BIP draft

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Backward compatibility and availability are not guaranteed.

This directory contains the formal specification for the Mnemonic Descriptor
(MD) format in BIP MediaWiki format.

- [`bip-mnemonic-descriptor.mediawiki`](bip-mnemonic-descriptor.mediawiki) — the spec.

## Status

The BIP is in **Pre-Draft, AI only, not yet human reviewed** status. It has
not been assigned a BIP number; the placeholder `BIP: ?` will be replaced
once the spec is mature enough for community review and submission to the
BIP editor. The standard BIP 2 status `Draft` will be claimed only after
end-to-end human review.

## Reference implementation

A Rust reference implementation lives in
[`../crates/md-codec/`](../crates/md-codec/) and locks the v0.30 wire
format. It includes:

- Encode and decode pipelines.
- Unit + integration tests, including corpus round-trips and negative
  conformance vectors.
- BCH encode, decode and error-correction tests (`tests/bch_*.rs`).
- Locked test vectors in
  [`../crates/md-codec/tests/vectors/`](../crates/md-codec/tests/vectors/)
  (per-shape files) that cross-implementations can consume directly. The
  manifest is `MANIFEST` in
  [`../crates/md-codec/src/test_vectors.rs`](../crates/md-codec/src/test_vectors.rs).

See the crate's [`README.md`](../crates/md-codec/README.md) for a
quickstart, and [`../crates/md-cli/README.md`](../crates/md-cli/README.md)
for the `md` CLI reference.

## See also

- [`../design/POLICY_BACKUP.md`](../design/POLICY_BACKUP.md) — design
  rationale and open decisions.
- [`../design/PRIOR_ART.md`](../design/PRIOR_ART.md) — survey of related
  encoding schemes.
- [`../design/CORPUS.md`](../design/CORPUS.md) — reference miniscript
  test corpus.
