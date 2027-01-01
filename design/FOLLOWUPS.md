# Follow-up tracker

Single source of truth for items that surfaced during a review or implementation pass but were not fixed in the same commit. Replaces the previous practice of scattering follow-ups across decision docs, commit messages, inline TODOs, and conversation history.

## How to use this file

**Format for each entry:**

```markdown
### `audit-2026-06-10-backlog` — verified findings from the first independent Fable constellation audit

- **Surfaced:** 2026-06-10, the 23-agent read-only architecture audit (find → adversarial-verify → synthesize). 48 verified findings constellation-wide (0 critical); this repo's share below. **Full report + per-finding detail (claim/evidence/fix/disposition):** `../../mnemonic-toolkit/design/agent-reports/constellation-architecture-audit-2026-06-10.md` (committed in the toolkit repo). Promote any line to its own `### <id>` entry when worked; resolve here as fixed.
- **This repo's verified findings (4):**
  - **[obs → RESOLVED md-codec 0.35.3, 2026-06-12]** `md-codec-accepts-mixed-case-bip173-leniency` — md-codec decoded per-char-lowercased, accepting MIXED-case md1 strings BIP-173 rejects. FIXED: a case-uniformity gate (`codex32::is_mixed_case`) rejects mixed at BOTH decode boundaries — `unwrap_string` (decode_md1_string + reassemble) and `parse_chunk_symbols` (decode_with_correction). All-upper (QR form) + all-lower unaffected; cross-chunk heterogeneity (per-string BIP-173) preserved. `Error::Codex32DecodeError` reused (no new variant — the toolkit's exhaustive friendly-match). PATCH; tests `tests/mixed_case_reject.rs` (8 cells). Toolkit tail: the v0.53.3 characterization test `cli_hrp_case_insensitive.rs::inspect_mixed_case_md1_accepted_characterization` INVERTS on the 0.35.3 pin bump. Residual (separate FOLLOWUP): a richer structured toolkit `repair.rs` pre-gate error + the ms1/mk1 pre-gate symmetry audit.
  - **[minor]** `taptree-leaf-validator-shallow` — The tap-script-tree leaf validator descends only through Tag::TapTree internal nodes; for any non-TapTree node it treats the node as a leaf and checks ONLY that node's own root tag against is_forbidde (`crates/md-codec/src/validate.rs:145-169`)
  - **[obs]** `multi-a-key-count-capped-at-32` — The multi-family wire layout encodes (k-1) and (n-1) in 5 bits each, so both k and n are limited to 1..=32. On encode, write_node validates (1..=32).contains for k and indices.len() and rejects larger (`crates/md-codec/src/tree.rs:106-121, crates/md-codec/src/tree.rs:226-237`)
  - **[obs]** `sortedmulti-a-derive-gap-fenced` — A tr(sortedmulti_a(...)) md1 string encodes (tag 0x09), decodes back to the AST cleanly and passes decoder validation, but to_miniscript_descriptor cannot build an address because the pinned rust-mini (`crates/md-codec/src/to_miniscript.rs:584-586`)
  - **[obs]** `tlv-rollback-7bit-tolerance` — On any TLV parse failure the decoder rolls back and treats the trailing bits as padding when remaining_at_entry_start <= 7. The codex32 single-string path only ever leaves <=4 bits of symbol-padding,  (`crates/md-codec/src/tlv.rs:286-302`)
- **Status:** open (backlog index; individual items dispositioned in the report).
- **Tier:** audit-backlog.

### `<short-id>` — <one-line title>

- **Surfaced:** Phase X.Y review of commit <SHA>, or "inline TODO at <file>:<line>"
- **Where:** `<file>:<line>` or "design — Cargo.toml `[patch]` block"
- **What:** 1–3 sentences describing the gap or improvement opportunity
- **Why deferred:** the reason it didn't ship in the original commit
- **Status:** `open` | `resolved <COMMIT>` | `wont-fix — <one-line reason>`
- **Tier:** `v0.1-blocker` | `v0.1-nice-to-have` | `v0.2` | `cross-repo` | `v1+` | `external`
```

The `<short-id>` is a stable handle (e.g., `5d-from-impl`, `5e-checksum-correction-fallback`, `p10-miniscript-dep-audit`). Reference this id from commit messages when you close the item: `closes FOLLOWUPS.md 5d-from-impl`.

## Conventions for adding items

**During a review subagent run:** the reviewer should append to this file (with a small entry per minor item) and reference it in their report. Reviewers in parallel batches must not write to this file simultaneously — the controller appends afterwards from the consolidated reports.

**During an implementer subagent run:** if the implementer notices a side concern they explicitly chose not to fix in their commit, they append an entry here in the same commit. This keeps the deferral visible.

**During controller (main-thread) work:** when wrapping a task, the controller verifies all minor items from that task's reviews are either resolved or recorded here.

**Persisting agent reports to disk (durable audit trail):** in addition to FOLLOWUPS.md, every implementer or reviewer subagent that produces a commit MUST also save its full final report (the verbatim text the agent returns to the controller) to `design/agent-reports/<filename>.md` per the file-naming convention in `design/agent-reports/README.md`. This protects against the controller losing minor items between conversation sessions: the raw report is durable on disk, and the post-batch FOLLOWUPS.md aggregation can re-read agent reports if the controller's working memory missed something. For parallel-batch dispatches, each agent saves to a distinct filename (no merge conflicts since filenames embed the bucket id).

**When closing an item:** change `Status:` to `resolved <COMMIT>` (where `<COMMIT>` is the short SHA of the fix). Do not delete the entry — closure history is informative for future reviewers. After 6+ months of resolved entries, a separate cleanup pass can archive them to `FOLLOWUPS_ARCHIVE.md`.

## Tiers (definitions)

- **`v0.1-blocker`**: must fix before tagging `wdm-codec-v0.1.0` (Phase 10). Failing to fix = ship blocked.
- **`v0.1-nice-to-have`**: should fix before v0.1 if time permits, but won't block release. Document the deferral in v0.1's CHANGELOG/README if shipped.
- **`v0.2`**: explicitly deferred to v0.2 by a phase decision or spec note. Tracked here for visibility; no v0.1 fix expected.
- **`v0.15.2`**: low-severity findings deferred from v0.15.1 spec/plan/per-phase reviews. Targeted for the next patch release. Each entry cites the source review report under `design/agent-reports/v0.15.1-*.md`.
- **`cross-repo`**: depends on coordination with sibling repo(s) (`mnemonic-key`, `mnemonic-secret`, future `mnemonic-toolkit`). Mirrored by a companion entry in the affected sibling's `design/FOLLOWUPS.md`; both entries cite each other.
- **`v1+`**: deferred indefinitely. May be revisited only as part of a major version revision.
- **`external`**: depends on work outside this repo (e.g., upstream PR merging).

---

### `display-grouping-render-strip-v1` — ✓ RESOLVED (full cycle shipped; reconciled 2026-06-22) — standardized mstring display-grouping (`md-codec` `render_grouped`/`strip_display_separators`; `md` CLI flags + intake strip)

- **Surfaced:** 2026-06-15, the cross-constellation **mstring display-grouping** cycle (P1 = descriptor-mnemonic). User-requested standardization of `ms1`/`mk1`/`md1` display output across all four CLIs (`mnemonic`/`md`/`ms`/`mk`).
- **Where:** `crates/md-codec/src/encode.rs` (`render_grouped`, `strip_display_separators`, `is_display_separator`; `render_codex32_grouped` now a thin hyphen wrapper); `crates/md-cli/src/cmd/mod.rs` (`strip_md1_inputs`); `md encode` flags in `crates/md-cli/src/main.rs`; intake strip on all six md1-intake surfaces (`cmd/{decode,bytecode,verify,inspect,address,repair}.rs`); canonical vectors `design/display-grouping-vectors.tsv` (+ `.sha256`, CI-pinned).
- **What (SHIPPED this cycle, md-codec 0.36.0 + md-cli 0.7.0):** `md encode` gains `--group-size <u16>` (default 5, `0`=unbroken) + `--separator <space|hyphen|comma>` (default space); text output is now space/5 print-once; `--json` + `repair` output stay UNBROKEN. Every md1-intake surface strips display separators (whitespace + `-` + `,`) so grouped/unbroken/any-separator cards re-ingest. Drift control = copy-with-checksum conformance vectors (canonical TSV authored in the toolkit; this repo carries a byte-identical copy + `.sha256`; CI `sha256sum -c` + a driver test over every row).
- **Why deferred / residual:** the cross-repo pieces land in their own phases — toolkit pin-bump + `format.rs` collapse + golden regen + both manuals (P4), and `mnemonic-gui` `schema_mirror` flags + separator keyword dropdown (P5). The end-user manual entry for the `md` flags lives in the TOOLKIT repo's `docs/manual` (md has no own manual) and lands in P4. The canonical-vector checksum is a **lagging** drift gate (only fires once a sibling has copied the file); the leading control is the paired-PR discipline.
- **Status:** ✓ RESOLVED (reconciled 2026-06-22) — full cross-repo cycle shipped: P1 md-codec 0.36.0 / md-cli 0.7.0 (this repo), P2 ms-cli 0.8.0, P3 mk-cli 0.9.0, P4 toolkit v0.56.0, P5 mnemonic-gui v0.41.0. Verified at reconcile: `md encode --group-size/--separator` live; vectors + `.sha256` present. Canonical record: `../../mnemonic-toolkit/design/FOLLOWUPS.md` (`display-grouping-render-strip-v1`).
- **Tier:** `cross-repo`.
- **Companion:** mnemonic-toolkit `design/FOLLOWUPS.md` (`display-grouping-render-strip-v1`, to be filed in P4 with the toolkit pin-bump) + sibling `mnemonic-secret` / `mnemonic-key` companions (P2/P3). Canonical spec: `../../mnemonic-toolkit/design/SPEC_mstring_display_grouping.md`.

### `toolkit-check-pkk-non-tap-non-canonical` — ✓ RESOLVED (toolkit v0.55.0, 2026-06-12) — md-cli conformant / mnemonic-toolkit walker keeps `Check(PkK/PkH)` in wsh/sh (companion)

- **Resolution (mnemonic-toolkit v0.55.0, 2026-06-12):** the TOOLKIT conformed — its walker now collapses `Terminal::Check(PkK|PkH) → bare Tag::PkK|PkH` unconditionally (the `tap_context` gate dropped + param removed; deviant test `walk_check_kept_in_non_tap_context` renamed/inverted to `walk_check_collapsed_in_non_tap`). **No md-cli / md-codec change** (md-cli was already conformant per SPEC v0.30 §5.1). The toolkit's Cycle-D differential now reports `Match` for `wsh-pk`/`wsh-pkh`/`wsh-and_v`/`wsh-or_d` (confirmed locally, 8/8 Match against this repo's `md` binary). Both md1 forms (old `Check(PkK)` + new bare) still `md decode` to the same descriptor — no card-reading regression for cards already on steel. Primary record + SPEC: `../../mnemonic-toolkit/design/FOLLOWUPS.md` (`toolkit-check-pkk-non-tap-non-canonical`) + `…/design/BRAINSTORM_check_pkk_non_tap_canonical_fix.md`.
- **Surfaced:** 2026-06-12, the toolkit's stress Cycle D — cross-tool md1 DIFFERENTIAL harness (`mnemonic-toolkit/crates/mnemonic-toolkit/tests/cli_cross_tool_differential.rs` + `.github/workflows/cross-tool-differential.yml`). Design + 2 R0 rounds (GREEN 0C/0I): `../../mnemonic-toolkit/design/BRAINSTORM_stress_cycle_d_cross_tool_differential.md`; `…/design/agent-reports/cycle-d-differential-r0-round{1,2}-review.md`.
- **What:** the toolkit and md-cli walk a descriptor STRING → md1 via near-identical hand-written walkers, but they DISAGREE on the `c:pk_k`/`c:pk_h` (`pk(@N)`/`pkh(@N)`) shape in NON-tap (`wsh`/`sh`) context. **md-cli is CONFORMANT** — its `Terminal::Check` arm collapses to bare `Tag::PkK`/`PkH` unconditionally per SPEC v0.30 §5.1 (`crates/md-cli/src/parse/template.rs:607`, "v0.30 SPEC §5.1 (Q12 — walker normalization): emit bare … regardless of context"). The **mnemonic-toolkit walker is the deviant** — it KEEPS `Tag::Check(Tag::PkK)` in wsh/sh (gated on `tap_context` at `parse_descriptor.rs:601-602`, deliberately pinned by `walk_check_kept_in_non_tap_context:2551`; toolkit `origin/master` @ 9d3da6c). ⇒ `wsh(pk)`-shaped descriptors produce DIFFERENT md1 bytes + a different `wallet_policy_id`/`wallet_descriptor_template_id` between the two tools (interop hazard; wire-canonicity, NOT funds-loss — both `md decode` to the SAME descriptor via md-codec 0.35.1's `to_miniscript` Check-idempotence arm).
  - **Canonicity authority:** md-codec defines NO canonical wrapper for `c:pk_k` in wsh (`canonical_origin` returns non-canonical for `wsh(pk)` in either form; encode/`compute_wallet_policy_id` faithfully hash whatever tree the walker emits). The ONLY authority is SPEC v0.30 §5.1 (`design/SPEC_v0_30_wire_format.md:246`) = bare PkK. md-cli already conforms; nothing to fix md-cli-side.
- **Proven example:** `wsh(pk(@0))` @ depth-4 key (mfp `73c5da0a`, m/48'/0'/0'/2') → md-cli policy-id `58d18033…`/template-id `9208f590…` vs toolkit `9ad78e4f…`/`ef980fcc…`.
- **Fix (SHIPPED, toolkit v0.55.0):** the TOOLKIT dropped its `tap_context` gate (collapse to bare in non-tap too) and inverted `walk_check_kept_in_non_tap_context`. No md-cli change. Tracked primary in `mnemonic-toolkit/design/FOLLOWUPS.md` (`toolkit-check-pkk-non-tap-non-canonical`). See the Resolution line above.
- **Companion:** mnemonic-toolkit `design/FOLLOWUPS.md` (the primary, toolkit-pointed entry — now resolved). See also the related `v2-design-questions` item 12 below ("Walker context-dependent `Check(PkK)` mangling") — that item described the OLD md-codec wire-design question (resolved by the v0.30 cycle, which made md-cli's walker conformant); THIS toolkit-side residual is now also resolved.
- **Tier:** ✓ RESOLVED (companion; the actionable fix landed toolkit-side at v0.55.0).

### `to-miniscript-check-pkh-double-wrap` — ✓ RESOLVED (md-codec 0.35.1, 2026-06-11)

- **Surfaced:** 2026-06-11, the `mnemonic-toolkit` restore C1 deep-dive (companion to toolkit v0.54.0). `node_to_miniscript` (`src/to_miniscript.rs`) rendered a key-check node twice — the `Tag::PkK`/`PkH` arms re-apply `Check`, and the `Tag::Check` arm wrapped a SECOND `Check` → `Check(Check(PkH))` = `c:` over type-B → "cannot wrap a fragment of type B". A wire `Tag::Check(Tag::PkK/PkH)` (toolkit non-tap walker + pre-v0.30 md-cli cards, both already on steel) failed to render, blocking faithful restore of `pk(@N)`/`pkh(@N)`-keyed policies.
- **Resolution:** Tier A1 Check-idempotence collapse in the `Tag::Check` arm — a `Check` over a BARE key tag returns the child's render directly (the PkK/PkH arms already apply `Check`). Strictly error→success; shape C (`Check(or_i(pk_k,pk_k))`) still errors (deferred to A2, never mis-renders). md-codec PATCH 0.35.1 + md-cli exact-pin `=0.35.1` (zero md-cli code). SPEC `design/SPEC_to_miniscript_check_pkh_double_wrap.md`; R0 GREEN r1 (`design/agent-reports/to-miniscript-check-pkh-double-wrap-r0-round1-review.md`). Tests in `tests/address_derivation.rs` (RED-proven).
- **Companion:** `mnemonic-toolkit` FOLLOWUP `to-miniscript-check-pkh-double-wrap` (PART 2 of the restore C1 fix; after a `cargo update -p md-codec` the toolkit's v0.54.0 general arm reconstructs the flagship with no toolkit code change).
- **Deferred A2** (type-directed `want_k` rendering — closes shape C `Check(or_i(pk_k,pk_k))`): file if a wallet policy with a key inside `or_i`-under-`c:` ever surfaces; A1 covers every toolkit-emitted bundle shape.
- **Tier:** cross-repo (resolved).

## Open items

### `md-json-error-envelope` — `md … --json` prints no error envelope on stdout when it fails; mk and ms do
- **Surfaced:** final exit-code review, mnemonic-engrave `design/agent-reports/exit-codes-2026-11-26/final-review-md-mk-ms.md` M-3.
- **Where:** `crates/md-cli/src/main.rs` (`main` prints `md: {e}` on stderr and exits `e.exit_code()`). Each verb's `--json` flag is local to its arm, so `main` cannot tell that `--json` was given.
- **What:** under `--json`, a failing `md` verb (exit 2, 8, 32, 64 or 101) leaves stdout empty and puts the text on stderr. `mk` and `ms` print a JSON error envelope (`kind`, `message`, `exit_code`) on stdout. A consumer that reads only stdout therefore handles md differently.
- **Why deferred:** this is not small. It needs `--json` threaded to `main` for every verb, a `kind` word per `CliError` class, and the kind names settled across the three CLIs. Those names already differ between mk and ms (review N-3). `md repair --json` did gain `not_a_card` and `incomplete` in this cycle.
- **Status:** `open`
- **Tier:** `cross-repo`

### `closed-stdout-windows-gap` — a stdout closed at start is not detected on Windows (md, mk, ms)
- **Surfaced:** final exit-code review M-8.
- **Where:** `crates/md-cli/src/out.rs` `fd_probe`, which is built only for Linux, Android, macOS, iOS and the BSDs. mk and ms carry the same probe.
- **What:** on Windows and the platforms not listed, `md … >&-` still loses its output and returns the verb's own code (0 for a clean run). The README and CHANGELOG say so.
- **Why deferred:** Windows needs a different probe (`GetStdHandle` returning a null or invalid handle). It has not been designed or tested there.
- **Status:** `open`
- **Tier:** `cross-repo`
- **Companion:** the same gap is documented in mnemonic-secret (CHANGELOG, `SPEC_ms_cli_v0_1.md`) and mnemonic-key (to be documented in its CHANGELOG).

### `md-exit-codes-manual-lockstep` — the toolkit's user manual and GUI manual still state md's pre-cutover exit codes (companion to toolkit)
- **Surfaced:** independent review of the exit-code cutover, `design/agent-reports/exit-codes-impl-review-2026-11-26.md` M-7.
- **Where:** mnemonic-toolkit `docs/manual/src/40-cli-reference/42-md.md` and `docs/manual-gui/src/50-md/`; mnemonic-engrave `demo/sh2/rehearse.sh:60`; mnemonic-gui's exit badge (spec §7j).
- **What:** md-cli moved to the constellation exit codes (mnemonic-engrave `design/SPEC_constellation_exit_codes.md` rev 5, §7a). These lines must follow:
  - `42-md.md`:
    - :205: a chain index out of range is 2, checked before any `--verify-against` verdict.
    - :228: `--verify-against` is 0 spend-equal, 1 NOT spend-equal, 2 an input that does not decode, 32 a file that cannot be read.
    - :399: `compile` with too many nested `or`s is 2.
    - :523 and :560: the `--md-only` refusal is 8.
    - :683-721 and :741: repair is 0, 16, 20, 22, 2, 32 or 64.
      - An incomplete set (fewer chunks than the set holds, each once) is printed with 16 or 0.
      - A set with a repeated, stray or extra chunk is 2 with nothing printed.
      - "md1 always 5" and the divergence note go.
    - :799-805: a `gen-man` I/O error is 32.
    - :810-812: a stdout failure adds 32 to the verb's code.
    - The appendix legend changes, and every usage error is 64.
  - `manual-gui/src/50-md/`:
    - Every clap usage line becomes 64: 53-encode:294, 59-address:224, 5C-compose:22/173/174, 5D-shape-key:60/61, 5E-descriptor:19/152/238-240, 5F-decompose:150/151.
    - 5A-repair takes the repair codes above.
    - 5C-compose:
      - `--unspendable` with a non-tr wrapper is 2.
      - Needs `--experimental` is 8.
      - `--md-only` is 8.
    - 5E-descriptor:
      - :197 is 0/1.
      - :241 is 2 for an xprv and 8 for a key of the other network.
    - 5F-decompose:116/152-154 is 2.
  - `rehearse.sh:60` expects 5 from `md repair` of a single string; it now gets 20.
  - `md repair --json` gains `not_a_card` (at 22) and `incomplete: true` (an incomplete set or lone chunk). The JSON schema in `42-md.md` and in the GUI's repair page should list both.
- **Why deferred:** these are cross-repo changes, made by the toolkit, engrave and GUI changes that pair with this cutover.
- **Status:** `open`
- **Tier:** `cross-repo`
- **Companion:** mnemonic-toolkit `design/FOLLOWUPS.md` (to be filed with the manual change; the primary entry lives there under `manual-cli-surface-mirror`).

### `md-chunk-set-id-bundle-stamped` — `md descriptor` / `md address` warn about the chunk-set id of every card `mnemonic bundle` makes (companion of mk `mk-chunk-set-id-bundle-stamped`)
- **Surfaced:** toolkit `design/agent-reports/architect-pins-md-0.20.6-mk-0.15.0-stops.md` S4/FU1; graded 2026-11-14, coordinator `agent-reports/grade-mk-chunk-set-id-bundle.md` (Q1, Q2, "md companion"); Brian chose Option A (silent) 2026-11-14.
- **Where:** `crates/md-cli/src/seat/input.rs` (`seat_notes`, the `declared != derived` test; new private `is_bundle_stamped`).
- **What:** The toolkit stamps each mk1 card with the leading 20 bits of its first policy_id_stub XOR the cosigner slot (mk BIP :327); slots run 0..=31 (md1 caps keys at 32). `seat_notes` warned "was not derived from its content" on every such card and advised a re-mint. Fix: no warning when `declared ^ top20(stubs[0]) < 32`.
- **Why deferred:** n/a, fixed in the same cycle.
- **Status:** `resolved` (md#55).
- **Tier:** `cross-repo`

### `md-bundle-stamped-first-stub-untested` — no test pins that only the FIRST policy_id_stub counts in `is_bundle_stamped`
- **Surfaced:** 2026-11-14, Sonnet whole-diff review of md#55 (`design/agent-reports/review-md-csid-bundle-stamped.md` M1).
- **Where:** `crates/md-cli/src/seat/input.rs`, unit test `is_bundle_stamped_window_is_xor_below_32`.
- **What:** (Minor) The test uses one stub, so a `.first()` -> `.last()` plant survives (cargo-mutants cannot make that mutant). The review report gives a two-stub test it ran both ways.
- **Why deferred:** Minor; the code is right today and matches the toolkit, whose bundle stubs are all equal.
- **Status:** `deferred-minor`. **Owner:** next md-cli seat change.
- **Tier:** `v1+`

### `md-bip-32-key-cap-attributed-to-bip388` — the md BIP calls 32 "the BIP 388 placeholder cap"
- **Surfaced:** 2026-11-14, grade `agent-reports/grade-mk-chunk-set-id-bundle.md` ("Also found", coordinator repo).
- **Where:** `bip/` at lines :437, :608, :756.
- **What:** (Nit) These lines attribute the 32-key cap to BIP 388, but the BIP-388 text sets no key-count cap; the 32 is md-codec's own limit (`KeyCountOutOfRange` outside `1..=32`). Text only, no fix made.
- **Why deferred:** A Nit in the BIP's wording; nothing fails.
- **Status:** `deferred-minor`. **Owner:** next md BIP change.
- **Tier:** `v1+`

### `md-seat-remedy-chunk-cost-understated` — the REMEDIES text says a fingerprint per slot costs "about one extra md1 chunk"
- **Surfaced:** 2026-11-13, grade of the md and mk printed remedies (`agent-reports/grade-md-mk-remedies.md` §10, coordinator repo).
- **Where:** `crates/md-cli/src/seat/matching.rs:229-230` (`REMEDIES`, remedy (1)).
- **What:** The sentence "It costs about one extra md1 chunk" is understated: measured +4 chunks at 32 slots. The unseatable-template advisory in `encode.rs` now prices its own remedy exactly, so this is the separate seating-refusal text.
- **Why deferred:** Minor, an understated cost in a refusal's advice; the refusal itself is correct. Not fixed in the printed-remedies PR.
- **Status:** `deferred-minor`. **Owner:** next md-cli change.
- **Tier:** `v1+`

### `md-seat-network-review-minors` — Minors and a Nit from the review of the seat-network refusal
- **Surfaced:** 2026-11-13, the diff review of the seat-network fix (`agent-reports/review-md-seat-network-diff.md` M-1, M-2, M-3, N-1, coordinator repo).
- **Where:** `crates/md-cli/src/seat/mod.rs` (`seat::run`, `check_card_network_kinds`); `crates/md-cli/tests/seat_network.rs`; `design/SPEC_wallet_form_converter.md` PHASE A; `CHANGELOG.md`.
- **What:** (M-1) No row pins that the network refusal comes before the other seating checks: moving the call to just before PHASE B leaves every row passing. The missing row is written and was run both ways (`the_network_refusal_precedes_the_seating_checks`, in the review's `plants/row-order.diff`). (M-2, owner's word) A card with mainnet version bytes minted at a testnet coin type (`m/48'/1'/0'/2'`), run under `--network signet`, is told to re-run with `--network mainnet`, which prints a `bc1` address; whether the version bytes or the coin type decide a card's network is not ruled. (M-3) The doc comment of `seat::run` and the spec's PHASE A list do not name the new check, which needs the card set but runs before the declaration-only checks. (N-1) The CHANGELOG clause "printed a `bc1` address and `xpub` keys" can be read as saying testnet cards now render `tpub`; md prints `xpub` under every `--network` (`md-descriptor-network-regtest-renders-mainnet-xpub`).
- **Why deferred:** Minors and a Nit; the refusal fails closed and its printed remedies run. Not fixed in the seat-network PR.
- **Status:** `deferred-minor`. **Owner:** next md-cli change.
- **Tier:** `v1+`

### `md-bughunt-fixb-s1-m1-shape-key-refusal-text` — shape-key refusal text misdescribes a known nested disjunction
- **Surfaced:** md bug hunt, `design/agent-reports/whole-diff-md-fix-b-s1.md` M-1, line 153 (Minor).
- **Where:** `crates/md-cli` shape-key refusal; `SkeletonError::IncompleteShape`.
- **What:** After R-5 a known nested disjunction is refused with "the policy walk met a node it does not understand", which misdescribes the cause (it fails closed). Suggested text: "a branch holds a nested or/andor; no single key describes it".
- **Why deferred:** Minor deferred to its owner; fails closed or text-only.
- **Status:** `resolved` by the md thresh / seedhammer I-1 commit (branch `claude/project-thread-utm1aa`): `IncompleteShape` now reads "md cannot break this policy into spend paths: it has a threshold or an or that md does not summarise, or a fragment md does not know; no key can be computed from a partial decomposition". **Owner:** md toolkit migration of verify/inspect (verb placement ruling 2026-11-01).
- **Tier:** `v1+`

### `md-bughunt-fixb-s1-n1-per-key-r4-check` — R-4 check is per expanded key, so an overridden unused baseline origin is not refused
- **Surfaced:** md bug hunt, `design/agent-reports/whole-diff-md-fix-b-s1.md` N-1, line 157 (Nit).
- **Where:** `crates/md-codec/src/to_miniscript.rs:175-185` (`assemble_origin_and_xkey`).
- **What:** The R-4 check runs per expanded key, so an unused baseline origin above 2^29-1 that every placeholder overrides is not refused by `to_miniscript`. Library-only (encode refuses it), no wrong result; from reading only, not run.
- **Why deferred:** Nit deferred to its owner; fails closed or text-only.
- **Status:** `deferred-minor`. **Owner:** next md-codec change.
- **Tier:** `nit`

### `md-bughunt-fixb-s2-m1-r4-first-offending-order` — R-4 first-offending-value order is untested
- **Surfaced:** md bug hunt, `design/agent-reports/whole-diff-md-fix-b-s2.md` M-1, line 70 (Minor).
- **Where:** `crates/md-codec/src/to_miniscript.rs` guard chain; 04f.
- **What:** The origin-then-alts order is untested: planting `alt_values.chain(origin_values)` passes 14/14; only the reported value would differ, fail closed. Fix: add an origin 536870913 plus alt 536870912 case to 04f and assert `VarintOverflow{value:536870913}` on every entry.
- **Why deferred:** Minor deferred to its owner; fails closed or text-only.
- **Status:** `deferred-minor`. **Owner:** next md-codec change.
- **Tier:** `v1+`

### `md-bughunt-fixreview-b-n1` — FIX-B doc stale line citation (`assemble_origin_and_xkey`, line 172 vs 175)
- **Surfaced:** md bug hunt, `design/agent-reports/fix-review-r1-md-b.md` N-1, line 148 (Nit).
- **Where:** `design/FIX_bughunt_md_b.md` §2.4/§2.5.
- **What:** FIX-document text cites a stale line number: stale line citation (`assemble_origin_and_xkey`, line 172 vs 175). Text-only; the doc's own anchors disambiguate.
- **Why deferred:** Nit deferred to its owner; fails closed or text-only.
- **Status:** `deferred-minor`. **Owner:** end-of-bughunt batch.
- **Tier:** `nit`

### `md-bughunt-fixreview-b-n2` — FIX-B doc stale line citation (`/// Translate`, line 349 vs 348)
- **Surfaced:** md bug hunt, `design/agent-reports/fix-review-r1-md-b.md` N-2, line 149 (Nit).
- **Where:** `design/FIX_bughunt_md_b.md` §2.4/§2.5.
- **What:** FIX-document text cites a stale line number: stale line citation (`/// Translate`, line 349 vs 348). Text-only; the doc's own anchors disambiguate.
- **Why deferred:** Nit deferred to its owner; fails closed or text-only.
- **Status:** `deferred-minor`. **Owner:** end-of-bughunt batch.
- **Tier:** `nit`

### `md-bughunt-fixreview-b-n3` — FIX-B doc stale line citation (multipath alternative, line 258 vs 261-262; the edit there is a no-op)
- **Surfaced:** md bug hunt, `design/agent-reports/fix-review-r1-md-b.md` N-3, line 150 (Nit).
- **Where:** `design/FIX_bughunt_md_b.md` §2.4/§2.5.
- **What:** FIX-document text cites a stale line number: stale line citation (multipath alternative, line 258 vs 261-262; the edit there is a no-op). Text-only; the doc's own anchors disambiguate.
- **Why deferred:** Nit deferred to its owner; fails closed or text-only.
- **Status:** `deferred-minor`. **Owner:** end-of-bughunt batch.
- **Tier:** `nit`

### `md-bughunt-fixreview-a-m1` — FIX-A review finding M1
- **Surfaced:** md bug hunt, `design/agent-reports/fix-review-r1-md-a.md` M1, line 112 (Minor).
- **Where:** `design/FIX_bughunt_md_a.md:180` (§2.9).
- **What:** The §2.9 parenthetical conditions #13's owner line on Q-B, which a builder cannot observe; it fails safe because a default is given. Fix: "Write #13's owner line as given; Q-B is Brian's and does not block this commit."
- **Why deferred:** Minor deferred to its owner; fails closed or text-only.
- **Status:** `deferred-minor`. **Owner:** end-of-bughunt batch.
- **Tier:** `v1+`

### `md-bughunt-fixreview-a-m2` — FIX-A review finding M2
- **Surfaced:** md bug hunt, `design/agent-reports/fix-review-r1-md-a.md` M2, line 122 (Minor).
- **Where:** `design/FIX_bughunt_md_a.md` §3 rows 04, 12, 14.
- **What:** The §3 row table describes rows 04, 12 and 14 differently from the committed `tests/bughunt.rs` (keyed args; row 14 encodes then decodes). The literal commands were run and give the stated outputs. Fix: make each cell quote the committed row's command.
- **Why deferred:** Minor deferred to its owner; fails closed or text-only.
- **Status:** `deferred-minor`. **Owner:** end-of-bughunt batch.
- **Tier:** `v1+`

### `md-bughunt-fixreview-a-m3` — FIX-A review finding M3
- **Surfaced:** md bug hunt, `design/agent-reports/fix-review-r1-md-a.md` M3, line 135 (Minor).
- **Where:** `crates/md-cli/src/cmd/inspect.rs` (R-11 WatchOnly note).
- **What:** On a keyed card, text `md inspect` says "public keys only" where stdout prints no keys; fails safe (under-claims spend power) and is arguably a design line. No FIX-A fix; file with the inspect migration.
- **Why deferred:** Minor deferred to its owner; fails closed or text-only.
- **Status:** `deferred-minor`. **Owner:** end-of-bughunt batch.
- **Tier:** `v1+`

### `md-bughunt-fixreview-a-n1` — FIX-A review finding N1
- **Surfaced:** md bug hunt, `design/agent-reports/fix-review-r1-md-a.md` N1, line 142 (Nit).
- **Where:** `design/FIX_bughunt_md_a.md` §2.6.
- **What:** §2.6 does not say whether the hex check goes before or after `from_utf8`; a non-UTF-8 chunk gives "non-utf8 hex" either way, exit 1.
- **Why deferred:** Nit deferred to its owner; fails closed or text-only.
- **Status:** `deferred-minor`. **Owner:** end-of-bughunt batch.
- **Tier:** `nit`

### `md-bughunt-fixreview-a-n2` — FIX-A review finding N2
- **Surfaced:** md bug hunt, `design/agent-reports/fix-review-r1-md-a.md` N2, line 146 (Nit).
- **Where:** `design/FIX_bughunt_md_a.md` §2.6.
- **What:** §2.6 cites "line 522" while `parse_key_with_origin` has a similar loop (keys.rs:665); the function name `parse_fingerprint` disambiguates and the :665 loop is already hex-checked.
- **Why deferred:** Nit deferred to its owner; fails closed or text-only.
- **Status:** `deferred-minor`. **Owner:** end-of-bughunt batch.
- **Tier:** `nit`

### `md-bughunt-fixa-wd-n1-stale-open-question-comments` — FIX-A whole-diff review finding N1
- **Surfaced:** md bug hunt, `design/agent-reports/whole-diff-md-fix-a.md` N1 (Nit).
- **Where:** `crates/md-cli/tests/bughunt.rs`, doc comments on rows 10 and 14.
- **What:** the comments still say "OPEN PRODUCT QUESTION" though the rulings for R-10 and R-14 closed them.
- **Why deferred:** Nit deferred to its owner; comment text only.
- **Status:** `deferred-minor`. **Owner:** end-of-bughunt batch.
- **Tier:** `nit`

### `md-bughunt-15-ap2-grind-determinism` — `gen_ap2_grind` fixture output is not deterministic across thread schedules
- **Surfaced:** md bug hunt, finding #15 (`design/agent-reports/grade-bughunt-md.md`, ruling R-15, Nit).
- **Where:** `crates/md-cli/src/bin/gen_ap2_grind.rs`.
- **What:** `gen_ap2_grind` is a developer tool that is not shipped; fixture determinism matters only when someone regenerates a fixture. Fix: "`fetch_min` on the winning counter; threads stop once past the best". No row.
- **Why deferred:** not shipped; no holder-visible effect.
- **Status:** `deferred-minor`. **Owner:** next AP2 fixture regeneration.
- **Tier:** `nit`

### `md-bughunt-05-policy-shape-cross-product` — `policy_shape` does not enumerate the branch cross product of a nested disjunction
- **Surfaced:** md bug hunt, finding #5 (`design/agent-reports/grade-bughunt-md.md`, ruling R-5, line 48).
- **Where:** `crates/md-codec/src/policy_shape.rs` (`branch_of`, `collect`).
- **What:** FIX-B marks a nested disjunction inside a branch `complete = false` (the module's honesty path) instead of expanding the cross product. The cross product is a feature, not a defect; a branch-count cap is a product number nothing has asked for.
- **Why deferred:** a feature, not a defect.
- **Status:** `deferred-minor`. **Owner:** none until a branch-count cap is requested.
- **Tier:** `v1+`

### `md-bughunt-06-comparison-form-mint-policy` — a pre-F-218 duplicate-slot card gets no comparison form
- **Surfaced:** md bug hunt, finding #6 (grade-bughunt-md.md, M).
- **Where:** `crates/md-cli/src/seat/compose_bughunt.rs` (`bughunt_md_06_comparison_form_independent_of_mint_policy`, `#[ignore]`d).
- **What:** verify/seating refuses (exit 1, mint-policy error) a card minted before F-218 (38cc2fb5) that seats one xpub in two slots; checking an existing card should not depend on today's mint policy. Fails closed; no wrong verdict.
- **Why deferred:** owned by the toolkit migration of verify and seating; that migration's spec owes a row asserting a verdict on such a card. Un-ignore the row there.
- **Status:** open. **Owner:** toolkit migration of verify and seating.
- **Tier:** cross-repo

### `md-bughunt-13-dedupe-display-separators` — a hyphen-grouped and an unbroken paste of one mk1 card are not deduped
- **Surfaced:** md bug hunt, finding #13 (grade-bughunt-md.md, M).
- **Where:** `crates/md-cli/src/seat/input_bughunt.rs` (`bughunt_md_13_dedupe_strings_strips_display_separators`, `#[ignore]`d).
- **What:** `--from-mk1` intake does not strip display separators before deduping. Downstream md fails closed: the same card twice exits 1 ("not a decodable mk1 string: invalid data-part length: 135"; FIX-A §3 probe).
- **Why deferred:** Minor, fails closed; seating code moves with the toolkit migration of verify and seating. Un-ignore the row there.
- **Status:** open. **Owner:** toolkit migration of verify and seating.
- **Tier:** cross-repo

### `render-bare-constant-sugar` — `descriptor_to_template` prints bare `0`/`1`; Coldcard EDGE's parser refuses them (companion)

- **Surfaced:** 2026-10-05, Refugium M15 signer rehearsal: a Coldcard EDGE 6.6.1X refused to import an added-wait member written `andor(pk(K),and_v(v:older(3),1),…)`. Coldcard's parser (tag `2026-08-31T1606-v6.6.1X`, `shared/miniscript.py` L174-183, L875-900, L1171) refuses only a bare `0` or `1` token; it accepts the `t:`, `l:`, `u:` and `and_n` spellings. The same member written `tv:older(3)` imported and showed the same address.
- **Where:** `crates/md-codec/src/render.rs` — the `Tag::True` / `Tag::False` arms push `'1'` / `'0'`; the `Tag::AndV`, `Tag::OrI` and `Tag::AndOr` arms print their constant children verbatim.
- **What:** render md1's constant nodes the way rust-miniscript's `Display` does: `and_v(X,1)` as `t:X`, `or_i(0,X)` as `l:X`, `or_i(X,0)` as `u:X`, `andor(X,Y,0)` as `and_n(X,Y)`, with wrapper letters joined into one prefix and one colon (`tv:older(3)`, never `t:v:older(3)`, which both parsers refuse). A constant anywhere else (e.g. `andor(X,0,Z)`) has no sugar and stays bare. Script bytes, addresses, the md1 wire form and `WalletPolicyId` are unchanged; only text changes. `md` CLI output that goes through the renderer (and the toolkit's, via the pin) follows.
- **Why deferred:** the Refugium `mr` tool works around it on its own side (its spec §5a "no bare 0 or 1 in any text `mr` writes", mnemonic-refugium PR 39, b86c4cc), so nothing is blocked; md-codec should match so other consumers' exported text imports on Coldcard too.
- **Companion:** mnemonic-refugium `design/SPEC_refugium_mr1.md` §9 Q46 (private repo).
- **Status:** open.
- **Tier:** `v0.2`.

### `bsd-process-hardening-parity-procctl-rlimit-core` — `md`'s `set_non_dumpable()` was a silent no-op on the BSDs (companion)

- **Surfaced:** 2026-06-23, the constellation-wide musl/BSD secret-hygiene recon (toolkit `design/SPEC_bsd_hygiene_and_freebsd_gate.md`, Cycle A). `md`'s `set_non_dumpable()` in `crates/md-cli/src/process_hardening.rs` was fenced `#[cfg(target_os = "linux")]` and a silent no-op on FreeBSD/OpenBSD/NetBSD — the anti-core-dump + anti-ptrace-introspection protection did not run, so a `md` process on a BSD could be ptrace/ktrace-introspected and could drop a core file a secret (passed inline on argv/heap) spills into.
- **Status:** ✓ **RESOLVED (`md-cli` 0.11.1, 2026-06-23).** Added a BYTE-IDENTICAL (across all four CLI crates) BSD cfg arm: `#[cfg(any(target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]` doing (i) FreeBSD-only `procctl(P_PID, 0, PROC_TRACE_CTL, PROC_TRACE_CTL_DISABLE)` and (ii) all-three-BSD `setrlimit(RLIMIT_CORE, {0, 0})`. Best-effort. macOS/Windows remain a documented no-op. No `libc` bump. `md-codec` NO-BUMP. No CLI flag / subcommand / output-shape change → manual-mirror UNTOUCHED. Linux behavior unchanged.
- **Tier:** `cross-repo`. **Companion:** `mnemonic-toolkit` (primary spec author) + `mnemonic-secret` + `mnemonic-key` `design/FOLLOWUPS.md` `bsd-process-hardening-parity-procctl-rlimit-core`.

### `freebsd-compile-gate-ci` — no CI leg compile-checked `md`'s FreeBSD build / BSD hardening arm (companion)

- **Surfaced:** 2026-06-23, the BSD recon (Cycle C). Nothing in `md`'s CI caught a Linux-only syscall/cfg/crate breaking the `cargo install`-on-FreeBSD path or the new BSD hardening arm.
- **Status:** ✓ **RESOLVED (NO-BUMP CI infra, 2026-06-23).** Added a `freebsd-compile-gate` job to `.github/workflows/ci.yml` running WHOLE-CRATE `cargo check --target x86_64-unknown-freebsd -p md-cli` (NEVER `--lib` — `md-cli` is bin-only with no `src/lib.rs`; `process_hardening` lives in the bin target, so `--lib` would be silent false-green). `x86_64-unknown-freebsd` is Tier 2 with Host Tools; bare `rustup target add` validated locally (the cross-rs fallback was not needed).
- **Tier:** `cross-repo` / `infra`. **Companion:** `mnemonic-toolkit` (toolkit-primary, `--lib`-correct) + `mnemonic-secret` + `mnemonic-key` `design/FOLLOWUPS.md` `freebsd-compile-gate-ci`.

### `md-codec-decode-with-correction-public-api` — promote BCH primitives + `decode_with_correction` for md HRP

- **Surfaced:** 2026-05-17, mnemonic-toolkit v0.22.0 cycle (BCH error-correction launch).
- **Where:** `crates/md-codec/src/bch.rs` (currently `pub(crate)`).
- **What:** Promote `bch::polymod_run` / `bch::hrp_expand` / `bch::MD_REGULAR_CONST` to `pub`, OR add a `pub fn decode_with_correction(strings: &[&str]) -> Result<Descriptor>` wrapper. Either path lets toolkit `repair.rs` consume md-codec primitives instead of vendoring `MD_NUMS_TARGET = 0x0815c07747a3392e7`.
- **Why deferred:** toolkit v0.22.0 vendored the constant and drift-gates it via `#[cfg(test)]` against an md1 stability suite (3 distinct valid md1 strings); promotion is a v0.23+ cleanup.
- **Status:** `resolved 56dc300` — v0.22.x follow-ups cycle Phase B.1+B.2: visibility promotions landed at `94069ea` (B.1: `pub const GEN_REGULAR` / `MD_REGULAR_CONST` / `pub fn polymod_run` / `hrp_expand` / `bch_create_checksum_regular` / `bch_verify_regular`); `decode_with_correction` wrapper + new `bch_decode` module (~450 LOC BM+Chien port) + `CorrectionDetail` + new `Error::TooManyErrors { chunk_index, bound: 8 }` variant + 12 unit cells landed at `56dc300` (B.2). md-codec v0.34.0. Toolkit-side consumer migration tracked at `toolkit-repair-consume-native-codec-api`. Follow-up: non-chunked-form md1 wire-format coverage tracked at new `md-codec-decode-with-correction-supports-non-chunked-md1` (this file).
- **Tier:** `cross-repo`
- **Companion:** `bg002h/mnemonic-toolkit` FOLLOWUPS.md `md-codec-decode-with-correction-public-api`

### `md-cli-repair-flag` — `md repair` subcommand mirroring toolkit's `mnemonic repair`

- **Surfaced:** 2026-05-17, mnemonic-toolkit v0.22.0 brainstorm.
- **Where:** `crates/md-cli/src/cmd/` (NEW subcommand).
- **What:** Add `md repair <md1>...` for md1 BCH error-correction (regular code only; md-codec dropped long-code in v0.x). Mirrors toolkit's `mnemonic repair --md1` subcommand. Blocked on `md-codec-decode-with-correction-public-api`.
- **Status:** `resolved d4fbe48` — v0.22.x follow-ups cycle Phase B.6: new `md-cli/src/cmd/repair.rs` with variadic `<MD1_STRINGS>...` positional + `--json` flag + atomic per-chunk semantics per plan §1 D28 (any chunk failing BCH capacity aborts the whole call with no partial output) + exit-code parity (`0` already valid / `5` REPAIR_APPLIED / `2` unrepairable) + cross-CLI `RepairJson` schema parity (D27). Wraps `md_codec::decode_with_correction` (B.2). 5 integration cells. md-cli v0.6.0.
- **Tier:** `cross-repo`
- **Companion:** `bg002h/mnemonic-toolkit` FOLLOWUPS.md `md-cli-repair-flag`

### `toolkit-repair-consume-native-codec-api` — toolkit-side consumer of native md-codec correction API

- **Surfaced:** 2026-05-17, mnemonic-toolkit v0.22.0 R1.
- **Where:** cross-repo coordination point; informational mirror in this sibling.
- **What:** Once `md-codec-decode-with-correction-public-api` lands, toolkit `repair.rs` will switch its md1 path from the vendored constant to the native md-codec API.
- **Status:** `resolved b8ca6df` — v0.22.x follow-ups cycle Phase B.7: toolkit `repair.rs` deleted `MD_NUMS_TARGET` vendored constant + `(Self::Md1, BchCode::Regular)` arm in `target_residue()`; new `repair_via_md_codec` private helper delegates to `md_codec::decode_with_correction` (B.2) with `md_codec::Error` → `RepairError` translation per plan §2.B.4 D29 table; new `RepairError::PostCorrectionDecodeFailed { chunk_index: Option<usize>, detail: String }` catch-all variant absorbs orphan §4-rule decoder errors. mk1 branch unchanged (mk-codec primitives still consumed natively). mnemonic-toolkit v0.23.0.
- **Tier:** `cross-repo`
- **Companion:** `bg002h/mnemonic-toolkit` FOLLOWUPS.md `toolkit-repair-consume-native-codec-api`

### `md-codec-decode-with-correction-supports-non-chunked-md1` — extend `decode_with_correction` to accept non-chunked-form md1 strings

- **Surfaced:** 2026-05-17, v0.22.x follow-ups cycle Phase B.6 implementation (`d4fbe48`) + Phase B.7 toolkit migration (`b8ca6df`). md-codec v0.34.0's `decode_with_correction(&[&str]) -> Result<(Descriptor, Vec<CorrectionDetail>), Error>` integrates via `chunk::split` + `chunk::reassemble`, which only accept chunked-form md1 strings (those bearing a chunk header, as emitted by `md encode --force-chunked` or by automatic chunking when payload > 320 bits). Non-chunked single-string md1 (the form emitted by plain `md encode` for small payloads) is rejected with a wire-format error — `md repair` documents this in its `--help` epilog. Post-toolkit-migration (B.7), the toolkit's `mnemonic repair --md1` inherits the same constraint: users attempting to repair a non-chunked md1 see a wire-format-version-mismatch error instead of an attempted fix.
- **Where:** `crates/md-codec/src/decode_with_correction.rs` (or wherever `decode_with_correction` integrates with `chunk::split`); `crates/md-cli/src/cmd/repair.rs` (--help epilog already documents the limitation).
- **What:** Extend `decode_with_correction` to detect non-chunked-form md1 input and either (a) wrap it transparently as a single-chunk call to the existing BCH-correction pipeline (preferred — preserves single-call API), or (b) emit a structured error variant that downstream callers (md-cli + toolkit) can translate into a user-facing "non-chunked form not yet supported" message. Implementation likely requires teaching `chunk::split` to accept a single non-chunked string as a 1-chunk degenerate case, OR adding a `decode_with_correction_single(s: &str)` entry point that bypasses `chunk::split` and runs BCH correction directly against the payload before invoking the codec's non-chunked decoder.
- **Why deferred:** v0.22.x follow-ups cycle locked the public API surface around the chunked-form pipeline; non-chunked support requires either a `chunk::split` API extension or a new public entry point, and adding either at B.6 would have widened the cycle scope. The chunked-form path covers the most common error-recovery use case (multi-chunk engravings where one chunk is corroded) — the non-chunked-form gap is a tail-case where users would otherwise just re-type the short string.
- **Status:** RESOLVED in md-codec-v0.35.0
- **Tier:** `cross-repo`
- **Companion:** `bg002h/mnemonic-toolkit` `design/FOLLOWUPS.md` `md-codec-decode-with-correction-supports-non-chunked-md1` (toolkit-side companion — consumer); `bg002h/mnemonic-secret` `design/FOLLOWUPS.md` `md-codec-decode-with-correction-supports-non-chunked-md1` (informational mirror — sibling-codec consistency tracking); `bg002h/mnemonic-gui` `FOLLOWUPS.md` `md-codec-decode-with-correction-supports-non-chunked-md1` (GUI-side companion — GUI users hit this through `mnemonic repair --md1`).

### `md-cli-vectors-manifest-inlined` — `crates/md-cli/src/cmd/vectors.rs::manifest::MANIFEST` is a working copy of `crates/md-codec/tests/vectors/manifest.rs`

- **Surfaced:** 2026-05-15, v0.3 `mnemonic-gui` cycle crates.io publish round. `md-cli` `cargo publish --dry-run` rejected `include!(concat!(MANIFEST_DIR, "/../md-codec/tests/vectors/manifest.rs"))` because `cargo publish` refuses out-of-package source includes (the published `.crate` file must be self-contained). Quick-fix at commit `93937d4` inlined the 10-entry `Vector` struct + `MANIFEST` const directly into `crates/md-cli/src/cmd/vectors.rs`.
- **Where:** `crates/md-cli/src/cmd/vectors.rs:7-43` (inlined `mod manifest` block) + `crates/md-codec/tests/vectors/manifest.rs` (canonical source).
- **What:** The 10-entry `MANIFEST` is duplicated in two locations. Both must be kept in sync when a vector entry is added/removed/renamed. The doc-comment at `crates/md-cli/src/cmd/vectors.rs:7-16` documents the duplication + maintenance discipline. Proper resolution: factor `Vector` + `MANIFEST` into `md-codec`'s public API as a `#[cfg(test)]`-or-feature-gated module (e.g., `md_codec::test_vectors`), then re-import from `md-cli`. Alternative: feature-gate the `vectors` subcommand off by default in published `md-cli` builds (it's primarily a developer-debugging tool, not an end-user surface).
- **Why deferred:** Quick crates.io publishability fix at `93937d4`; the duplication is a known smell but harmless (the working copy is small + the `md-codec` test suite already exercises `MANIFEST`, so divergence is detected at `cargo test` time even without dedicated cross-check).
- **Status:** `resolved 8a52bed` — md-codec 0.33.0 promotes `MANIFEST` + `Vector` to `pub mod test_vectors` (`#[non_exhaustive]` on `Vector` for future-proofing); md-cli 0.5.1 re-imports via `use md_codec::test_vectors::{Vector, MANIFEST};` and drops the inline `mod manifest` (~32 LOC). Same refactor across `src/cmd/vectors.rs`, `tests/json_snapshots.rs`, `tests/template_roundtrip.rs`. Both crates published to crates.io 2026-05-15.
- **Tier:** `v1+`
- **Companion:** `mnemonic-key/design/FOLLOWUPS.md` entry `mk-cli-vector-corpus-inlined` (same publishability pattern, different corpus: `mk-cli`'s `v0.1.json` was a working copy of `mk-codec`'s test corpus); resolved at mnemonic-key commit `33f2ca2` (mk-codec 0.3.0 + mk-cli 0.3.2).

### `bip-vector-adoption-v0_8` — cross-repo cycle: BIP-vector adoption v0.8.0

- **Surfaced:** 2026-05-13. Cycle SPEC at `mnemonic-toolkit/design/SPEC_test_vector_audit_v0_8_0.md`. Plan at `/home/bcg/.claude/plans/v0_8_0-bip-vector-adoption.md`. R1 review at `mnemonic-toolkit/design/agent-reports/v0_8_0-phase-0-spec-plan-r1.md`.
- **Where:** descriptor-mnemonic Phase 1 = BIP-341 wallet-test-vectors.json adoption in `crates/md-codec/tests/bip341_wallet_vectors.rs` (+7 cells against the upstream `scriptPubKey` array; key-spend, single-leaf, balanced two-leaf, asymmetric subtree).
- **What:** This repo's contribution to the v0.8.0 cross-repo vectors-only patch cycle. Closes when the cycle's audit-matrix successor doc lands in this repo at `design/agent-reports/v0_8_0-bip-test-vector-audit-matrix.md` (Phase 4) and the patch tag is cut at Phase E.
- **Status:** `resolved ef00e07` — md-codec-v0.32.1 tag pushed; cycle close PR #30 merged. Companion sibling-repo tags: ms-codec-v0.1.2 (mnemonic-secret 527c9c7), mnemonic-toolkit-v0.9.1 (f036737).
- **Tier:** `cross-repo`
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md`, `mnemonic-secret/design/FOLLOWUPS.md`, `mnemonic-key/design/FOLLOWUPS.md` — same `bip-vector-adoption-v0_8` short-id in each.

### `md-mk-private-key-surface-watch` — reopen md/mk Cycle A participation if this repo grows a private-key surface

- **Surfaced:** 2026-05-13, v0.9.0 Cycle A Phase 0 R3 architect-review I-R3-4 fold (drop md/mk symmetry-stubs); opened as a standalone tracker entry per Phase 3 hygiene-matrix R1 (Opus, finding C-1). SPEC §3 `OOS-md-mk` class. Primary tracker entry in `mnemonic-toolkit/design/FOLLOWUPS.md`.
- **Where:** This repo (`md-codec` + `md-cli`). Currently holds descriptor / wallet-policy material only — no private-key buffer.
- **What:** v0.9.0 Cycle A's secret-memory hygiene work (toolkit + ms repos; tags `mnemonic-toolkit-v0.9.2`, `ms-codec-v0.1.3`, `ms-cli-v0.2.2`, shipped 2026-05-13) dropped the no-scope-symmetry matrix stubs originally planned for md/mk repos because they have no secret material to audit. If this repo later gains a private-key surface (e.g., a future md-codec descriptor-binding with embedded xprv), this FOLLOWUP fires and Cycle A's hygiene discipline (Zeroizing + SAFETY anchors + matrix delta) reopens for md.
- **Why deferred:** No secret material to audit today.
- **Status:** `open` (monitoring)
- **Tier:** `cross-repo`
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md` (primary tracker), `mnemonic-secret/design/FOLLOWUPS.md`, `mnemonic-key/design/FOLLOWUPS.md` — same `md-mk-private-key-surface-watch` short-id.

### `bip341-keypath-signing-vector-coverage` — BIP-341 `keyPathSpending` corpus deferred until a Schnorr signing surface exists

- **Surfaced:** 2026-05-13, v0.8.0 Phase 1 architect review (R1 disposition fold).
- **Where:** `crates/md-codec/tests/bip341_wallet_vectors.rs` — file-level doc-comment marks `keyPathSpending` (length-1 sibling array in the same upstream JSON fixture) as OUT-OF-SCOPE-PER-LAYER.
- **What:** The BIP-341 `wallet-test-vectors.json` fixture has a companion `keyPathSpending` array (1 vector) covering Schnorr signing flow (sighash computation, signing, verification). md-codec exposes no signing surface — `cargo doc` shows zero `sign(...)` / `signing_key` / `schnorr` entry points. Adding the vector would require implementing a Schnorr signing surface first. If that surface lands in a future cycle, this FOLLOWUP closes by adding the cell.
- **Status:** `open` (deferred until signing surface lands; coverage gap accepted at v0.8.0).
- **Tier:** `v1+`
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md` — `bip340-schnorr-signing-surface-evaluation` (the broader OOS-PER-LAYER classification of all signing-related BIPs in this constellation).

### `md-cli-unspendable-key-v0.19-error-string-stale` — `--unspendable-key` error message still says "track v0.19+"

- **Surfaced:** 2026-05-11, toolkit-repo Phase 0.B audit review r1 (commit `713178c` in `bg002h/mnemonic-toolkit`). The toolkit user-manual's `42-md.md` chapter was updated to say "caller-supplied internal-key support is deferred to a future version"; the reviewer noticed the underlying CLI error string in this repo still carries the stale `v0.19+` reference.
- **Where:** `crates/md-cli/src/main.rs:224` — error message `"track v0.19+ for caller-supplied internal-key support"`.
- **What:** Update the user-visible error string to remove the stale version reference. v0.19 through v0.32 all shipped without delivering xpub-style internal-key support; the `v0.19+` reference is misleading. Resolution: replaced the trailing clause with `"are deferred to a future version."` Also updated the matching doc-comment in `crates/md-cli/src/compile.rs:54` and the historical migration note in `MIGRATION.md:108`, plus the test predicate in `crates/md-cli/tests/cmd_compile.rs:158` that pinned the stale string.
- **Status:** `resolved` (2026-05-11, this commit).
- **Tier:** `cross-repo`
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md` — `md-cli-unspendable-key-v0.19-error-string-stale-companion`

### `terminal-rawpkh-walker-arm-missing` — `walk_miniscript_node` has no `Terminal::RawPkH` arm

- **Surfaced:** 2026-05-10, v0.4.3 architect r1 review (Q4 — distinguished from the renderer-side gap closed by v0.4.3).
- **Where:** `crates/md-cli/src/parse/template.rs::walk_miniscript_node`. The function dispatches over `miniscript::Terminal` variants; it previously had no arm for `Terminal::RawPkH(hash)`. The clause *"The encoder therefore cannot produce `Tag::RawPkH` from any input, even hypothetically"* was **empirically false** — `wsh(c:expr_raw_pkh(<hash>))` reaches the walker via the `Check` arm (see Why deferred). The arm now exists (md-cli v0.10.0).
- **What:** Add a walker arm that translates `Terminal::RawPkH(hash)` into `Node { tag: Tag::RawPkH, body: Body::Hash160Body(hash.to_byte_array()) }`. Symmetric to the v0.4.3 renderer fix: post-arm, encode→decode would round-trip correctly (the renderer at `format/text.rs:178` now emits `expr_raw_pkh(<hex>)` which is the form miniscript-rs's parser accepts).
- **Why deferred:** Resolution corrects a false premise: the arm is NOT descriptor-unreachable. `wsh(c:expr_raw_pkh(<hash>))` PARSES through md-cli's miniscript 13.0.0 pin (display `wsh(expr_raw_pkh(...))#…`) and walks to `Terminal::Check(Terminal::RawPkH(<hash>))` → caught by the walker's `Check` arm which recurses into the (previously-missing) `RawPkH` arm. Bare `expr_raw_pkh(...)` is rejected only as a non-T; the `c:` wrapper makes it type B and parseable. Added the walker arm + a `MsDescriptor::from_str`/`walk_root` round-trip test (the form is placeholderless so `parse_template` is not its entry point). Because RawPkH was the LAST uncovered `Terminal` variant, the walker's catch-all `_ =>` is now unreachable and is retained behind `#[allow(unreachable_patterns)]` (required — `-D warnings` would otherwise hard-fail the build).
- **Status:** `resolved` (2026-06-23, md-cli v0.10.0).
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md` — `walker-backport-to-md-cli`.
- **Tier:** v0.5+ (Low; speculative, blocked on upstream admit-set decision)


### `error-enum-non-exhaustive-attribute` — `md_codec::Error` lacks `#[non_exhaustive]`; every variant addition is a downstream-breaking change

- **Surfaced:** 2026-05-09, v0.20 whole-PR architect review (Low finding). The v0.20 cycle bumped md-codec 0.18.0 → 0.19.0 (semver-minor under the pre-1.0 `0.X` breaking-change axis) specifically because adding `Error::DecodeRecursionDepthExceeded` is technically downstream-breaking for any matcher without a wildcard arm.
- **Where:** `crates/md-codec/src/error.rs:7` (`pub enum Error`).
- **What:** Add `#[non_exhaustive]` to the `Error` enum declaration. Future variant additions then become semver-additive (downstream matchers MUST already include a wildcard catch-all when matching a non_exhaustive enum, so adding variants doesn't break their compile). Without this attribute, every new variant continues to require an `0.X` breaking-component bump just for the variant addition, even when the actual behavioral change is purely additive hardening.
- **Why deferred:** v0.20's release shape is correct as-shipped (the `0.X` bump matches the technical breakage, MIGRATION accurately documents it). Adding `#[non_exhaustive]` itself is a one-line breaking change that would warrant its own labeled cycle, and it pairs naturally with v1.0 API stabilization (where the `Error` shape gets pinned anyway). Filing as a forward-looking design-debt item rather than mid-cycle.
- **Status:** `open`
- **Tier:** v1.0 (API stabilization pairing)

### `manual-cli-surface-mirror` — md-cli flag/API changes must mirror to the toolkit-side user manual

- **Surfaced:** 2026-05-07, m-format-star user manual v0.1 release in `bg002h/mnemonic-toolkit` (`manual-v0.1.0` tag; toolkit PR #1).
- **Where:** Cross-repo coordination only; no md-codec / md-cli source change required at filing time. Future md-cli flag additions must touch `mnemonic-toolkit/docs/manual/src/40-cli-reference/42-md.md` in lockstep.
- **What:** v0.1 of the m-format-star user manual lives in the `mnemonic-toolkit` repo and mirrors `md-cli`'s 8 subcommands (~22 flags) verbatim against md-codec v0.16.2 / md-cli v0.16.x. The manual's `tests/lint.sh flag-coverage` CI step parses `--help` output for each `<binary, subcommand>` pair and asserts each flag appears in the manual chapter. Adding or removing a flag in `md-cli` without updating the manual will fail the manual-side CI on the next push to `docs/manual/`. **Companion:** primary entry `manual-cli-surface-mirror` in `mnemonic-toolkit/design/FOLLOWUPS.md`; sibling companions in `mnemonic-secret/design/FOLLOWUPS.md` and `mnemonic-key/design/FOLLOWUPS.md`.
- **Why filed:** the manual is a separate artifact (its own `manual-v*` versioning); without an explicit mirror invariant, sibling-side flag changes would silently drift the manual.
- **Status:** `open` (mirror invariant active for the lifetime of `mnemonic-toolkit/docs/manual/`)
- **Tier:** `cross-repo`
- **TRIGGERED 2026-08-30 by the wallet-form-converter cycle** — the debt is now concrete, not hypothetical. `md-cli` gained one SUBCOMMAND (`decompose`, with `--in`, `--emit`, `--network`) and three flags on each of `descriptor` and `address` (`--from-mk1`, `--from-mk1-file`, `--seat`), plus the origin-notated `--key` value form. `mnemonic-toolkit/docs/manual/src/40-cli-reference/42-md.md` must mirror them or the manual-side `tests/lint.sh flag-coverage` step fails on its next push. Not done in-cycle: the manual is a SIBLING repo and the converter cycle's worktree does not reach it. Owning phase: the toolkit's next manual pass, before the next `manual-v*` tag.

### `ms1-v01-payload-bracket-overflow-prefix-byte-incompatibility` — ms1 v0.1 wire-format plan needs revision (BIP-93 codex32 length-bracket conflict with locked `0x00` prefix byte)

- **Surfaced:** 2026-05-03 pre-SPEC spike in `mnemonic-secret` repo (in conversation; before ms1's SPEC drafted). Companion: primary entry of same id in `mnemonic-secret/design/FOLLOWUPS.md`; mirror in `mnemonic-key/design/FOLLOWUPS.md`.
- **Where:** Cross-repo coordination only; no md1/mk1 wire-format change required. Affects: ms1 v0.1 SPEC (not yet drafted) and downstream `mnemonic-toolkit` (when it lands) — both will need to know which payload kinds ms1 v0.1 actually emits (currently locked as {seed, entr, xprv}, likely to narrow).
- **What:** ms1 v0.1's `0x00` reserved-prefix byte (designed to make the v0.2 share-encoding migration non-breaking for v0.1 strings) pushes 64-B BIP-32 master seeds to 65-B payloads — one byte past BIP-93 codex32's long-code max (rust-codex32 v0.1.0 rejects with `InvalidLength(128)`). `xprv` (78 B) was never inside any BIP-93 bracket. Likely remediation: narrow ms1 v0.1 to `entr`-only payloads; defer `seed`/`xprv` to v0.2+ with their own framing. Awaiting user direction in the ms1 session.
- **Why deferred:** ms1-internal SPEC decision; no md1 source change. Logged here so future sessions in this repo don't re-litigate the four-format-star payload assumptions when toolkit work begins.
- **Status:** `resolved 2026-05-03 — ms1 v0.1 shipped with Option A remediation: v0.1 narrowed to entr-only; seed/xprv deferred to v0.2+ with own framing. ms-codec v0.1.0 release commit ab374ed in mnemonic-secret; primary FOLLOWUPS entry there records full mechanics. md1 source unchanged — this entry was a coordination flag only. Four-format-star payload assumptions for downstream toolkit work: ms1 emits entr only in v0.1.`
- **Tier:** `cross-repo`

### `mc-codex32-extraction-retired-2026-05-03` — original shared-crate plan retired in favor of ms1 adopting `rust-codex32` directly

- **Surfaced:** 2026-05-03, ms1 plan-mode brainstorm in this repo (plan file: `/home/bcg/.claude/plans/c-ultimately-what-we-quirky-avalanche.md`). Companion: same-id entry in `mnemonic-key/design/FOLLOWUPS.md`.
- **Where:** Cross-repo design / process. Affects `descriptor-mnemonic/CLAUDE.md` (cross-repo section already updated 2026-05-03 to retire the trigger language and add ms1 as a sibling), `mnemonic-key/CLAUDE.md` (mirrored), and the future cross-repo `PATTERNS.md` doc that will replace the shared-crate plan.
- **What:** mk1's closure Q-9 originally specified that md1 and mk1 would extract their shared BIP-93 BCH plumbing into a third sibling crate `mc-codex32` once both formats hit v1.0 with cross-validated conformance vectors. With the addition of a third sibling format ms1 (HRP `ms`, repo `bg002h/mnemonic-secret`) that adopts BIP-93 codex32 *directly* via Andrew Poelstra's `rust-codex32` crate, the calculus changed: md1↔mk1 use HRP-mixed BCH with per-format target residues that are NOT upstreamable to `rust-codex32`'s vanilla BIP-93 implementation, and ms1 doesn't need them either. There is no longer shared code worth extracting — only a shared *pattern* (HRP-mixed BCH with per-format target residue) that is better captured as documentation. md1↔mk1 BCH plumbing stays forked indefinitely; the pattern will be documented in a future cross-repo `PATTERNS.md`.
- **Why deferred:** Decision was locked during ms1 plan-mode r1..r5 review convergence on 2026-05-03; CLAUDE.md updates landed in lockstep. The `PATTERNS.md` doc itself is non-blocking and can be drafted opportunistically when the next BCH-plumbing concern surfaces in either repo.
- **Status:** `wont-do — superseded by ms1 adopting rust-codex32 directly (2026-05-03 cross-repo decision)`. CLAUDE.md retirement language landed same day.
- **Tier:** `cross-repo`

### `v0.15.1-spec-l2-address-json-arg-row` — `--json` arg row missing from address arg-semantics table

- **Surfaced:** SPEC review r1 (`design/agent-reports/v0.15.1-spec-review-r1.md` finding L2)
- **Where:** `design/SPEC_v0_15_1_address_and_network.md` §Subcommand surface
- **What:** All other args have explicit rows; `--json` was only mentioned in the CLI synopsis. Cosmetic.
- **Why deferred:** doesn't affect implementation correctness.
- **Status:** `wont-fix — false positive in r1 review; the `--json` row was already present in the SPEC at line 62 from the original commit. Confirmed by `grep "Emit JSON" design/SPEC_v0_15_1_address_and_network.md` on 2026-05-03.`
- **Tier:** `v0.15.2`

### `v0.15.1-phase-1-low-1` — `#[allow(dead_code)]` on `ABANDON_TPUB_DEPTH4_BIP48` is redundant inside `#[cfg(test)]`

- **Surfaced:** Phase 1 review (`design/agent-reports/v0.15.1-phase-1-review.md`)
- **Where:** `crates/md-codec/src/bin/md/parse/keys.rs` `ABANDON_TPUB_DEPTH4_BIP48` const
- **What:** The `#[allow(dead_code)]` is inside a `#[cfg(test)]` block; outside test builds the compiler does not see it. Cosmetic.
- **Why deferred:** harmless.
- **Status:** `wont-fix — false positive in Phase 1 review. Verified at v0.15.2 by removing the allow and observing clippy --features cli,json,cli-compiler --all-targets -D warnings fire dead_code (the const is compiled-in but unread in test builds). Allow IS necessary; intent now annotated inline at 94e739e.`
- **Tier:** `v0.15.2`

### `v0.15.1-phase-2-low-1` — `let _ = args.force_long_code;` silently ignored in encode

- **Surfaced:** Phase 2 review (`design/agent-reports/v0.15.1-phase-2-review.md`); pre-existing from v0.15.0
- **Where:** `crates/md-codec/src/bin/md/cmd/encode.rs:63`
- **What:** Flag accepted by clap but discarded unconditionally. Pre-existing forward-compat stub.
- **Why deferred:** intentional in v0.15.0 design; revisit if a real long-code mode lands.
- **Status:** `wont-fix — long-code mode dropped in v0.12.0; --force-long-code is forward-compat scaffold for unchanged scripts. Intent annotated inline at e2cb942. Removing the clap arg would break user scripts; deferred indefinitely until a real long-code mode lands.`
- **Tier:** `v0.15.2`

### `v0.15.1-phase-2-low-2` — `parse_key` wildcard match on `bitcoin::Network`

- **Surfaced:** Phase 2 review
- **Where:** `crates/md-codec/src/bin/md/parse/keys.rs` `parse_key` (network match)
- **What:** Uses `_ =>` to group Testnet/Signet/Regtest. Future bitcoin crate version adding a new Network variant would silently land in the testnet path.
- **Why deferred:** idiomatic for non-exhaustive external enums; explicit by design.
- **Status:** `resolved 0711e3b — wildcard arm replaced with explicit Testnet | Testnet4 | Signet | Regtest =>. bitcoin 0.32.8's Network is NOT #[non_exhaustive] (verified by reading network.rs lines 70-88), so exhaustive matching is permitted. Future variants now compile-error.`
- **Tier:** `v0.15.2`

### `v0.15.1-phase-3-low-1` — Latent fragility if clap's ArgGroup ever fails to block zero-arg `md address`

- **Surfaced:** Phase 3 review (`design/agent-reports/v0.15.1-phase-3-review.md`)
- **Where:** `crates/md-codec/src/bin/md/cmd/address.rs` `build_descriptor`
- **What:** If clap's `ArgGroup::required(true)` on a positional `num_args = 0..` ever fails to block zero-arg invocation, `build_descriptor` would call `reassemble(&[])` → exit 1 instead of 2. Suggested defensive guard: `if args.phrases.is_empty() && args.template.is_none() { return Err(BadArg(..)); }`.
- **Why deferred:** `address_no_input_exits_2` integration test is the guard; not currently failing.
- **Status:** `resolved cdae427 — defense-in-depth guard added at the top of build_descriptor. Routes to clean exit-2 BadArg if clap ever fails to catch the zero-arg case.`
- **Tier:** `v0.15.2`

### `v0.15.1-phase-4-low-1` — `account_xpub_testnet` wrapper specified in plan but inlined

- **Surfaced:** Phase 4 review (`design/agent-reports/v0.15.1-phase-4-review.md`)
- **Where:** `crates/md-codec/tests/cmd_address.rs`
- **What:** Plan called for an `account_xpub_testnet(path)` convenience wrapper; the actual test inlines the call. Functionally equivalent.
- **Why deferred:** cosmetic; arguably cleaner inlined.
- **Status:** `resolved ada560e — wrapper added matching v0.15.1 SPEC text; testnet test call site updated.`
- **Tier:** `v0.15.2`

### `v0.15.1-phase-5-low-1` — `args.network_str` lacks unused-warning suppressor when `json` feature off

- **Surfaced:** Phase 5 review (`design/agent-reports/v0.15.1-phase-5-review.md`)
- **Where:** `crates/md-codec/src/bin/md/cmd/address.rs`
- **What:** `args.json` has an explicit `let _ = ...` suppressor for the no-`json`-feature case; `args.network_str` does not. May or may not trigger an unused-field lint depending on rustc/clippy version.
- **Why deferred:** cosmetic; not currently triggering.
- **Status:** `resolved f54f486 — let _ = args.network_str; added next to the existing args.json suppressor.`
- **Tier:** `v0.15.2`

### `v0.16-md-codec-cargo-toml-description-stale` — md-codec `description` still says "with `md` CLI"

- **Surfaced:** Spec self-review + brainstorm-stage architect review of the md-cli extraction PR.
- **Where:** `crates/md-codec/Cargo.toml` line 8 (`description = "Reference implementation of the Mnemonic Descriptor (MD) format for engravable BIP 388 wallet policy backups, with \`md\` CLI"`)
- **What:** As of v0.16.0 md-codec is library-only; the trailing "with `md` CLI" clause is misleading. Update to library-only phrasing, e.g. drop the trailing clause: `"Reference implementation of the Mnemonic Descriptor (MD) format for engravable BIP 388 wallet policy backups"`.
- **Why deferred:** Per spec § "Deferred to FOLLOWUPS" — not in scope for the v0.16.0 extraction PR; queued for v0.16.1 cleanup.
- **Status:** `resolved 4fff2f2`
- **Tier:** `v0.16.1`

### `v0.16-md-codec-cargo-toml-categories-stale` — `command-line-utilities` category no longer applies to md-codec

- **Surfaced:** Spec self-review + brainstorm-stage architect review of the md-cli extraction PR.
- **Where:** `crates/md-codec/Cargo.toml` line ~13 (`categories = ["cryptography::cryptocurrencies", "encoding", "command-line-utilities"]`)
- **What:** `"command-line-utilities"` is now md-cli-only. Remove from md-codec's categories list when shipping the description cleanup.
- **Why deferred:** Same FOLLOWUPS deferral as the description cleanup; bundle them together in v0.16.1.
- **Status:** `resolved 4fff2f2`
- **Tier:** `v0.16.1`

### `v0.16-md-cli-vectors-default-out-dir-cwd-relative` — `vectors --out` default path is CWD-relative

- **Surfaced:** Spec-stage architect review of the md-cli extraction PR.
- **Where:** `crates/md-cli/src/cmd/vectors.rs` line ~12 (`out_dir = PathBuf::from(out.unwrap_or_else(|| "crates/md-codec/tests/vectors".into()))`)
- **What:** The default output directory is a CWD-relative path that only resolves correctly when the CLI is invoked from the workspace root. Pre-existing bug not introduced by the extraction PR. Either make `--out` a required arg, resolve from `CARGO_MANIFEST_DIR`, or document the CWD requirement explicitly in the subcommand's `--help`.
- **Why deferred:** Pre-existing behavior; no behavior change in the v0.16.0 extraction.
- **Status:** `resolved 4fff2f2 — default resolves from concat!(env!("CARGO_MANIFEST_DIR"), "/../md-codec/tests/vectors") so it works regardless of CWD.`
- **Tier:** `v0.16.1`

### `v0.16-md-cli-md-codec-path-dep-needs-version-for-publish` — md-cli's path-only md-codec dep blocks `cargo publish`

- **Surfaced:** Spec-stage architect review of the md-cli extraction PR (Q4).
- **Where:** `crates/md-cli/Cargo.toml` (`md-codec = { path = "../md-codec" }`)
- **What:** Cargo rejects path-only deps at `cargo publish` time. Before the C-state transplant (md-cli moves to a third sibling repo) or any direct `cargo publish md-cli`, the dep must gain a `version` field: `md-codec = { path = "../md-codec", version = "0.16.0" }`. Path-only is fine for in-repo development now.
- **Why deferred:** No publish is happening at v0.16.0; the C-state cycle's brainstorm will own this transition.
- **Status:** `resolved 4fff2f2 — md-cli/Cargo.toml now declares md-codec = { path = "../md-codec", version = "0.16.0" }.`
- **Tier:** `external` (deferred to the C-state cycle)

### `v0.16-cargo-bin-md-invocation-caveat` — smoke.rs doc-comment should note `-p md-cli` invocation requirement

- **Surfaced:** Phase 1 architect review (`design/agent-reports/phase-1-review-md-cli-extraction.md` N1)
- **Where:** `crates/md-cli/tests/smoke.rs` doc-comment
- **What:** `assert_cmd::Command::cargo_bin("md")` resolves the binary by name. While md-codec retains a `[[bin]] name = "md"` (it doesn't post-Phase-2, but other crates in the workspace may add similar bins later), naive `cargo test --workspace` runs may pick up the wrong binary if multiple `md` targets exist. Recommend a comment in smoke.rs noting the `-p md-cli` invocation as the prescribed test command.
- **Why deferred:** Documentation polish; today's workspace state has only one `md` bin, so the failure mode is theoretical.
- **Status:** `resolved 4fff2f2 — doc-comment now names cargo test -p md-cli as the prescribed invocation and explains why.`
- **Tier:** `v0.16.1`

### `v0.16-md-cli-manifest-publish-fields-missing` — md-cli omits `readme`, `homepage`, `documentation`

- **Surfaced:** Phase 1 architect review (`design/agent-reports/phase-1-review-md-cli-extraction.md` N2)
- **Where:** `crates/md-cli/Cargo.toml` `[package]` block
- **What:** md-codec's manifest declares `readme`, `homepage`, and `documentation`; md-cli's does not. Appropriate for a v0.1.0 pre-release crate (no README exists yet, no docs.rs page), but these fields should be added when md-cli becomes a primary published crate.
- **Why deferred:** No publish is happening at v0.16.0/v0.1.0; deferred to the publish cycle.
- **Status:** `resolved 4fff2f2 — readme = "README.md", homepage, documentation fields added; README itself was created in dc712e4.`
- **Tier:** `external` (publish-cycle prep)

### `v0.16-plan-task4-step11-cargo-test-claim-incorrect` — Phase 2 commit-message body wrongly claims `cargo test --workspace` passes

- **Surfaced:** Phase 2 architect review (`design/agent-reports/phase-2-review-md-cli-extraction.md` N1)
- **Where:** `design/IMPLEMENTATION_PLAN_md_cli_extraction.md` Task 4 Step 11 commit-message-body explanatory note (~line 615)
- **What:** The plan's Phase 2 commit-message template asserts `cargo test --workspace` passes after Phase 2 because `cargo_bin("md")` resolves uniquely once md-codec drops `[[bin]]`. That claim is wrong: md-codec/tests/cmd_*.rs files reference `assert_cmd`/`predicates`/`insta`/`tempfile`, but Phase 2 strips md-codec's `[dev-dependencies]`. Phase 2's commit leaves `cargo test --workspace` broken in a transient state; Phase 3's `git mv` resolves it. The plan-text claim should be corrected to "cargo test -p md-cli passes; cargo test --workspace is transiently broken until Phase 3 mechanically resolves it."
- **Why deferred:** Plan-text correction has no functional impact; plan is a historical artifact at this point.
- **Status:** `resolved 4fff2f2 — plan prose updated to describe the actual transient-break-until-Phase-3 state.`
- **Tier:** `v0.16.1`

### `v0.16-insta-snap-source-headers-stale` — moved snapshot files retain `source: crates/md-codec/tests/...` metadata

- **Surfaced:** Phase 3 architect review (`design/agent-reports/phase-3-review-md-cli-extraction.md` N1)
- **Where:** `crates/md-cli/tests/snapshots/*.snap` (all 22 files)
- **What:** All 22 moved `.snap` files contain insta-generated `source:` YAML headers that still reference `crates/md-codec/tests/...`. Snapshot matching is keyed on the snapshot name, not the source header, so the headers do not affect test correctness. The headers will auto-correct on the next `cargo insta review` or `cargo insta accept` cycle.
- **Why deferred:** Cosmetic; resolves automatically on next snapshot review cycle.
- **Status:** `resolved 4fff2f2 — sed-replaced all 22 source: headers from crates/md-codec/tests/ to crates/md-cli/tests/.`
- **Tier:** `v0.16.1`

### `v0.16-phase2-review-mis-confirmation-process-note` — Phase 2 architect review confirmed an unstaged edit as committed

- **Surfaced:** Phase 3 architect review (`design/agent-reports/phase-3-review-md-cli-extraction.md` N2)
- **Where:** `design/agent-reports/phase-2-review-md-cli-extraction.md` Confirmation #2 ("All three corpus-path pre-fixes are confirmed in 9e12253")
- **What:** The Phase 2 review claimed the `cmd/vectors.rs` `include!` edit landed in commit `9e12253`. In fact the edit was performed in the working tree but never staged; the hotfix at `f9e01ee` committed it after Phase 2's review was written. The reviewer apparently read the working tree, not HEAD. The remediation is in place (hotfix + a feedback memory `feedback_verify_committed_content_not_working_tree.md`); this entry is a process audit trail.
- **Why deferred:** No code action needed; the hotfix is on the branch and the review process now has a concrete example.
- **Status:** `wont-fix — process-audit record only; closed without code action. Remediation already in place via the hotfix at f9e01ee + feedback memory feedback_verify_committed_content_not_working_tree.md.`
- **Tier:** `v0.16.1`

### `v0.16-workspace-deps-bitcoin-clap-anyhow-regex-bip39-not-centralized` — direct deps duplicated across md-codec and md-cli

- **Surfaced:** Phase 1 code-quality review (minor finding)
- **Where:** workspace root `Cargo.toml` `[workspace.dependencies]` and per-crate `[dependencies]`
- **What:** `bitcoin = "0.32"` is declared in both `crates/md-codec/Cargo.toml` and `crates/md-cli/Cargo.toml` at the same version. Same applies to `clap`, `anyhow`, `regex`, `serde`, `serde_json`, `bip39` (md-codec uses bip39; md-cli reserves it for future use). The workspace already centralizes `miniscript`. Lift the duplicated deps to `[workspace.dependencies]` and have each crate inherit via `workspace = true`. Highest-value lift is `bitcoin` because version drift between the two crates would be a real bug. Out of scope for the v0.16.0 extraction PR.
- **Why deferred:** Workspace refactor; no behavior change in the v0.16.0 extraction.
- **Status:** `resolved 4fff2f2 — bitcoin and bip39 (the actually-shared deps) lifted to [workspace.dependencies]; both crates inherit via workspace = true. clap/anyhow/regex/serde/serde_json remain per-crate (md-cli only) since they're not duplicated.`
- **Tier:** `v0.16.1`

### `v0.17.1-from-policy-round-trip-integration` — round-trip integration test for `encode --from-policy`

- **Surfaced:** v0.17 Phase 5 — attempted to add an `encode → decode/inspect` round-trip integration test for the 2-of-3 multisig pattern; the decode-side canonicity gate (`non-canonical wrapper requires explicit origin for @0, but none provided`) blocked it. The blocker is unrelated to v0.17: md-cli's existing canonicity validation predates this cycle.
- **Where (as resolved):** `crates/md-cli/tests/cmd_encode.rs::encode_decode_roundtrip_thresh_2_of_3_tap_with_explicit_path` and `encode_decode_roundtrip_inheritance_pattern_with_explicit_path`. The v0.18 Phase 1 `--path` fix unblocked the canonicity gate (explicit path satisfies the non-canonical wrapper origin requirement without needing per-`@N` `--key` xpubs). v0.18 Phase 5 (Item F) added both round-trip tests.
- **What shipped:** Two integration tests that round-trip `thresh(2,pk(@0),pk(@1),pk(@2))` with `--path "48'/0'/0'/2'"` and `or(pk(@0),and(pk(@1),older(144)))` with `--path "86'/0'/0'"`. Both encode → decode and verify the rendered template contains the expected fragments (NUMS hex for the 2-of-3, extracted @0 + and_v + older for the inheritance pattern).
- **Why this resolution:** Phase 1's `--path` threading provides a simpler path to the canonicity gate than the original three-xpub `--key @N=<xpub>` plan. No real testnet xpubs needed.
- **Status:** `resolved 2026-05-09 by v0.18 Phase 5 (commit follows)`
- **Tier:** v0.17.1 (closed by v0.18).

### `v0.17-md-cli-tap-multi-leaf-policy-compile` — `md compile --context tap` rejects multi-leaf policies; needs NUMS internal-key emission

- **Surfaced:** 2026-05-09 user-driven exploration of `md compile` against Pieter Wuille's online policy-to-miniscript compiler example.
- **Where (as resolved):**
  - `crates/md-cli/src/compile.rs` — bare-pk gate dropped; switched to `Policy::compile_tr` with auto-NUMS fallback default.
  - `crates/md-cli/src/main.rs` — `Compile` and `Encode` subcommands gained `--unspendable-key <KEY>` flag.
  - `crates/md-cli/src/parse/template.rs` — `walk_tr` recognizes BIP-341 NUMS H-point and emits `Tag::TrUnspendable`; `walk_miniscript_node` extended for `Terminal::AndV`, `Terminal::Older`, `Terminal::Verify`.
  - `crates/md-codec/src/tag.rs` + `tree.rs` — new `Tag::TrUnspendable` (extension sub-code 0x05) + `Body::TrUnspendable { tree }`.
- **What shipped (v0.17):**
  1. ✅ Accept any `policy.compile_tr(unspendable_key)` output, not just bare `pk(...)`. Bare-pk gate removed.
  2. ✅ Auto-NUMS internal key for policies where miniscript can't extract a key-path candidate. Implemented via new `Tag::TrUnspendable` (md-codec wire-format extension sub-code 0x05) with implicit BIP-341 NUMS H-point — internal key not encoded on the wire, every conforming decoder substitutes the canonical x-only hex.
  3. ✅ New `--unspendable-key <KEY>` flag on `md compile` and `md encode --from-policy`. Tap-context-only fallback hint passed to miniscript's `compile_tr`. Defaults to BIP-341 NUMS H-point (auto-NUMS) when omitted. Rejected for `--context segwitv0`, when used without `--from-policy`, and when empty. (Note: original followup proposed `--internal-key`; renamed to `--unspendable-key` per v0.7.2 precedent which fixed the same naming-as-coercion mistake.)
  4. ✅ Tap-leaf miniscript fragments AndV/Older/Verify wired through (covers inheritance / timelock pattern). Other terminals (AndB, AndOr, OrB/C/D, OrI, After, hashes) deferred to v0.18+.
- **What did NOT ship (deferred):**
  - **BIP-388 `{a,b}` brace syntax for multi-branch tap trees.** Spike-verified that miniscript's policy compiler does not emit this shape from any tested policy (compact single-leaf miniscript fragments like `multi_a`, `and_v` are preferred). Hand-written `tr(KEY, {a,b})` templates remain rejected by `walk_tap_tree` with a v0.18+ followup error. This was originally proposed as item 4 above but turned out to be unnecessary for real-world policies and is a separate cycle.
  - **Followup correction note:** the original entry claimed md-codec already shipped `policy_to_bytecode` machinery in v0.7.0 with the substrate intact through v0.16. Verification showed the substrate was deleted in commit `5350f8a` (v0.12.0) along with the v0.x byte-aligned format. v0.17 therefore implements multi-leaf support md-cli-locally (with new wire-format tag in md-codec for the NUMS case), not by wiring through to a pre-existing md-codec API.
- **Status:** `resolved 5d2de0f` (md-codec v0.17.0 + md-cli v0.2.0; commits 49739e5..5d2de0f on branch `feat/v0.17-tap-multi-leaf-policy`).
- **Tier:** v0.17 (closed). Carry-over followup `v0.17.1-from-policy-round-trip-integration` filed for the round-trip integration test.

### `v0.16-smoke-rs-doc-comment-renamed-claim-mismatch` — Phase-1 smoke.rs claims "renamed in Phase 3" but Phase 3 keeps it

- **Surfaced:** Phase 1 code-quality review (minor finding)
- **Where:** `crates/md-cli/tests/smoke.rs` doc-comment line ~3 (`Renamed in Phase 3 once the moved CLI test suite arrives.`)
- **What:** The Phase-1 spec template for smoke.rs included a doc-comment promising rename in Phase 3. The plan's Phase 3 task does not actually rename or remove smoke.rs (it stays as a CLI sanity canary alongside the 15 moved tests). The doc-comment is therefore misleading. Either rephrase the comment to match reality (e.g., "Retained as a canary smoke test after Phase 3 lands the full CLI suite") or remove the comment entirely.
- **Why deferred:** Cosmetic; not a behavioral or correctness issue.
- **Status:** `resolved 4fff2f2 — doc-comment rewritten to drop the stale Phase-3 rename claim and add the cargo test -p md-cli invocation note.`
- **Tier:** `v0.16.1`

### `wallet-id-is-really-template-id` — current `WalletId` identifies a policy template, not a wallet instance

- **Surfaced:** 2026-04-29 mk1 design discussion. While drafting `design/mk/SPEC_mk_v0_1.md` §5 (recovery-flow linkage between policy card and key cards), the user observed that md-encoded wallet descriptors are themselves reusable across wallets and may have zero-many actual wallet instances associated with them. The `WalletId = SHA-256(canonical_bytecode)[0..16]` is computed over the BIP 388 *template* (with `@N` placeholders), not over the assembled descriptor with concrete cosigner xpubs. Therefore two distinct wallets that share an identical policy template (same multisig shape + same shared path, different cosigner sets) produce identical md1 wallet IDs. The "wallet ID" name is misleading; what we have is really a "policy ID" or "template ID."

- **Implications:**
  - **md1 cards** have a many-to-many relationship with actual wallets: zero (engraved speculatively for "I might use this template"), one (instantiated for a single wallet), or many (re-used across multiple wallets that happen to share the template). The wallet-ID-as-anchor framing in the BIP draft and the `wallet_id` rustdoc treats this as one-to-one, which is wrong.
  - **mk1 wallet-ID stubs** (per `design/mk/SPEC_mk_v0_1.md` §3.3) inherit the same naming. The stub on a key card identifies the *template* the xpub serves, not a unique wallet instance. The mk SPEC's §5 recovery flow already does the right thing (cryptographic match happens at descriptor reassembly, not at stub match), but the WORDING calls the stub a "wallet ID" which is misleading.
  - **The "wallet ID anchor"** described in the MD BIP draft (the optional 12-word BIP 39 mnemonic engraved on a separate medium for cross-verifying a digital backup) is anchoring the *template*, not the wallet. Users who hold two wallets at the same template would have two physical anchor cards with identical 12-word phrases — confusing at best.

- **Where:**
  - `crates/md-codec/src/wallet_id.rs` (canonical computation: `compute_wallet_id`, `WalletId` type)
  - `bip/bip-mnemonic-descriptor.mediawiki` §"Wallet identifier (Tier 3)" (line ~679 in current draft)
  - `crates/md-codec/src/chunking/...` (chunk-header `wallet_id` stub field)
  - `design/mk/SPEC_mk_v0_1.md` §3.3, §5 (mk1 wallet-ID stubs and recovery flow)
  - `bip/bip-mnemonic-key.mediawiki` (TBD; mk1 BIP draft will inherit the rename)

- **Proposed v0.8 shape** (agreed in 2026-04-29 design session):

  1. **Rename** the existing 16-byte template-only hash from `WalletId` → `PolicyId` (or `TemplateId`; bikeshed at v0.8 implementation time). Pure naming change in code, rustdoc, spec text, and BIP draft. The 16-byte value, the 4-byte chunk-header stub, and the 12-word BIP 39 anchor encoding are all **unchanged**; only the name and the framing shift. No wire-format break.

  2. **Define** a new derived quantity:

     ```text
     WalletInstanceId = SHA-256(canonical_bytecode || canonical_xpub_serialization)
     ```

     where `canonical_xpub_serialization` is the concatenation of each `@N`-placeholder's resolved xpub in placeholder-index order, in BIP 32 78-byte serialization form. The `WalletInstanceId` is **defined in the BIP** (so every tool computes it the same way) but is NOT carried by any physical card or wire structure. It's a recovery-time derivation: tools that have the policy card + the cosigners' xpubs (whether from md1 + mk1 cards, from a digital descriptor backup, or from the wallet itself) can compute it on demand.

     No new physical Tier-3 anchor for `WalletInstanceId` is introduced. The existing BIP 39 12-word phrase anchor remains a `PolicyId` anchor, with renamed framing.

  3. **Use `WalletInstanceId` in mk SPEC §5** recovery flow. The current mk1 spec recomputes the policy ID at step 4 to verify reassembly; the v0.8 update changes step 4 to compute and verify the `WalletInstanceId` — which is the actual cryptographic check that distinguishes "this xpub set, plugged into this template, produces this exact wallet" from "some other xpub set in the same template family." The stub-match in step 2 stays exactly as is (template-level filter, fast).

- **Why deferred:** Naming change is mechanical but touches many surfaces (code identifiers, rustdoc, spec text, BIP draft, in-flight mk1 design). The new `WalletInstanceId` definition is small (one paragraph in the BIP, ~20 lines of derived helper in md-codec) but should land alongside the rename so the conceptual split is introduced atomically rather than across two releases.

- **Status:** resolved md-codec-v0.8.0. All three steps of the proposed v0.8 shape landed atomically: (1) `WalletId` → `PolicyId` rename across ~720 references and ~40 files (code, rustdoc, spec, BIP draft, README, CHANGELOG, MIGRATION); (2) new `WalletInstanceId` 16-byte derived identifier with `pub fn compute_wallet_instance_id(canonical_bytecode, xpubs)` helper, three unit tests, and a new `===Wallet Instance ID===` BIP draft section; (3) the mk1 SPEC §5 recovery-flow step-4 update lands in the sibling `bg002h/mnemonic-key` repo (not in this commit; doc-only follow-up over there). Wire format byte-identical to v0.7.x; vector files regenerated under `"md-codec 0.8"` family token.
- **Tier:** v0.8 (closed)

### `chunk-set-id-rename` — rename "wallet identifier" → `chunk_set_id` in md1

- **Surfaced:** 2026-04-29 mk1 v0.1 closure-design pass (Q-5 / D-15). Companion entry: `chunk-set-id-rename` in `bg002h/mnemonic-key` `design/FOLLOWUPS.md`.
- **Where:**
  - `bip/bip-mnemonic-descriptor.mediawiki` §"Header" line ~188 ("Wallet identifier (4 chars, 20 bits)…")
  - `crates/md-codec/src/chunking/...` (chunked-header field name, getters, error messages)
  - `crates/md-codec/src/...` (any other "wallet identifier" / `wallet_identifier` symbol references)
  - `MIGRATION.md` and CHANGELOG (rename note for the docs-only release)
- **What:** md-codec v0.8.x ships the chunked-string-header 20-bit per-encoding random tag under the name "wallet identifier." Per the closure-design naming review the name conflicts with `Policy ID` and `Wallet Instance ID` and means neither — it identifies the chunk-set assembly, nothing more. Rename to `chunk_set_id` across the BIP, code, and docs. Wire format unchanged; this is purely a documentation and code-symbol rename, suitable for a docs-and-symbols-only release (proposed: md-codec v0.9.0).
- **Why deferred:** Surfaced after v0.8.0 ship; needs its own docs-only release. The mk1 BIP submission is gated on this rename landing first (mk1 cannot publish referencing a name md1 itself does not use).
- **Sequencing requirement:** This rename is a hard precondition for mk1's formal BIP submission. Should be released before mk1's `bip-cross-reference-completeness` audit closes.
- **Status:** resolved md-codec-v0.9.0. Renamed `ChunkPolicyId → ChunkSetId`, `PolicyIdSeed → ChunkSetIdSeed`, `EncodeOptions::policy_id_seed → chunk_set_id_seed`, error variants `PolicyIdMismatch → ChunkSetIdMismatch` / `ReservedPolicyIdBitsSet → ReservedChunkSetIdBitsSet`, struct fields `ChunkHeader::Chunked.policy_id → chunk_set_id` / `Chunk.policy_id → chunk_set_id` / `Verifications.policy_id_consistent → chunk_set_id_consistent`, plus all related test helpers and prose (~85 sites; ~150 references). BIP §"Wallet identifier" → §"Chunk-set identifier" with v0.8→v0.9 naming-note. Wire format byte-identical to v0.8.x; test-vector corpora regenerate due to rename of `expected_error_variant` strings and family-token roll. mk1's BIP-submission gate is now cleared.
- **Tier:** v0.9 (closed)

### `md-path-dictionary-0x16-gap` — add missing testnet 0x16 entry to path dictionary

- **Surfaced:** 2026-04-29 mk1 v0.1 Phase 2 BIP review (commit `4728230` in `bg002h/mnemonic-key`). Companion: `md-path-dictionary-0x16-gap` in `bg002h/mnemonic-key` `design/FOLLOWUPS.md`.
- **Where:**
  - `bip/bip-mnemonic-descriptor.mediawiki` §"Path dictionary" lines ~339-349 — testnet rows list 0x11, 0x12, 0x13, 0x14, 0x15, 0x17 with no 0x16.
  - `crates/md-codec/src/bytecode/path/` — `Tag::SharedPath` indicator dictionary in code (mirror).
- **What:** Mainnet has indicator 0x06 (`m/48'/0'/0'/1'`, BIP 48 nested-segwit multisig) but the testnet companion 0x16 (`m/48'/1'/0'/1'`) is absent from md1's published BIP table and code. This is plausibly an oversight rather than a deliberate omission — every other mainnet path family has a testnet pair, and BIP 48 nested-segwit is the only one missing on the testnet side. mk1 v0.1 inherits the gap by its byte-for-byte mirror clause and currently documents `0x16` as reserved-pending-md1-update; closing the gap on the md1 side lets mk1 inherit cleanly.
- **Why deferred:** Single-row dictionary addition, low complexity, but is technically a wire-format extension (existing decoders treat 0x16 as reserved). Suitable for the next md-codec release that touches the path dictionary.
- **Status:** resolved md-codec-v0.9.0. Added `0x16 = m/48'/1'/0'/1'` to dictionary in `crates/md-codec/src/bytecode/path.rs` (DICT array, FIXTURE table, both negative-test arrays adjusted, dictionary array size 13 → 14). BIP §"Path dictionary" gains the new row between `0x15` and `0x17`. New TDD-style positive test `indicator_0x16_decodes_to_bip48_testnet_p2sh_p2wsh` plus corpus vector `t1_sh_wsh_testnet_0x16` (schema 2) exercising the indicator via `EncodeOptions::with_shared_path("m/48'/1'/0'/1'")`. Verified single-byte `0x16` encoding (not explicit-path fallback) per opus P2 review Q7.
- **Tier:** v0.9 (closed)

### `path-dictionary-mirror-stewardship` — formalize the md1↔mk1 path-dictionary inheritance contract

- **Surfaced:** 2026-04-29 mk1 v0.1 Phase 2 BIP review open observation (commit `4728230` in `bg002h/mnemonic-key`). Companion: `path-dictionary-mirror-stewardship` in `bg002h/mnemonic-key` `design/FOLLOWUPS.md`.
- **Where:** Process / cross-repo coordination. Likely lands as a one-paragraph note in `bip/bip-mnemonic-descriptor.mediawiki` §"Path dictionary" plus a parallel note in mk1's spec, plus a CHANGELOG / RELEASE_PROCESS checklist item.
- **What:** mk1's path dictionary is contractually identical to md1's `Tag::SharedPath` table ("byte-for-byte mirror"). Today this is a prose statement in mk1's spec/BIP, not a tracked invariant. If md1 allocates new dictionary entries (e.g., closing the 0x16 gap or adding new BIP-style accounts in a future md1 release), mk1 inherits the allocation by the mirror clause — but a future md1 release could land a path-dictionary change without an mk1 spec amendment, producing silent drift. Formalize the inheritance contract: bidirectional release-checklist item that "if path dictionary changes, both repos must update in lockstep before either ships."
- **Why deferred:** Process / stewardship concern, not blocking any specific release. Becomes load-bearing the next time either repo touches the path dictionary.
- **Status:** resolved md-codec-v0.9.0. Created `design/RELEASE_PROCESS.md` documenting the lockstep-checklist invariant (any path-dictionary change requires a coordinated mk1 spec amendment in the same release window), CLAUDE.md crosspointer maintenance rules, SHA pin / family-generator practice, and a 16-step standard release checklist. BIP §"Path dictionary" gains a "Cross-format inheritance" paragraph pointing readers to the release-process doc.
- **Tier:** external (closed — invariant now tracked)

### `tag-sharedpath-rustdoc-stale-0x33` — `path.rs` rustdoc says `Tag::SharedPath` is `0x33`; actual is `0x34`

- **Surfaced:** opus P2 review of v0.9.0 (commit `e622540`, see `design/agent-reports/v0-9-phase-2-review.md` finding F2).
- **Where:** `crates/md-codec/src/bytecode/path.rs` lines 63, 168, 170, 171, 188, 199, 260 — rustdoc references claim `Tag::SharedPath` is `0x33`.
- **What:** Actual value is `0x34` (per `crates/md-codec/src/bytecode/tag.rs:122`). The v0.5→v0.6 renumber bumped `Placeholder → 0x33` and `SharedPath → 0x33 → 0x34`, but `path.rs` rustdoc was not swept. Cosmetic but misleading for anyone reading the rustdoc to understand wire-format byte positions. No functional impact; the actual encoder/decoder uses the correct `Tag::SharedPath.as_byte()`.
- **Why deferred:** Pre-existing in v0.6+; surfaced during P2 review but P2-orthogonal. Trivial sed `s/SharedPath\` (`0x33`)/SharedPath\` (`0x34`)/g` plus a few prose forms. Suitable for any v0.9.x housekeeping window.
- **Status:** resolved md-codec-v0.9.1. Eight rustdoc sites updated; `cargo doc` clean.
- **Tier:** v0.9.x (closed)

### `policy-compiler-rustdoc-broken-link` — `Concrete::compile_tr(unspendable_key)` intra-doc-link warning

- **Surfaced:** Observed during cargo doc runs in v0.7.2+ and again during v0.9.0 P1 work. Pre-existing rustdoc warning unrelated to v0.9 changes.
- **Where:** `crates/md-codec/src/policy_compiler.rs:19` — `[\`Concrete::compile_tr(unspendable_key)\`]` rustdoc link.
- **What:** rustdoc emits `warning: unresolved link to \`Concrete::compile_tr(unspendable_key)\`` because the `(unspendable_key)` parameter notation isn't valid intra-doc syntax (parens are interpreted as a method-disambiguator, which fails to resolve). Lines 78 and `bin/md/main.rs:143` use the same prose but without bracket-link syntax, so they don't warn.
- **Fix:** drop the bracket form on line 19 (keep just backticks: `` \`Concrete::compile_tr(unspendable_key)\` ``), or rewrite as a proper link to `[\`miniscript::policy::Concrete::compile_tr\`]` and move the `(unspendable_key)` clarification into surrounding prose.
- **Why deferred:** Pre-existing pre-v0.9; doesn't block CI (warning, not error). Catches whenever the implementer next runs `cargo doc`.
- **Status:** resolved md-codec-v0.9.1. Dropped bracket-link form on `policy_compiler.rs:19`; kept code-formatting backticks. `cargo doc` now warning-free.
- **Tier:** v0.9.x (closed)

### `reproducible-builds` — bit-for-bit reproducible builds

- **Surfaced:** 2026-04-29 conversation post-md-codec-v0.9.0 ship. User asked whether reproducible builds are achievable and when to implement.
- **Where:**
  - `rust-toolchain.toml` (new, repo root) — pin exact rustc version + components
  - `.cargo/config.toml` (new, repo root) — `--remap-path-prefix`, deterministic codegen flags
  - `flake.nix` or `Dockerfile.repro` (new, v1.0 milestone) — hermetic build environment
  - `.github/workflows/repro-build.yml` (new, v1.0) — CI job that builds twice and diffs
  - README + RELEASE_PROCESS — verification recipe for end users
- **What:** Two-phase plan.
  1. **Cheap wins (any time, ~30 min).** Pin the rust toolchain via `rust-toolchain.toml` so all builds use the exact same compiler. Add `.cargo/config.toml` with `--remap-path-prefix=$(pwd)=.` and `-C codegen-units=1` so binaries don't bake in the build path or vary by parallelism. These are no-ops for normal contributors, modest improvement for any auditor diffing two builds. Cargo.lock is already committed; SHA-pinned test vectors already demonstrate reproducibility-aware design at the test-data level.
  2. **Full hermetic build (v1.0 milestone).** Add a Nix flake (or pinned Docker image) that fixes every input — toolchain, system libraries, build env — so any auditor can produce the same binary as the published release. Add a CI job that builds twice on different runners and asserts byte-identical output (Linux only initially; macOS/Windows linker reproducibility is a long tail). Document a verification recipe in README so users can verify a release tag against a published binary. Pairs naturally with v1.0 API+wire stability — once those settle, it's worth the trust statement.
- **Why deferred:** Pre-v1.0, the wire format and public API are still moving (cf. v0.7→v0.8→v0.9 rename cascade). Building hermetic-build infrastructure now means re-doing it each time a major release breaks something. Auditors don't typically care about pre-1.0 reproducibility either — there are too many other moving parts. The cheap pins are different: they're free now and accumulate value, so they can land in any housekeeping window before v1.0.
- **Status:** ✓ **RESOLVED 2026-06-24 — the toolkit-led `reproducible-builds-musl` cycle, P3b (md leg).** The remap that phase-1's own plan listed as the key path-reproducibility win — and that md-codec-v0.9.1 had **OMITTED** from `.cargo/config.toml` (grep-verified absent; root cause of the **empirically PROVEN** path-leak: two release builds from byte-identical source at DIFFERENT paths were NOT byte-identical, an absolute build-path leak in `.rodata` panic-`Location` strings + a `$HOME` PRIVACY leak baked into every shipped binary) — is now **DELIVERED**, and BOTH phases of this slug are complete:
  - **The `--remap-path-prefix` remap is now ADDED**, in the **re-homed** release build (`.github/workflows/man-pages.yml` `musl-binaries`), not in a committed `.cargo/config.toml` value (a committed config value passes to rustc verbatim with no `$PWD` expansion → no-op + false assurance). The x86_64 leg runs `cargo build … --remap-path-prefix=/build/src=/build` inside the hermetic container at the fixed `/build/src`; the aarch64 (`cross`) leg uses `--remap-path-prefix=/project=/build` for cross's fixed internal mount. CFLAGS `-ffile-prefix-map` + `SOURCE_DATE_EPOCH` close the secp256k1-sys `cc`-under-musl leaks.
  - **Phase 2's hermetic build is DELIVERED** via the **digest-pinned container** (`rust:1.85.0@sha256:0ff31c…` + musl-tools, homed in the toolkit's `Dockerfile.repro`, consumed BY BUILT-DIGEST) for x86_64 and the **digest-pinned `cross` image** (`Cross.toml`, `ghcr.io/cross-rs/aarch64-unknown-linux-musl@sha256:702154f5…`) for aarch64.
  - **Committed `vendor/`** (the full crates.io dep graph, INERT — no committed `[source]` block) makes the build `--locked --offline`. md is **fork-free** → the **TWO-block** `--config` `[source]` activation (crates-io + vendored-sources; no git-fork stanza). Offline two-block resolution from committed `vendor/` empirically verified (EXIT 0; dropping `vendored-sources.directory` REDs EXIT 101 — the directory block is load-bearing).
  - **CI proves it** via the toolkit's reusable `reproducible-musl-build.yml` (the `repro` caller job; two-distinct-path double-build + cc-validate + gzip-residue), runnable WITHOUT a release tag via `man-pages.yml`'s `workflow_dispatch` (the man-build + release-upload steps are `if:`-guarded off for a manual dispatch). Per-binary verify recipe authored at `docs/verify-reproducibility.md`. All NO-BUMP (CI-infra + docs).
- **Tier:** ✓ RESOLVED — phase 1 (the remap) + phase 2 (hermetic env) both delivered by the toolkit-led `reproducible-builds-musl` cycle, P3b. **Companion:** the toolkit `reproducible-builds-musl` cycle (`mnemonic-toolkit` — `cycle-prep-recon-reproducible-builds-musl.md` + the P3 recon `design/P3_RECON_codec_repos.md`; the centralized recipe `reproducible-musl-build.yml` + `Dockerfile.repro` + `ci/repro/*.sh` + `Cross.toml`, pinned at toolkit `6e37b18e`). md is the FIRST codec re-home (proves the cross-repo pattern); `ms`/`mk` follow.

### `walletinstanceid-rendering-parity` — should `WalletInstanceId` (Type 0) get a BIP-39 word rendering parallel to `PolicyId`?

- **Surfaced:** 2026-04-29 v0.10 brainstorm conversation (post-Q11). Asked while exploring the Type 0 / Type 1 PolicyId typology framing.
- **Where:** `crates/md-codec/src/policy_id.rs` — `WalletInstanceId` currently has only `Display` (32 hex chars), no `to_words()`. `PolicyId` has both.
- **What:** v0.8.0 added `WalletInstanceId` as a recovery-time derivation, deliberately omitting BIP-39 rendering because Type 0 has no engraving use case (it's derivable from inputs the user already has — bytecode from md1 + xpubs from mk1/seeds — so engraving the output is redundant). Adding `WalletInstanceId::to_words()` is technically trivial (~5 lines; same BIP-39 input shape as `PolicyId`) but would imply an engraving use case that doesn't currently exist, inviting users to engrave Type 0 phrases under false impressions.
- **When this becomes load-bearing:** if a real workflow surfaces that wants Type 0 in 12-word form (e.g., "engrave the assembled-wallet instance fingerprint as a stronger anchor than just template fingerprint" — useful for foreign-xpub-multisig recovery where you want to verify the *complete* wallet, not just the template). At that point also reopen the type-tagging question (HRP-prefix codex32 vs BIP-39, since rendering Type 0 alongside Type 1 in the same encoding scheme would create user-confusion risk).
- **Why deferred:** No current workflow requires it. Adding it speculatively reinforces the wrong mental model (suggesting Type 0 is engrave-worthy). YAGNI.
- **Status:** open
- **Tier:** v1+ (or wont-fix if no Type 0 engraving workflow ever surfaces)

### `v2-design-questions` — clean-slate questions to revisit at a major redesign

> **RESOLUTION (2026-05-10): Addressed via the md-codec v0.30 wire-format-redesign cycle.** See `design/SPEC_v0_30_wire_format.md`, `design/IMPLEMENTATION_PLAN_v0_30.md`, and `design/agent-reports/spike-v0.30-{q9,q10,q11,q13,q6}-pre-spec.md`. Per-item disposition table below; original analysis preserved unchanged for historical context.
>
> **Per-item disposition (Q1–Q13 + 3 smaller wins):**
>
> | Item | Disposition | Where |
> |------|-------------|-------|
> | Q1 (unified per-`@N` block) | Absorbed into Q11 | SPEC §6 |
> | Q2 (path dictionary) | Resolved-by-v0.11 (path dictionary already retired pre-v0.30) | SPEC §1.3 |
> | Q3 (md1+mk1 unification) | Foreclosed (sibling-format-bundle decision per `CLAUDE.md`) | SPEC §1.5 |
> | Q4 (encoding uniformity) | LP4-ext for variable fields; **fixed-5 retained for bounded `k`/`n`** per "most bit-efficient encoding in circumstances that matter" principle | SPEC §3.3 |
> | Q5 (string-layer split) | Status quo retained (bytecode-layer metadata) | SPEC §8 |
> | Q6 (BCH polynomial separation) | **DEFERRED** per Phase 0a Spike Q6; per-HRP-residue + HRP-mixing sufficient for hand-transcription threat model | spike-v0.30-q6 + SPEC §10 |
> | Q7 (semantic tag ranges) | Implemented within v0.30's 6-bit primary space | SPEC §3.2 |
> | Q8 (version field width) | Widened to 4 bits (absorbs SW1) | SPEC §2 |
> | Q9 (multi child packing) | **SHIPPED** in v0.30 (raw `key_index` only; no per-child tag) | spike-v0.30-q9 + SPEC §4 |
> | Q10 (header bit alignment + in-band discriminator) | Implemented (chunked-flag at bit 0; `version=4`; usable WF set {4, 8, 12}) | spike-v0.30-q10 + SPEC §2 |
> | Q11 (per-`@N` override unification) | **WONT-FIX** per Phase 0a Spike Q11; current bifurcated design empirically optimal | spike-v0.30-q11 + SPEC §6 |
> | Q12 (walker normalization) | Implemented (bare `PkK`/`PkH` on wire; renderer reconstructs `c:` from context) | SPEC §5 |
> | Q13 (tag-space rework) | Bytecode 6-bit / TLV 5-bit split per Phase 3.6 lock | spike-v0.30-q13 + SPEC §3.1 |
> | SW1 (reserved bit folded into version) | Absorbed by Q10 + Q8 | SPEC §2 |
> | SW2 (TLV section length prefix) | **REVERTED** in Phase 3.6 (rollback-as-padding retained from v0.x) per "most bit-efficient encoding in circumstances that matter" | SPEC §9 |
> | SW3 (NUMS-sentinel removal) | Implemented (1-bit `is_nums` flag in `tr()` body; `kiw = ⌈log₂(n)⌉`) | SPEC §7 |
>
> Empirically validated against a 17-wallet × 3-mode corpus: v0.30 wins in all three modes (Mode A −159 bits; Mode B −172 bits; Mode C −182 bits aggregate vs v0.x).

- **Surfaced:** 2026-04-29 v0.10 brainstorm conversation. While locking Q6 (Tag::Fingerprints vs Tag::OriginPaths separation), the question came up: "if we were starting the format from scratch today, would we pick something different?" Yes — and the same question generalizes to other accumulated design choices. Additional items appended 2026-05-10 from the v0.4.5 BIP bitstream-native rewrite cycle, which exercised the v0.11+ wire format deeply enough to surface concrete pain points worth carrying into a v2 retrospective.
- **Where:** Conceptual / cross-cutting. Lives as a v2+ scoping document if/when major-redesign is on the table. Not tied to any specific code path.
- **What:** This entry catalogs design choices that v0.x ships with for good reason (path dependence, accumulated constraints, organic evolution) but that a clean-slate v2.0 redesign would likely re-evaluate. Capturing them now prevents future sessions from reinventing the analysis.

  Specific questions to revisit:

  1. **Unified per-`@N` metadata block.** Today md1 has three different ways to express path/fingerprint metadata (`Tag::SharedPath`, `Tag::Fingerprints`, `Tag::OriginPaths` from v0.10). A fresh design would likely use one block carrying `(fingerprint, path, ...)` tuples per `@N`, with optional shared-path / shared-fingerprint optimizations layered on top. Wire format closer to BIP 380's `[fp/path]xpub` origin-block structure.

  2. **Path dictionary.** v0.x has a 14-entry dictionary of well-known BIP paths (`0x01`–`0x17`) plus explicit-path encoding via `0xFE`. A fresh design might choose: always-explicit (simpler decoder, bigger wire), or a more aggressive dictionary (more compact for common cases, but more allocation churn).

  3. **md1 + mk1 unification.** v0.x ships md1 and mk1 as twin formats with shared BCH plumbing (codex32 + HRP-mixing). A fresh design might unify them into a single "MC" format with one HRP and a top-level type discriminator, eliminating the cross-format coordination overhead. Or — going the other way — split further, with separate HRPs per use case.

  4. **Bytecode encoding uniformity.** v0.x mixes varints, LEB128, and fixed-width u8 fields somewhat ad-hoc. A fresh design might pick one (probably LEB128 throughout for unsigned integers; fixed-width for byte arrays) and apply uniformly.

  5. **String-layer vs bytecode-layer metadata split.** Today most metadata lives in the bytecode layer; the string-layer header carries only chunking metadata. A fresh design might move some per-`@N` metadata directly into the string-layer header for streaming-decoder friendliness.

  6. **BCH polynomial domain separation.** v0.x reuses BIP 93 polynomials with HRP-mixing for cross-format domain separation (md1, mk1, ms1 all share polynomials). A fresh design might use distinct polynomials per format (more rigorous separation; complicates the shared `mc-codex32` extraction targeted at v1.0+).

  7. **Tag space layout.** v0.x has tag bytes scattered across `0x00`–`0x35` (now `0x36+` post-v0.10) due to organic accumulation. A fresh design might reserve byte ranges semantically — operators 0x00-0x3F, framing 0x40-0x4F, etc.

  8. **Header version field width.** v0.x uses 4 bits for version (allowing 16 future versions). A fresh design might use 8 bits or none (using the format-name itself for major-version discrimination).

  **Post-v0.11 retrospective batch (added 2026-05-10).** The v0.4.5 BIP bitstream-native rewrite cycle dug into the v0.11+ wire format in detail and surfaced these additional concrete pain points worth carrying into a v2 retrospective. Items 1-8 above pre-date the v0.11 wire-format reset; items 9-13 below are framed against the shipped v0.11+ wire.

  9. **Variable-arity children should be raw `key_index` fields, not full `Node`s.** `multi(2, @0, @1)` currently encodes each child as a full Node with its own 5-bit `Tag::PkK` + `kiw`-bit `key_index`, even though the parent operator (`Multi`, `SortedMulti`, `MultiA`, `SortedMultiA`) implies "all children are keys." The redundant per-child `Tag::PkK` is 5 wasted bits each. A 3-of-5 multisig burns 25 bits; a 7-of-11 burns 55. Trivial to fix in a wire break — encode `n × kiw` bits directly after the `k − 1` and `n − 1` threshold/count fields.

  10. **Payload header and chunk header bit positions don't align.** Today the payload header packs `[paths:1][reserved=0:1][version:3]` into one 5-bit symbol; the chunk header packs `[version:3][chunked=1:1][reserved=0:1]` into the first 5 bits of its 37-bit header. The dispatch-relevant bit lands at numeric position 3 in payload-header value but position 1 in chunk-header value — which is precisely why the cross-spec "examine bit 3 to dispatch" prose was wrong (fixed 2026-05-10 in commit `2c25259`). A v2 design should put a single unambiguous discriminator bit at the same numeric position across both modes (and ideally encode `version` at the same position too) so an in-band auto-dispatcher works without a caller-provided hint.

  11. **Origin-paths-vs-use-site-paths is asymmetric.** Origin-path divergence is signaled by a header flag (bit 4) with the per-`@N` block packed inline; use-site-path overrides are carried in the `UseSitePathOverrides` TLV entry (tag 0x00). Both are per-`@N` override concerns but use different mechanisms. A v2 design should unify: either both in TLV (saves a header bit and unifies the "per-`@N` override" code path), or both inline (uniform but loses the sparse-encoding win for use-site overrides). TLV-for-both is probably cleaner.

  12. **Walker context-dependent `Check(PkK)` mangling.** In tap context, `walk_miniscript_node` collapses `Terminal::Check(Terminal::PkK(K))` to bare `Tag::PkK` on the wire (because BIP 388 tap-leaf canonical form is bare `pk_k`). In segwitv0 (wsh) context, the same `Check(PkK)` is preserved as `Tag::Check` wrapping `Tag::PkK`. Same miniscript input produces different wire shapes depending on the top-level descriptor. A v2 design could normalize uniformly at the walker (always collapse `Check(PkK)` and `Check(PkH)` to bare key tags) and shift the context-aware decoration to the renderer. Trades wire complexity for renderer complexity, but unifies the wire-shape audit surface. **(Cross-ref, 2026-06-12: FULLY RESOLVED. The v0.30 cycle resolved it for md-cli's walker — `template.rs:607` collapses unconditionally per SPEC §5.1 — and mnemonic-toolkit v0.55.0 dropped its `tap_context` gate so its walker now collapses uniformly too. No remaining context-dependent `Check(PkK)` divergence in the constellation; see the resolved `toolkit-check-pkk-non-tap-non-canonical` companion entry above.)**

  13. **5-bit primary tag space is exhausted.** As of v0.18, every primary slot 0x00–0x1E is allocated, with 0x1F as the extension prefix; the extension subspace (5 more bits) has 5 of 32 slots used (Hash256, Ripemd160, RawPkH, False, True). Future operators must always pay the 5-bit extension overhead. A v2 design should pick a larger primary space (6-bit / 64 slots) or a more spacious extension subspace, sized against the realistic admit-set ceiling for active miniscript fragments.

  **Smaller wins (file under "yes but not load-bearing"):**

  - Fold the payload-header reserved bit (bit 3) into the version field for a 4-bit version (16 generations of breaking changes; same as item 8 above but motivated by the v0.11 reserved-bit being dead space rather than by version-field width).
  - Add an explicit TLV-section length prefix so end-of-section detection isn't an implicit rollback-as-padding contract. (The current 7-bit padding tolerance is load-bearing for codex32 symbol alignment; a length prefix would let decoders distinguish "padding" from "truncation" without the rollback ceremony.)
  - Replace the `kiw = ⌈log₂(n + 1)⌉` NUMS-sentinel widening trick on `tr()` with a separate 1-bit "is-NUMS" flag on the `tr()` body, so `kiw` matches "bits to address n keys" without the off-by-one and so NUMS-vs-not is grep-able at the bit level rather than implicit in the key_index value.

- **Why deferred:** None of these affect v0.10 (or v0.11, v0.12, v1.0). They're meta-design questions worth capturing once and revisiting if a major redesign is ever contemplated. Pursuing any one of them now would mean re-doing wire-format work each iteration, which the project has explicitly avoided pre-v1.0.
- **Status:** **resolved-via-v0.30-cycle (2026-05-10)** — see Resolution block at top of entry.
- **Tier:** v0.30 (design-frozen 2026-05-10; implementation pending across Cycles 2–5 per `IMPLEMENTATION_PLAN_v0_30.md`)

### `v0.30-wire-format-redesign` — md-codec v0.30 design cycle outputs

- **Surfaced:** 2026-05-10. Brainstorm + SPEC + Implementation Plan + Phase 0a empirical spikes + 17-wallet × 3-mode validation comparison cycle ran 2026-05-10. Resolves the `v2-design-questions` catalog wholesale (see disposition table in that entry's Resolution block).
- **Where:**
  - SPEC: `design/SPEC_v0_30_wire_format.md`
  - Implementation plan: `design/IMPLEMENTATION_PLAN_v0_30.md`
  - Spike reports (Phase 0a empirical validation): `design/agent-reports/spike-v0.30-{q9,q10,q11,q13,q6}-pre-spec.md`
  - Originating plan file (in-session brainstorm + iteration log): `/home/bcg/.claude/plans/typed-rolling-spindle.md`
- **What:** Pre-alpha wire-format redesign with clean break (no v0.x decode path; `WireVersionMismatch` rejection of v0.x payloads). Internal `version = 4`; crate version 0.18.x → 0.30.0. Nine concrete changes addressing 11 of the 16 v2-design-questions catalog items; 5 disposed of without code change (Q1/Q2/Q3 archived, Q6/Q11 deferred-or-wont-fix per spike). Empirical validation: −159/−172/−182 bits across the 17-wallet corpus in Modes A/B/C respectively.
- **Cycle structure:** Cycle 1 (design, this cycle) closed by the `md-codec-v0.30-spec-frozen` tag. Cycle 2 (Phases A + B = tag-space rework + header layout). Cycle 3 (Phases C + E + F + G = multi packing + walker normalization + NUMS flag + error taxonomy sweep). Cycle 4 (Phase H = corpus regen). Cycle 5 (Phases I + J = BIP draft rewrite + final tag `md-codec-v0.30.0`). See `IMPLEMENTATION_PLAN_v0_30.md` §3–§5 for per-phase detail.
- **Status:** resolved (verified shipped 2026-11-28 incomplete-CLI survey: implemented in md-codec 0.30.0, 2026-05-10, Phases A-H with their commits listed in `CHANGELOG.md:1973`; `WireVersionMismatch` at `chunk.rs:72`; md-codec is now 0.48.7). Was: Cycle 1 design-frozen, implementation pending.
- **Tier:** v0.30

### `v0.30-phase-a-tree-tests-ignored-pending-corpus-regen` — 12 `tree::tests` marked `#[ignore]` by Phase A

- **Surfaced:** 2026-05-10, md-codec v0.30 Phase A execution. The `IMPLEMENTATION_PLAN_v0_30.md` §3 Phase A stop condition implicitly assumed full `cargo test -p md-codec --lib` would stay green after the 5→6-bit primary tag width change; reality is that 12 unit tests in `tree::tests` carry bit-count pin assertions whose values shift by ±N bits per tag emitted. None are logic failures; all are predictable corpus-regen-class fallout.
- **Where:** `crates/md-codec/src/tree.rs` — search for `#[ignore = "v0.30 Phase A:"]`. Affected tests:
  - **Lifted in Phase F (NUMS `is_nums` flag replaces sentinel):** ~~`tr_bip86_no_tree`, `tr_sentinel_n_1_bare_round_trip` (→ `tr_nums_n_1_bare_round_trip`), `tr_sentinel_n_4_bare_round_trip` (→ `tr_nums_n_4_bare_round_trip`), `key_arg_n1_zero_bits`, `key_arg_n3_two_bits`~~ — un-ignored 2026-05-10 in Phase F; sentinel-suffixed tests renamed; bit counts re-pinned against v0.30 §7 (kiw=⌈log₂(n)⌉ + is_nums flag).
  - **Lifted in Phase C (multi child packing):** ~~`sortedmulti_2of3_bit_cost`~~ — un-ignored 2026-05-10; bit count re-pinned at 22 (was 36 pre-v0.30).
  - **Lifted in Phase H (corpus regen):** ~~`after_700_000_round_trip`, `sha256_round_trip`, `hash160_round_trip`, `hash256_extension_round_trip` (renamed → `hash256_round_trip`), `false_round_trip`, `tap_tree_two_leaf_round_trip`~~ — un-ignored 2026-05-10 in Phase H; bit counts re-pinned (38, 262, 166, 262, 6, 32 respectively); `hash256_extension_round_trip` renamed to `hash256_round_trip` (Hash256 is primary in v0.30); doc-comment on `tap_tree_two_leaf_round_trip` rewritten to v0.30 widths.
- **What:** All 12 tests still have valid round-trip logic in their bodies; only the pinned-bit-count assertion values are stale relative to v0.30 widths. Each `#[ignore]` annotation states the target lift phase verbatim. Phase H's corpus regen pass MUST un-ignore the H-phase tests and update their bit-count constants; Phases C/F MUST un-ignore their respective tests as a step of those phases' commits.
- **Why deferred:** The plan explicitly scoped tree.rs OUT of Phase A (its real touch happens in Phases C/E/F). Fixing the bit-count pins in Phase A would pull tree.rs into Phase A scope and risk error-prone recomputation, with some pins needing re-update at Phase F (kiw formula change). The `#[ignore]` deferral preserves test code intact for trivial un-ignore + recompute in the proper phase. Decision made by user 2026-05-10 in the Phase A execution flow.
- **Status:** resolved (Phase H: 6 remaining tests lifted; total 12/12)
- **Tier:** v0.30

### `v0.30-phase-a-r1-low-1` — `tree::tests::ripemd160_extension_round_trip` retains stale `_extension` suffix

- **Surfaced:** 2026-05-10, md-codec v0.30 Phase A code-reviewer r1.
- **Where:** `crates/md-codec/src/tree.rs` — test renamed to `ripemd160_round_trip`.
- **What:** Phase A renamed the three tag-level `_extension`-suffixed tests in `tag.rs::tests` (Hash256/False/True) to drop the misleading suffix, since those variants are now primary-space in v0.30. The parallel tree-layer test was renamed in Phase C bundle.
- **Status:** resolved (phase c: tree.rs ripemd160 test renamed)
- **Tier:** v0.30

### `v0.30-phase-a-r1-nit-1` — multiple `v0.11`-branded prose strings in `error.rs` remain after Phase A

- **Surfaced:** 2026-05-10, md-codec v0.30 Phase A code-reviewer r1.
- **Where:** `crates/md-codec/src/error.rs` lines 17-18 (`ReservedHeaderBitSet`), 37-38 (`KeyCountOutOfRange`), 53-54 (`AltCountOutOfRange`), 72-73 (`ThresholdOutOfRange`), 80 (`ChildCountOutOfRange`), 176-177 (`ChunkCountOutOfRange`) and likely several other variant doc-comments and `#[error("...")]` format strings that retain `v0.11` literal references.
- **What:** Phase A correctly cleaned up the module-level + enum-level doc (line 1 + 5) and `ForbiddenTapTreeLeaf`'s field doc (line 172). The "v0.11" branding inside individual variant doc-comments and error format strings (e.g., `"v0.11 requires 1 ≤ count ≤ 64"`) is unchanged. Phase B will REMOVE two of these variants (`ReservedHeaderBitSet`, `UnsupportedVersion`) but won't touch the rest. The `v0.11` literals will outlive both Phase A and Phase B in their current scope.
- **Why deferred:** Phase A's scope was tag-related only. Expanding to clean all `v0.11` prose would have been out-of-scope. The cleanest sweep happens in Phase G (decoder error taxonomy refactor) which already touches every `error.rs` call site.
- **Status:** resolved (phase g: v0.11 prose purged from 5 error variants — `KeyCountOutOfRange`, `AltCountOutOfRange`, `ThresholdOutOfRange`, `ChildCountOutOfRange`, `ChunkCountOutOfRange`; each now cites a v0.30 SPEC section)
- **Tier:** v0.30 (lift gated by Phase G or by an explicit "tidy v0.x prose" sub-task in Phase B)

### `v0.30-phase-b-r1-low-1` — `ChunkHeaderChunkedFlagMissing` doc-comment references stale 3-bit version + spec §9.3

- **Surfaced:** 2026-05-10, md-codec v0.30 Phase B code-reviewer r1.
- **Where:** `crates/md-codec/src/error.rs:207` (the doc-comment on the `ChunkHeaderChunkedFlagMissing` variant, currently "The chunked-flag bit follows the 3-bit version field in a chunk header (see `chunk.rs` / spec §9.3) and MUST be 1.").
- **What:** Phase B widened the chunk-header version field from 3 to 4 bits and re-cited the layout under SPEC v0.30 §2.2 (the §9.3 reference is from the v0.x SPEC numbering). The variant itself remains in the error enum (Phase G handles broader error-taxonomy cleanup); only its doc-comment is now stale.
- **Why deferred:** Phase B's atomic-commit-discipline focus was on header layout + version-mismatch semantics. The `ChunkHeaderChunkedFlagMissing` variant's path is reachable only after `WireVersionMismatch` does NOT fire (version=4 path) yet chunked-flag is somehow 0 — a narrow edge case that does NOT arise from any realistic v0.x payload. Updating the doc-comment now would touch error.rs unrelated-to-Phase-B; cleaner to defer to Phase G's full error-taxonomy sweep.
- **Status:** resolved (phase g: `ChunkHeaderChunkedFlagMissing` doc + format string updated to cite SPEC v0.30 §2.2 and the new 4-bit version-field layout)
- **Tier:** v0.30 (lift gated by Phase G — broader error-taxonomy refactor — or a sub-task in Phases C-G that touches error.rs)

### `v0.30-phase-b-r1-nit-1` — `encode.rs` module doc says "v0.11 wire payload"

- **Surfaced:** 2026-05-10, md-codec v0.30 Phase B code-reviewer r1.
- **Where:** `crates/md-codec/src/encode.rs:11` (the `Descriptor` struct's module-level doc-comment, currently containing "Top-level descriptor parsed/built from a v0.11 wire payload").
- **What:** Phase B's scope expansion to `encode.rs` updated only the single `version: 0` literal at line 83 — not the module/struct doc-comment at line 11. Phase J (final tag + crate-level doc sweep per `IMPLEMENTATION_PLAN_v0_30.md` §3 Phase J: `lib.rs:8-11` module doc rewrite) is the natural home for this prose update.
- **Why deferred:** Phase B's scope was header layout. Module-doc prose belongs to Phase J's crate-doc sweep.
- **Status:** resolved (Phase J: encode.rs:11 module-doc updated for v0.30)
- **Tier:** v0.30 (lift gated by Phase J — final tag + crate doc rewrite)

### `v0.30-phase-c-help-examples-md1-strings-drift` — md-cli `--help` text embeds literal md1 strings that drift on wire-format change

- **Surfaced:** 2026-05-10, md-codec v0.30 Phase C execution.
- **Where:** md-cli's `help_examples` integration test crate (`crates/md-cli/tests/help_examples.rs` — grep `decode_example_matches_actual_output` and `encode_example_matches_actual_output`). The `--help` text of `md-cli decode` and `md-cli encode` carries literal `md1...` strings as examples; the tests assert these match runtime output exactly.
- **What:** Phase C's multi-family packing shrinks the wire (e.g. SortedMulti 2-of-3 goes from 36 bits per multi-family arity-3 occurrence to 22 bits per the new packing), so any literal `md1...` example embedded in `--help` text now mismatches runtime encoding. The 2 named tests fail; rest of `help_examples` may also drift after Phases E/F.
- **Why deferred:** Phase C's scope was AST + encoder/decoder + walker/renderer + fixture rewrites; `--help` text regeneration belongs with the Phase H corpus regen (every example string drifts under the new wire and must be re-encoded against the post-Phase-G binary).
- **Status:** resolved (Phase H: 2 literal md1 strings updated in main.rs — `md1qqpqqxqq0zkd22pw8dmd3` → `md1yqpqqxqq8xtwhw4xwn4qh` in encode + decode `after_long_help`)
- **Tier:** v0.30

### `v0.30-phase-c-canonicalize-pkk-helpers-dead-code` — two `pkk` test helpers in `canonicalize.rs` retained under `#[allow(dead_code)]`

- **Surfaced:** 2026-05-10, md-codec v0.30 Phase C code-reviewer r1.
- **Where:** `crates/md-codec/src/canonicalize.rs:474` and `:1028`.
- **What:** After multi-family fixtures were converted from `Body::Variable { children: vec![Node{tag:PkK,...}, ...] }` to `Body::MultiKeys { indices: vec![...] }`, the `pkk(idx)` helpers that built `Node{tag:Tag::PkK, body:Body::KeyArg{index:idx}}` lost their call sites. Implementer marked them `#[allow(dead_code)]`; reviewer prefers deletion. Either choice is defensible — keep for hypothetical Phase H/J fixture additions, or delete for cleanliness.
- **Why deferred:** Phase C's scope was core variant + sweep; the dead-helper cleanup is cosmetic. Decide at Phase H (when corpus regen revisits tree-test fixtures) whether to delete or rewire.
- **Status:** resolved (Phase H: both helpers deleted)
- **Tier:** v0.30

### `v0.30-phase-i-tag-rs-operator-count-off-by-one` — `tag.rs:3` says "35 operators" but actual primary count is 36

- **Surfaced:** 2026-05-10, md-codec v0.30 Phase I code-reviewer r1.
- **Where:** `crates/md-codec/src/tag.rs:3` (`//! 35 operators in primary 6-bit space (0x00..=0x23).`).
- **What:** The primary range `0x00..=0x23` is 36 slots (0x23 − 0x00 + 1). The BIP rewrite at `bip/bip-mnemonic-descriptor.mediawiki:403` correctly says "36 operators". The tag.rs comment is off-by-one; either it incorrectly counts a slot, or one of the 36 primary slots is reserved-not-operator (unlikely given the Tag::codes mapping). Trivial 1-character fix to align the doc comment with the BIP + the Tag::codes implementation.
- **Why deferred:** Pre-existing in tag.rs (predates Phase I); pulling tag.rs into Phase I's BIP-rewrite commit would violate "don't refactor beyond scope" memory. File for opportunistic cleanup or fold into Phase J's lib.rs/encode.rs doc sweep.
- **Status:** resolved (Phase J: tag.rs:3 doc-comment updated to 36 operators)
- **Tier:** v0.30 (active; lift gated by Phase J doc sweep or opportunistic touch)

### `v0.30-phase-g-operator-context-violation-unwired` — `Error::OperatorContextViolation` + `ContextKind` carry SPEC §11 but have no live fire sites

- **Surfaced:** 2026-05-10, md-codec v0.30 Phase G implementation.
- **Where:** `crates/md-codec/src/error.rs` — `ContextKind { TopLevel, TapLeaf, MultiBody }` and `Error::OperatorContextViolation { tag: Tag, context: ContextKind }` (both v0.30 Phase G additions per SPEC v0.30 §11.1).
- **What:** SPEC v0.30 §11.1 reserves `OperatorContextViolation` for three context-violation cases. None have a natural decoder-side raise site at v0.30 entry:
  - `MultiBody`: post-Phase-C, multi-family bodies carry raw `kiw`-bit indices (not child tags), so the decoder never reads a non-key tag where it expects an index. Variant is structurally unreachable.
  - `TopLevel`: top-level shape (e.g., bare `PkK` as a descriptor root) is enforced parser-side in `md-cli/src/parse`, not decoder-side in `md-codec`.
  - `TapLeaf`: the narrower [`Error::ForbiddenTapTreeLeaf`] already covers BIP-342-forbidden tags inside tap-script-tree leaves; replacing it would be a downgrade in precision.
- **Why deferred:** Phase G's sub-plan explicitly instructed "Don't invent fictional fire sites just to make the variant live"; SPEC compliance is satisfied by the type's existence + a construct-and-Display unit test pinning the shape. Lift gated by a future v1+ wire-extension that surfaces a context-violation case (e.g., parser-side enforcement migrating into the decoder, or a new multi-family encoding that re-introduces context-sensitive child tags).
- **Status:** resolved (v0.31.0: TopLevel wired at decode.rs; TapLeaf intentionally covered by narrower ForbiddenTapTreeLeaf; MultiBody structurally unreachable post-Phase-C)
- **Tier:** v0.30 (active; lift gated by parser-side migration or v1+ extension that surfaces a natural raise site)

### `repo-hygiene-stale-file-location-doc-artifacts` — `//! #file location ...` / `//! file location ...` strings at line 1 of various Rust files

- **Surfaced:** 2026-05-10, md-codec v0.30 Phase C code-reviewer r1 (pre-existing on HEAD `7944f00`; not introduced by Phase C).
- **Where:** at least `crates/md-codec/src/derive.rs:1` (`//! #file location crates/md-codec/src/derive.rs`) and `crates/md-codec/tests/address_derivation.rs:1` (`//! file location /home/user/repo/crates/md-codec/tests/address_derivation.rs`). Likely more across the workspace; not enumerated.
- **What:** Tooling-injected doc-comment artifacts that render literally in `cargo doc` output. Inconsistent format (one has `#`, one omits; one has a real path, one has a `/home/user/repo/...` placeholder). Repo-hygiene drift, not a behavior issue.
- **Why deferred:** Out-of-scope for Phase C — pre-exist on the HEAD commit before any Phase C edits. Sweeping these mid-Phase-C would violate the "Don't add features, refactor, or introduce abstractions beyond what the task requires" memory. Worth a dedicated cleanup commit later.
- **Status:** resolved (v0.31.0: 2 sites deleted)
- **Tier:** v1+ (low-priority; opportunistic sweep)

### `rust-miniscript-multi-a-in-curly-braces-parser-quirk` — concrete-key `multi_a(...)` inside `tr({...})` fails to parse

- **Surfaced:** Phase 6 implementer (commit `7d6e278`). T6 fixture's plan-prescribed concrete-key policy string failed to parse via rust-miniscript's wallet-policy parser; switched to the `@N`-template form which parses cleanly and matches existing `vectors.rs` convention.
- **Where:** rust-miniscript's wallet-policy parser; not a direct md-codec issue
- **What:** Concrete-key form `tr(<concrete>, {pk(<concrete>), multi_a(2, <concrete>, <concrete>)})` fails; `@N`-template form `tr(@0/**, {pk(@1/**), multi_a(2, @2/**, @3/**)})` works. Possibly an upstream parser bug or a documented limitation.
- **Why deferred:** Workaround is sound (use template form, which matches the rest of the corpus). Not blocking md-codec v0.5.
- **Upstream status (verified 2026-05-10):** No upstream PR or issue addressing this specific parser-quirk found in `rust-bitcoin/rust-miniscript`. Searched merged PRs (`gh search prs --merged "multi_a"`, no curly-braces matches); searched issues (`gh search issues "multi_a curly"`, no matches); scanned current open PRs (#940, #941, #937, #935, #933, #914, etc.) — none touch the parser quirk. Workaround remains in our corpus.
- **Status:** open
- **Tier:** v1+ (file as upstream issue if desired; not on md-codec critical path)

### `p2-inline-key-tags` — Reserved tags 0x24–0x31 (descriptor-codec inline-key forms)

- **Surfaced:** Phase 2 D-2 (`design/PHASE_2_DECISIONS.md`)
- **Where:** `crates/wdm-codec/src/bytecode/{tag,encode,decode}.rs`
- **What:** Tags `0x24..=0x31` are reserved by descriptor-codec for inline-key forms (raw xpubs, key origins, wildcards). v0.1 rejects them per BIP-388 wallet-policy framing. v1+ may expose them for foreign-xpub support if/when WDM extends beyond pure BIP-388.
- **Why deferred:** v0.1 spec scope.
- **Status:** wont-fix — out of scope per design (2026-04-28 decision: drop the Reserved\* range entirely as part of `md-tag-space-rework`; MD's BIP 388 wallet-policy framing explicitly forbids inline keys, and the descriptor-codec inline-key-form vendoring is dead weight relative to MD's stated scope. Engravable steel backup is incompatible with raw-xpub or full-pubkey encoding by size alone — a separate format with its own HRP would be the right home if anyone ever wanted that, not a v1+ extension of MD)
- **Tier:** v1+ → wont-fix

### `external-pr-1-hash-terminals` — rust-bitcoin/rust-miniscript PR #935

- **Surfaced:** Phase 5-B; submitted 2026-04-27 (originally as `apoelstra/rust-miniscript#1`); re-routed to true upstream as `rust-bitcoin/rust-miniscript#935` on 2026-04-29.
- **Where:** https://github.com/rust-bitcoin/rust-miniscript/pull/935 (closed predecessor: https://github.com/apoelstra/rust-miniscript/pull/1)
- **What:** PR replacing `translate_hash_fail!` with real translator implementations in `WalletPolicyTranslator` (both directions) so BIP 388 templates with hash terminals (`sha256`/`hash256`/`ripemd160`/`hash160`) round-trip through `WalletPolicy::from_descriptor` and `WalletPolicy::into_descriptor`. Adds a new `WalletPolicyError::TranslatorInvalidHashHex(&'static str, String)` variant. Without the fix, those templates return `WalletPolicyError` (graceful failure via `translate_hash_fail!`), so md-codec's hash-terminal test vectors (e.g. `wsh(andor(pk(@0/**),sha256(...),...))`) cannot encode/decode. Until merged, our workspace `[patch]` redirects to a local clone of the patched fork.
- **Why deferred:** waiting for upstream maintainer review. Originally framed as a "panic fix" — that wording was inaccurate; the upstream behavior is graceful `WalletPolicyError` return, and our PR adds real hash-terminal SUPPORT (a feature) rather than fixing a panic.
- **Upstream status (verified 2026-05-10):** `rust-bitcoin/rust-miniscript#935` is still OPEN, base `master`, no merge or close. Our workspace `[patch]` redirect remains in place.
- **Status:** open
- **Tier:** external

### `phase-d-tap-leaf-wrapper-subset-clarification` — widen the tap-leaf wrapper subset if signers document broader safe support

- **Surfaced:** Phase D implementer (Opus 4.7) on commit `6f6eae9`
- **Where:** `crates/wdm-codec/src/bytecode/encode.rs::validate_tap_leaf_subset`
- **What:** Phase D allows only `c:` and `v:` wrapper terminals in tap leaves (BIP 388 parser emits both implicitly when expanding `pk(K)` and `and_v(v:..., ...)`). All other wrappers (`a:`/`s:`/`d:`/`j:`/`n:`/`u:`/`l:`/`t:`) are rejected. If hardware signers (Coldcard, others) document broader safe support for additional wrappers, widen the subset and update both encode-side and decode-side validators.
- **Why deferred:** v0.2 errs on the side of strict per the BIP MUST clause; widening requires evidence from real signers.
- **Status:** wont-fix — superseded by `md-scope-strip-layer-3-signer-curation` (the broader meta-question dissolves: MD no longer curates a signer-specific admit set, so per-wrapper widening decisions are no longer MD's concern; named signer subsets move to `md-signer-compat-checker-separate-library`)
- **Tier:** v0.3 → wont-fix

### `phase-d-tap-miniscript-type-check-parity` — full Tap-context type-check rules beyond the named subset

- **Surfaced:** Phase D implementer (Opus 4.7) on commit `6f6eae9`
- **Where:** `crates/wdm-codec/src/bytecode/encode.rs::validate_tap_leaf_subset` (and downstream — full type-check parity may need its own module)
- **What:** Phase D's subset filter accepts any `Terminal` from the named operator set (`PkK`/`PkH`/`MultiA`/`OrD`/`AndV`/`Older` plus `c:`/`v:` wrappers) without re-running miniscript's full Tap-context type-check. Coldcard and other signers may enforce more than just the operator-name set (e.g., satisfaction-cost bounds, dust-amount minimums). Full type-check parity with deployed signers is out of v0.2 scope; consider adding a `validate_tap_leaf_full()` wrapper that re-runs miniscript's Tap-context type-check + any signer-specific extras.
- **Why deferred:** the operator-name subset matches the BIP MUST clause and is sufficient for the v0.2 ship target; full parity is a tighter contract than the BIP requires.
- **Status:** wont-fix — superseded by `md-scope-strip-layer-3-signer-curation` (signer-specific type-check parity is no longer MD's concern; if implemented at all it lives in `md-signer-compat-checker-separate-library` as part of a named signer subset's validation logic)
- **Tier:** v0.3 → wont-fix

### `tap-leaf-admit-sortedmulti-a` — admit `sortedmulti_a` in tap leaves (signer evidence available)

- **Surfaced:** 2026-04-28 evidence-gathering session in response to `phase-d-tap-leaf-wrapper-subset-clarification`. Two independent hardware-signer vendors document admittance:
  - **Coldcard** (firmware/edge branch): `docs/taproot.md` §"Allowed descriptors" lists `tr(internal_key, sortedmulti_a(2,@0,@1))` and `tr(internal_key, {sortedmulti_a(2,@0,@1),pk(@2)})` as admitted shapes.
  - **Ledger** (LedgerHQ/vanadium): `apps/bitcoin/common/src/bip388/cleartext.rs` has first-class `SortedMultisig` variant in the BIP 388 wallet-policy validator.
  Plus rust-miniscript's `VALID_TEMPLATES` test fixture (`src/descriptor/wallet_policy/mod.rs:351`) and a working address-invariance example (`examples/xpub_descriptors.rs::p2tr_sortedmulti_a`).
- **Where:** `crates/md-codec/src/bytecode/tag.rs` (allocate new Tag — currently no wire-format slot exists; `Terminal::SortedMultiA` falls through to a literal `"sortedmulti_a"` string in `tap_terminal_name`); `crates/md-codec/src/bytecode/{encode,decode}.rs` (loosen `validate_tap_leaf_subset` + add round-trip path); `crates/md-codec/src/vectors.rs` (positive corpus fixture); `bip/bip-mnemonic-descriptor.mediawiki` §"Taproot tree" admit-list update with vendor citations.
- **What:** Allocate a Tag byte for `sortedmulti_a`. Candidates: `0x34` (currently "reserved-invalid" — would change `tag.rs:225-232` test gate semantics) or somewhere in `0x36+` (cleaner — further from existing operator block). Wire-format question covered separately: tag space has ~203 free bytes. Add encode/decode dispatch; loosen validators on both sides; add positive vector(s) covering bare `sortedmulti_a` in single-leaf form and inside a multi-leaf TapTree; update BIP draft to document admission with citations to Coldcard `docs/taproot.md` (edge) and Ledger `vanadium/apps/bitcoin/common/src/bip388/cleartext.rs`.
- **Why deferred:** Wire-format-additive change (new Tag allocation) — should land in a labelled release for clean CHANGELOG/MIGRATION coverage. Could land in 0.6.0 alongside the `decoded-string-data-memory-microopt` API break and `tap-leaf-admit-after`.
- **Status:** wont-fix — superseded by `md-tag-space-rework` (Tag allocation absorbed into the broader v0.6 reorganization) + `md-strip-validator-default-and-corpus` (the validator widening is moot once the gate is removed by default; `sortedmulti_a` is admitted along with everything else)
- **Tier:** v0.6 → wont-fix

### `tap-leaf-admit-after` — admit `after` (absolute timelock) in tap leaves

- **Surfaced:** 2026-04-28 evidence-gathering session in response to `phase-d-tap-leaf-wrapper-subset-clarification`. Ledger's vanadium bitcoin app (`apps/bitcoin/common/src/bip388/cleartext.rs`) admits 4 timelocked-multisig compound shapes as first-class wallet-policy variants. 2 of them use `after(n)`: `and_v(v:multi_a(...), after(n))` with `n < 500000000` (absolute height) and with `n >= 500000000 && n < 4194304` (absolute time-based, second range derived from BIP 65). MD's current admit set covers all other parts of these shapes (`and_v`, `v:`, `multi_a`); only `after` is missing.
- **Where:** `crates/md-codec/src/bytecode/encode.rs::validate_tap_leaf_subset` (and decode-side counterpart); `crates/md-codec/src/vectors.rs` (positive corpus fixture for absolute-timelock multisig shape); `bip/bip-mnemonic-descriptor.mediawiki` §"Taproot tree" admit-list update.
- **What:** Add `Terminal::After` to the tap-leaf admit set in `validate_tap_leaf_subset` (and matching `Tag::After` arm on decode side). The Tag is already allocated (`Tag::After = 0x1E`); no wire-format change needed. Add at least one positive corpus vector capturing a `tr(KEY, and_v(v:multi_a(2,@1,@2), after(700000)))`-style shape so the round-trip is exercised by conformance tests. Update BIP draft.
- **Why deferred:** Validator-only change but technically expands MD's admitted surface — should ship in a labelled release rather than a silent v0.5.x patch. v0.6 candidate (alongside `tap-leaf-admit-sortedmulti-a`) so signer-evidence-driven widenings land in one breaking release with a coherent CHANGELOG entry.
- **Status:** wont-fix — superseded by `md-strip-validator-default-and-corpus` (`after` is admitted by default once the gate is removed; positive corpus vector for the absolute-timelock multisig shape is part of the corpus expansion in that entry). **Now shipping end-to-end as of v0.18 Phase 4a (md-cli v0.3.0):** walker arm at `crates/md-cli/src/parse/template.rs:651` (`Terminal::After(abs) → Tag::After + Body::Timelock(abs)`), renderer arm at `crates/md-cli/src/format/text.rs:119` (`write!(out, "after({v})")`), and a positive round-trip walker test at `parse/template.rs:1479` exercising `tr(@0/<0;1>/*,and_v(v:pk(@1/<0;1>/*),after(700000)))`. `after()` in tap leaves is no longer just admittable — it round-trips through encode/decode/render today.
- **Tier:** v0.6 → wont-fix

### `tap-leaf-corpus-timelocked-multisig-shapes` — add positive corpus vectors for signer-canonical timelocked-multisig compound shapes

- **Surfaced:** 2026-04-28 evidence-gathering session. Ledger's vanadium bitcoin app (`apps/bitcoin/common/src/bip388/cleartext.rs`) classifies 4 timelocked-multisig compound shapes as first-class wallet-policy variants for UX display: `RelativeHeightlockMultiSig` (`and_v(v:multi_a(...), older(n))` with `n < 65536`), `RelativeTimelockMultiSig` (`older` with `n >= 4194305 && n < 4259840` per BIP 112's relative-time encoding), `AbsoluteHeightlockMultiSig` (`after(n)` with `n < 500000000`), `AbsoluteTimelockMultiSig` (`after` with `n >= 500000000`). MD doesn't need first-class detection (we're a wire format, not a UI), but currently has zero positive corpus vectors exercising these compound shapes, so round-trip behaviour is not pinned by the conformance suite.
- **Where:** `crates/md-codec/src/vectors.rs` (positive corpus fixtures); `bip/bip-mnemonic-descriptor.mediawiki` §"Taproot tree" example list.
- **What:** Add 2–4 positive corpus vectors capturing canonical timelocked-multisig shapes — e.g. `tr(@0/**, and_v(v:multi_a(2,@1/**,@2/**), older(144)))` for relative height, plus `after`-using variants once `tap-leaf-admit-after` lands. The relative-height/time variants (using `older`) work today with our current admit set; only the corpus coverage is missing. Absolute variants (using `after`) are blocked on `tap-leaf-admit-after`. Update BIP draft examples to mirror the Ledger compound-shape vocabulary so signer-aware tooling can recognize the patterns even though MD itself is shape-agnostic.
- **Why deferred:** Pure corpus expansion + spec example growth. No validator changes; not blocking. Family-stable SHA promise means new corpus vectors cannot land in a v0.5.x patch — they'd change the v0.5.json SHA. v0.6 is the natural home alongside the other admit-set widenings.
- **Status:** wont-fix — superseded by `md-strip-validator-default-and-corpus` (the corpus expansion in that entry covers all 4 timelocked-multisig compound shapes alongside the broader strip-driven corpus growth)
- **Tier:** v0.6 → wont-fix

### `tap-leaf-corpus-pkh-shape` — verify and lock in `pkh()` round-trip in tap leaves

- **Surfaced:** 2026-04-28 evidence-gathering session. Coldcard's `docs/taproot.md` (edge branch) lists `tr(internal_key, {or_d(pk(@0), and_v(v:pkh(@1), older(1000))), pk(@2)})` as an admitted descriptor — uses `pkh()` inside a tap leaf. MD's current admit set already admits `Terminal::PkH` (`Tag::PkH = 0x1C`) and `Terminal::Check` (`Tag::Check = 0x0C`), so `pkh(K)` (BIP 379 sugar for `c:pk_h(K)`) is expected to round-trip via rust-miniscript's parse-time desugaring — but no positive corpus vector locks this in.
- **Where:** `crates/md-codec/src/vectors.rs` (positive corpus fixture); `bip/bip-mnemonic-descriptor.mediawiki` §"Taproot tree" examples (mention `pkh()` as part of Coldcard's documented shape vocabulary).
- **What:** First, verify `tr(@0/**, and_v(v:pkh(@1/**), older(144)))` round-trips through MD today. Expected: rust-miniscript desugars `pkh(K)` → `c:pk_h(K)` at parse time, both terminals already admitted, so round-trip succeeds. If verified, add a positive corpus vector capturing the shape so the round-trip is locked by conformance tests. If the round-trip unexpectedly fails (e.g., rust-miniscript preserves a distinct `Pkh` AST node we don't handle), reframe as an admit-set widening rather than a corpus addition.
- **Why deferred:** Verification + corpus expansion. No validator changes expected; sub-day work. Family-stable SHA constraint pushes this to v0.6.
- **Status:** wont-fix — superseded by `md-strip-validator-default-and-corpus` (`pkh()` round-trip is part of the corpus expansion; the verification step still runs but now within the broader strip work)
- **Tier:** v0.6 → wont-fix

### `v0-6-release-prep` — coordinate the cross-cutting v0.6 release work

- **Surfaced:** 2026-04-28. Several v0.6-tagged FOLLOWUPS entries have landed (`decoded-string-data-memory-microopt` already done in `d79125d`; `tap-leaf-admit-sortedmulti-a`, `tap-leaf-admit-after`, `tap-leaf-corpus-timelocked-multisig-shapes`, `tap-leaf-corpus-pkh-shape` queued). They share cross-cutting concerns that don't fit any single entry: a Tag-byte-allocation decision for `sortedmulti_a`, a coordinated CHANGELOG / MIGRATION pass at release time, the family-stable SHA reset (`"md-codec 0.5"` → `"md-codec 0.6"`), and the version bump itself. This entry coordinates the meta-work.
- **Where:** `crates/md-codec/Cargo.toml` (version bump); `crates/md-codec/src/bytecode/tag.rs` (`Tag::SortedMultiA` allocation); `crates/md-codec/src/vectors.rs` (`GENERATOR_FAMILY` major.minor token); `crates/md-codec/tests/vectors_schema.rs` (v0.1.json + v0.2.json SHA pin updates after regen); `CHANGELOG.md` (`[Unreleased]` → `[0.6.0]` rename + consolidated entries); `MIGRATION.md` (rewrite or extend `v0.5.x → v0.6.0` section to cover all the breaking/widening changes); `bip/bip-mnemonic-descriptor.mediawiki` (admit-list updates).
- **What:** Three coordinated tasks beyond the per-entry work:
  1. **Tag-byte allocation decision for `sortedmulti_a`.** Candidates per the wire-format audit: `0x34` (currently the only "reserved-invalid" byte in the 0x00–0x33 range — would change `tag.rs:225-232` test gate semantics) or anywhere in `0x36+` (further from the existing operator block but cleaner). Decision affects `tap-leaf-admit-sortedmulti-a` only.
  2. **Coordinated validator + corpus + BIP-draft pass.** Land the `validate_tap_leaf_subset` widening (covers `tap-leaf-admit-sortedmulti-a` and `tap-leaf-admit-after` together), regenerate corpus with the new positive vectors (covers `tap-leaf-corpus-timelocked-multisig-shapes` and `tap-leaf-corpus-pkh-shape`), update BIP draft §"Taproot tree" admit-list with vendor citations (Coldcard `docs/taproot.md` edge + Ledger `vanadium/apps/bitcoin/common/src/bip388/cleartext.rs`). Single PR or stacked PRs at controller's discretion.
  3. **Release plumbing.** `Cargo.toml` version 0.5.0 → 0.6.0; `GENERATOR_FAMILY` token rolls `"md-codec 0.5"` → `"md-codec 0.6"`; v0.1.json and v0.2.json regenerated with the new family token (SHAs change once at the v0.5.x → v0.6.0 boundary, then stable across the v0.6.x patch line per the family-stable promise); `vectors_schema.rs` SHA pins updated; CHANGELOG `[Unreleased]` section renamed to `[0.6.0] — <date>` with entries from all v0.6 work consolidated; MIGRATION's `v0.5.x → v0.6.0` section extended to cover the admit-set widenings (currently only documents the `DecodedString.data` field removal).
- **Why deferred:** Coordination only — no per-entry blocker. Lands at the v0.6 release cut, after the per-entry implementation work is done.
- **Status:** wont-fix — superseded by `v0-6-release-prep-revised` (the original framing assumed admit-set widening; the strip-Layer-3 design pivot replaces that approach, and the release-prep-revised entry covers the new plumbing requirements including Tag-space reorganization rather than per-operator admit decisions)
- **Tier:** v0.6 → wont-fix


### `cli-json-debug-formatted-enum-strings` — replace `format!("{:?}", enum_value)` with serde-typed enum mirrors in CLI JSON output

- **Surfaced:** Phase B bucket C reviewer (Opus 4.7) on commit `231574d`. Substrate revisited 2026-05-09.
- **Where (as filed):** `crates/wdm-codec/src/bin/wdm/json.rs` `confidence_debug` and `outcome_debug` helpers — substrate gone since the v0.11 wire-format reset (no `wdm-codec` crate, no `confidence_debug` / `outcome_debug` helpers). The Debug-coupled antipattern persists in current code at `crates/md-cli/src/format/json.rs:209` (`format!("{:?}", n.tag)`) for the `Tag` enum; that is the live site this entry now tracks.
- **What:** The CLI's `--json` output stringifies enum variants via `format!("{:?}", e)`. This works but couples the JSON contract to the library's `Debug` impl — if anyone ever changes a `Debug` derive (e.g., to add a field), the JSON output silently changes. Replacement: define bin-private serde-able enum mirrors with `#[serde(rename_all = "PascalCase")]` (or explicit `#[serde(rename = "...")]` per variant) so the JSON contract is anchored in the wrapper, not in `Debug`.
- **Why deferred:** Pre-v1.0 the JSON shape is not yet a stability contract — the `Debug` shortcut is acceptable. Decoupling becomes a real liability when v1.0 pins JSON as a contract. Until then, drift risk is bounded (only one site; only one enum).
- **Status:** resolved (v0.31.0: JsonTag serde mirror at md-cli/src/format/json.rs)
- **Tier:** v1+

### `legacy-pkh-permanent-exclusion` — `pkh(KEY)` is permanently excluded

- **Surfaced:** v0.4 spec brainstorming 2026-04-27 (user decision: "modern post-segwit only")
- **Where:** `bip/bip-mnemonic-descriptor.mediawiki` §"Top-level descriptor scope" reject-list + §FAQ "Why is MD narrower than BIP 388?"
- **What:** Top-level `pkh(KEY)` legacy P2PKH single-sig is permanently excluded from MD's accepted surface, even though BIP 388 admits it. Rationale: engravable steel backup is overkill for legacy single-sig (BIP 39 seed alone suffices); negligible new deployment.
- **Why deferred:** Permanent design exclusion, not a deferral.
- **Status:** wont-fix — modern post-segwit only per design.
- **Tier:** wont-fix

### `legacy-sh-multi-permanent-exclusion` — `sh(multi(K, ...))` is permanently excluded

- **Surfaced:** v0.4 spec brainstorming 2026-04-27 (user decision: address-prefix-ambiguity rationale)
- **Where:** `bip/bip-mnemonic-descriptor.mediawiki` §"Top-level descriptor scope" reject-list + §FAQ "Why is MD narrower than BIP 388?"
- **What:** Top-level `sh(multi(K, ...))` legacy P2SH unsorted multisig is permanently excluded from MD's accepted surface, even though BIP 388 admits it. Rationale: address-prefix-ambiguity with `sh(wsh(...))` (both produce 3... addresses) creates recovery footgun; negligible new deployment of pre-segwit multisig wallets.
- **Why deferred:** Permanent design exclusion, not a deferral.
- **Status:** wont-fix — modern post-segwit only per design.
- **Tier:** wont-fix

### `legacy-sh-sortedmulti-permanent-exclusion` — `sh(sortedmulti(K, ...))` is permanently excluded

- **Surfaced:** v0.4 spec brainstorming 2026-04-27 (user decision: address-prefix-ambiguity rationale)
- **Where:** `bip/bip-mnemonic-descriptor.mediawiki` §"Top-level descriptor scope" reject-list + §FAQ "Why is MD narrower than BIP 388?"
- **What:** Top-level `sh(sortedmulti(K, ...))` legacy P2SH sorted multisig is permanently excluded from MD's accepted surface, even though BIP 388 admits it. Rationale: address-prefix-ambiguity with `sh(wsh(...))` (both produce 3... addresses) creates recovery footgun; negligible new deployment of pre-segwit multisig wallets.
- **Why deferred:** Permanent design exclusion, not a deferral.
- **Status:** wont-fix — modern post-segwit only per design.
- **Tier:** wont-fix


### `md-scope-strip-layer-3-signer-curation` — strip MD's signer-compatibility curation layer

- **Surfaced:** 2026-04-28 design discussion. The premise that MD must enforce hardware-signer-subset compatibility was challenged: MD is a wire format for BIP 388 wallet policies; whether a given policy is signable on a given signer is a layered concern handled by tools above and below MD. BIP 388 §"Implementation guidelines" (`bip-0388.mediawiki:216`) explicitly permits subsets but doesn't direct implementations to mirror signers — "It is acceptable to implement only a subset of the possible wallet policies defined by this standard." The MUST clause in MD's own BIP draft (`bip/bip-mnemonic-descriptor.mediawiki:547`) was a Phase D / Phase 2 design choice, not a spec inheritance. Recovery-footgun argument reconsidered: the responsibility chain is wallet software → MD → signer, not "MD curates for the signer."
- **Where:** Cross-cutting design pivot. See child entries for component-level work: `md-strip-validator-default-and-corpus`, `md-strip-spec-and-docs`, `md-tag-space-rework`, `md-signer-compat-checker-separate-library`, `md-policy-compiler-feature`, `v0-6-release-prep-revised`.
- **What:** Reframe MD's scope to encoding-only (BIP 388 wallet-policy serialization with BCH error correction). Drop the implicit "MD-encoded backups are guaranteed signable on Coldcard" promise; replace with explicit responsibility-chain framing in BIP draft and READMEs. The Phase D `validate_tap_leaf_subset` infrastructure is retained as `pub fn` for explicit-call use but no longer gates encoding/decoding by default. Named signer subsets become a separately-versioned layer (`md-signer-compat-checker-separate-library`).
- **Why deferred:** Master principle entry; no commits close it directly. Closes when all child entries close at the v0.6.0 tag.
- **Status:** resolved md-codec-v0.6.0. All child entries closed. MD scope is now encoding-only; signer-compatibility moves to the layered `md-signer-compat` crate (shipped v0.7.0). BIP draft, READMEs, and rustdocs updated to reflect the responsibility-chain framing.
- **Tier:** v0.6 (closed)

### `md-strip-validator-default-and-corpus` — flip encoder/decoder defaults; expand corpus

- **Surfaced:** 2026-04-28; child of `md-scope-strip-layer-3-signer-curation`.
- **Where:** `crates/md-codec/src/bytecode/encode.rs` (encoder's `EncodeTemplate for Miniscript<_, Tap>` impl + `validate_tap_leaf_subset` infrastructure); `crates/md-codec/src/bytecode/decode.rs` (`decode_tap_terminal` rejection paths + the `validate_tap_leaf_subset` calls at `decode.rs:295` and `decode.rs:802`); `crates/md-codec/src/error.rs` (`Error::TapLeafSubsetViolation` variant — retained); `crates/md-codec/src/vectors.rs` (positive corpus vectors for newly-admitted shapes); negative-fixture generators that asserted rejection of out-of-subset operators (flip or remove).
- **What:** Three coupled changes:
  (a) **Encoder default**: tap-leaf encode path no longer calls `validate_tap_leaf_subset`. The function and `validate_tap_leaf_terminal` helper stay as `pub fn` so callers can invoke them explicitly. Decoder mirrors: drop the catch-all rejection arms in `decode_tap_terminal`; drop the `validate_tap_leaf_subset` calls at `decode.rs:295` (single-leaf path) and `decode.rs:802` (multi-leaf path).
  (b) **Corpus**: add positive vectors for previously-rejected-but-now-admitted shapes — `sortedmulti_a` (once Tag allocated by `md-tag-space-rework`), `after` in tap context, `thresh`, `or_b`, hash terminals (`sha256`/`hash256`/`ripemd160`/`hash160`) in tap leaves, timelocked-multisig compounds (`and_v(v:multi_a(...), older(n))` and `after(n)` variants), `pkh()` round-trip via desugaring, and a representative wrapper-richer fixture (`s:`/`a:`/`d:`/`j:`/`n:` wrappers in legitimate compositions). Negative vectors that asserted rejection of these get flipped to positive or removed.
  (c) **`Error::TapLeafSubsetViolation` retained**: the variant stays in `error.rs` for use by the explicit-call validator path. Optional opt-in API design (`EncodeOptions::with_signer_subset(...)`) is deferred to `md-signer-compat-checker-separate-library` — not part of this v0.6 entry.
- **Why deferred:** Wire-format-affecting (corpus changes regenerate v0.1.json + v0.2.json). v0.6 breaking release.
- **Status:** resolved md-codec-v0.6.0. Encoder/decoder default validator gate removed; `validate_tap_leaf_subset` retained as `pub fn` (and refactored in v0.7.0 to accept a caller-supplied allowlist). Corpus expanded with 17 new positive fixtures for previously-rejected shapes; negative fixtures asserting rejection were flipped or removed. `Error::TapLeafSubsetViolation` renamed to `Error::SubsetViolation`.
- **Tier:** v0.6 (closed)

### `md-strip-spec-and-docs` — rewrite BIP draft + README + CLI help for the new framing

- **Surfaced:** 2026-04-28; child of `md-scope-strip-layer-3-signer-curation`.
- **Where:** `bip/bip-mnemonic-descriptor.mediawiki` §"Taproot tree" (line 547 MUST clause) + new informational §"Signer compatibility"; `README.md` (top-level scope framing); `crates/md-codec/README.md`; CLI help text in `crates/md-codec/src/bin/md/main.rs`; rustdoc on relevant public API.
- **What:** Two coupled doc changes:
  (a) **BIP draft**: rewrite §"Taproot tree" subset paragraph from MUST to MAY-informational. Cite BIP 388 §"Implementation guidelines" (line 216) allowing subsets. Add a §"Signer compatibility (informational)" section that (1) explains MD's scope is encoding/decoding, not signer curation; (2) frames the responsibility chain (wallet software → MD → signer); (3) provides vendor-citation pattern as an example (Coldcard `docs/taproot.md` edge, Ledger vanadium `apps/bitcoin/common/src/bip388/cleartext.rs`) without endorsing a specific subset; (4) points readers at the layered checker (`md-signer-compat-checker-separate-library`) once it exists.
  (b) **READMEs + CLI help**: add a "you are responsible for ensuring your policy is signable on your target signer" warning. Link to the BIP §"Signer compatibility" section. CLI help on `md encode`: brief one-liner pointer.
- **Why deferred:** Spec text changes paired with the v0.6 code release.
- **Status:** resolved md-codec-v0.6.0. BIP draft §"Taproot tree" rewrote MUST → MAY-informational; new §"Signer compatibility (informational)" section frames the responsibility chain. README and CLI help updated for the new framing. Note: a v0.7.x doc-sync pass (this commit) adds pointers to the v0.7.0 layered checker (`md-signer-compat`) and the policy-compiler wrapper.
- **Tier:** v0.6 (closed)

### `md-tag-space-rework` — allocate `Tag::SortedMultiA`, reorganize Tag enum, drop Reserved\* range

- **Surfaced:** 2026-04-28; child of `md-scope-strip-layer-3-signer-curation`. User confirmed pre-1.0 backwards compatibility is not a constraint ("nobody has used the software yet"), opening the full Tag enum to reshuffling. User chose Option B for the Reserved\* tags: drop entirely, since MD's BIP 388 wallet-policy framing explicitly forbids inline keys and the descriptor-codec inline-key-form vendoring is dead weight.
- **Where:** `crates/md-codec/src/bytecode/tag.rs` (Tag enum + `from_byte` match + tests + module rustdoc); `crates/md-codec/src/bytecode/{encode,decode}.rs` (any code matching Tag values explicitly); `bip/bip-mnemonic-descriptor.mediawiki` Tag table (§"Bytecode operators" or wherever the tag list lives); `crates/md-codec/src/vectors.rs` (every existing fixture's `expected_bytecode_hex` changes); `crates/md-codec/tests/vectors/v0.1.json` + `v0.2.json` (fully regenerated); `crates/md-codec/tests/vectors_schema.rs` (SHA pin updates).
- **What:** Coordinated wire-format-breaking reorganization, lands once for v0.6:
  (a) **Allocate `Tag::SortedMultiA`** — adjacent to the rest of the multisig family. `Terminal::SortedMultiA` exists in miniscript (used by Coldcard / Ledger / rust-miniscript wallet-policy fixture); MD currently has no Tag for it.
  (b) **Reorganize the Tag enum** from descriptor-codec-vendored layout to a coherent grouping. Move `SortedMulti = 0x09` (descriptor-codec heritage, out-of-place) adjacent to `Multi`. Group all multisig adjacent (`Multi`, `SortedMulti`, `MultiA`, `SortedMultiA`).
  (c) **Drop `Reserved*` variants entirely (Option B)** — remove all 14 variants (`ReservedOrigin`/`ReservedNoOrigin`/`Reserved*FullKey`/`ReservedXOnly`/`Reserved*XPub`/`Reserved*Priv*`/`Reserved*Wildcard`) at 0x24–0x31 from the Tag enum. The bytes 0x24–0x31 become unallocated (return `None` from `from_byte`); MD's BIP 388 wallet-policy scope explicitly forbids inline keys, so the descriptor-codec inline-key-form vendoring is dead weight. Reclaims a contiguous 14-byte block adjacent to the operator block. Update `tag.rs:225-232` test gates accordingly. Document the design rationale in module rustdoc.
  (d) **Reshuffle remaining tags** for clean blocks (constants / top-level descriptors / framing / wrappers / logical / multisig / keys / timelocks / hashes). Final layout documented in `tag.rs` and the BIP draft Tag table.
  (e) **Corpus regen**: every existing positive-vector `expected_bytecode_hex` changes. v0.1.json + v0.2.json fully regenerated; SHA pins in `tests/vectors_schema.rs` updated. `GENERATOR_FAMILY` token roll covered separately by `v0-6-release-prep-revised`.
- **Why deferred:** Once-and-done opportunity — pre-1.0 + no users yet means we can reshape; after v0.6 ships and gets used, this freedom evaporates. v0.6 is the moment.
- **Status:** resolved md-codec-v0.6.0. `Tag::SortedMultiA = 0x0B` allocated; multisig family contiguous (Multi 0x08, SortedMulti 0x09, MultiA 0x0A, SortedMultiA 0x0B); 14 `Reserved*` variants dropped (0x24–0x31 unallocated); wrappers/logical operators shifted by 2 for clean blocks; `Tag::Bare` dropped (byte 0x07 reused for `TapTree`); `Placeholder` 0x32→0x33 (byte 0x32 left unallocated to surface v0.5→v0.6 transcoder mistakes). Spec §2.2 documents the final layout; v0.7.1 added §2.2.1 alphabetical index.
- **Tier:** v0.6 (closed)

### `md-signer-compat-checker-separate-library` — named signer subsets + opt-in validation API (aspirational)

- **Surfaced:** 2026-04-28; child of `md-scope-strip-layer-3-signer-curation`. Phase D's `validate_tap_leaf_subset` infrastructure is preserved by `md-strip-validator-default-and-corpus`; this entry covers (a) the *named signer subset* registry that should live separately from md-codec, and (b) the opt-in validation API design that lets callers wire the checker into the encoder/decoder.
- **Where:** New crate, e.g. `crates/md-signer-compat/` (or a separate repo if MD ever spins out). md-codec stays neutral on signer specifics.
- **What:** Two coupled deliverables:
  (a) **Named signer subsets**: `md_signer_compat::COLDCARD_TAP`, `md_signer_compat::LEDGER_TAP`, etc. Each is a `SignerSubset` value (operator allowlist) populated from the vendor's documented admit list, with a citation comment pointing at the source (e.g., Coldcard `docs/taproot.md` edge SHA, Ledger `vanadium/apps/bitcoin/common/src/bip388/cleartext.rs`). Update cadence: vendor doc revision → subset bump → patch release of the layered crate.
  (b) **Opt-in validation API**: design and ship the `EncodeOptions::with_signer_subset(subset: SignerSubset)` / `DecodeOptions::with_signer_subset(...)` mechanism. Recommended shape per the 2026-04-28 design discussion: `SignerSubset` is a public struct (operator allowlist) defined in md-codec, *populated by the caller*. md-codec ships only the validation mechanism; named subsets ship in the separate crate so vendor-tracking concerns don't bleed into md-codec.
  (c) Optional CLI surface: `md validate --signer coldcard <bytecode>` decodes a bytecode and runs the named subset check, reporting any out-of-subset operators.
- **Why deferred:** Aspirational — does not block the strip. Provides an opt-in safety net for users who want signer-aware validation without committing md-codec itself to tracking signer firmware. Maintenance burden concentrates in this crate, where it belongs.
- **Status:** resolved md-codec-v0.7.0 (Phase 4). NEW workspace crate `crates/md-signer-compat/` ships `pub const COLDCARD_TAP`, `pub const LEDGER_TAP`, `pub fn validate(subset, ms, leaf_index)`, and `pub fn validate_tap_tree(subset, tap_tree)` for DFS-pre-order leaf-index threading. Vendor-citation discipline established: each subset rustdoc cites source URL, repo SHA, last-checked date.
- **Tier:** v0.6+ (closed)

### `md-policy-compiler-feature` — expose policy-to-bytecode compilation (future release)

- **Surfaced:** 2026-04-28; child of `md-scope-strip-layer-3-signer-curation`. Now-clean feature add since the admit-set gate is gone.
- **Where:** `crates/md-codec/Cargo.toml` (enable rust-miniscript `compiler` feature); new public API surface in md-codec; CLI tool exposure.
- **What:** Enable the `compiler` feature on the `miniscript` git-pinned dep. Expose a `pub fn policy_to_bytecode(policy: &str, options: &EncodeOptions) -> Result<Vec<u8>, Error>` (or similar shape) that parses a high-level Concrete-Policy string, runs miniscript's policy compiler to produce optimal miniscript, and encodes the result. CLI tool gains a `md encode --from-policy <expr>` mode. With Layer 3 stripped, the compiler can pick any miniscript shape and md-codec will encode it; signer compatibility is the caller's concern. Optional pairing with the layered checker (`md-signer-compat-checker-separate-library`) for "compile then validate against signer X" workflows.
- **Why deferred:** Independent feature. Future release post-strip; the strip itself doesn't require the compiler.
- **Status:** resolved md-codec-v0.7.0 (Phase 5). Added `compiler` and `cli-compiler` cargo features (default-off). New `pub fn policy_to_bytecode(policy, options, ScriptContext, internal_key)` with caller-supplied Tap internal key per Plan reviewer #1 Concern 2 (None → upstream NUMS unspendable). New `md from-policy <expr> --context <tap|segwitv0> [--internal-key <KEY>]` CLI subcommand.
- **Tier:** v0.7+ (closed)

### `v06-plan-targeted-decoder-arm-tests` — per-arm decoder unit tests for Phase 3 (defensive)

- **Surfaced:** v0.6 plan round-1 review (`design/agent-reports/v0-6-plan-review-1.md` TDD audit); flagged as nice-to-have, not blocking.
- **Where:** `crates/md-codec/tests/taproot.rs` or a new `tests/decoder_arms.rs`.
- **What:** Phase 3 of the strip plan adds ~20 new arms to `decode_tap_terminal`. The plan relies on corpus round-trip (Phase 5 fixtures) to catch decoder bugs. This is adequate but defensive: a decoder arm that consumes the wrong number of payload bytes AND a symmetrically-wrong encoder arm would both round-trip but produce malformed wire output. Add 5-7 targeted unit tests that synthesize a known bytecode (Tag byte + payload), feed to `decode_tap_terminal` directly, and assert the resulting Terminal matches the expected AST shape and consumed-byte-count. ~30-minute effort.
- **Why deferred:** corpus round-trip is sufficient for normal regression catching; this is purely defensive against a class of bug that hasn't actually occurred in the v0.5 codebase. Can land as a v0.6.x patch or v0.7+ when convenient.
- **Status:** resolved md-codec-v0.7.0 (Phase 2). Added 6 per-arm decoder unit tests in `crates/md-codec/src/bytecode/hand_ast_coverage.rs`: multi_a, andor, thresh, after, sortedmulti_a, hash256.
- **Tier:** v0.6+ (closed)

### `v06-test-byte-literal-rebaseline` — rebaseline 38 unit tests pinning v0.5 byte literals

- **Surfaced:** v0.6 Phase 10 release plumbing. After Tag enum reorganization (Phase 1), the wire format changed for many operators (e.g., `Tag::Multi` 0x19 → 0x08; `Tag::Placeholder` 0x32 → 0x33; logical operators shifted by 2). 38 unit tests in `bytecode::{encode,decode,path}::tests` and `policy::tests` and `vectors::tests` use literal byte values like `vec![0x05, 0x16, 0x00, 0x01]` that encode v0.5 byte sequences. These tests now fail because the decoder interprets the bytes per v0.6 semantics.
- **Where:** Tests in `crates/md-codec/src/bytecode/decode.rs` (~16 tests), `crates/md-codec/src/bytecode/encode.rs` (~10 tests), `crates/md-codec/src/bytecode/path/...` (~6 tests), `crates/md-codec/src/policy.rs` (~5 tests), `crates/md-codec/src/vectors.rs` (~1 test).
- **What:** Walk each failing test and update literal byte values per the v0.5→v0.6 byte-shift table in `design/SPEC_v0_6_strip_layer_3.md` §2.3. Pattern: replace literal v0.5 bytes (e.g., `0x16` for OrD) with v0.6 bytes (`0x18` for OrD). Where possible, replace literals with symbolic `Tag::Foo.as_byte()` references so future Tag changes don't re-break. The test SEMANTICS are correct; only the BYTE LITERALS need updating.
- **Why deferred:** v0.6.0 release ships with these tests temporarily failing because the wire format change is a coordinated single-commit operation; rebaseline is mechanical follow-up work suitable for a v0.6.0.1 patch. The release cuts with v0.6.0 release-prep complete; rebaseline lands in v0.6.0.1.
- **Status:** resolved md-codec-v0.7.0 (Phase 1, commits 35caa24/d7de42d/de63db3). All 38 unit tests + ~11 integration tests rebaselined to v0.6 byte codes using symbolic `Tag::Foo.as_byte()` references where helpful. Three subset-violation tests rewrote to use the v0.6 opt-in `validate_tap_leaf_subset` API; corpus-count assertions updated for the regenerated v0.6 corpus (43 positive vectors).
- **Tier:** v0.7.0 (closed)

### `v06-corpus-d-wrapper-coverage` — add d: wrapper tap-leaf round-trip vector

- **Surfaced:** v0.6 Phase 10 corpus regen. Initial fixture `tr_d_wrapper_in_tap_leaf_md_v0_6` with form `tr(@0/**, andor(pk(@1/**), pk(@2/**), d:older(144)))` failed parser typing: `d:` requires Vz-type child, but `older(n)` is B-type. Removed from corpus; filed for follow-up.
- **Where:** `crates/md-codec/src/vectors.rs` TAPROOT_FIXTURES.
- **What:** Add a d: wrapper round-trip fixture using a Vz-type child (e.g., `d:v:older(144)` if v:older is V and z; or hand-construct the AST in `tests/taproot.rs`). Exercises `Tag::DupIf = 0x0F`. The wrapper byte is wire-format-supported and exercised by encoder/decoder symmetric arms; only the corpus pin is missing.
- **Why deferred:** Same as `v06-corpus-or-c-coverage` and `v06-corpus-j-n-wrapper-coverage`. Not blocking ship; defensive corpus growth.
- **Status:** resolved md-codec-v0.7.0 (Phase 2). Added `d_wrapper_tap_leaf_byte_form` hand-AST test in `crates/md-codec/src/bytecode/hand_ast_coverage.rs`: pins wire bytes for `d:v:older(144)` (= `Terminal::DupIf(Verify(Older))`) including LEB128(144) = `[0x90, 0x01]`.
- **NOTE 2026-06-12 (re-grounded):** `hand_ast_coverage.rs` was REMOVED in the v0.12.0 strip (`5350f8a`) — that bytecode-layer pin no longer exists. The RENDER-layer equivalent (decoded `Node` → miniscript `d:`) is now covered by `tests/proptest_to_miniscript.rs::self_test_wsh_or_i_dupif_v_older` (golden `dv:older(144)` + mainnet address) plus the `t_segwit_tree` `seven` production under the P6 property (post-0.35.2 NO-BUMP GAP-2 cycle).
- **Tier:** v0.6.x (closed)

### `v06-corpus-or-c-coverage` — add or_c tap-leaf round-trip vector

- **Surfaced:** v0.6 Phase 5 execution. The plan listed `tr_or_c_in_tap_leaf_md_v0_6` as a per-Terminal coverage vector with the form `tr(@0/**, or_c(pk(@1/**), v:pk(@2/**)))`. Parser rejected it: `or_c` returns V-type, but BIP 388 / rust-miniscript wallet-policy parser requires top-level tap leaves to be B-type.
- **Where:** `crates/md-codec/src/vectors.rs` TAPROOT_FIXTURES.
- **What:** Add an or_c fixture using a B-typed wrapping like `tr(@0/**, t:or_c(pk(@1/**), v:pk(@2/**)))` (where `t:` desugars to `and_v(X, 1)` = B-type) OR construct the AST hand-coded in a unit test rather than via Descriptor::from_str. The Tag::OrC byte form needs corpus coverage; the parser reject is a typing constraint, not a wire-format issue.
- **Why deferred:** Plan's per-Terminal coverage rule; not blocking v0.6.0 ship since OrC byte is wire-format-supported and exercised by encoder/decoder symmetric arms, just not pinned in a fixture.
- **Status:** resolved md-codec-v0.7.0 (Phase 2). Added `or_c_unwrapped_tap_leaf_byte_form` (encoder wire-byte pin) and `t_or_c_tap_leaf_round_trips` (full encode→decode→re-encode round-trip via `t:or_c` wrap) hand-AST tests.
- **NOTE 2026-06-12 (re-grounded):** `hand_ast_coverage.rs` was REMOVED in the v0.12.0 strip (`5350f8a`); those bytecode-layer pins are gone. The RENDER-layer equivalent (decoded `Node` → miniscript `or_c`) is now covered by `tests/proptest_to_miniscript.rs::self_test_wsh_t_or_c_true` (golden `t:or_c(pk,v:pk)` + mainnet address) plus the `t_segwit_tree` `seven` production under the P6 property (post-0.35.2 NO-BUMP GAP-2 cycle).
- **Tier:** v0.6+ (closed)

### `v06-corpus-j-n-wrapper-coverage` — add j: and n: wrapper tap-leaf round-trip vectors

- **Surfaced:** v0.6 spec round-1 review (IMP-5) + Phase 5 execution. The j: (NonZero) and n: (ZeroNotEqual) wrappers have typing constraints (j: requires Bn-type child; n: requires B-type child) that make them awkward to spell in BIP 388 source form. Plan flagged as TBD; deferred to FOLLOWUPS.
- **Where:** `crates/md-codec/src/vectors.rs` TAPROOT_FIXTURES (or `tests/taproot.rs` hand-AST tests).
- **What:** Add round-trip fixtures for Tag::NonZero (0x11) and Tag::ZeroNotEqual (0x12). If the BIP 388 source-form policies don't naturally produce these wrappers, hand-construct the AST via `Terminal::NonZero(Arc::new(child))` / `Terminal::ZeroNotEqual(Arc::new(child))` in unit tests. Encoder + decoder arms exist and are byte-symmetric; only the corpus pin is missing.
- **Why deferred:** Same as `v06-corpus-or-c-coverage`. Not blocking ship; defensive corpus growth.
- **Status:** resolved md-codec-v0.7.0 (Phase 2). Added `j_wrapper_tap_leaf_byte_form` (`j:pk_k(a)` = `Terminal::NonZero(PkK)`) and `n_wrapper_tap_leaf_byte_form` (`n:c:pk_k(a)` = `Terminal::ZeroNotEqual(Check(PkK))`) hand-AST tests pinning wire-byte form for both wrappers.
- **NOTE 2026-06-12 (re-grounded):** `hand_ast_coverage.rs` was REMOVED in the v0.12.0 strip (`5350f8a`); those bytecode-layer pins are gone. The RENDER-layer equivalents (decoded `Node` → miniscript `j:`/`n:`) are now covered by `tests/proptest_to_miniscript.rs::self_test_wsh_nonzero_pk` (golden `j:pk`) and `::self_test_wsh_or_i_zne_and_v` (golden `n:and_v(...)`), plus the `t_segwit_tree` `seven` production under the P6 property (post-0.35.2 NO-BUMP GAP-2 cycle).
- **Tier:** v0.6+ (closed)

### `v07-cli-validate-signer-subset` — `md validate --signer <name> <bytecode>` CLI mode

- **Surfaced:** v0.7.0 spec round-1 review (Q5). Spec §9 deferred this CLI surface to v0.7.x patch.
- **Where:** `crates/md-codec/src/bin/md/main.rs` (CLI subcommand for validate-against-signer); depends on `crates/md-signer-compat` (NEW in v0.7.0).
- **What:** Add a `validate` subcommand to the `md` CLI that takes a bytecode (or string) input and a `--signer <NAME>` arg, decodes the bytecode, and runs the named SignerSubset's `validate()` against each tap leaf. Output: pretty-print pass/fail per leaf with operator name + leaf_index on rejection. Considerations: machine-readable mode (`--json`), exit code on subset violation, handling of decoded but partial-validation cases.
- **Why deferred:** v0.7.0 release adds three new things (md-signer-compat crate, compiler feature, CLI policy mode); a fourth would dilute focus. CLI UX questions (output format, exit code, machine-readable) deserve their own design pass.
- **Status:** resolved md-codec-v0.7.1 (`md-signer-compat` 0.1.1). Shipped as a NEW binary `md-signer-compat` in the md-signer-compat crate with subcommands `validate --signer <coldcard|ledger> {--bytecode-hex HEX | --string MD-STRING...}` and `list-signers`. Architectural divergence from the original "extend `md` binary" framing: md-signer-compat already depends on md-codec, so adding the reverse dep for the CLI would cycle. The new binary delivers the equivalent functionality.
- **Tier:** v0.7.x (closed)

### `v06-corpus-byte-order-defensive-test` — defensive hand-pinned hash byte-order test

- **Surfaced:** v0.6 spec round-1 review (§6.3 spec-coverage concern). Plan Step 5.1.6 specified adding a defensive byte-pin test in `tests/taproot.rs` that takes a known input hash, encodes via the Hash256/Sha256/Ripemd160/Hash160 path, and asserts the bytecode contains the input bytes in **internal byte order** (NOT reversed-display-order). The corpus round-trip alone cannot catch a regression where encoder + decoder both flip to display-order (would be round-trip-stable but format-changed).
- **Where:** `crates/md-codec/tests/taproot.rs` (or new `tests/hash_byte_order.rs`).
- **What:** Hand-coded byte-pin assertion: construct a known 32-byte hash (e.g., all-0xAA), invoke encoder via `encode_template` or similar, assert the bytecode bytes immediately after the Tag byte equal the input bytes UNREVERSED. Repeat for all 4 hash terminals.
- **Why deferred:** Plan's defensive-test step deferred to v0.6+ during overnight autonomous execution to focus on shipping. Round-trip via the corpus fixtures provides indirect coverage; the dedicated byte-pin would catch the very specific encoder+decoder symmetric regression.
- **Status:** resolved md-codec-v0.7.0 (Phase 2). Added `hash_terminals_encode_internal_byte_order_with_decode_round_trip` covering Sha256, Hash256, Ripemd160, Hash160 with **asymmetric** input patterns (`[0x00..0x1F]` and `[0x80..0x93]` via `std::array::from_fn`) per Phase 2 reviewer IMP-1 — palindromic constant-fill defeats the asymmetric encode/decode reversal bug class. Decode-direction round-trip per Plan reviewer #1 Concern 5.
- **Tier:** v0.6+ (closed)

### `v06-spec-tag-byte-display-table` — alphabetical Tag→byte index for spec audit convenience

- **Surfaced:** v0.6 spec round-1 review (agent report `v0-6-spec-review-1.md`); flagged as nice-to-have, not blocking.
- **Where:** `design/SPEC_v0_6_strip_layer_3.md` §2.2.
- **What:** §2.2 lists the Tag enum grouped-by-purpose (constants, top-level, framing, multisig, wrappers, logical, keys, timelocks, hashes). For audit-by-name (e.g., "where is `Hash160`?"), an alphabetical secondary listing `Tag → byte` would make spot-checks fast. Add a small subsection §2.2.1 with the alphabetical index after §2.2's grouped listing.
- **Why deferred:** Cosmetic spec readability; doesn't affect implementation. Easy to add at any time.
- **Status:** resolved md-codec-v0.7.1. Added §2.2.1 "Alphabetical Tag → byte index (audit convenience)" listing all 39 Tag variants in alphabetical order with their v0.6 bytes.
- **Tier:** v0.6 (closed)

### `v0-6-release-prep-revised` — coordinate the v0.6 release plumbing under the strip framing

- **Surfaced:** 2026-04-28; replaces `v0-6-release-prep` (which was framed around the now-superseded admit-set widening approach).
- **Where:** `crates/md-codec/Cargo.toml` (version bump); `crates/md-codec/src/vectors.rs` (`GENERATOR_FAMILY` token); `crates/md-codec/tests/vectors_schema.rs` (SHA pin updates after regen); `CHANGELOG.md`; `MIGRATION.md`.
- **What:** Release plumbing for v0.6 once the per-entry implementation work lands:
  - Cargo.toml: 0.5.0 → 0.6.0
  - GENERATOR_FAMILY token: `"md-codec 0.5"` → `"md-codec 0.6"`
  - v0.1.json + v0.2.json fully regenerated (Tag-space rework changes every `expected_bytecode_hex`; corpus expansion adds new positive vectors)
  - vectors_schema.rs SHA pins updated
  - CHANGELOG `[Unreleased]` → `[0.6.0] — <date>` with consolidated entries from all v0.6 strip work + the `decoded-string-data-memory-microopt` change already landed in `d79125d`
  - MIGRATION's `v0.5.x → v0.6.0` section extended to cover:
    - The `DecodedString.data` field removal (already documented; reaffirm)
    - The strip (no longer-validated tap-leaf shapes — `Error::TapLeafSubsetViolation` no longer fired by default; explicit-call path documented for callers who want it)
    - Tag-space reorganization (every Tag value changes; consumers depending on specific bytes break)
    - Spec changes (BIP MUST → MAY clause; new §"Signer compatibility (informational)")
- **Why deferred:** Coordination only — no per-entry blocker. Lands at the v0.6 release cut.
- **Status:** resolved md-codec-v0.6.0 (commit `e8243fd`, tag `md-codec-v0.6.0`). Cargo.toml bumped 0.5.0 → 0.6.0; `GENERATOR_FAMILY` rolled to `"md-codec 0.6"`; vector files regenerated; SHA pins updated; CHANGELOG `[0.6.0]` and MIGRATION `v0.5.x → v0.6.0` sections shipped.
- **Tier:** v0.6 (closed)

### `v07-tap-leaf-iterator-with-index-coverage` — Phase 4 must include a multi-leaf DFS-pre-order leaf-index attribution test

- **Surfaced:** v0.7.0 Phase 1 reviewer (Opus). The Phase 1 commit `de63db3` deleted MD-codec test `tap_leaf_subset_violation_carries_leaf_index` (LI2) on the rationale that "leaf-index attribution moves to md-signer-compat." LI2 was the only test exercising **multi-leaf DFS-pre-order** `leaf_index` correctness.
- **Where:** `crates/md-signer-compat/src/tests.rs`.
- **What:** at least one multi-leaf test where the offending operator's `leaf_index` in the resulting `Error::SubsetViolation` is *derived* from a tap-tree walker (the v0.7+ "iterate tap leaves and call `validate(...)` per leaf" primitive), **not** supplied as a constant.
- **Status:** resolved (this commit). md-signer-compat exposes `pub fn validate_tap_tree(subset, tap_tree)` that walks `TapTree::leaves()` in DFS pre-order, threading an enumerated `leaf_index` per call. New test `tests::validate_tap_tree_attributes_violation_to_dfs_pre_order_index` constructs a 3-leaf `{leaf_0, {leaf_1_violator, leaf_2}}` shape, places `sha256(...)` (out of COLDCARD_TAP) at leaf 1, and asserts the resulting `SubsetViolation.leaf_index == Some(1)`.
- **Tier:** v0.7-blocker (closed)

### `v07-phase2-asymmetric-byte-order-test-inputs` — palindromic byte-fill defeats decode-direction asymmetric-reversal check

- **Surfaced:** v0.7.0 Phase 2 reviewer (Opus). `hash_terminals_encode_internal_byte_order_with_decode_round_trip` originally used palindromic `[0xAA; 32]` and `[0xBB; 20]`; reversing a constant-fill array is a no-op, so a symmetric encode/decode reversal bug (the bug class Plan reviewer #1 Concern 5 motivated) would not be caught.
- **Where:** `crates/md-codec/src/bytecode/hand_ast_coverage.rs::hash_terminals_encode_internal_byte_order_with_decode_round_trip`.
- **What:** replace constant fills with strictly increasing patterns: `known_32 = [0x00..0x1F]` via `std::array::from_fn(|i| i as u8)`; `known_20 = [0x80..0x93]` via `std::array::from_fn(|i| 0x80 + i as u8)`.
- **Status:** resolved (this commit). Inputs are now asymmetric so any reversal is observable.
- **Tier:** v0.7-blocker (closed)

### `v07-decode-rejects-sh-bare-rename` — rename or delete `decode_rejects_sh_bare` (mislabelled in v0.6)

- **Surfaced:** v0.7.0 Phase 1 reviewer (Opus). `crates/md-codec/src/bytecode/decode.rs:2413-2423` defines `decode_rejects_sh_bare` whose inline comment says `// [Sh=0x03, Bare=0x07, ...]`, but in v0.6 byte 0x07 is `Tag::TapTree`. The test passes (assertion is `msg.contains("sh(")` — generic) but is misleadingly named.
- **Where:** `crates/md-codec/src/bytecode/decode.rs::tests::decode_rejects_sh_bare`.
- **What:** rename to `decode_rejects_sh_taptree` and update the inline byte comment, or delete as redundant with `decode_rejects_sh_inner_script_andv` + `decode_rejects_sh_key_slot`.
- **Status:** resolved md-codec-v0.7.1. Renamed `decode_rejects_sh_bare` → `decode_rejects_sh_with_disallowed_inner_tag`; rewrote with symbolic `Tag::Sh.as_byte()` / `Tag::TapTree.as_byte()` and updated docstring/inline comment to match v0.6 reality.
- **Tier:** v0.7.x (closed)

### `v07-stale-byte-annotation-comments` — sweep stale v0.5 byte comments in integration tests

- **Surfaced:** v0.7.0 Phase 1 reviewer (Opus). Several integration tests use symbolic `Tag::Foo.as_byte()` (correct) but trail with stale `// 0x32`, `// 0x19`, `// 0x33`, `// 0x05` annotations naming **v0.5** byte values. Tests function correctly; comments mislead future readers.
- **Where:** `crates/md-codec/tests/fingerprints.rs:175`; `crates/md-codec/tests/conformance.rs:765, 768, 771, 773, 1083, 650`.
- **What:** mechanical sed sweep — either remove the byte-value comment entirely or update to the v0.6 byte.
- **Status:** resolved md-codec-v0.7.1. Removed stale v0.5 byte comments at `tests/fingerprints.rs:175` and 6 sites in `tests/conformance.rs` (lines 650, 765, 768, 771, 773, 1083). Symbolic `Tag::Foo.as_byte()` refs now stand on their own.
- **Tier:** v0.7.x (closed)

### `v07-taptree-diagnostic-runtime-byte` — refactor TapTree-at-top diagnostic to format byte at runtime

- **Surfaced:** v0.7.0 Phase 1 reviewer (Opus). Phase 1 added the literal `(0x07)` to `decode_descriptor`'s `Tag::TapTree` arm error message at `decode.rs:78-82` (test-driven; see `taptree_at_top_level_produces_specific_diagnostic`). Hardcoding the byte creates a Tag-byte-rolling drift liability — a future major release re-numbering TapTree must update both the production string AND test pin in lockstep.
- **Where:** `crates/md-codec/src/bytecode/decode.rs:78-82` and the test at `decode.rs:2429-2447`.
- **What:** refactor to `format!("TapTree (0x{:02X}) is not a valid top-level...", Tag::TapTree.as_byte())` so the byte tracks the enum.
- **Status:** resolved md-codec-v0.7.1. Diagnostic message now formats the byte at runtime via `Tag::TapTree.as_byte()`; future Tag-byte rolls won't desync the production string from the enum.
- **Tier:** v0.7.x (closed)

### `v07-phase2-decoder-arm-cursor-sentinel-pattern` — strengthen decoder-arm cursor-consumption assertions with trailing sentinel

- **Surfaced:** v0.7.0 Phase 2 reviewer (Opus). All six `decoder_arm_*` tests in `crates/md-codec/src/bytecode/hand_ast_coverage.rs` assert `cur.is_empty()` after decode, but the wire bytes contain no trailing sentinel — over-consumption surfaces as `UnexpectedEnd` rather than as a cursor-position drift, and under-consumption can't surface at all.
- **Where:** `crates/md-codec/src/bytecode/hand_ast_coverage.rs` (six `decoder_arm_*` tests); `crates/md-codec/src/bytecode/cursor.rs` (add `pub(crate) fn remaining(&self) -> &[u8]`).
- **What:** add a `0xFF` sentinel byte to each test's wire form and assert remaining cursor contents equal `[0xFF]`. Requires adding `Cursor::remaining()` (~3 lines).
- **Why deferred:** decoder primitives are themselves tightly bounded; bug class is unlikely in practice. Defensive nice-to-have.
- **Status:** resolved md-codec-v0.7.1. Added `pub(crate) Cursor::remaining()` (test-only via `#[cfg(test)]`) and converted all six `decoder_arm_*` tests in `hand_ast_coverage.rs` to the trailing-sentinel pattern.
- **Tier:** v0.7.x (closed)

### `v07-phase2-or-c-unwrapped-test-docstring-drift` — `or_c_unwrapped_tap_leaf_byte_form` docstring promises decoder-branch assertion the test body doesn't perform

- **Surfaced:** v0.7.0 Phase 2 reviewer (Opus). Docstring describes a two-branch decoder-behavior policy ("If decoder accepts... If decoder rejects, this test asserts the rejection diagnostic"), but the test only asserts encoder wire bytes — the decoder is never run on `out`.
- **Where:** `crates/md-codec/src/bytecode/hand_ast_coverage.rs::or_c_unwrapped_tap_leaf_byte_form`.
- **What:** either tighten the docstring to "encoder wire-form pin only" or extend the test to run the decoder and assert the actual outcome.
- **Why deferred:** test passes; coverage is provided by the companion `t_or_c_tap_leaf_round_trips`. Future-reader-confusion issue, not functional.
- **Status:** resolved md-codec-v0.7.1. Tightened docstring to "encoder wire-byte pin only" with a one-line pointer to `t_or_c_tap_leaf_round_trips` for the round-trip variant.
- **Tier:** v0.7.x (closed)

### `v07-coldcard-multi-a-citation-gap` — `COLDCARD_TAP` initially included `multi_a` not cited in vendor source

- **Surfaced:** v0.7.0 Phase 4 reviewer (Opus). The cited Coldcard `docs/taproot.md` allowed-descriptors list documents only `sortedmulti_a` for tap-leaf multisig — bare `multi_a` was not cited. The initial Phase 4 commit included `multi_a` in `COLDCARD_TAP.allowed_operators`.
- **Where:** `crates/md-signer-compat/src/coldcard.rs::COLDCARD_TAP`.
- **What:** removed `multi_a` from the allowlist; rustdoc explicitly notes "multi_a deliberately omitted" with rationale tying back to the cited source. If a future Coldcard revision admits `multi_a`, add back with a citation note.
- **Status:** resolved (folded inline post-Phase-4)
- **Tier:** v0.7-blocker (closed)

### `v07-tap-tree-leaves-docstring-iterator-shape` — `validate_tap_tree` docstring drift on iterator-yield shape

- **Surfaced:** v0.7.0 Phase 4 reviewer (Opus). `lib.rs::validate_tap_tree` originally claimed `TapTree::leaves()` "yields `(depth, leaf_ms)` tuples"; reality is a `TapTreeIterItem` struct with `.miniscript()` / `.depth()` accessors.
- **Where:** `crates/md-signer-compat/src/lib.rs::validate_tap_tree`.
- **What:** updated docstring to describe the actual `TapTreeIterItem` struct API.
- **Status:** resolved (folded inline post-Phase-4)
- **Tier:** v0.7-blocker (closed)

### `v07-ledger-rustdoc-variant-enumeration-incomplete` — `LEDGER_TAP` rustdoc enumerates 7/16 vanadium variants

- **Surfaced:** v0.7.0 Phase 4 reviewer (Opus). `ledger.rs` rustdoc lists 7 variants from `cleartext.rs` but the vanadium enum has 16. Operator-set is still sound (the omitted variants use already-listed operators) but doc enumeration is incomplete.
- **Where:** `crates/md-signer-compat/src/ledger.rs::LEDGER_TAP` rustdoc.
- **What:** expand to full 16-variant list, OR change framing to "representative subset" with note that the operator union covers all variants.
- **Why deferred:** allowlist itself is correct; doc-enumeration completeness is cosmetic.
- **Status:** resolved md-codec-v0.7.1. Reframed the variant list as "representative subset" with explicit note that the operator union remains complete; added pointers to the additional single-sig + timelock and multisig + locktime shapes.
- **Tier:** v0.7.x (closed)

### `v07-md-signer-compat-shared-test-key-helpers` — `dummy_key_a` / `dummy_key_b` duplicated across crates

- **Surfaced:** v0.7.0 Phase 4 reviewer (Opus). Same two test pubkey strings appear in both `crates/md-codec/src/bytecode/hand_ast_coverage.rs` and `crates/md-signer-compat/src/tests.rs`.
- **Where:** both files.
- **What:** consider a shared test-only helper module (e.g., a `pub(crate)` module in md-codec exported under `#[cfg(feature = "test-helpers")]`).
- **Why deferred:** small duplication; cross-crate test utility is over-engineering at this scale.
- **Status:** resolved md-codec-v0.7.1. Added `pub mod test_helpers` in md-codec gated on `#[cfg(any(test, feature = "test-helpers"))]` exposing `dummy_key_a/b/c()`. md-signer-compat enables the `test-helpers` feature in `[dev-dependencies]` and consumes them; `hand_ast_coverage.rs` follows the same pattern.
- **Tier:** v0.7.x (closed)

### `v07-historical-coldcard-const-visibility` — tighten `pub const HISTORICAL_COLDCARD_TAP_OPERATORS` to `pub(crate)`

- **Surfaced:** v0.7.0 Phase 3 reviewer (Opus). Plan §3.3 specified `const` (private); implementation used `pub const`. md-signer-compat (Phase 4) defines its own `COLDCARD_TAP.allowed_operators` array and does not reference this constant; the only in-tree consumer is the same-module back-compat shim.
- **Where:** `crates/md-codec/src/bytecode/encode.rs` `pub const HISTORICAL_COLDCARD_TAP_OPERATORS`.
- **What:** change `pub const` → `pub(crate) const`.
- **Why deferred:** harmless as `pub`; modest auditor-facing value; not breaking.
- **Status:** resolved md-codec-v0.7.3. Tightened to `pub(crate) const`. Added rustdoc note explaining the visibility choice (md-signer-compat defines its own `COLDCARD_TAP.allowed_operators` and does not reference the historical constant).
- **Tier:** v0.7.x (closed)

### `v07-walker-deepest-violation-pin-test` — add regression test for depth-first leaf-first walker semantics

- **Surfaced:** v0.7.0 Phase 3 reviewer (Opus). The new walker's "depth-first leaf-first reporting → deepest violation surfaced" contract is observable in `taproot_rejects_wrapper_alt_outside_subset` (which defensively allows both old "thresh" and new "s:" outcomes) but no test pins it. A future regression flipping back to top-down rejection would pass existing tests.
- **Where:** `crates/md-codec/src/bytecode/hand_ast_coverage.rs` (suggested location).
- **What:** ≤20-line hand-AST test on `thresh(1, sha256(H))` with empty allowlist — assert `operator == "sha256"`, not `"thresh"`.
- **Why deferred:** test passes today (semantics match the docstring); regression-pin coverage is defensive.
- **Status:** resolved md-codec-v0.7.1. Added `walker_reports_deepest_violation_first` in `hand_ast_coverage.rs` exercising `thresh(1, sha256(H))` against an empty allowlist; asserts the reported operator is `"sha256"`.
- **Tier:** v0.7.x (closed)

### `v07-phase5-tap-none-test` — add unit test for `ScriptContext::Tap` with `internal_key=None` NUMS path

- **Surfaced:** v0.7.0 Phase 5 reviewer (Opus). Initial Phase 5 unit-test set covered `Some(internal)` for Tap; the `None` (NUMS-unspendable internal-key) path — the very behaviour Plan reviewer #1 Concern 2 motivated — was untested.
- **Where:** `crates/md-codec/src/policy_compiler.rs::tests`.
- **What:** new test `tap_pk_with_nums_internal_key_compiles_and_encodes` exercising `internal_key = None`.
- **Status:** resolved (folded inline post-Phase-5)
- **Tier:** v0.7-blocker (closed)

### `v07-phase5-cli-test-gate` — tighten CLI test gate from `compiler` to `all(compiler, cli)`

- **Surfaced:** v0.7.0 Phase 5 reviewer (Opus). `tests/cli.rs::md_from_policy_segwitv0_pk_emits_bytecode_hex` was gated `#[cfg(feature = "compiler")]`, but the `md` binary requires `cli`. A `compiler`-only feature combo would compile the test and then panic at `cargo_bin("md")`.
- **Where:** `crates/md-codec/tests/cli.rs::md_from_policy_segwitv0_pk_emits_bytecode_hex`.
- **What:** changed gate to `#[cfg(all(feature = "compiler", feature = "cli"))]`.
- **Status:** resolved (folded inline post-Phase-5)
- **Tier:** v0.7-blocker (closed)

### `v07-phase5-policyscopeviolation-rustdoc` — `Error::PolicyScopeViolation` rustdoc still says "v0.1 scope"

- **Surfaced:** v0.7.0 Phase 5 reviewer (Opus). `error.rs::Error::PolicyScopeViolation` rustdoc opens with "Policy violates the v0.1 implementation scope" — pre-strip language. Phase 5's `policy_to_bytecode` wrapper widens the variant's semantic load by also returning it when the compiler emits a top-level shape MD can't encode.
- **Where:** `crates/md-codec/src/error.rs::Error::PolicyScopeViolation` rustdoc.
- **What:** add a one-line note: "Also returned by `policy_to_bytecode` when the compiler emits a top-level shape MD does not encode."
- **Why deferred:** doc-only refresh; low-priority.
- **Status:** resolved md-codec-v0.7.1. Reframed the rustdoc to drop the v0.1-only language ("Policy violates MD encoding scope" instead of "v0.1 implementation scope"), added the `policy_to_bytecode` use-site note, and updated the Display message accordingly.
- **Tier:** v0.7.x (closed)

### `v07-phase5-cli-context-error-msg` — `--context` error message omits `wsh`/`tr` aliases

- **Surfaced:** v0.7.0 Phase 5 reviewer (Opus). `cmd_from_policy` accepts `segwitv0`/`wsh`/`tap`/`tr` (case-insensitive) but the bail message says "must be one of: segwitv0, tap; got X".
- **Where:** `crates/md-codec/src/bin/md/main.rs::cmd_from_policy`.
- **What:** update error message to enumerate all four accepted forms.
- **Why deferred:** user-facing UX nit; not blocking.
- **Status:** resolved md-codec-v0.7.1. Bail message now reads `"--context must be one of: segwitv0, wsh, tap, tr; got X"`.
- **Tier:** v0.7.x (closed)

### `v07-phase2-decode-helpers-pub-super-tightening` — tighten `decode_tap_miniscript` / `decode_tap_terminal` to `pub(super)`

- **Surfaced:** v0.7.0 Phase 2 reviewer (Opus). Both functions are currently `pub(crate)` solely for `bytecode::hand_ast_coverage` (sibling test module). `pub(super)` would suffice and constrain visibility tighter.
- **Where:** `crates/md-codec/src/bytecode/decode.rs:583` (`decode_tap_miniscript`), `crates/md-codec/src/bytecode/decode.rs:608` (`decode_tap_terminal`).
- **What:** change `pub(crate)` → `pub(super)` for both.
- **Why deferred:** `pub(crate)` is already well-scoped (no public API leakage); tightening defensively guards against unintended future cross-module use, but no concrete risk today.
- **Status:** resolved md-codec-v0.7.3. Both `decode_tap_miniscript` and `decode_tap_terminal` tightened to `pub(super)`. The only sibling consumer (`bytecode::hand_ast_coverage`) compiles unchanged.
- **Tier:** v0.8 housekeeping (closed early; pulled into v0.7.3 cleanup pass)

### `v07-n_taptree_at_top_level-description-stale-v05-byte` — `n_taptree_at_top_level` description still says "0x08"

- **Surfaced:** v0.7.0 Phase 1 reviewer (Opus). `vectors.rs:1867-1895` — the in-source comment AND the public-facing `description` field of the negative vector say "Tag::TapTree (0x08)" (v0.5). The vector itself is correct (built via `Tag::TapTree.as_byte()` symbolic refs). The `description` ships in `tests/vectors/v0.2.json` and is part of the v0.2 schema-2 SHA pin; updating requires regenerating the SHA.
- **Where:** `crates/md-codec/src/vectors.rs:1867-1895`.
- **What:** update both the in-source comment and the `description` field to "(0x07)" when v0.7 regenerates `v0.2.json`.
- **Status:** resolved md-codec-v0.7.3. Description string updated to "(0x07)" in both the in-source comment and the negative-vector `description` field. Vector files regenerated; v0.2.json SHA pin updated `014006ea…f99628` → `4f8afba0…dbb8b9`.
- **Tier:** v0.7-Phase-6 (closed)

### `v07-from-policy-internal-key-semantic-clarification` — `--internal-key` is upstream `unspendable_key`, not "force this internal key"

- **Surfaced:** v0.7.x docs-sync smoke test (2026-04-29). The `md from-policy --context tap --internal-key K1` CLI flag is plumbed through to rust-miniscript's `Concrete::compile_tr(unspendable_key=Some(K1))`. Upstream `compile_tr` calls `extract_key(unspendable_key)` first, which extracts a key from the *policy itself* if it can serve as the internal key (single-key spend), and only falls back to `K1` if no such extraction is possible. So passing `--internal-key K1` with a policy like `pk(K2)` produces `tr(K2)` (the optimizer picks K2; K1 is unused), not `tr(K1, pk(K2))`. The behaviour is upstream-correct but easily surprises a CLI user who expects "force K1 as internal".
- **Where:** `crates/md-codec/src/policy_compiler.rs::policy_to_bytecode` rustdoc + `crates/md-codec/src/bin/md/main.rs::cmd_from_policy` `--internal-key` argument doc string.
- **What:** rename the CLI flag and parameter doc to clarify the fallback semantic — e.g., `--unspendable-key <KEY>` (mirroring upstream naming) — and update the rustdoc on `policy_to_bytecode` to spell out the precedence rule. Optionally add an example in the CLI help showing how to force a specific internal key (use a policy that doesn't contain a single extractable key, or pre-build the descriptor manually).
- **Status:** resolved md-codec-v0.7.2. CLI flag renamed `--internal-key` → `--unspendable-key`; library parameter on `policy_to_bytecode` renamed `internal_key` → `unspendable_key` (Rust positional-args semantics: not ABI-breaking; existing callers compile unchanged). Module rustdoc gains a "Tap-context internal key — `unspendable_key` semantics" section that describes the upstream precedence rule (`extract_key` first, fallback parameter second). Workaround for "force this internal key" use case spelled out: build the `Tr` descriptor manually via `miniscript::Descriptor::new_tr` and pass through `WalletPolicy::from_descriptor`.
- **Tier:** v0.7.x (closed)

### `v010-p1-origin-paths-count-too-large-zero-message` — `OriginPathsCountTooLarge` Display message awkward when `count = 0`

- **Surfaced:** v0.10.0 Phase 1 reviewer (commit `3b38242`). Spec §3 line 457 explicitly endorses one variant covering both bounds (`count == 0` and `count > 32`), and the implementer's docstring at `crates/md-codec/src/error.rs:514–530` documents this correctly. However, the `#[error("OriginPaths count {count} exceeds maximum {max}")]` template renders as "OriginPaths count 0 exceeds maximum 32" for the count-zero case — grammatical but semantically weak ("0 doesn't exceed 32 in arithmetic terms; it's just structurally invalid").
- **Where:** `crates/md-codec/src/error.rs:524` (the `#[error(...)]` template on `BytecodeErrorKind::OriginPathsCountTooLarge`).
- **What:** consider rewording the template to cover both bounds explicitly, e.g., `"OriginPaths count {count} is out of range (must be 1..={max})"`. Phase 2 introduces the actual `decode_origin_paths` callsite that surfaces this message; that's a natural revisit point.
- **Why deferred:** the variant name + docstring already match the spec convention; the wording nit doesn't block Phase 2 and the actual check site lands in Phase 2, so any rewording is best done together with the implementation that exercises both bounds.
- **Status:** resolved by Phase 2 inline-fix (per Phase 2 reviewer recommendation). Template reworded to `"OriginPaths count {count} is out of range (must be 1..={max})"`. Resolved in the Phase-2-followup commit alongside MAX_PATH_COMPONENTS cap + OriginPaths helpers.
- **Tier:** v0.10-nice-to-have (closed)

### `v010-p2-origin-paths-round-trip-spec-byte-pin` — Example B round-trip test pins prefix only

- **Surfaced:** v0.10.0 Phase 2 reviewer (commit `1936b19`). The
  `encode_origin_paths_round_trip_three_paths` test at
  `crates/md-codec/src/bytecode/path.rs:1196–1227` asserts the first 5
  bytes of the encoded output (`bytes[0..=4] = [0x36, 0x03, 0x05, 0x05, 0xFE]`)
  but does not byte-pin the remaining 6 bytes (`04 61 01 01 C9 01`) of
  the explicit-form third path. Spec §2 line 157 pins the full 11-byte
  sequence `36 03 05 05 FE 04 61 01 01 C9 01`. The
  `assert_eq!(recovered, paths)` round-trip provides indirect
  verification but doesn't catch byte-level encoder drift in the
  explicit-path tail.
- **Where:** `crates/md-codec/src/bytecode/path.rs:1196–1227`
  (`encode_origin_paths_round_trip_three_paths`).
- **What:** strengthen the assertion to pin the full 11-byte sequence
  per spec §2:
  ```rust
  assert_eq!(
      bytes,
      vec![0x36, 0x03, 0x05, 0x05, 0xFE, 0x04, 0x61, 0x01, 0x01, 0xC9, 0x01],
      "must match spec §2 Example B byte sequence"
  );
  ```
  Optionally keep the existing prefix-byte asserts as
  documentation-of-layout, or replace them with the full-sequence
  assert.
- **Why deferred:** the round-trip eq-comparison provides indirect
  verification of the explicit-path tail bytes (an encoder bug there
  would cause decode mismatch), so the test is correct, just not
  spec-pinned at maximum strength. Phase 4 conformance vectors will
  also pin Example B's full byte sequence as a fixture, providing a
  second line of defense.
- **Status:** resolved by md-codec-v0.10.0 phase 4 (commit 2e61d38)
- **Tier:** v0.10-nice-to-have (closed)
- **Resolution:** Phase 4 added the `o2_vector_origin_paths_block_matches_spec_example_b` test in `crates/md-codec/src/vectors.rs:2693-2707`, which asserts the o2 corpus vector's `expected_bytecode_hex` contains the full 11-byte SPEC §2 Example B sequence `36030505fe04610101c901`. This is the "second line of defense" coverage the original entry pre-acknowledged. The `path.rs:1199` round-trip test itself remains prefix-pinned (still relies on the `assert_eq!(recovered, paths)` round-trip for the explicit-path tail), but the spec byte sequence is now durably pinned at the corpus layer; an encoder regression on the explicit-path tail would surface as a vector hex mismatch + corpus SHA delta.

### `v010-p3-tier-2-kiv-walk-deferred` — Tier 2 KIV walk in `placeholder_paths_in_index_order` is stubbed in v0.10.0

- **Surfaced:** v0.10.0 Phase 3 implementation. The 4-tier per-`@N`-path
  precedence chain in `WalletPolicy::placeholder_paths_in_index_order`
  (spec §4) defines Tier 2 as "walk the key-information vector for
  concrete-key policies, extracting per-key origin paths in
  placeholder-index order." Phase 3 ships this tier as a stub returning
  `Ok(None)` (always falls through to Tier 3 shared-path fallback).
- **Where:**
  - `crates/md-codec/src/policy.rs` — `WalletPolicy::try_extract_paths_from_kiv` (TODO comment in body).
  - `WalletPolicy::placeholder_paths_in_index_order` consults this method as Tier 2.
- **What:** wire up Tier 2 to walk the policy's key-information vector
  and extract `(fingerprint, origin_path)` for each placeholder in
  placeholder-index order. The natural input is the materialized
  `Descriptor<DescriptorPublicKey>` already built in `to_bytecode`, but
  `descriptor.iter_pk()` traverses in AST order — for `sortedmulti(...)`
  this yields lex-sorted-by-pubkey-bytes order, NOT placeholder-index
  order. A correct implementation must either (a) walk the inner
  `WalletPolicy.template` (a `Descriptor<KeyExpression>`) using each
  `KeyExpression`'s `index` field to map AST position → placeholder
  index — currently blocked because the fork's `WalletPolicy.template`
  field is private (no public accessor), or (b) perform the walk at the
  policy-construction layer (e.g., on `from_descriptor` ingestion) and
  cache per-`@N` paths in a new `WalletPolicy` field — the
  decoded-vs-source-of-truth state machine then mirrors
  `decoded_origin_paths`. The implementation choice and surface impact
  warrant a separate design pass.
- **Why deferred:** v0.10.0's hot path for per-`@N` divergence is the
  Tier 0 `EncodeOptions::origin_paths` override (test-vector generation)
  and the Tier 1 `decoded_origin_paths` round-trip stability source
  (any policy decoded from a `Tag::OriginPaths`-bearing bytecode). Both
  are fully wired and tested in Phase 3. Tier 2 only matters for the
  freshly-parsed concrete-key descriptor case — a path that exists in
  v0.x ≤ 0.9 today and silently flattens to shared-path. Stubbing Tier
  2 in v0.10.0 leaves that path's behavior IDENTICAL to v0.9 (Tier 3
  shared-path fallback fires, encoder emits `Tag::SharedPath`),
  preserving wire-format byte-equality for v0.9-shaped concrete-key
  inputs. The known bug — losing per-`@N` divergence on
  freshly-parsed-from-string concrete-key policies — is a known
  v0.x limitation that v0.10.0 does not regress and does not fully
  fix; v0.11 (or a v0.10.1) closes it with the API design above.
- **Status:** resolved by md-codec-v0.10.1 (commit `c3a290d`). Wired up `try_extract_paths_from_kiv` to walk `inner.template().iter_pk()` + `inner.key_info()` in lockstep and extract per-`@N` origin paths in placeholder-index order, using the fork's new public `template()` and `key_info()` accessors (apoelstra/rust-miniscript#2, available via the workspace `[patch]` block). Tier 2 is gated to skip when `decoded_shared_path` is populated, preventing dummy-key origin leakage on `from_bytecode`-materialized policies. The headline behavior change — concrete-key descriptors with divergent origin paths now emit `Tag::OriginPaths` instead of being silently flattened to `Tag::SharedPath` via Tier 3 — is pinned by the new `tier_2_drives_encoder_dispatch_change_from_v0_10_0` test in `crates/md-codec/src/policy.rs`.
- **Tier:** v0.11 → v0.10.1 (closed; folded into v0.10.1)

### `cli-policy-id-fingerprint-flag` — CLI rendering of `PolicyId::fingerprint()` short form

- **Surfaced:** v0.10 Phase 5 implementation 2026-04-29 (commit pending). Spec Q13 added the `PolicyId::fingerprint() -> [u8; 4]` API; the implementation plan suggested optional CLI integration for printing the short form via something like `md encode --fingerprint`.
- **Where:** `crates/md-codec/src/bin/md/main.rs` — `cmd_encode` currently prints `Policy ID: {12 words}` unconditionally (line ~381); there is no toggle to switch to a short hex form. The natural rendering is `0x{:08x}`.
- **What:** Add a CLI flag (or new subcommand) that renders the freshly-computed `PolicyId` as `fingerprint()` (8 hex chars / 4 bytes) instead of, or in addition to, the 12-word form. Use cases per Q13: log lines, CLI scripts, minimal-cost engraving anchor for users who don't want the full 12-word phrase. The library API ships in v0.10.0; only the CLI toggle is deferred.
- **Why deferred:** The obvious flag name `--fingerprint` is already taken in `md encode` for embedding **master-key** fingerprints (`@INDEX=HEX` form, BIP §"Fingerprints block"). Adding an output-rendering `--fingerprint` flag to the same subcommand creates a flag-name conflict that cannot be resolved without either renaming the existing flag (wire-affecting CLI break) or picking a different name (e.g., `--policy-id-fingerprint`, `--short-id`) which then no longer matches the API method name. Either choice deserves a small design pass with the user — not in scope for Phase 5's "small additive change" criterion. Library API is sufficient for downstream tools to use immediately.
- **Status:** resolved by commit `82af0ea` (folded into v0.10.0). User chose the rename path: existing `--fingerprint` renamed to `--master-key-fingerprint` (CLI break, no deprecation alias per pre-v1.0 break freedom); new `--policy-id-fingerprint` flag added as a boolean that additively prints `Policy ID fingerprint: 0x{:08x}` after the existing 12-word `Policy ID:` line. MIGRATION.md and CHANGELOG.md document the rename + addition.
- **Tier:** v0.11 (closed; folded into v0.10.0)

### `bip-byte-layout-examples-stale-v0_6-renumber` — BIP byte-layout examples reference pre-v0.6 tag values

- **Surfaced:** v0.10.0 Phase 6 implementer (commit `b5f00f9`). While editing `bip/bip-mnemonic-descriptor.mediawiki` to insert the v0.10 OriginPaths sections, the implementer noticed that several byte-layout examples elsewhere in the BIP still reference `Tag::Placeholder (0x32)` and `Tag::SharedPath (0x33)` — both stale per the v0.6 tag-renumber. Correct values per the current tag table: `Placeholder = 0x33`, `SharedPath = 0x34`. The v0.9.1 CHANGELOG noted that the rustdoc sweep for the v0.5→v0.6 renumber missed some sites; the BIP byte-layout examples are an analogous unfixed sweep miss that pre-dates v0.10.
- **Where:** `bip/bip-mnemonic-descriptor.mediawiki` — multiple inline byte-layout example blocks. Pre-edit-shift line numbers were 478, 519, 532, 582, 593; post-Phase-6 edits these have shifted but the stale references remain. Locate via `rg -n '0x32|0x33' bip/bip-mnemonic-descriptor.mediawiki` and check each occurrence against the v0.6+ tag table at the top of the file.
- **What:** sweep all `0x32` references (should be `0x33` for Placeholder) and `0x33`-as-SharedPath references (should be `0x34`). The Phase-6 implementer fixed exactly one occurrence (the path-declaration tag-table location adjacent to the v0.10 insertion); the rest were left to avoid scope creep into a v0.5→v0.6 sweep that pre-dates v0.10.
- **Why deferred:** stale references pre-date v0.10 (v0.5→v0.6 renumber sweep miss); not in Phase 6 scope; would balloon the v0.10 docs commit. Best done as a v0.10.0.1 patch cleanup after the v0.10.0 release ships.
- **Status:** resolved by Phase-6-followup commit (folded into v0.10.0). Swept all 5 stale occurrences in the byte-layout example for `wsh(multi(2,@0/**,@1/**))`: the example bytecode line + 4 annotation rows now correctly reference `Tag::SharedPath = 0x34`, `Tag::Multi = 0x08`, `Tag::Placeholder = 0x33`. Also fixed the "Key references" section (`0x32 <index>` → `0x33 <index>`).
- **Tier:** v0.10.0.1-cleanup (closed; folded into v0.10.0)


---

## Resolved items

(Closure log. Items move here from "Open items" when their `Status:` changes to `resolved <COMMIT>`. Useful for spec/audit reasons; not deleted to preserve provenance.)

### `v0-5-multi-leaf-taptree` — multi-leaf TapTree (`tr(KEY, TREE)`) admission

- **Surfaced:** v0.4 spec brainstorming 2026-04-27; named in BIP §FAQ "Why is multi-leaf TapTree deferred (vs excluded)?"
- **Where:** `crates/md-codec/src/bytecode/decode.rs` Tr handler; `bip/bip-mnemonic-descriptor.mediawiki` §"Top-level descriptor scope" + §"Taproot tree"
- **What:** Admit `tr(KEY, TREE)` with non-trivial multi-leaf TapTree (BIP 388 §"Taproot tree"). Required TapTree depth/balancing rules (BIP 341 depth-128 cap), per-leaf miniscript Tap-context validation, leaf-wrapper subset enforcement on every leaf, and recursive `[Tag::TapTree=0x08][LEFT][RIGHT]` framing. Delivered in v0.5.0 across 11 phases (spec ratification → type wiring → top-level dispatcher → encoder rewrite → tap_leaves population → 29 NEW + 1 RENAMED conformance vectors → BIP doc updates → CLI integration test → final cumulative review → CHANGELOG/MIGRATION → release prep).
- **Status:** resolved 865f889 (PR #1 merge commit; release tag md-codec-v0.5.0)
- **Tier:** v0.5 (planned admission, closed)

### `v0-5-stale-v0-4-message-strings-sweep` — sweep remaining "v0.4 does not support" / "reserved for v1+" stale strings

- **Surfaced:** Phase 3 review of v0.5 (commit `59797ef`). Phase 3 only updated the four `decode_descriptor` strings in scope; reviewer flagged additional stale "v0.4" / "v1+" strings in adjacent code that are now factually wrong at v0.5.
- **Where (all closed in Phase 4):**
  - `crates/md-codec/src/bytecode/encode.rs:116` — sh(legacy P2SH) error → "permanently rejected (legacy non-segwit out of scope per design)"
  - `crates/md-codec/src/bytecode/encode.rs:123,163` — top-level pkh/bare → split into separate Pkh and Bare messages, both with "permanently rejected" framing
  - `crates/md-codec/src/bytecode/encode.rs:13-17` — module doc rewritten: replaced "Multi-leaf TapTree is reserved for v1+" with v0.5 admission paragraph
  - `crates/md-codec/src/bytecode/decode.rs:167` — `decode_sh_inner` catch-all → "permanently rejected"
  - `crates/md-codec/src/bytecode/decode.rs:11-14` — module doc: replaced v1+ Tag::TapTree reservation with v0.5 admission paragraph + depth-128 mention
  - `crates/md-codec/src/bytecode/decode.rs:255-257` — `decode_tr_inner` doc: replaced "reserved for v1+" with v0.5 multi-leaf admission note
- **What:** Sweep all sites to version-agnostic / v0.5-correct text. Folded into Phase 4 encoder-rewrite commit; verified zero remaining "v0.4 does not support" / "reserved for v1+" strings in `encode.rs` and `decode.rs` post-commit.
- **Why deferred:** Phase 3 scope was only the top-level dispatcher; the implementer correctly kept scope tight. Reviewer recommended folding the encoder messages into Phase 4 (which already touches `encode.rs:126-158`).
- **Status:** resolved bca2804
- **Tier:** v0.5-nice-to-have (closed before v0.5.0 ship)

### `p10-bip-header-status-string` — align BIP draft header with the ref-impl-aware status

- **Surfaced:** Phase 10 Task 10.7 closure
- **Where:** `bip/bip-mnemonic-descriptor.mediawiki:8`
- **What:** The BIP draft preamble's `Status:` field still reads `Pre-Draft, AI only, not yet human reviewed`. The root README and project memory now use `Pre-Draft, AI + reference implementation, awaiting human review`. The BIP draft is its own artifact and could legitimately stay on the older string (the spec text itself hasn't been ref-impl-validated by a human), but for consistency the next BIP touch should consider aligning.
- **Why deferred:** stylistic; not a contract issue. The BIP draft predates the impl; the spec's status is independent.
- **Status:** resolved 270bf57
- **Tier:** v0.1-nice-to-have

### `bip-preliminary-hrp-disclaimer-tension` — reconcile "preliminary HRP" disclaimer with collision-vet claim

- **Surfaced:** Phase 2 (BIP rename) spec-compliance + code-quality reviewers, both flagged independently
- **Where:** `bip/bip-mnemonic-descriptor.mediawiki` — HRP §disclaimer vs §"Why a new HRP?" collision-vet claim
- **What:** Line saying the HRP "is preliminary and subject to change before this BIP is finalized" reads awkwardly alongside the collision-vet claim. Both reviewers classified this as "not a Phase 2 defect; flag for finalization."
- **Why deferred:** Reconciliation was deferred until SLIP-0173 PR (`slip-0173-register-md-hrp`) status was clearer. Fixed in v0.4.1 by upgrading the disclaimer to "subject to formal SLIP-0173 registration" which is consistent with the collision-vet claim.
- **Status:** resolved 270bf57
- **Tier:** v0.3-finalization (pre-1.0 BIP cleanup)

### `bch-known-vector-repin-with-md-hrp` — repin BCH known-vector tests with Python-computed checksums for HRP "md"

- **Surfaced:** Phase 5 (string literal sweep) spec compliance reviewer, judgment-call adjudication
- **Where:** `crates/md-codec/src/encoding.rs` — `bch_known_vector_regular` and `bch_known_vector_long` test functions
- **What:** Phase 5 implementer converted these from hardcoded-expected-checksum tests to round-trip tests. Both could go wrong together (wrong polynomial constant) and the test would still pass. Fix: compute Python-reference checksums for HRP `"md"` and add `assert_eq!(actual, &[…])` pin lines.
- **Why deferred:** Repinning required computing the new BCH-over-md-HRP checksums via an external Python reference.
- **Status:** resolved 270bf57
- **Tier:** v0.3-nice-to-have (downgraded from v0.3-blocker; redundant with SHA-pin layer but adds unit-level isolation)
- **Pins (v0.4.1):** regular `[25, 14, 21, 4, 26, 20, 18, 15, 5, 15, 23, 30, 15]`; long `[23, 8, 11, 10, 1, 2, 13, 8, 29, 0, 17, 11, 14, 25, 11]`. Script: `/tmp/compute_bch_md_pins.py`.

### `bip48-nested-name-table-entry` — CLI affordance for indicator 0x06

- **Surfaced:** v0.4 spec §3 / Phase 4 plan
- **Where:** `crates/md-codec/src/bin/md/main.rs` NAME_TABLE
- **What:** Add `("bip48-nested", 0x06)` and testnet variant to NAME_TABLE so users can write `--path bip48-nested` rather than `--path 0x06` or literal-path form.
- **Status:** resolved 45f6736 (Phase 4 of v0.4)
- **Tier:** v0.4-task

### `v0-4-bip-388-surface-completion` — extend top-level descriptor support to `wpkh` and `sh(wsh(...))`

- **Surfaced:** Design discussion 2026-04-27 prompted by user noticing the `PolicyScopeViolation` rejection of `wpkh()` at top level
- **Where:** `crates/md-codec/src/bytecode/encode.rs` (currently rejects `Descriptor::Wpkh`, `Descriptor::Sh`, `Descriptor::Pkh`, `Descriptor::Bare`); `bip/bip-mnemonic-descriptor.mediawiki` §"Top-level descriptor scope"; bytecode tag.rs (Wpkh tag 0x04 already reserved; Sh would need a new tag)
- **What:** v0.1 scoped to `wsh(...)` only; v0.2 added `tr(...)`. BIP 388 itself covers four top-level shapes: `wpkh`, `wsh`, `sh(wsh(...))`, `tr`. Expanding to the full BIP 388 surface lets BIP 84 single-sig wallets and BIP 48 P2SH-P2WSH multisig wallets (still emitted by Coldcard / Trezor / Ledger for backwards-compat) round-trip through MD without the awkward `wsh(pk(@0/**))` workaround. Scope: add `wpkh(@0/**)` and `sh(wsh(...))` encode/decode/round-trip + conformance vectors. Skip legacy `pkh(...)` and bare `sh(multi(...))` permanently — pre-segwit, no new wallets.
- **Why deferred:** v0.3 is the rename release (wdm→md); compounding it with new encode paths would muddy the wire-break audit. v0.4 is the natural home: "BIP 388 surface completion." Wire format additive: tags are allocated, wpkh likely reuses existing `Wpkh = 0x04` tag (already reserved per `bytecode/tag.rs:28`); `sh(wsh(...))` needs a new top-level tag in the unallocated range. Schema bump from 2 → 3 with `v0.3.json` carried forward unchanged + new `v0.4.json` adding wpkh + sh-wsh corpora.
- **Estimated effort:** 1 phase (~3 days). Encode path mechanical (single-key wpkh + composition for sh-wsh); decode path needs new tag dispatch + minor BIP §"Top-level descriptor scope" rewrite. Conformance vectors expand; family-stable promise carries to v0.4.x.
- **Status:** resolved 3ed3f2402bac712bcac86e49d36e7c931fbf1d55

**Closure note**: Stated scope (wpkh + sh(wsh)) addressed; v0.4 also adds
sh(wpkh) (BIP-388-required, omitted from original entry). Entry name
imprecise — v0.4 is the modern post-segwit SUBSET of BIP 388, narrower
than BIP 388 itself. Multi-leaf TapTree filed as new entry
`v0-5-multi-leaf-taptree`. Legacy exclusions filed as
`legacy-{pkh,sh-multi,sh-sortedmulti}-permanent-exclusion` (wont-fix).
See BIP §FAQ for rationale.

- **Tier:** v0.4 (post-rename, closed)

### `5a-from-inner-visibility` — `WalletPolicy::from_inner` should be `pub(crate)` not `pub`

- **Surfaced:** Phase 5-A code review of `56124c3`
- **Status:** resolved `2ec1d41` — function was removed entirely; no in-crate caller existed.
- **Tier:** v0.1-nice-to-have (closed)

### `5b-hash-byte-overcount` — `count_placeholder_indices` byte-scan over-counts on hash bytes ≡ 0x32

- **Surfaced:** Phase 5-B code review of `f0d9346`
- **Status:** resolved `48809b7` — Option A adopted; `count_placeholder_indices` deleted; `decode_template` now receives 32 dummy keys and `from_descriptor` re-derives `key_info` from actual descriptor structure.
- **Tier:** v0.1-blocker (closed)

### `5b-dummy-table-too-small` — DUMMY_KEYS table 8 entries; corpus C5 needs 11

- **Surfaced:** Phase 5-B code review of `f0d9346`
- **Status:** resolved `48809b7` — table grown to 32 entries (BIP 388 max placeholder count).
- **Tier:** v0.1-blocker (closed)

### `5c-walletid-words-display` — `WdmBackup::wallet_id()` hand-rolled space-join

- **Surfaced:** Phase 5-C code review of `62ae611`
- **Status:** resolved `8e00766` — uses `WalletIdWords::Display::to_string()`; also fixed an adjacent pre-existing `clippy::needless_borrows_for_generic_args` warning in `bip39::Mnemonic::parse` call.
- **Tier:** v0.1-nice-to-have (closed)

### `5d-chunk-index-from-header` — `EncodedChunk.chunk_index`/`total_chunks` should read from header, not loop counter

- **Surfaced:** Phase 5-D code review of `308b2e1`
- **Status:** resolved `9529ee8` — fields now destructured from `chunk.header`; loop is plain `for chunk` (no enumerate).
- **Tier:** v0.1-nice-to-have (closed)

### `5d-loop-invariant-bch-code` — BCH code lookup hoisted out of Stage 5 loop

- **Surfaced:** Phase 5-D code review of `308b2e1`
- **Status:** resolved `9529ee8` — match on `plan` to determine `bch_code` now happens once before the loop.
- **Tier:** v0.1-nice-to-have (closed)

### `5e-tests-13-14-merge` — `decode_report_outcome_clean` and `verifications_all_true_on_happy_path` were one combined test

- **Surfaced:** Phase 5-E code review of `7b7400b`
- **Status:** resolved `111f176` — split into two `#[test]` functions sharing a `happy_path_decode()` helper.
- **Tier:** v0.1-nice-to-have (closed)

### `5e-corrupted-hash-test-name` — `decode_rejects_corrupted_cross_chunk_hash` didn't exercise public API

- **Surfaced:** Phase 5-E code review of `7b7400b`
- **Status:** resolved `111f176` — test deleted; equivalent coverage already exists in `chunking.rs::tests::reassemble_cross_chunk_hash_mismatch_with_corrupted_hash_byte` (Phase 4-E followup) and `reassemble_cross_chunk_hash_mismatch`.
- **Tier:** v0.1-nice-to-have (closed)

### `5f-rustdoc-broken-links` — 5 rustdoc errors blocking the new `cargo doc` CI job

- **Surfaced:** Phase 5-F implementer's DONE_WITH_CONCERNS report on `571104b`
- **Status:** resolved across `111f176` (decode.rs:28 fix) + `4c73338` (4 fixes in key.rs/encode.rs/wallet_id.rs/encoding.rs); `RUSTDOCFLAGS="-D warnings" cargo doc` now finishes cleanly.
- **Tier:** v0.1-blocker (closed; doc CI green)

### `5b-from-exact-bytes-removed` — `Chunk::from_exact_bytes` and `Error::TrailingChunkBytes` were unreachable dead code

- **Surfaced:** Phase 4-E review of `f0d9346` (the Opus reviewer noticed the helper was structurally identical to `from_bytes` because chunk fragments have no length-bound)
- **Status:** resolved `e7a7a16` (Phase 4-E followup); rationale captured in `design/PHASE_7_DECISIONS.md` CF-1 (Phase 7 codex32 layer is the chunk byte-boundary source of truth).
- **Tier:** v0.1-nice-to-have (closed)

### `5a-test-7-tautology` — `shared_path_returns_none_for_template_only_policy` used `matches!(.., None | Some(_))`

- **Surfaced:** Phase 5-A code review of `56124c3`
- **Status:** resolved `22beba8` (Phase 5-B); test now uses `assert!(p.shared_path().is_none())` since the 5-B implementation correctly returns `None` for template-only policies.
- **Tier:** v0.1-nice-to-have (closed)

### `5a-key-count-cast` — `(m + 1) as usize` cast in `key_count`

- **Surfaced:** Phase 5-A code review of `56124c3`
- **Status:** resolved `2ec1d41` (Phase 5-A followup); `key_count` now uses `usize` throughout its scan, eliminating the cast entirely.
- **Tier:** v0.1-nice-to-have (closed)

### `5a-key-count-numeric-type` — `key_count` should use `usize` end-to-end (was `u32`-then-cast)

- **Surfaced:** Phase 5-A code review of `56124c3`
- **Status:** resolved `2ec1d41` (Phase 5-A followup); `Option<u32>` → `Option<usize>`, `parse::<u32>()` → `parse::<usize>()`.
- **Tier:** v0.1-nice-to-have (closed)

### `5a-key-count-rustdoc` — rustdoc clarification that `inner.to_string()` writes only the template

- **Surfaced:** Phase 5-A code review of `56124c3`
- **Status:** resolved `2ec1d41` (Phase 5-A followup); rustdoc explicitly notes BIP 388 template form (`@N`-only) and that origin xpubs appear only in full-descriptor display.
- **Tier:** v0.1-nice-to-have (closed)

### `5d-from-impl` — add `From<ChunkCode> for BchCode` impl

- **Surfaced:** Phase 5-D code review of `308b2e1`
- **Status:** resolved `430dbfc` (post-v0.1 followup batch 1, bucket A); `From<ChunkCode> for BchCode` impl added in `chunking.rs`; private `chunk_code_to_bch_code` helper in `encode.rs` removed and call sites switched to `BchCode::from(plan.code)`.
- **Tier:** v0.1-nice-to-have (closed)

### `5d-decision-cross-reference` — note force_long_code post-processor in chunking_decision rustdoc

- **Surfaced:** Phase 5-D code review of `308b2e1`
- **Status:** resolved `430dbfc` (post-v0.1 followup batch 1, bucket A); `chunking_decision` rustdoc now cross-references `EncodeOptions.force_long_code` and the `encode.rs` post-processor.
- **Tier:** v0.1-nice-to-have (closed)

### `6c-encode-options-builder` — `EncodeOptions` `#[non_exhaustive]` blocks struct-update syntax from external tests

- **Surfaced:** Phase 6 bucket C; Task 6.18 (`natural_long_code_boundary`)
- **Status:** resolved `a74e21b` (post-v0.1 followup batch 1, bucket B); fluent builder added — `EncodeOptions::default().with_force_chunking(true).with_force_long_code(true).with_seed(seed)` now works from external integration tests despite `#[non_exhaustive]`.
- **Tier:** v0.1-nice-to-have (closed)

### `5e-skip-silent` — tests with size-conditional assertions skip silently

- **Surfaced:** Phase 5-E code review of `7b7400b`
- **Status:** resolved `fa83737` (post-v0.1 followup batch 1, bucket C); tests at `decode.rs:270` and `decode.rs:530` now use `with_force_chunking(true)` so the chunked path is exercised deterministically regardless of bytecode length.
- **Tier:** v0.1-nice-to-have (closed)

### `5e-dead-branch` — `decode_rejects_chunks_with_duplicate_indices` has unreachable fallback

- **Surfaced:** Phase 5-E code review of `7b7400b`
- **Status:** resolved `fa83737` (post-v0.1 followup batch 1, bucket C); the unreachable `if backup.chunks.len() < 2` branch removed; test now goes straight to the multi-chunk assertion path on the 9-key multisig.
- **Tier:** v0.1-nice-to-have (closed)

### `5e-correction-position-doc` — rustdoc cross-reference for `Correction.char_position` coordinate system

- **Surfaced:** Phase 5-E code review of `7b7400b`
- **Status:** resolved `fa83737` (post-v0.1 followup batch 1, bucket C); `decode` rustdoc now cross-references the `Correction.char_position` coordinate system documented at `chunking.rs::Correction`.
- **Tier:** v0.1-nice-to-have (closed)

### `5e-five-bit-truncated-mapping` — `five_bit_to_bytes` failure error-variant choice

- **Surfaced:** Phase 5-E code review of `7b7400b`
- **Status:** resolved `fa83737` (post-v0.1 followup batch 1, bucket C); branch now `unreachable!()` with a justification comment that successful BCH validation guarantees a multiple-of-8 data part.
- **Tier:** v0.1-nice-to-have (closed)

### `6e-missing-children-unreachable` — `BytecodeErrorKind::MissingChildren` defined but never emitted

- **Surfaced:** Phase 6 bucket E; Task 6.21 — `rejects_invalid_bytecode_missing_children` was `#[ignore]`d
- **Status:** resolved `1ccc1d4` (post-v0.1 followup batch 1, bucket D); explicit arity check added in variable-arity decoder branches now emits `MissingChildren { expected, got }`; conformance test un-`#[ignore]`d (test count: 1 ignored → 0 ignored).
- **Tier:** v0.1-nice-to-have (closed)

### `7-cli-integration-tests` — CLI integration tests via `assert_cmd`

- **Surfaced:** Phase 7 implementation (Task 7 prompt, §Tests)
- **Status:** resolved `1ccc1d4` (post-v0.1 followup batch 1, bucket E); `tests/cli.rs` added with 12 `assert_cmd` tests (8 happy-path + 4 error-path) covering `encode`, `decode`, `verify`, `inspect`, `bytecode`; `assert_cmd = "2"` and `predicates = "3"` added as dev-deps. Closed early (was tier'd v0.2; accelerated to post-v0.1 nice-to-have).
- **Tier:** v0.2 (closed; accelerated)

### `p10-miniscript-dep-audit` — release-readiness audit of the miniscript git pin

- **Surfaced:** Phase 5 D-1 (`design/PHASE_5_DECISIONS.md`); Phase 7 carry-forward CF-1 documents adjacent context
- **Status:** resolved at tag `wdm-codec-v0.1.0` (`fef8dcb`) via option (b): git-dep pin documented in `crates/wdm-codec/Cargo.toml`, the workspace `[patch]` rationale captured in the root `Cargo.toml`, the BIP draft's reference-implementation section names the apoelstra fork dep, and the root README status notes the dep. Tag annotation message also contains the dep rationale. Forward work (flipping the `[patch]` block off when upstream PR merges) is tracked separately as `external-pr-1-hash-terminals`.
- **Tier:** v0.1-blocker (closed)

### `p4-chunking-rs-split` — split `chunking.rs` into a `chunking/` directory

- **Surfaced:** Phase 4-A and 4-D code reviews; Phase 4-E code review
- **Status:** wont-fix — every reviewer through Phase 7 confirmed the section-banner organization is navigable; no Phase 6/7/8/9/10 consumer found it unwieldy. Splitting now is pure churn (touches every test in the file, breaks any external pin to module path) for no reader-experience win. Revisit only if a future caller is genuinely impeded.
- **Tier:** v0.1-nice-to-have (closed)

### `6a-coldcard-corpus-shape` — Coldcard corpus entry uses representative shape (same as C2)

- **Surfaced:** Phase 6 bucket A; Task 6.11
- **Status:** wont-fix — v0.1 corpus is operator-shape based by design; the Coldcard entry is an existence-proof that real-world export shapes round-trip, not a coverage gap. Revisit if a future signer's BIP 388 export is structurally distinct from existing corpus shapes.
- **Tier:** v0.1-nice-to-have (closed)

### `6d-rand-gen-keyword` — `rng.r#gen()` raw-identifier workaround for Rust 2024 reserved keyword

- **Surfaced:** Phase 6 bucket D; Task 6.20 (`many_substitutions_always_rejected`)
- **Status:** resolved `ff7d1ea` — `rand` dev-dep bumped 0.8 → 0.9; all `r#gen()` and `gen_range` callsites switched to `random()` and `random_range()`.
- **Tier:** v0.1-nice-to-have (closed)

### `8-negative-fixture-placeholder-strings` — negative vector `input_strings` are placeholder-grade, not confirmed-correct WDM strings

- **Surfaced:** Phase 8 implementation (Task 8.3); implementer's own follow-up
- **Status:** resolved `c46f2c0` via option (b) — `vectors.rs` `NEGATIVE_FIXTURES` rustdoc rewritten to honestly document fixture provenance: `expected_error_variant` is the authoritative contract; `input_strings` are representative placeholders demonstrating the error class; n12, n29, n30 explicitly flagged as targeting lower-level APIs (`reassemble_chunks`, `policy.parse`, `chunking_decision`). The original misleading "all placeholder inputs are confirmed to trigger the correct variant" claim was deleted. Dynamic generation (option a) deferred as `8-negative-fixture-dynamic-generation` (open, v0.2).
- **Tier:** v0.1-nice-to-have (closed)

### `p10-cross-platform-ci-sanity` — confirm GitHub Actions green on Windows + macOS

- **Surfaced:** Phase 10 Task 10.2; deferred at controller closure
- **Status:** resolved `651c402` (post-push verification at run [25022150945](https://github.com/bg002h/descriptor-mnemonic/actions/runs/25022150945)) — full pipeline now green across `cargo test (ubuntu/windows/macos)` + `cargo clippy` + `cargo fmt` + `cargo doc`. Required four code/CI fixes that previous local-only validation never caught: `f4c8d3c` (workflow `git clone --depth` couldn't reach the SHA on a non-default branch), `06557a3` (matrix-ize the test job), `b12b814` (clippy 1.85.0 `precedence` lint in `polymod_step`), and `651c402` + `c46f2c0` (clippy 1.85.0 `format_collect` lint in `vectors.rs` and `bin/wdm.rs`). Lesson: pin a CI-equivalent toolchain locally if you need pre-push lint parity.
- **Tier:** v0.1-nice-to-have (closed)

### `p3-decode-declaration-from-bytes` — `decode_declaration_from_bytes(&[u8]) -> Result<(DerivationPath, usize), Error>` ergonomic alt

- **Surfaced:** Phase 3.5' code review of `bdeb639`
- **Status:** resolved (post-v0.1.1 v0.2 batch 1) — new `pub fn decode_declaration_from_bytes(&[u8]) -> Result<(DerivationPath, usize), Error>` added to `crates/wdm-codec/src/bytecode/path.rs`. Constructs an internal Cursor, calls the existing `pub(crate)` cursor-based decoder, returns `(path, cur.offset())`. Four new tests cover dictionary path round-trip, explicit path round-trip, trailing-bytes-not-consumed semantics, and error propagation. Purely additive; no existing API changed.
- **Tier:** v0.2 (closed)

### `p2-decoded-template-hybrid` — hybrid `DecodedTemplate` decoder shape

- **Surfaced:** Phase 2 D-5 (`design/PHASE_2_DECISIONS.md`)
- **Status:** wont-fix — Phase 2 D-5 chose option (A) (`decode_template` returns `Descriptor<DescriptorPublicKey>` directly via key substitution); through v0.1.1 no caller has surfaced needing lazy key substitution. The 2-arg `decode_template(bytes, &keys)` API is the natural inverse of `encode_template(d, &map)`. Revisit only if a real recovery-flow consumer needs to inspect the template before binding keys.
- **Tier:** v0.2 (closed)

### `4a-from-bytes-shape` — reconsider `Chunk::from_bytes` shape (slice+usize vs `&mut Cursor`)

- **Surfaced:** Phase 4-A code review of `aefdf3f` (deferred to "after 4-E"); 4-E used the slice+usize shape unchanged
- **Status:** wont-fix — through v0.1.1 no caller has surfaced needing the shape switched. Phase 7 CLI consumed `Chunk::from_bytes` via the slice+usize shape without friction; no Phase 5–10 consumer needed the Cursor shape. Both shapes do equivalent work; consolidating now is style-only churn. Revisit only if a non-test consumer surfaces a concrete need.
- **Tier:** v0.2 (closed)

### `p4-chunking-mode-enum` — `force_chunked: bool` → `ChunkingMode { Auto, ForceChunked }`

- **Surfaced:** Phase 4-D code review of `1fe9505`
- **Status:** resolved `fbbe6ec` (v0.2 Phase A bucket A) — pub enum `ChunkingMode { Auto, ForceChunked }` added to `chunking.rs`; `pub fn chunking_decision(usize, ChunkingMode)`; `EncodeOptions.force_chunking: bool` → `chunking_mode: ChunkingMode`. `with_force_chunking(self, bool)` builder preserved as a `bool → enum` shim for v0.1.1 source-compat. Wire format unchanged; vectors verify byte-identical. 2 new tests cover the bool↔enum shim and `Default = Auto`. Reviewer `APPROVE_WITH_FOLLOWUPS`; the `matches!` → exhaustive `match` nit applied inline by controller; 3 minor follow-ups filed (`p4-chunking-mode-stale-test-names`, `p4-with-chunking-mode-builder`).
- **Tier:** v0.2 (closed; breaking — see commit `fbbe6ec` body for full migration note)

### `6a-bytecode-roundtrip-path-mismatch` — encode→decode→encode is not byte-stable for template-only policies

- **Surfaced:** Phase 6 bucket A (corpus.rs idempotency test); Task 6.12 had to be reframed
- **Status:** resolved `86ca5df` (v0.2 Phase A bucket B) — `WalletPolicy` newtype gains `decoded_shared_path: Option<DerivationPath>` field; `from_bytecode` populates it from `decode_declaration`'s return value; `to_bytecode` consults it under the Phase A precedence rule (`decoded_shared_path > shared_path() > BIP 84 fallback`). Public signatures of `from_bytecode` / `to_bytecode` unchanged. `tests/corpus.rs` idempotency test tightened to assert FIRST-pass raw-byte equality (was second-pass-onward only). New inline test in `policy.rs` proves the round-trip for `m/48'/0'/0'/2'` (distinguishes from both BIP 84 fallback and dummy-key origin). Wire format unchanged; vectors verify byte-identical. Reviewer `APPROVE_WITH_FOLLOWUPS`; the field rustdoc note about `PartialEq` semantics applied inline by controller; MIGRATION.md follow-up filed (`wallet-policy-eq-migration-note`).
- **Tier:** v0.2 (closed; behavioral — see commit `86ca5df` body for full migration note)

### `5e-checksum-correction-fallback` — `Correction.corrected = 'q'` for checksum-region corrections

- **Surfaced:** Phase 5-E code review of `7b7400b`; `// TODO(post-v0.1)` added inline at `decode.rs:119` in `111f176`
- **Status:** resolved `5f13812` (v0.2 Phase B bucket A) — `DecodedString` extended with `pub fn corrected_char_at(char_position: usize) -> char` backed by a new `pub data_with_checksum: Vec<u8>` field (`#[non_exhaustive]` so additive). `decode.rs` Correction translator now uses `corrected_char_at(pos)` instead of the `'q'` placeholder; the `// TODO(post-v0.1)` comment is removed. Two new tests cover both checksum-region and data-region correction reporting. Wire format unchanged; vectors verify byte-identical. Reviewer `APPROVE_WITH_FOLLOWUPS`; rustdoc disambiguation on `corrected_char_at` Panics section applied inline by controller; v0.3 memory micro-opt filed (`decoded-string-data-memory-microopt`).
- **Tier:** v0.2 (closed)

### `7-encode-path-override` — `--path` override does not yet affect bytecode encoder

- **Surfaced:** Phase 7 implementation
- **Status:** resolved `0993dc0` (v0.2 Phase B bucket B) — `EncodeOptions::shared_path: Option<DerivationPath>` field added (additive on `#[non_exhaustive]`) along with a `with_shared_path(path)` builder method. `WalletPolicy::to_bytecode(&self)` signature changed to `to_bytecode(&self, opts: &EncodeOptions)` (breaking) so the encoder can consult the override. The 4-tier shared-path precedence is now: `EncodeOptions::shared_path > WalletPolicy.decoded_shared_path > WalletPolicy.shared_path() > BIP 84 mainnet fallback`. CLI `cmd_encode` no longer prints "warning: --path is parsed but not applied" — it actually applies the override. 22 `to_bytecode` call sites updated (1 pipeline, 1 wrapper, 1 wallet-id helper, 1 vector builder, 1 CLI handler, 16 tests). 5 new tests including a CLI integration test. Side-effect: `EncodeOptions` lost its derived `Copy` impl because `DerivationPath` isn't `Copy`. Wire format unchanged for default-path case; vectors verify. Reviewer `APPROVE_WITH_FOLLOWUPS`; the override-wins test strengthening (assert bytes != baseline) applied inline by controller; MIGRATION.md follow-up filed (`phase-b-encode-signature-and-copy-migration-note`).
- **Tier:** v0.2 (closed; breaking — see commit `0993dc0` body for full migration note)

### `7-serialize-derives` — manual JSON construction vs `#[derive(Serialize)]` on library types

- **Surfaced:** Phase 7 implementation
- **Status:** resolved `231574d` (v0.2 Phase B bucket C) — chosen strategy was option (A): bin-private serde-able wrapper types in a new `crates/wdm-codec/src/bin/wdm/json.rs` module. Library types unchanged (no serde derives sneaked into `WalletPolicy`, `WdmBackup`, etc.). Seven wrappers added (`EncodeJson`, `EncodedChunkJson`, `BchCodeJson`, `DecodeJson`, `DecodeReportJson`, `CorrectionJson`, `VerificationsJson`) with `From<&LibraryType>` impls and full `Serialize + Deserialize` round-trip. JSON output is byte-identical to v0.1.1's `serde_json::json!{}` literals — alphabetical wrapper-field ordering preserves `BTreeMap`-backed key order from `serde_json::Map`. File layout: `bin/wdm.rs` → `bin/wdm/main.rs` (Cargo bin-with-submodule convention) + new `bin/wdm/json.rs` (module rename from initial `wdm_json` per reviewer N-2). 10 new tests. Reviewer `APPROVE_WITH_FOLLOWUPS`; signature consistency (N-1) + module rename (N-2) applied inline by controller; v1.0 entry filed for the `Debug`-formatted enum strings (`cli-json-debug-formatted-enum-strings`).
- **Tier:** v0.2 (closed)

### `p1-bch-4-error-correction` — proper Berlekamp-Massey/Forney decoder for full 4-error correction

- **Surfaced:** inline `// TODO(v0.2)` at `crates/wdm-codec/src/encoding.rs:379` (since Phase 1)
- **Status:** resolved `3aabcf6` (v0.2 Phase C) — replaces brute-force 1-error correction with full syndrome-based BCH decoder: Berlekamp-Massey for the error-locator polynomial Λ(x), Chien search for the error positions, shifted Forney for the error magnitudes. Field representation `GF(1024) = GF(32)[ζ]/(ζ²-ζ-1)` per BIP 93. Primitive elements β = G·ζ (regular, order 93) and γ = E + X·ζ (long, order 1023). 8-consecutive-roots windows `{β^77..β^84}` and `{γ^1019..γ^1026}`. Defensive `bch_verify_*` re-check after applying corrections guards the >4-error edge case. Public API surface unchanged — only behavioral difference is that 2/3/4-error inputs now succeed instead of returning `BchUncorrectable`. Wire format unchanged; `gen_vectors --verify` PASS. New `crates/wdm-codec/src/encoding/bch_decode.rs` (~620 LOC) plus `crates/wdm-codec/tests/bch_correction.rs` (42 integration tests + 11 lib tests = 53 new tests, including 3,200 randomized round-trips at the t=4 capacity boundary). BIP §"Error-correction guarantees" gains a SHOULD-clause naming the canonical algorithm + field representation so cross-implementations report byte-identical `Correction.corrected` values. Reviewer (Opus 4.7) `APPROVE_WITH_FOLLOWUPS` with no algorithmic findings — explicitly cross-checked field, primitive orders, generator roots, BM, Chien, Forney, defensive verify ("no bugs found", "an unusually clean port"). 4 stylistic nits filed as cluster `phase-c-bch-decode-style-cleanups`.
- **Tier:** v0.2 (closed)

### `p2-taproot-tr-taptree` — taproot `Tr` / `TapTree` operator support

- **Surfaced:** Phase 2 (D-2, D-4, plan task 2.11 marked deferred)
- **Status:** resolved `6f6eae9` (v0.2 Phase D, cherry-picked from worktree commit `267036f`) — top-level `tr()` taproot descriptors now encode and decode end-to-end with the Coldcard per-leaf miniscript subset enforced at BOTH encode and decode time. Single-leaf only at depth 0 per BIP §"Taproot tree" v0 constraint; multi-leaf `Tag::TapTree` (`0x08`) reserved for v1+ and rejected with `PolicyScopeViolation("multi-leaf TapTree reserved for v1+")`. New `Error::TapLeafSubsetViolation { operator: String }` variant for the subset-violation case (registered in the conformance exhaustiveness gate). `Cursor::is_empty()` and `peek_byte()` helpers added for the optional-leaf delimiter detection. Wrapper terminals: only `c:` and `v:` allowed (BIP 388 parser emits implicitly); all others rejected. Phase 2's pre-shipped `multi_a` arms (`encode.rs:178`, `decode.rs:222`) now exercised in Tap context. New `tests/taproot.rs` (8 tests) + 1 conformance test for the exhaustiveness mirror. Wire format unchanged for the v0.1 corpus (`gen_vectors --verify v0.1.json` byte-stable); taproot corpus fixtures deferred to Phase F (filed as `phase-d-taproot-corpus-fixtures`). BIP draft updated: heading "Taproot tree (forward-defined)" → "Taproot tree", tag `0x08` clarified as v1+, concrete byte-layout examples added (regenerated from live encoder). Phase D decision log committed at `24a7a4b` resolved D-1..D-5 in advance. Reviewer (Opus 4.7) `APPROVE_WITH_FOLLOWUPS` with no spec deviations, no algorithmic findings; 3 nits + 4 v0.2/v0.3 follow-ups filed.
- **Tier:** v0.2 (closed; breaking — `Tr` rejection removed; new `Error::TapLeafSubsetViolation` variant)

### `p2-fingerprints-block` — v0.2 fingerprints block support

- **Surfaced:** Phase 5-B; documented at `crates/wdm-codec/src/policy.rs:316-317` and `:668`
- **Status:** resolved `6559c17` (v0.2 Phase E) — full fingerprints block end-to-end. `EncodeOptions::fingerprints: Option<Vec<bitcoin::bip32::Fingerprint>>` field (additive on `#[non_exhaustive]`) + `with_fingerprints(...)` builder. `Tag::Fingerprints = 0x35` added to the `#[non_exhaustive]` Tag enum + `from_byte` arm. Encoder default `None` → header `0x00` (preserves v0.1 wire output); `Some(fps)` → header `0x04` + emit block immediately after path declaration. Decoder validates count == `key_count()` per BIP MUST clause. New `Error::FingerprintsCountMismatch { expected, got }` variant (registered in conformance exhaustiveness gate). `from_bytecode_with_fingerprints` internal helper returns `(WalletPolicy, Option<Vec<Fingerprint>>)`; legacy `from_bytecode` preserved as thin wrapper. `DecodeResult.fingerprints: Option<Vec<Fingerprint>>` additive field surfaces the parsed block. v0.1 `PolicyScopeViolation` rejection at `policy.rs:416` REMOVED — header bit 2 = 1 is now valid (behavioral break tracked as `phase-e-fingerprints-behavioral-break-migration-note` for Phase G). New `tests/fingerprints.rs` (8 tests) + 1 conformance test + 1 unit test = 10 new. Wire format unchanged for no-fingerprints path; vectors verify byte-identical. BIP §"Fingerprints block" gains a normative Privacy paragraph + concrete byte-layout example (`0433033502deadbeefcafebabe0519020232003201` for `wsh(multi(2,@0/**,@1/**))` with two test fingerprints) pinned by `fingerprints_block_byte_layout_matches_bip_example` test. Phase E decision log committed + pushed at `0def1ec` resolved E-1..E-12 in advance. Reviewer (Opus 4.7) `APPROVE_WITH_FOLLOWUPS` with no spec deviations, no algorithmic findings — explicitly verified `key_count()` semantics match BIP MUST, encoder validation order, tag dispatch airtightness, and BIP byte-layout reproducibility.
- **Tier:** v0.2 (closed; breaking — header bit 2 rejection removed; new `Tag::Fingerprints` variant; new `Error::FingerprintsCountMismatch` variant; additive `EncodeOptions::fingerprints` and `DecodeResult.fingerprints` fields)

### `8-negative-fixture-dynamic-generation` — generate negative vectors dynamically by exercising actual error paths

- **Surfaced:** v0.2 carry-forward from `8-negative-fixture-placeholder-strings` closure
- **Status:** resolved `5348b12` (v0.2 Phase F) — schema bumped 1 → 2 (additive). `build_test_vectors_v2()` populates `input_strings` with byte-for-byte exact strings via ~30 per-variant generator functions; each asserts via `debug_assert!` that decode returns the expected variant. Variants that genuinely cannot be triggered via a WDM string (n12 `EmptyChunkList`, n17 `ChunkIndexOutOfRange`, n30 `PolicyTooLarge`, plus the 2 new encode-side rejections from Phase D/E) carry empty `input_strings` with honest `provenance` documenting the lower-level API or encode-side rejection that triggers them. `v0.1.json` LOCKED (SHA `1957b542...` byte-identical); `v0.2.json` NEW at SHA `92f0d5b2f365df38a6b22fcf24c3f0bc493883fd14f1db591f82418c001e0e42` (14 positive + 34 negative). Schema-2 additive fields: `Vector.expected_fingerprints_hex: Option<Vec<String>>` and `Vector.encode_options_fingerprints: Option<Vec<[u8; 4]>>` and `NegativeVector.provenance: Option<String>` — all `serde(default, skip_serializing_if = "Option::is_none")` so schema-1 readers parse v0.2.json cleanly. `gen_vectors` extended with `--schema <1|2>` (default 2 for output; inferred for verify). Reviewer (Opus 4.7) `APPROVE` (cleanest of any v0.2 phase; no FOLLOWUPS).
- **Tier:** v0.2 (closed; breaking-tagged because schema bump but additive enough that schema-1 consumers can still parse v0.2.json)

### `phase-d-taproot-corpus-fixtures` — add tr() positive + negative vectors to CORPUS_FIXTURES

- **Surfaced:** Phase D implementer (Opus 4.7) on commit `6f6eae9`
- **Status:** resolved `5348b12` (absorbed into v0.2 Phase F) — 3 positive taproot entries (`tr_keypath`, `tr_pk`, `tr_multia_2of3`) + 2 negative (`n_tap_leaf_subset`, `n_taptree_multi_leaf`) added to schema-2's `CORPUS_FIXTURES` / `NEGATIVE_FIXTURES`. The `tr_multia_2of3` policy uses `tr(@0/**, multi_a(2,@1/**,@2/**,@3/**))` (4 distinct placeholders) instead of the decisions-doc original (3-key reusing `@0`) because the original fails BIP 388's disjoint-paths constraint — sound in-flight correction by the agent, verified against the `tests/taproot.rs::taproot_single_leaf_multi_a_round_trips` precedent.
- **Tier:** v0.2 (closed)

### `p4-chunking-mode-stale-test-names` — sweep `force_chunked_*` test names + comments to new terminology

- **Surfaced:** Phase A bucket A reviewer (Opus 4.7) on commit `fbbe6ec`
- **Status:** resolved `0ef70f9` (Phase G polish sweep) — renamed 4 test functions (`force_chunked_skips_single_string` → `chunking_mode_force_chunked_skips_single_string` etc.) plus the `force_chunking_opts` test helper (3 call sites) plus inline comments. All sites in `chunking.rs::tests` and `decode.rs::tests`. Functionally no-op; vocabulary aligned with the `ChunkingMode` enum.
- **Tier:** v0.2-nice-to-have (closed)

### `phase-d-tap-decode-error-naming-parity` — encode/decode tap-leaf-subset rejection messages use different operator-name format

- **Surfaced:** Phase D reviewer (Opus 4.7) on commit `6f6eae9`
- **Status:** resolved `0ef70f9` (Phase G polish sweep) — added a new `tag_to_bip388_name(Tag) -> &'static str` helper in `bytecode/decode.rs` covering all 38 tag variants (operator tags + framing tags + reserved-for-v1+ inline-key tags get `<framing:0xNN>` / `<reserved:0xNN>` labels). Replaced `format!("{:?}", other)` (PascalCase: `"Sha256"`) with `tag_to_bip388_name(other).to_string()` (BIP 388 lowercase: `"sha256"`). Encode-side and decode-side rejections of the same out-of-subset operator now surface byte-identical user-facing diagnostics.
- **Tier:** v0.2-nice-to-have (closed)

### `phase-e-encoder-count-cast-hardening` — replace `fps.len() as u8` with `u8::try_from` for defense-in-depth

- **Surfaced:** Phase E reviewer (Opus 4.7) on commit `6559c17`
- **Status:** resolved `0ef70f9` (Phase G polish sweep) — replaced `fps.len() as u8` (gated only on `debug_assert!`) with `u8::try_from(fps.len()).map_err(|_| Error::FingerprintsCountMismatch { ... })?`. Returns a structured error in release mode if the validation funnel is ever bypassed, instead of silently truncating. Currently safe via the validation funnel but defense-in-depth for future refactors.
- **Tier:** v0.2-nice-to-have (closed)

### `phase-c-bch-decode-style-cleanups` — 4 stylistic / micro-opt nits in `encoding/bch_decode.rs`

- **Surfaced:** Phase C reviewer (Opus 4.7) on commit `3aabcf6`
- **Status:** resolved `0ef70f9` + `511e7a9` (Phase G polish sweep + N-3 follow-up) — all 4 nits applied. N-1: `lam.last().unwrap().is_zero()` → `lam.last().is_some_and(|x| x.is_zero())`. N-2: `k.wrapping_sub(i)` + `s_idx < n` guard → explicit `if i <= k && i < lam.len()` with direct `k - i` indexing. N-3 (initially skipped on cost/benefit, applied after user prompt): bumped `polymod_run` visibility in `encoding.rs` from private to `pub(in crate::encoding)`; replaced 15-line local copy in `bch_decode::tests` with `use super::super::polymod_run`; updated 4 call sites; dropped now-unused `POLYMOD_INIT` import. The dedup is **correctness coupling** not style — a future bug in `polymod_run` would be silently masked by a duplicate that agrees on the wrong answer. N-4: replaced `Vec<u8>` allocation in `compute_syndromes` with stack `[u8; 15]` + slice-the-active-prefix.
- **Tier:** v0.2-nice-to-have (closed)

### `wallet-policy-eq-migration-note` — document `WalletPolicy` `PartialEq` semantics around `decoded_shared_path` in MIGRATION.md

- **Surfaced:** Phase A bucket B reviewer (Opus 4.7) on commit `86ca5df`
- **Status:** resolved `548dc10` (Phase G `MIGRATION.md` write) — Phase G's `MIGRATION.md` §2 documents the breaking change with before/after code examples and recommends `.to_canonical_string()` for construction-path-agnostic equality.
- **Tier:** v0.2-nice-to-have (closed)

### `phase-b-encode-signature-and-copy-migration-note` — document Phase B breaking changes in MIGRATION.md

- **Surfaced:** Phase B bucket B reviewer (Opus 4.7) on commit `0993dc0`
- **Status:** resolved `548dc10` (Phase G `MIGRATION.md` write) — `MIGRATION.md` §1 documents both breaking changes (`to_bytecode` signature; `EncodeOptions: !Copy`) with before/after code examples and migration recipes (`&EncodeOptions::default()` for no-override callers; explicit `.clone()` for callers assuming `Copy`).
- **Tier:** v0.2-nice-to-have (closed)

### `phase-e-fingerprints-behavioral-break-migration-note` — document v0.1→v0.2 fingerprints rejection removal in MIGRATION.md

- **Surfaced:** Phase E decision log E-9 (deferred at dispatch)
- **Status:** resolved `548dc10` (Phase G `MIGRATION.md` write) — `MIGRATION.md` §3 documents the behavioral break (header bit 2 = 1 no longer fires `PolicyScopeViolation`) and recommends inspecting `WdmBackup.fingerprints` / `DecodeResult.fingerprints` directly for fingerprints-aware caller code.
- **Tier:** v0.2-nice-to-have (closed)

### `p4-with-chunking-mode-builder` — additive `EncodeOptions::with_chunking_mode(ChunkingMode)` builder

- **Surfaced:** Phase A bucket A dispatch (deferred per controller); reaffirmed by reviewer
- **Status:** resolved in v0.2.1 — `pub fn with_chunking_mode(mut self, mode: ChunkingMode) -> Self` added to `EncodeOptions` alongside the preserved `with_force_chunking(bool)` shim. Rustdoc cross-references both forms; new code prefers the typed enum, the bool shim stays for v0.1.1 source-compat.
- **Tier:** v0.2-nice-to-have (closed)

### `phase-e-cli-fingerprint-flag` — `wdm encode --fingerprint @i=<hex>` CLI flag

- **Surfaced:** Phase E decision log E-10 (deferred at dispatch)
- **Status:** resolved in v0.2.1 — `wdm encode --fingerprint @INDEX=HEX` repeatable flag added to `bin/wdm/main.rs::cmd_encode`. New `parse_fingerprint_arg` + `parse_fingerprints_args` helpers validate hex format (8 chars, optional `0x` prefix), index format (`@N` or `N`), and that supplied indices cover `0..N` with no gaps + no duplicates. CLI prints a stderr privacy warning whenever the flag is used per BIP §"Fingerprints block" Privacy paragraph (recovery tools MUST warn). 3 new CLI integration tests in `tests/cli.rs` (happy path + index-gap rejection + short-hex rejection).
- **Tier:** v0.2-nice-to-have (closed)

### `vectors-generator-string-patch-version-churn` — vector file SHA churns on every patch bump because `generator` field embeds full version

- **Surfaced:** v0.2.1 release prep (2026-04-28); v0.2.json regen produced a different SHA only because `generator: "wdm-codec 0.2.0"` → `"wdm-codec 0.2.1"`, despite byte-identical wire format and corpus.
- **Status:** resolved in v0.2.1 — `pub const GENERATOR_FAMILY: &str = "wdm-codec <major>.<minor>"` added to `vectors.rs` via `concat!` of `CARGO_PKG_VERSION_MAJOR` / `_MINOR`. Both v1 and v2 builders use this. `gen_vectors --output` logs the full crate version to stderr for traceability. v0.2.json regen now produces SHA `b403073b8a925bdda37adb92daa8521d527476aa7937450bd27fcbe0efdfd072` — stable across the entire 0.2.x patch line. (v0.2.0 SHA `3c208300...` remains correct for the v0.2.0 tag; consumers pinning it experience a one-time migration at v0.2.1 then no further churn.)
- **Tier:** v0.2-nice-to-have (closed; was originally filed as v0.3 but applied during v0.2.1 prep per user direction)

### `phase-5-cli-wdm1-assertion-sweep` — sweep `"wdm1"` string literals in tests/cli.rs

- **Surfaced:** Phase 4 (identifier mass-rename) code-quality reviewer (Important #1)
- **Status:** resolved `12da91f` (Phase 5 wire-format string literal sweep — HRP `wdm`→`md`); zero `wdm1` string literals remain in `crates/md-codec/tests/cli.rs` (verified post-rename).
- **Tier:** v0.3-blocker (closed)

### `slip-0173-register-md-hrp` — file SLIP-0173 PR registering `md` HRP

- **Surfaced:** Pre-flight Gate 1 of the wdm→md rename (HRP collision vet)
- **Status:** resolved 2026-04-28 — PR filed at https://github.com/satoshilabs/slips/pull/2011. The requested action (FILE the PR) is complete; merge state is now tracked externally on SatoshiLabs review cadence and is no longer an MD-side deferral.
- **Tier:** external (closed; awaiting upstream merge tracked separately)

### `v0-5-spec-section-3-helper-snippet-missing-per-leaf-gate` — spec §3 decoder-helper snippet omits the leaf-subset validation call

- **Surfaced:** Phase 2 spec compliance reviewer (mid-execution, returned to controller; not persisted at the time)
- **Status:** resolved `6aef662` (Pass-1 housekeeping batch) — added `validate_tap_leaf_subset(&leaf, Some(index))?;` call to the §3 `decode_tap_subtree` helper sketch in `design/SPEC_v0_5_multi_leaf_taptree.md` so the spec matches the working implementation at decode.rs:802.
- **Tier:** v0.5-nice-to-have (closed)

### `v0-5-decode-rs-comment-stale-task-number-references` — code comments reference plan-task numbers that will rot

- **Surfaced:** Phase 2 code-quality reviewer (mid-execution, not persisted at the time)
- **Status:** resolved `6aef662` (Pass-1 housekeeping batch) — replaced "see Task 2.3" / "see Task 2.6+2.8" plan refs at `encode.rs:529` and `decode.rs:728` with stable function-name anchors. Note: ~25 other `Task X.Y` references remain in the same files, but they are test-section organizational headers (e.g., `// --- Wsh inner / Terminal leaf round-trips and rejections (Task 2.13) ---`), a different category than the "see Task X for context" cross-refs the reviewer flagged. Broader sweep deliberately deferred — not in original scope.
- **Tier:** v0.5-nice-to-have (closed)

### `v0-5-decode-rs-module-doc-version-prefix-relax` — module-level rustdoc keeps "v0.5" prefixes that will read awkwardly post-release

- **Surfaced:** Final cumulative reviewer (Phase 9) M4 — explicitly marked optional
- **Status:** resolved `6aef662` (Pass-1 housekeeping batch) — replaced four chronologically-tangled "v0.X scope:" paragraphs (v0.1, v0.2, v0.5, v0.4) in `crates/md-codec/src/bytecode/decode.rs` module rustdoc with a single version-agnostic description of accepted top-level descriptors and TapTree decoding. Same approach as the earlier v0.4→v0.5 stale-strings sweep.
- **Tier:** v0.5-nice-to-have (closed)

### `v0-5-tap-terminal-name-and-tag-to-bip388-name-parallel-tables` — consolidate parallel hand-maintained operator-name tables

- **Surfaced:** Phase 2 code-quality reviewer (mid-execution, returned to controller; not persisted to `design/agent-reports/` at the time)
- **Status:** resolved `aa318ea` (Pass-2 batch) — refactored `tap_terminal_name` to delegate to `tag_to_bip388_name` via a new `terminal_to_tag` (`Terminal → Option<Tag>`) adapter. `tag_to_bip388_name` is now `pub(crate)` and is the single source of truth for tap-context operator names; `tap_terminal_name` falls back to a literal `"sortedmulti_a"` for `Terminal::SortedMultiA` (no Tag counterpart exists). New regression test `tap_terminal_name_delegates_to_tag_to_bip388_name` enumerates 30 (Terminal, Tag) pairs and locks the byte-identical guarantee. Reviewed by feature-dev:code-reviewer subagent — DONE, no concerns; report at `design/agent-reports/pass-2-item-1-review-tap-terminal-name-refactor.md`.
- **Tier:** v0.5-nice-to-have (closed)

### `v0-5-t7-chunking-boundary-misnomer` — T7 fixture doesn't actually cross chunking boundary

- **Surfaced:** Phase 6 reviewer (commit `7d6e278`)
- **Status:** resolved `aa318ea` (Pass-2 batch) — lane (a) rename selected. Renamed `tr_multi_leaf_chunking_boundary_md_v0_5` → `tr_multi_leaf_right_spine_md_v0_5` in `crates/md-codec/src/vectors.rs` and regenerated `crates/md-codec/tests/vectors/v0.2.json` via `gen_vectors --output`. Also corrected the description's leaf count (claimed 7, actually 6). v0.2.json SHA pin in `tests/vectors_schema.rs` updated `4206cce1...e2ea9c230` → `39476f04...81a8de3eed`. T7 remains a useful 6-leaf right-spine asymmetric regression anchor distinct from T3-T5; chunking-boundary coverage is provided elsewhere in the corpus.
- **Tier:** v0.5-nice-to-have (closed)

### `cargo-toml-crates-io-metadata-fields` — add `keywords`, `categories`, `documentation`, `homepage` to crate manifest

- **Surfaced:** Phase 3 (Cargo rename) code-quality reviewer
- **Status:** resolved `aa318ea` (Pass-2 batch) — added `homepage = "https://github.com/bg002h/descriptor-mnemonic"`, `documentation = "https://docs.rs/md-codec"`, `keywords = ["bitcoin", "bip388", "wallet", "descriptor", "bech32"]`, and `categories = ["cryptography::cryptocurrencies", "encoding", "command-line-utilities"]` to `crates/md-codec/Cargo.toml`. Verified parsing via `cargo metadata --no-deps`. Note: `cargo publish` is still blocked separately by the `external-pr-1-hash-terminals` git-pin entry; this commit closes only the metadata-fields gap.
- **Tier:** v1+ (closed; was originally v1+ publish-prep but applied during Pass-2 cleanup)

### `v0-5-spec-plan-encode-tap-subtree-entry-depth-bug` — spec + plan say `target_depth=1` at outer entry; should be `0`

- **Surfaced:** Phase 4 implementer (commit `bca2804`); Phase 4 reviewer confirmed independently
- **Status:** resolved `75e22f2` (`chore(v0.5 m2): fix target_depth literal in spec + plan`, on the v0.5 feature branch; merged to main via `865f889`). Working code at `encode.rs:166` was already correct; the doc fix updated `design/SPEC_v0_5_multi_leaf_taptree.md` §4 and `design/IMPLEMENTATION_PLAN_v0_5_multi_leaf_taptree.md` Phase 4 Task 4.3 to match.
- **Tier:** v0.5-must-close-before-ship (closed)

### `v0-7-phase-1-integration-test-rebaseline` — rebaseline 17 integration-test failures using v0.5 byte literals

- **Surfaced:** v0.7.0 Phase 1 Track A rebaseline pass (the 27 enumerated unit tests). After fixing those, `cargo test -p md-codec --no-fail-fast` still has ~17 failures across `tests/cli.rs`, `tests/conformance.rs`, and `tests/vectors_*.rs` (e.g., `md_encode_path_bip48_nested_resolves_to_indicator_0x06`, `rejects_invalid_bytecode_unexpected_tag`, `taproot_key_path_only_round_trips`, `fingerprints_block_byte_layout_matches_bip_example`, `tap_leaf_subset_violation_carries_leaf_index`, `schema_2_contains_v0_4_corpus_additions`, etc.). Failures partition into the same v0.5→v0.6 byte-shift class as the unit tests: `Tag::SharedPath` 0x33→0x34, `Tag::Placeholder` 0x32→0x33, plus a few hand-crafted byte vectors and asserted error-kind payloads (`UnexpectedTag { expected: 0x33, .. }`).
- **Where:** `crates/md-codec/tests/cli.rs` (2 tests), `crates/md-codec/tests/conformance.rs` (~10 tests), `crates/md-codec/tests/vectors_*.rs` (~3 tests), `crates/md-codec/tests/build_test_vectors.rs`
- **What:** Apply the same symbolic-`Tag::Foo.as_byte()` rebaseline pattern used in the unit-test rebaseline (decode/encode/path commit) to the integration test files. Some tests may also need vectors-corpus regeneration (`schema_2_contains_v0_*_corpus_additions` and `build_test_vectors_has_expected_corpus_count`). Goal: `cargo test -p md-codec --no-fail-fast` reports 0 failures.
- **Why deferred:** The Phase 1 sub-task instruction explicitly enumerated exactly 27 unit tests in `bytecode::{decode,encode,path}::tests`; the integration-test failures fall outside that scope and were not flagged in the plan's failing-test inventory (plan §1.1.2 estimated ~38 across all modules but the actual count is higher). Folding them into a separate commit keeps the unit-test commit narrowly scoped per acceptance criterion #1 (`cargo test -p md-codec --lib` returns 0 failures).
- **Status:** resolved (this commit). All integration tests rebaselined to v0.6 byte codes with symbolic `Tag::Foo.as_byte()` refs where helpful. Three subset-violation tests (`rejects_subset_violation`, `taproot_rejects_out_of_subset_sha256`, `taproot_rejects_wrapper_alt_outside_subset`, plus `tap_leaf_subset_violation_*` in v0_5_type_wiring.rs) were rewritten to call the v0.6 opt-in `validate_tap_leaf_subset` API directly — `to_bytecode` is scope-agnostic post-v0.6-strip. One test (`tap_leaf_subset_violation_carries_leaf_index` in v0_5_taptree_roundtrip.rs) was removed: the leaf-index attribution it pinned is a Layer-3 concern md-signer-compat (Phase 4) will own. Two corpus-count tests in `vectors_schema.rs` updated for v0.6's regenerated 43-vector corpus and the deletions of `n_tap_leaf_subset`, `n_top_bare`, `n_sh_bare`. `cargo test --workspace` reports 0 failures.
- **Tier:** v0.7-blocker (closed)

### `decoded-string-data-memory-microopt` — drop `DecodedString.data`, replace with accessor backed by `data_with_checksum`

- **Surfaced:** Phase B bucket A reviewer (Opus 4.7) on commit `5f13812`
- **Status:** resolved `d79125d` (Pass-3 batch) — `pub data: Vec<u8>` field removed from `DecodedString`; replaced with `pub fn data(&self) -> &[u8]` returning a slice into the existing `data_with_checksum` field (`&data_with_checksum[..len - checksum_len]`, where `checksum_len = 13` for `BchCode::Regular` and `15` for `BchCode::Long`). Internal `decoded_strings` buffer in `decode.rs` restructured from `Vec<(Vec<u8>, BchCode)>` to `Vec<DecodedString>` to preserve the single allocation produced by the BCH layer. CHANGELOG `[Unreleased]` (planned 0.6.0) and MIGRATION `v0.5.x → v0.6.0` sections added. Reviewed by feature-dev:code-reviewer subagent — DONE_WITH_CONCERNS; the reviewer's Important finding (a `data_with_checksum`-substitution trap in the migration docs) was addressed inline before commit. Report at `design/agent-reports/pass-3-item-2-review-decoded-string-data-accessor.md`.
- **Tier:** v0.3 → 0.6.0 (closed; was originally filed as v0.3 breaking-window candidate but applied during Pass-3 cleanup for inclusion in the 0.6.0 breaking release)

### v0.10.0

### `md-per-at-N-path-tag-allocation` — allocate per-`@N` origin path tag in md1 bytecode

- **Surfaced:** 2026-04-29 mk1 v0.1 closure-design pass (Q-4). Originally tracked in DECISIONS.md / mk1 closure as the open question that punted the wire-format decision to this repo. Companion: `md-per-N-path-tag-allocation` in `bg002h/mnemonic-key` `design/FOLLOWUPS.md`.
- **Where:**
  - `crates/md-codec/src/bytecode/path/` — Tag-table allocation
  - `bip/bip-mnemonic-descriptor.mediawiki` §"Tag table" + §"Path declaration" — wire-format extension
  - `design/SPEC_v0_X_*.md` — for the version that lands the change
- **What:** BIP 388 wallet policies routinely use different origin paths per cosigner (e.g. `[fp1/48'/0'/0'/2']xpub_A` and `[fp2/48'/0'/0'/100']xpub_B` in the same multisig). md1 v0.x today carries one shared `Tag::SharedPath`; per-`@N` paths require a new tag in the unallocated 0x36+ range, or a backfill of the 0x24-0x32 range. The exact tag-byte allocation is the md1 wire-format question; mk1 has already declared the cross-format authority-precedence semantics on its side (mk1's `origin_path` is authoritative; md1's per-`@N` path is descriptive — see mk1 BIP §"Authority precedence"), so the only decision pending here is the byte allocation.
- **Why deferred:** Wire-format change in md1 (semver-breaking). Not yet scheduled for a specific md-codec version; happens whenever per-`@N` paths become a planned md release feature.
- **Coordination:** When this lands, the mk1 BIP §"Authority precedence" subsection is unchanged (semantics already capture the contract). The mk1 side needs no wire-format change; md1's BIP gains the tag-table entry and a §"Per-`@N` path declaration" subsection.
- **Status:** resolved md-codec-v0.10.0. Allocated `Tag::OriginPaths = 0x36` (new, unallocated 0x36+ range; not a 0x24-0x32 backfill) carrying a dense per-`@N` path block. Reclaimed header bit 3 (was reserved-must-be-zero in v0.x ≤ 0.9) as the OriginPaths-present flag. `MAX_PATH_COMPONENTS = 10` enforced uniformly on both `Tag::SharedPath` and `Tag::OriginPaths`. Encoder auto-detects divergent-path policies and emits `OriginPaths` when needed, falling back to `SharedPath` otherwise; new `decoded_origin_paths` field on `WalletPolicy` preserves round-trip byte-stability. New `PolicyId::fingerprint() → [u8; 4]` short-identifier API. BIP gains §"Per-`@N` path declaration" + §"PolicyId types" teaching subsection + §"Authority precedence with MK" cross-reference. Wire-format break: v0.x ≤ 0.9 decoders reject v0.10 OriginPaths-using encodings via `Error::ReservedBitsSet` (intended forward-compat behavior); shared-path encodings remain byte-identical to v0.9 modulo family-token roll. Companion `md-per-N-path-tag-allocation` in mk1 closes in lockstep (mk1 BIP §"Authority precedence" semantics unchanged; mk1 side needs no wire-format change).
- **Tier:** v0.10 (closed)

### v0.12.0+ (wire-format reset)

### `to-bytecode-multipath-shared-at-n-set-key-info-mismatch` — `to_bytecode` fails for multipath-shared `@N` policies

- **Surfaced:** v0.10.1 implementation 2026-04-29. Surfaced while writing the Tier 2 multipath-shared `@N` test (`tier_2_multipath_shared_at_n_collapses_to_single_path`): the Tier 2 walk itself works correctly (collapses 2 AST positions for `@0` into a single output slot), but `WalletPolicy::to_bytecode` fails with `PolicyScopeViolation("Invalid key information for WalletPolicy template")` because its dummy-key materialization step calls `set_key_info(&dummy_keys(count))` where `count == key_count()` (distinct placeholders) — but the fork's `set_key_info` requires `keys.len() == template.iter_pk().count()` (AST positions). For multipath-shared `@N` (e.g., `sh(multi(1,@0/<0;1>/*,@0/<2;3>/*))`), AST positions > distinct placeholders, so the count mismatch errors out.
- **Where (as filed):** `crates/md-codec/src/policy.rs` — `to_bytecode`, the `dummies = dummy_keys(count)` / `inner_clone.set_key_info(&dummies)` block (~line 415-420). Both the file and the function were deleted in md-codec v0.12.0 commit `5350f8a`.
- **Status:** `wont-fix 2026-05-09` — substrate deleted in md-codec v0.12.0 commit `5350f8a` as part of the v0.11 from-scratch wire-format redesign (verified: no `crates/md-codec/src/policy.rs`, no `fn to_bytecode` anywhere in `crates/`). The v0.11+ wire format structurally constrains `@N` to one `UseSitePath` per placeholder (`crates/md-codec/src/use_site_path.rs`: shared default + per-`@N` override list `Vec<(u8, UseSitePath)>` at the TLV layer). Supporting divergent subpaths on the same `@N` would require either a per-AST-position override list (wire-format-additive break) or treating the divergent-subpath case as a separate `@M` allocation. The shape is now rejected cleanly at the walker (`crates/md-cli/src/parse/template.rs:175-185` consistency check returning `CliError::TemplateParse("@{i} appears with inconsistent path/multipath/hardening")`); failure mode improved from confusing `PolicyScopeViolation` (v0.10.x) to clean `TemplateParse` (v0.11+). No documented signer (Coldcard, Ledger, Sparrow, BlueWallet) admits `@N` reuse with divergent subpaths; BIP 388 itself doesn't use the shape in any example. Recorded as supported behavior: rejection at walker.
- **Tier:** v0.10.2 or v0.11 → wont-fix

### `tier-2-gate-revisit-when-public-set-key-info-lands` — revisit Tier 2 gate if public key-info mutation API is added

- **Surfaced:** v0.10.1 review 2026-04-29 (review report: `design/agent-reports/v0-10-1-tier-2-kiv-walk-review.md`, Finding 3 / §5).
- **Where (as filed):** `crates/md-codec/src/policy.rs` — the gate at the start of Tier 2 in `placeholder_paths_in_index_order` (~line 513): `if self.decoded_shared_path.is_none() { ... }`. The file, the function, the `WalletPolicy` type, and the `decoded_shared_path` field were all deleted in md-codec v0.12.0 commit `5350f8a`.
- **What (as filed):** the v0.10.1 Tier 2 gate used `decoded_shared_path == Some` as a proxy for "`key_info` is dummy-populated by `from_bytecode` and must not be Tier-2-walked." Airtight while the only path to populate `decoded_shared_path` was through `from_bytecode` (which always installed dummies). The concern: a future public `WalletPolicy::set_key_info(&mut self, ...)` API would let callers replace dummies with real keys post-decode, leaving `decoded_shared_path = Some` AND non-dummy `key_info` simultaneously — at which point the gate would silently skip Tier 2 and re-emit the original on-wire shared path instead of the new real-key paths.
- **Status:** `wont-fix 2026-05-09` — substrate deleted in md-codec v0.12.0 commit `5350f8a` as part of the v0.11 from-scratch wire-format redesign (verified: `grep -rn "placeholder_paths_in_index_order\|decoded_shared_path\|from_bytecode\|WalletPolicy\b" crates/md-codec/src/` returns no output). The proxy gate cannot exist because the gate's substrate doesn't. v0.11+ structures use-site paths via `UseSitePath` (`crates/md-codec/src/use_site_path.rs`) computed directly from the walker — no tiered KIV walk, no proxy gate, no surface for the silent-correctness-bug class this entry guarded against. If md-codec ever exposes public mutation on the new `UseSitePath` substrate, the equivalent concern would re-arise on that substrate, but it would be a fresh design point — the original entry's specific gate-replacement guidance (e.g., explicit `key_info_is_dummy: bool` flag) targets a substrate that no longer exists.
- **Tier:** vNext-API-expansion → wont-fix

### v0.19.0+ (decode-side hardening + polish)

### `tap-tree-depth-cap-hardening` — decode-side recursion depth cap for Tag::TapTree (and other recursive tags)

- **Surfaced:** 2026-05-09, v0.19 pre-design audit (Concern A) and architect review.
- **Where:** `crates/md-codec/src/tree.rs::read_node`. The match arms for `Tag::TapTree`, `Tag::Sh`, `Tag::Wsh`, `Tag::AndV`, and other recursive tags called `read_node` recursively without a depth bound. A wire payload nesting any of these tags arbitrarily deep would blow the Rust stack via mutual recursion.
- **What shipped:** `MAX_DECODE_DEPTH = 128` constant; new internal `read_node_with_depth(r, key_index_width, depth)` helper guards at function entry and recurses with `depth + 1` at the six recursion sites. Public `read_node(r, key_index_width)` API unchanged for callers (threads `depth = 0` internally). New `Error::DecodeRecursionDepthExceeded { depth: u8, max: u8 }` variant. Three tests in `tree.rs::tests`: TapTree at depth 128 fires, AndV chain at depth 128 fires (tag-agnostic), TapTree at depth 127 round-trips. Encode-side `write_node` intentionally not capped (bounded by API contract, not depth check).
- **Status:** resolved md-codec-v0.19.0 (commit `1af1e06`).
- **Tier:** v0.20 (closed)

### `v0.18-render-wrapper-chain-empty-prefix-defensibility` — guard render_wrapper_chain against non-wrapper entry

- **Surfaced:** 2026-05-09, v0.18 Phase 7 whole-PR architect review.
- **Where:** `crates/md-cli/src/format/text.rs::render_wrapper_chain`.
- **What shipped:** Doc-comment tightening (commit `b215d25`). The function's reachability invariant — single dispatch site at `render_node`, single permitted-tag set, debug_assert as the contract enforcer — is now explicit in the doc-comment. Structural restructure (peel the first letter unconditionally with bounds-check) declined per YAGNI; debug_assert covers tests/debug builds and the dispatch site is the actual contract enforcer. No live bug; defensibility hardening only.
- **Status:** resolved md-cli-v0.4.1 (commit `b215d25` — doc-comment tightening sufficient; structural restructure declined per YAGNI).
- **Tier:** v0.20 (closed)

### `v0.18-phase-4a-build-multi-node-k-bounds-parity` — apply same k-bounds guard to build_multi_node

- **Surfaced:** 2026-05-09, v0.18 Phase 4a per-phase code-reviewer round (Item A walker arms; reviewer I1 finding while reviewing the new Thresh arm).
- **Where:** `crates/md-cli/src/parse/template.rs::build_multi_node`.
- **What shipped:** `if !(1..=32).contains(&k)` guard at function entry returning `CliError::TemplateParse("multi/sortedmulti/multi_a threshold k=N out of range 1..=32")`, mirroring the v0.18 Phase 4a Thresh walker arm. Two unit tests pin k=0 and k=33 rejection. md-codec's `tree.rs::write_node` already returned `ThresholdOutOfRange` for the same range, so this was UX polish at the walker layer, not a corruption fix.
- **Status:** resolved md-cli-v0.4.1 (commit `ac1ff45`).
- **Tier:** v0.20 (closed)

### `v0.18-phase-1-low-2-cli-path-non-from-policy-test-gate` — non-feature-gated `--path` test for raw template input

- **Surfaced:** 2026-05-09, v0.18 Phase 1 per-phase code-reviewer round (Item J `--path` fix; reviewer L2 finding).
- **Where:** `crates/md-cli/tests/cmd_encode.rs`.
- **What shipped:** `encode_with_explicit_path_raw_template_differs_from_baseline` test — no `#[cfg(feature = ...)]` gate, exercises `md encode "wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*))" --path "84'/0'/0'"` against a raw-template input and asserts the phrase differs from the no-path baseline. Provides unconditional CI coverage of the `--path` override site, complementing the existing `#[cfg(feature = "cli-compiler")]` Phase 1 `--from-policy + --path` tests.
- **Status:** resolved md-cli-v0.4.1 (commit `89b5ec2`).
- **Tier:** v0.20 (closed)

### v0.4.2+ (renderer fixes)

### `rawpkh-renderer-pk_h-incorrect` — `Tag::RawPkH` rendering emits `pk_h(<hex>)` instead of a parser-accepted form

- **Surfaced:** 2026-05-10, v0.4.2 architect review.
- **Where (as filed):** `crates/md-cli/src/format/text.rs:186` (Tag::RawPkH render arm) emitted `pk_h(<hex>)`. The v0.4.2 architect's claim that the canonical form was `raw_pkh(<hex>)` was corrected by a Phase-1 Explore investigation in v0.4.3 planning: miniscript-rs's actual canonical Display is `expr_raw_pk_h(<hex>)` for bare `Terminal::RawPkH` (type K, internal artifact) and `expr_raw_pkh(<hex>)` for `Terminal::Check(Terminal::RawPkH)` (type B, the only form the parser accepts).
- **What shipped:** v0.4.3 changes the bare arm to emit `expr_raw_pkh(<hex>)` (the parser-accepted checked form), matching the v0.4.2 PkH pattern (bare wire tag → spec-level type-B sugar, not internal-K Display). Absorbs the would-be `Check(RawPkH)` shorthand-collapse case at the bare arm. Doc-comment expanded to document the Display-vs-parser asymmetry. Unit test `format::text::tests::render_bare_rawpkh_emits_expr_raw_pkh` constructs a Tag::RawPkH Node directly and pins the rendering invariant via private `render_node` (the walker has no Terminal::RawPkH arm so `parse_template` can't reach this path).
- **Status:** resolved md-cli-v0.4.3.
- **Tier:** v0.4.3 (closed; pre-existing renderer asymmetry similar to the v0.4.2 PkH fix)

### External (closed by upstream)

### `external-pr-2-template-accessor` — rust-bitcoin/rust-miniscript PR #936

- **Surfaced:** v0.10 follow-up 2026-04-29; originally as `apoelstra/rust-miniscript#2`; re-routed to true upstream as `rust-bitcoin/rust-miniscript#936` on 2026-04-29.
- **Where (as filed):** https://github.com/rust-bitcoin/rust-miniscript/pull/936. Proposed adding `WalletPolicy::template() -> &Descriptor<KeyExpression>` and `WalletPolicy::key_info() -> &[DescriptorPublicKey]` accessors so external consumers (specifically md-codec's per-`@N` divergent-path encoder) could walk a policy in placeholder-index order without consuming it via `into_descriptor()`. Motivating case: multipath-shared `@N` placeholders (e.g. `sh(multi(1,@0/**,@0/<2;3>/*))`) where `into_descriptor()` erases placeholder identity.
- **Status:** `wont-fix 2026-05-10 — closed-not-merged 2026-05-06 by mutual agreement after the underlying use case was solved differently`. Per upstream PR thread: rust-bitcoin/rust-miniscript#932 (`wallet_policy: fix set_key_info silently dropping keys for repeated placeholders`) merged 2026-05-02 fixed the `set_key_info` bug that was the concrete motivation for the proposed accessors. Brian agreed closing was wisest "until a genuine use case arises from a real programmer, as their needs may hint at a better form or way of accomplishing the same goal." Reviewer (trevarj) and maintainer (apoelstra) concurred. Companion entry retired at the same time. The originally-paired `v010-p3-tier-2-kiv-walk-deferred` followup that this would have unblocked is also closed in the v0.11 wire-format reset (the Tier 2 KIV walk substrate no longer exists). Workspace `[patch.crates-io]` block can drop the `md-codec-local-stack` PR-2 commit; the redirect for `external-pr-1-hash-terminals` (#935, still open) remains.
- **Tier:** external → wont-fix

### v0.4.4+ (BIP-text refresh)

### `bip-tag-table-5bit-vs-8bit-drift` — BIP tag table lists 8-bit byte-aligned codes, implementation uses 5-bit primary tags

- **Surfaced:** 2026-05-09, post-v0.19 BIP-alignment audit (commit `7902127` added a NUMS-sentinel cross-reference and surfaced this related drift).
- **Where (as filed):** `bip/bip-mnemonic-descriptor.mediawiki` lines 471-481 (tag table) listed 8-bit byte-aligned codes; `crates/md-codec/src/tag.rs:95-131` was the authoritative 5-bit primary tag space + 5-bit extension subspace.
- **What shipped:** v0.4.4 cycle (PR pending; commits `fcdcd38` + `0400346` + `1c331a3` + the FOLLOWUPS-bookkeeping commit). Approach C from the cycle's brainstorm: full tag-table rewrite (namespace reorganization — FALSE/TRUE moved primary→ext, Pkh moved 0x02→0x04, every operator freshly assigned per `tag.rs`); pre-v0.11 metadata-namespace rows (Placeholder/SharedPath/Fingerprints/OriginPaths at `0x33-0x36`) dropped from the table with a footnote pointing to `origin_path.rs` + `tlv.rs`; scattered operator-tag prose updated; sh-wrapper restriction matrix updated (wpkh 0x04→0x00, wsh 0x05→0x02, sh stays 0x03 with a "5-bit primary codes" caption); NUMS-sentinel cross-reference simplified; TapTree history extended through v0.11; byte-layout examples and bytecode-header / path-decl prose sections labeled-as-historical with editorial notes pointing to the deferred-followup `bip-pre-v0-11-sections-bitstream-rewrite` for the v0.11-native rewrite. Architect r1 + r2 convergence at 0C/0I before execution; whole-PR architect review post-execution.
- **Status:** resolved 2026-05-10 (v0.4.4 BIP-text refresh).
- **Tier:** v0.4.4 (closed)

### v0.4.5+ (BIP bitstream-native rewrite)

### `bip-pre-v0-11-sections-bitstream-rewrite` — pre-v0.11 sections in BIP draft need v0.11 bitstream-native rewrite

- **Surfaced:** 2026-05-10, deferred from the v0.4.4 BIP-text refresh cycle (which labeled the pre-v0.11 sections as historical pending a dedicated bitstream-native rewrite cycle).
- **What shipped:** v0.4.5 cycle (this commit). User direction "Fill out any empty sections of the bip and make sure BIP reflects implementation. Work autonomously with iterative agent review and merge when done." Phase 0 spike captured the v0.11+ bit layouts from `crates/md-codec/src/{header,origin_path,use_site_path,tlv,tree,chunk,varint,identity}.rs` and verified six representative templates by hand (report at `design/agent-reports/spike-v0_4_5-bip-bitstream-rewrite.md`). Phase 1 rewrote `====General structure====`, `====Bytecode header====`, `====Origin path declaration====` (with `=====origin-path-encoding=====` and `=====component=====`), and added a new `====Use-site path declaration====` section. Phase 2 wrote the `=====Bit-layout example=====` (wsh-multi 2-of-2 with and without `Fingerprints` TLV — 92 bits and 176 bits, full per-bit-field walkthrough) and `=====Bit-layout examples=====` (4 representative taproot shapes — 59 / 73 / 106 / 85 bits each, sourced from `md encode`). Phase 3 audited and rewrote: `====Header==== / ====Payload==== / ====Length envelope====` (encoding-layer; replaced 2-char/8-char header model with bit-packed 5-bit / 37-bit headers); `====Tree operators / =====Operator children layout===== / =====Key references=====` (replaced `0x33` placeholder framing with inline `key_index` bit-fields); replaced `====Fingerprints block (optional)====` with `====TLV section====` covering tag allocations 0x00-0x03 + end-of-section rollback-as-padding; replaced `====LEB128 encoding====` with `====LP4-ext varint====`; rewrote `===Chunking===` with the 37-bit chunk header, removed the retired 4-byte cross-chunk hash, and updated `====Reassembly====` to reference the chunk-set-identifier integrity check. Phase 4 dispatched whole-PR architect review; r1 found 1 important math error (path-component bit-count 12→11 for `48'`), 1 important wire-format-claim error (the cross-spec/cross-source "bit 3 dispatches chunked" prose was incorrect — chunk header packs the chunked flag at numeric bit 1 of the first 5-bit symbol, not bit 3), and 1 low (awkward self-correcting summary). All three folded; the bit-3 prose was rewritten to describe role-based dispatch with the appropriate fail-fast rejections (`ReservedHeaderBitSet` / `ChunkHeaderChunkedFlagMissing`).
- **Source-comment + SPEC followup filed and resolved same day.** The bit-3 dispatch error was also present in `crates/md-codec/src/header.rs:4` module doc-comment, `crates/md-codec/src/error.rs:195-196`, and `design/SPEC_v0_11_wire_format.md:113` / §13.2 / §11.3. See `bit-3-dispatch-prose-fix-cross-spec` below.
- **Status:** resolved 2026-05-10 (v0.4.5 BIP bitstream-native rewrite).
- **Tier:** v0.4.5 (closed)

### `bit-3-dispatch-prose-fix-cross-spec` — "bit 3 dispatches chunked-vs-single" claim is wrong in source comments + SPEC

- **Surfaced:** 2026-05-10, v0.4.5 BIP bitstream-native rewrite cycle (whole-PR architect review). Architect read `header.rs`, `chunk.rs`, and the v0.11 SPEC and showed that the chunk header packs the chunked flag at numeric bit 1 of the first 5-bit symbol (chunk header writes [version:3][chunked:1][reserved:1] in stream order; as a 5-bit symbol value with bit 4 = MSB, the chunked flag lands at bit 1, not bit 3). The "bit 3 dispatches chunked-vs-single" claim is therefore wrong in the cross-spec sites that share the language.
- **What shipped:** v0.4.5+ patch (this commit). Updated five sites: `crates/md-codec/src/header.rs:4` module doc (dropped the wrong "chunk header reuses this slot" cross-reference; added a note about role-based dispatch); `crates/md-codec/src/error.rs:195-197` doc + Display message for `Error::ChunkHeaderChunkedFlagMissing` (dropped the "(bit 3 must be 1)" specifier; replaced with a §9.3-grounded description); `design/SPEC_v0_11_wire_format.md:113` §3.3 dispatch note (replaced the bit-3 dispatch claim with role-based dispatch + accurate first-symbol layouts for both modes); `design/SPEC_v0_11_wire_format.md:689` §9.3 reserved-bit comment (rewrote the misleading "matches D9 bit 3 reservation" cross-reference); `design/SPEC_v0_11_wire_format.md:868-885` §13.2 decoder pseudocode + dispatch rationale (replaced bit-3 examination with role-based dispatch and corrected rationale paragraph). The implementation itself was always correct — dispatch is role-based via the API caller (`decode` for single-string, `reassemble` for chunked) — so this fix is doc-only with no runtime impact and no version bump. `cargo test --workspace --all-features` clean (zero failures); `cargo clippy --all-features --all-targets -- -D warnings` clean; `cargo doc --workspace --all-features --no-deps` clean.
- **Status:** resolved 2026-05-10 (v0.4.5+ source-comment + SPEC fix).
- **Tier:** v0.4.5+ (closed)

### v0.4.5+ (FOLLOWUPS bookkeeping)

### `wdm-symbol-rename-md` — rename WDM_REGULAR_CONST / WDM_LONG_CONST to MD_REGULAR_CONST / MD_LONG_CONST

- **Surfaced:** v1.0 wire-format brainstorm 2026-04-29.
- **What shipped (retroactive close-out, 2026-05-10).** Substantive rename work was already done before the followup was filed: commit `fba767c` (2026-04-27, "Phase 4c — constant renames WDM_\*_CONST → MD_\*_CONST") renamed `WDM_REGULAR_CONST` → `MD_REGULAR_CONST` and `WDM_LONG_CONST` → `MD_LONG_CONST` in `crates/md-codec/src/encoding.rs` two days before this followup was filed. The followup was never closed at the time. Plus, commit `5350f8a` (md-codec v0.12.0, "strip v0.x, flatten v11") consolidated the BCH plumbing into `crates/md-codec/src/bch.rs` and deleted long-code support entirely along with the v0.x format — so `MD_LONG_CONST` no longer exists, not as a rename but as a deletion when its use-case was retired. The followup's stale `Where:` line pointed at `crates/md-codec/src/encoding.rs:171, 218, 860, 864`; that file was deleted in v0.12.0. Current state: `MD_REGULAR_CONST` lives at `crates/md-codec/src/bch.rs:17, 61, 76` with value `0x0815c07747a3392e7` (NUMS preimage `SHA-256("shibbolethnums")` unchanged). Verified by `grep -rnE '\bWDM_REGULAR_CONST|\bWDM_LONG_CONST' crates/ bip/ design/SPEC_*.md` returning zero matches. The BIP §"Why new target constants?" uses spec-domain abstract names (`T_REGULAR` / `T_LONG`) — it never used `WDM_*` symbol-domain names, so nothing to rename there. The remaining `wdm` mentions in `MIGRATION.md`, `CHANGELOG.md`, `README.md`, and `bip/bip-mnemonic-descriptor.mediawiki` L974/L1004 are intentional historical pointers (rename-migration guide for users, changelog history, "renamed at v0.3.0" historical asides) and are correctly preserved. Cycle was a plan-mode brainstorm that surfaced "already done" — no code/SPEC/BIP/version changes; FOLLOWUPS bookkeeping only.
- **Status:** resolved 2026-05-10 (retroactive close-out; substantive work shipped 2026-04-27 `fba767c` + v0.12.0 `5350f8a`).
- **Tier:** v1.0 → closed retroactively

### `check-pkh-shorthand-collapse-unit-test-coverage` — no dedicated unit test pins `Check(PkH)` shorthand-collapse rendering

- **Surfaced:** 2026-05-10, v0.4.2 architect review (Low finding).
- **What shipped (2026-05-10).** Three-followup bundled mini-cycle. Phase 1 spike empirically resolved the core uncertainty the followup raised ("`pkh(K)` parses to `Terminal::PkH(K)` directly, not `Terminal::Check(Terminal::PkH(K))`"). Result: in segwitv0 (wsh) context, miniscript-rs's wallet-policy parser DOES produce `Terminal::Check(Terminal::PkH(K))` for `wsh(pkh(K))`, and the walker (`crates/md-cli/src/parse/template.rs::walk_miniscript_node` lines 614, 633-636) emits the `Tag::Check` wrapping `Tag::PkH` wire shape. Empirical verification: `md encode 'wsh(pkh(@0/<0;1>/*))' --path "84'/0'/0'"` produces a 68-bit payload whose tree portion is 16 bits = 5 (wsh) + 5 (Check) + 5 (PkH) + 1 (key_index), exactly the `Check(PkH)` shape, not the 11 bits a bare `PkH` would produce. Phase 2 added a dedicated `#[test] wsh_pkh_shorthand_collapse_round_trips` in `crates/md-cli/tests/template_roundtrip.rs` that exercises the bare `wsh(pkh(K))` shape — encode, decode, re-encode, with a re-encode-equality assertion that pins the shorthand-collapse arm in `format/text.rs::render_wrapper_chain` (gate `prefix.ends_with('c') && matches!(current.tag, Tag::PkK | Tag::PkH)`). The companion `inheritance_andor_or_i_pkh` case in `reencode_round_trip_curated_shapes` exercises the same arm under `or_i` siblings; the new test pins the minimal bare shape so future regressions surface specifically here. `cargo test --workspace --all-features` clean (full suite + new test). Doc-comment on the new test cites the surface invariants and the v0.4.2 origin.
- **Status:** resolved 2026-05-10 (v0.4.5+ bundled mini-cycle).
- **Tier:** v0.4.5+ (closed)

---

## Convention notes for future agents

If you are an implementer or reviewer subagent dispatched on a task and you identify **minor items** (Important or Minor severity per the standard review rubric) that you are NOT fixing in your own commit, append an entry to this file in the same commit. Use a `<short-id>` like `<phase>-<keyword>` (e.g., `6c-corpus-fixture-helper`, `8a-vectors-schema-comment`).

If you are running in a **parallel batch** with sibling agents, do NOT write to this file directly — return your follow-up items in your final report and the controller will append them. Two parallel agents writing here cause merge conflicts.

If you are **closing** an item, edit its entry from `Status: open` → `Status: resolved <COMMIT>` and move the entry to the "Resolved items" section. Don't delete entries.

### `mnemonic-gui-schema-mirror` — companion to `bg002h/mnemonic-gui` schema gate

- **Companion:** `bg002h/mnemonic-gui` `FOLLOWUPS.md` entry `mnemonic-gui-schema-mirror`; CI gate at `.github/workflows/schema-mirror.yml`.
- **Where:** This CLI's clap-derive `Args` blocks for every subcommand the GUI surfaces (v0.1: `md inspect`; v0.2+: encode/decode/verify/policy/id/roots/test-vectors).
- **What:** The `mnemonic-gui` GUI mirrors this CLI's clap-derive flag surface at pinned tag `descriptor-mnemonic-md-cli-v0.4.3`. Any flag add / remove / rename / `conflicts_with` / `required_unless_present_any` change in this repo's CLI surface must land in lockstep with a companion `mnemonic-gui` PR that bumps the schema + the `pinned-upstream.toml` tag for this CLI. The `mnemonic-gui` CI gate runs `cargo install --locked --git <this-repo> --tag <pin>` + `cargo test --test schema_mirror`, so drift surfaces as a CI failure.
- **Status:** `open` (mirror-invariant; tracking only — every flag-surface PR carries this lockstep work).
- **Tier:** `v1 / mirror-invariant`

---

### `stable-rust-1-95-toolchain-fmt-clippy-drift` — origin/main pre-existing CI-red under stable rust 1.95.0

- **Surfaced:** 2026-05-29, during the md-codec test-hardening cycle (Theme 1 execution). A stable-toolchain advance to rust 1.95.0 (rustfmt 1.9.0-stable, 2026-04-14) introduced new rustfmt wrapping rules + clippy lints that origin/main predates, so `cargo fmt --all --check` (`ci.yml:57`) AND `cargo clippy --workspace --all-targets -- -D warnings` (`ci.yml:47`) both fail on a *clean* origin/main — independent of any cycle change. This is the descriptor-mnemonic analog of the mk-codec cycle's `rustfmt-drift-fn-signature-collapse-3-files`.
- **What shipped (2026-05-29).** A `chore` commit on `md-codec-test-hardening` brings the tree into stable-1.95.0 compliance: `cargo +stable fmt --all` (5 files: md-cli `repair.rs`/`cli_repair.rs`, md-codec `chunk.rs`/`bch_decode.rs`/`parity_smoke.rs`) + 4 clippy fixes — `manual_div_ceil` → `.div_ceil()` (`codex32.rs:24`); `filter(..).last()` → `.rfind(..)` (`parity_smoke.rs:74`); `doc_overindented_list_items` (`repair.rs:19` doc continuation); `dead_code` `#[allow]` on the unwired `JsonHeader`/`JsonChunkHeader` mirror structs (`format/json.rs`, added v0.31.0). All mechanical / no behavior change; full md-codec + md-cli suites stay green.
- **Status:** resolved 2026-05-29 on the `md-codec-test-hardening` branch (lands on main with that branch's merge). NOTE: master/main remains latently CI-red under stable 1.95.0 until this branch merges.
- **Tier:** repo-hygiene (toolchain-advance drift).

### `output-type-stderr-advisory-sibling-sweep-mk-md` — add the output-class stderr advisory to this CLI (constellation cycle B, Phase 2)

- **Surfaced:** 2026-05-31, mnemonic-toolkit cycle B Phase 1 ship (mnemonic + ms shipped the always-emit 3-class stderr advisory).
- **What:** Add the always-emit one-line stderr classification of stdout's security nature — byte-identical wording to `mnemonic-toolkit/crates/mnemonic-toolkit/src/secret_advisory.rs` (`warning: stdout carries private key material (can spend) …` / `note: stdout is watch-only …` / `note: stdout is a keyless descriptor template (no keys)`) — to every output-producing subcommand; inert subcommands emit nothing. mk → watch-only (decode/derive/address/inspect). md → template (decode/encode — md1 is the keyless template, the class's first real exercise) + watch-only (address). Cross-repo byte-parity test.
- **Why deferred:** non-secret outputs; benign interim silence (over-caution, no fund-loss path) vs the secret-bearing mnemonic/ms surfaces shipped in Phase 1.
- **Status:** Resolved by the output-class-advisory Phase 2 cycle — mk-cli **v0.6.1** + md-cli **v0.6.2** + toolkit **v0.38.3** add the always-emit 1-line stderr output-class advisory (mk→watch-only; md→template, plus watch-only for `md address`); completes the constellation-wide 'no advisory line ⟺ inert stdout' invariant. Per-phase reviews persisted in mnemonic-toolkit `design/agent-reports/output-type-advisory-phase2-*`.
- **Tier:** `next-cycle`
- **Companion:** `mnemonic-toolkit` FOLLOWUP `output-type-stderr-advisory-sibling-sweep-mk-md` + `output-type-stderr-advisory` (Phase 1).

### `md-cli-canonical-policy-compiler-home` — bless `md-cli` as the constellation's concrete-policy compiler + document the optimize-and-engrave workflow

- **Surfaced:** 2026-06-08, mnemonic-toolkit descriptor-builder brainstorm — architect-decided constellation placement of the concrete-policy → miniscript compiler.
- **Where:** `crates/md-cli/src/compile.rs::compile_policy_to_template` (uses `miniscript::policy::concrete::Policy::compile::<Segwitv0>()` / `compile_tr()`; behind `Cargo.toml` `cli-compiler = ["miniscript/compiler"]`); CLI surface `crates/md-cli/src/main.rs` (`Compile` subcommand + `encode --from-policy`). Manual under `docs/manual/src/40-cli-reference/` (md chapter).
- **What:** `md` ALREADY owns concrete-policy compilation: `md encode --from-policy '<expr>' --context segwitv0|tap [--key @i=<xpub>]` does **policy → optimal miniscript (`compile`/`compile_tr`) → engraved md1** in one command; `md compile` does the policy→template step alone. **Decision: this is the constellation's canonical home for the optimizer** — NOT `md-codec` the lib (its `policy_compiler.rs`/`policy_to_bytecode` was deliberately stripped at v0.12.0 `5350f8a` to keep the codec pure) and NOT the `mnemonic` toolkit (which keeps `miniscript/compiler` OFF to pin canonical forms + minimize the funds crate's linked surface). The gap is **discoverability/docs, not capability**: (1) add a worked "optimize a spending policy and engrave it as md1" recipe to the md manual; (2) cross-reference the `md` → toolkit hand-off (`md` emits `wsh(M)`/single-leaf `tr` → toolkit `compare-cost --descriptor` for the cost review + the v0.19.0 `--descriptor` `bundle`/`export-wallet` ingest for the engraved backup); (3) note the one seam — `md compile` emits `@N` *abstract* templates, so the cost-preview leg uses `md encode --from-policy --key` (concrete) or toolkit `compare-cost --miniscript` (abstract). Optimizing an *existing* miniscript string is lossy (`lift`) and out of scope; "optimize" = compile-from-policy.
- **Why deferred:** docs/surfacing only — the capability ships. No code unless a future toolkit cycle adds a shell-out delegation (`mnemonic` → `md`), which stays a toolkit-side decision.
- **Status:** open (docs).
- **Tier:** `docs`
- **Companion:** `mnemonic-toolkit` `design/FOLLOWUPS.md::miniscript-compiler-optimize-policy` (re-scoped to "surface md's compiler") + `descriptor-builder-engine` (its deferred optimizer points here).

### `md-codec-sortedmulti-a-to-miniscript-rendering-gap` — `to_miniscript` cannot render `SortedMultiA` (md-codec pins crates.io miniscript 13.0.0, which lacks the fragment)

- **Surfaced:** 2026-06-08, toolkit Cycle A (`toolkit-trmultia-nums-internal-key`). Companion mirror filed 2026-06-09 (the toolkit-side primary is `mnemonic-toolkit/design/FOLLOWUPS.md::md-codec-sortedmulti-a-to-miniscript-rendering-gap`).
- **UPDATE 2026-11-03 (md `c8bb97a5`; recon `cycle-prep-recon-miniscript-13-2`):** RESOLVED for the tap-leaf root. Everything under **Where**, **What** and **NOTE** below is the 2026-06-09 filing, kept as history and no longer true as written: since the ff4732e pin (2026-08-20, `5b4d20ad`) `to_miniscript.rs:689-699` converts a tap-leaf-root `Tag::SortedMultiA` to `Terminal::SortedMultiA` (upstream #910); option (a) shipped there, and option (b) was not needed. The `Err` arm that remains (`to_miniscript.rs:869-889`) is the deliberate BIP-386/387 refusal for every other position (`sortedmulti_a` is not a sub-expression), not a gap. The `Cargo.toml` requirement text still reads `13.0.0` but resolves to git `ff4732e5` through `[patch.crates-io]`.
- **Where:** `crates/md-codec/src/to_miniscript.rs:407-411` — `(Tag::SortedMultiA, Body::MultiKeys {..})` unconditionally `Err("…rust-miniscript v13 has no Terminal::SortedMultiA fragment")`. (`Tag::MultiA` at `:394-398` DOES render.) md-codec's `Cargo.toml` pins `miniscript = 13.0.0` (crates.io). NOTE: this is a md-codec **pin + missing-arm** gap, not a true upstream gap — rust-miniscript git rev `95fdd1c` HAS `Terminal::SortedMultiA` (the toolkit uses that rev and renders `tr(sortedmulti_a)` fine via its own `build_descriptor_string`).
- **What:** a wallet-policy md1 whose tree is `Tr{…, SortedMultiA}` cannot be lowered to a `miniscript::Descriptor` by md-codec — so any consumer using `to_miniscript_descriptor`/`derive_address` on it errors. Options: (a) bump md-codec's miniscript pin to a rev with `SortedMultiA` + add the `to_miniscript.rs` arm; (b) lower `sortedmulti_a` → sorted `multi_a` at build time (semantically equivalent for taproot script-path; needs NO miniscript bump — md-codec already renders `multi_a`); (c) wontfix.
- **NOTE — no longer blocks toolkit restore.** `mnemonic restore --md1` (toolkit v0.49.1, `restore-multisig-taproot-reconstruction`) now reconstructs `tr-sortedmulti-a` by routing AROUND md-codec entirely (reads the tree + builds/derives via the toolkit's own miniscript). This gap remains for md-codec-native consumers (`md address`, `md decode → derive`); option (b) is the recommended close.
- **Status:** **resolved** 2026-08-20 for the tap-leaf root (md pin commit `5b4d20ad`); status corrected 2026-11-03. Remaining refusal outside a tap-leaf root is intentional (BIP-386/387). The toolkit-side decision (its `subtree_contains_sortedmulti_a` gate in `restore.rs`) belongs to the toolkit entry, not to md.
- **Tier:** `next-cycle`
- **Companion:** `mnemonic-toolkit` `design/FOLLOWUPS.md::md-codec-sortedmulti-a-to-miniscript-rendering-gap` (primary; also being corrected, toolkit branch `fix/miniscript-tripwire-13-2`) + `restore-multisig-taproot-reconstruction` (now routes around this).

### `encode-accepts-k-greater-than-n` — encoder accepts k > n multi/thresh bodies that decode rejects (`KGreaterThanN`)

- **Surfaced:** 2026-06-11, stress Cycle B (proptest fragment/domain/nesting expansion) P8, `design/BRAINSTORM_proptest_fragment_domain_expansion.md` [Q5] @ 69b7a74.
- **Where:** `crates/md-codec/src/tree.rs:90-121` — `write_node`'s `Body::Variable`/`Body::MultiKeys` arms gate only the 1..=32 ranges for `k` and the child/index count; nothing enforces `k ≤ n`. Decode-side `tree.rs:229-231` (multi-family) and `:241-243` (thresh) reject `k > count` with `Error::KGreaterThanN`.
- **What:** `encode_payload` (and therefore `encode_md1_string`/`split`) successfully encodes e.g. `wsh(multi(3, @0, @1))` — k=3-of-n=2 — producing an md1 string/chunk set that `decode_payload` then rejects. An **engrave-but-can't-restore** gap, same family as the toolkit Cycle-A find (`bundle-accepts-sortedmulti-in-combinator-restore-cannot`): a card can be engraved that no decoder will ever read back. Pinned LOUDLY by the characterization test `p8_encode_accepts_k_greater_than_n_decode_rejects` in `crates/md-codec/tests/proptest_to_miniscript.rs` (encode Ok + decode `Err(KGreaterThanN { k: 3, n: 2 })`); when the encoder gate lands the cell goes red — invert it and resolve this entry.
- **Why deferred:** Cycle B is harness-only (test-only, NO-BUMP per the stress-program charter); adding the encoder-side `k ≤ n` gate is library code with its own wire-compat review — its own cycle.
- **Status:** **resolved** 2026-06-12 (md-codec **0.35.2**) — `write_node`'s `Body::Variable` and `Body::MultiKeys` arms now reject `k > n` with `Error::KGreaterThanN { k, n }`, the exact mirror of the decode-side rejects; one gate covers all three encode doors (`encode_payload`/`encode_md1_string`/`chunk::split`). SemVer PATCH (narrows encode to the already-decodable domain; no valid card changes bytes). The characterization cell was inverted to `p8_encode_rejects_k_greater_than_n` + a thresh-arm twin + a k=n boundary cell + `p8_decode_still_rejects_k_greater_than_n` (a frozen pre-gate wire payload preserving the now-unreachable-via-encode decode-side `KGreaterThanN` coverage). md-cli's own template encode path inherits the refusal. Plan-doc `design/PLAN_encode_k_le_n_gate.md`; R0 + impl reviews `design/agent-reports/encode-k-le-n-{plan-r0,impl}-round1-review.md` (both GREEN 0C/0I). **Crates.io publish + the toolkit lockfile-bump tail pending user authorization at file time.**
- **Tier:** `cross-repo`
- **Companion:** `mnemonic-toolkit` `design/FOLLOWUPS.md::encode-accepts-k-greater-than-n` (toolkit-side companion, filed by the Cycle-B orchestrator per the cross-repo convention).

### `upstream-miniscript-taptree-depth2-display-asymmetry` — pinned miniscript 13.0.0 Displays depth-2 taptrees as malformed strings its own parser rejects

- **UPDATE 2026-11-03 (md `c8bb97a5`; recon `cycle-prep-recon-miniscript-13-2`):** RESOLVED at the pin, and released. The Display fix (#953) has been in the pinned rev ff4732e5 since 2026-08-20 (`5b4d20ad`) and was released on 2026-10-17 as #1039 in miniscript **13.2.0** (its CHANGELOG: "fix unbalanced Taproot tree formatting ..."). The lines below that say "13.0.0", "NOT in any release", "13.1.0 (latest tag)", "No 13.x backport PR exists", "generator ... depth <= 1" and "reparse asserted Err" are the 2026-06 filing, true then, false now. Current state: `t_tr_tree` (`crates/md-codec/tests/common/mod.rs`) generates depth <= 2 since the pin; the cell `upstream_taptree_depth2_display_asymmetry` (`crates/md-codec/tests/proptest_to_miniscript.rs`) was inverted and now asserts the reparse is Ok, panicking "UPSTREAM REGRESSED" otherwise. The pin is NOT removable for this reason or any 13.2.0 reason: 13.2.0 still lacks #910/#915/#911/#929 (root `Cargo.toml` comment; entry `md-codec-unpublishable-while-patched-to-miniscript-master`). Kept by decision 2026-11-03 (architect miniscript-13-2): no 13.x port; drop when one release carries #910, #915, #911 and #929; the toolkit tripwire watches for it.
- **Surfaced:** 2026-06-11, stress Cycle B P6 bring-up (`design/BRAINSTORM_proptest_fragment_domain_expansion.md` @ 69b7a74) — the property went red on `tr(K,{{a,b},c})` shapes; reduced to a PURE-upstream repro (zero md-codec involvement), independently re-reproduced by the impl reviewer.
- **Where (upstream):** rust-miniscript **13.0.0** (crates.io, md-codec's pin) — `TapTree::combine(TapTree::combine(a,b), c)` → `Descriptor::new_tr(K, Some(tree)).to_string()` emits `tr(K,{{pk(a),pk(b),pk(c)}})` instead of `tr(K,{{pk(a),pk(b)},pk(c)})`, and miniscript's OWN `Descriptor::from_str` rejects that output with `IncorrectNumberOfChildren { description: "taptree branch", n_children: 1, min: 2, max: 2 }`. The correctly-written depth-2 string parses Ok but re-Displays broken with the SAME checksum → Display is the faulty side. 2-leaf `{a,b}` is unaffected.
- **What (md-codec exposure):** md-codec's wire round-trip, `to_miniscript_descriptor`, and `derive_address` are all UNAFFECTED (none transit the string form); the blast radius is any consumer that STRINGIFIES the converted descriptor for a ≥3-leaf taptree (export, display, cross-tool hand-off) — the string is unparseable by miniscript itself. Pinned LOUDLY by the characterization cell `upstream_taptree_depth2_display_asymmetry` (`crates/md-codec/tests/proptest_to_miniscript.rs` — converter+derivation+wire asserted Ok; reparse asserted Err with an "UPSTREAM FIXED?" flip message), and the Cycle-B T generator is minimally constrained to taptree depth ≤ 1 (`tests/common/mod.rs::t_tr_tree` doc comment).
- **Upstream status (verified 2026-06-11):** ALREADY FIXED on master — rust-bitcoin/rust-miniscript **PR #953** "descriptor: fix Taproot tree descriptor formatting" (merged 2026-05-25, no API change; its description matches this find exactly: the old formatter "could put three leaves in one brace group and produce display output that failed to parse back"). NOT in any release: 13.1.0 (latest tag) empirically still buggy (repro re-run against 13.1.0 → malformed Display + reparse Err; git master → correct Display + reparse Ok). No 13.x backport PR exists. Do NOT file a duplicate bug report.
- **CHARACTERIZATION SHARPENED (2026-06-12, toolkit Cycle-7 probes on `95fdd1c`):** the bug is **LEFT-branch-specific, not depth-specific** — a `TapTree` as a LEFT child mis-Displays (brace-flattening, structurally unparseable: it can only produce wrong child-arity, never a valid-but-different tree); a right-spine taptree of any depth Displays fine. The "depth-2+" wording above is a conservative superset (kept deliberately — a gate keyed to "shapes the bug happens to spare" would be Display-luck).
- **Actions on close:** (1) watch for the first release containing #953 (14.0 or a 13.x point release); (2) on a miniscript bump past the fix: the flip cell goes red → invert it, restore the depth-2 arm in `t_tr_tree`, resolve this entry; (3) the TOOLKIT lifts its restore depth gate (`src/cmd/restore.rs::ensure_taptree_depth_le_one`) and flips its two depth-2 refusal cells in `tests/cli_restore_taproot.rs` to reconstruction cells (see the companion's Actions-on-close). (Not filing an upstream issue — the bug is already fixed on master; a backport request was considered and declined.)
- **Status:** **resolved** 2026-08-20 at the ff4732e5 pin (#953); released 2026-10-17 in 13.2.0 (#1039); status corrected 2026-11-03. Actions on close (2) were done at the pin; (3) is the toolkit's (its depth gate is already lifted, see the companion).
- **Tier:** `upstream`
- **Companion:** `mnemonic-toolkit` `design/FOLLOWUPS.md::upstream-miniscript-taptree-depth2-display-asymmetry` (also being corrected, toolkit branch `fix/miniscript-tripwire-13-2`) (filed 2026-06-12). VERIFIED 2026-06-12: the toolkit's pinned `95fdd1c` SHARES the bug — it is a merge of PR #932 dated 2026-05-02 (predates #953's 2026-05-25), and a trace of `95fdd1c:src/descriptor/tr/taptree.rs:87-114` `fmt_helper` confirms the comma-before-close-brace defect. Toolkit exposure as of toolkit v0.55.1 is a LIVE, slug-citing structural refusal: restore reconstructs general single-leaf + depth-1 two-leaf `tr(NUMS,…)` faithfully and refuses depth ≥2 conservatively. The same miniscript bump > 13.1.0 dissolves both entries, plus `md-codec-sortedmulti-a-to-miniscript-rendering-gap` option (a) and the toolkit's own `[patch.crates-io]`.

### `bitcoind-differential-corpus-breadth` — widen the offline bitcoind differential corpus beyond its current shapes

- **Surfaced:** 2026-06-12, m-format miniscript-coverage audit (GAP 4 sub-c) cycle-prep (`mnemonic-toolkit/cycle-prep-recon-differential-harness-breadth.md`).
- **Where:** `crates/md-codec/tests/bitcoind_differential.rs` — the `#[ignore]`-by-default, env-gated differential against Bitcoin Core v27 (offline `-chain=main`). The corpus (~10 shapes) OMITS plain `multi`, all four hashlocks, `after`, multi-leaf taptrees, and every wrapper except `v:`/`s:`.
- **What:** add corpus rows (one `Shape { label, desc }` per fragment family) for the omitted shapes in the "md-codec-renderable ∩ Core-v27-sane" intersection: plain `multi`, the 4 hashlocks, `after`, the `or_d`/`or_i`/`andor` combinators. Each row is ~30-45 LOC of mechanical Descriptor/TLV construction mirroring `address_derivation.rs`; the test renders the per-chain single descriptor itself (no `<0;1>` multipath reaches Core). EXCLUDE `sortedmulti_a` (crates.io miniscript 13.0.0 gap, `md-codec-sortedmulti-a-to-miniscript-rendering-gap`); a multi-leaf-taptree row needs a probe that `Body::Tr { tree }` + to_miniscript renders a branch node.
- **Why deferred:** test-breadth, not a bug; cheap to ride any future md-codec cycle. Lower value-per-effort than the toolkit cross-tool corpus widening (GAP 4a, the prioritized sibling).
- **Status:** `resolved` — 2026-06-16, Phase-0 test-hardening (toolkit `design/PLAN_phase0_test_hardening_2026-06-16.md` item B4). Added 5 corpus rows (shapes 11–15) to `corpus()`: `wsh(multi 2-of-3, unsorted)` (plain `Tag::Multi`, order-preserving — catches an erroneous sort), `wsh(and_v(v:pk, sha256))` (a `Tag::Sha256` hashlock), `wsh(and_v(v:pk, after(800000)))` (an absolute-height `Tag::After` CLTV), `wsh(or_d(pk, and_v(v:pk, older(144))))` (the `Tag::OrD` "primary OR backup-after-delay" recovery policy), and `wsh(andor(pk, older(144), pk))` (the 3-ary `Tag::AndOr` combinator). EXCLUDES `sortedmulti_a` (crates.io miniscript 13.0.0 gap) per plan. Corpus 10→15 shapes; the differential now runs 150 address checks (×2 chains × 5 indices) all byte-identical vs an offline `-chain=main` node (verified locally during impl). Test-only NO-BUMP; runs in the existing daily-cron bitcoind workflow unchanged. (Multi-leaf taptrees + remaining hashlock variants/`or_i` deliberately left for a future ride — diminishing returns vs the 5 added families.)
- **Tier:** `test-hardening`.
- **Companion:** `mnemonic-toolkit` `design/FOLLOWUPS.md::toolkit-bitcoind-end-to-end-oracle` (the toolkit-side end-to-end Core oracle; this is the codec-side half).

### `h13-hardened-multipath-reject` — `md encode` silently dropped a hardened multipath alt at the template lexer → typed REJECT

- **Surfaced:** 2026-06-20, constellation bug-hunt (`mnemonic-toolkit/design/agent-reports/constellation-bughunt-2026-06-20.md`, finding H13) — empirically proven CRITICAL across BOTH `md encode` and the toolkit's `bundle --descriptor`. This is the md-cli half; the toolkit half is the companion below.
- **Where:** `crates/md-cli/src/parse/template.rs` — the placeholder lexer regex `@(\d+)((?:/\d+'?)*)(?:/<([0-9;]+)>)?(/\*(?:'|h)?)?` (multipath body = group 3 = `([0-9;]+)`), the group-3 parse loop, `make_use_site_path` (already `Result<UseSitePath, CliError>`), and the `substitute_synthetic` strip regex.
- **What:** the multipath capture group used the hardening-blind class `[0-9;]`, which CANNOT match a `'`/`h` hardened marker. A hardened multipath alt (`md encode "wsh(multi(2,@0/<0';1'>/*,@1/<0';1'>/*))"`, `<0h;1h>`) was therefore SILENTLY DROPPED before the parse ran — `md encode` emitted a bare-`/*` `md1` card (collapsing to a wrong watch-only address) instead of erroring. md-codec already refuses hardened PUBLIC derivation at derive-time; the defect was that the lexer never WROTE the hardened marker through, so md-codec's guard was never reached. This lexer is an INDEPENDENT COPY of the same defect that the toolkit's `parse_descriptor.rs` carried — md-cli is a `[[bin]]` (not a library), the toolkit does NOT depend on it, so the two fixes are self-contained per-crate and the coupling is behavioral PARITY (both lexers reject the same input class), NOT a build/publish-ordering dependency.
- **Fix (SHIPPED, cycle-1):** widen the multipath capture to SEE the marker (strict alternation `((?:\d+(?:'|h)?)(?:;\d+(?:'|h)?)*)`), per-alt detect the hardened marker (mirroring the existing `wildcard_hardened` idiom), and on ANY hardened alt return `CliError::TemplateParse` naming the offending alt and stating hardened derivation is impossible on a watch-only (xpub) card → **exit 1** (the `main.rs` catch-all `Err(e) => ExitCode::from(1)`; matches `tests/exit_codes.rs::encode_bad_template_returns_1`). NO new error variant (reuses `CliError::TemplateParse`); NO md-codec change. The production path is funds-safe via call-order pre-emption (the lexer/`make_use_site_path` reject fires BEFORE `substitute_synthetic`); the `substitute_synthetic` strip regex additionally widened to `[0-9;'h]` in lockstep as defense-in-depth for direct `pub`/test callers. Clean-negative: non-hardened `<0;1>` still round-trips (receive + change).
- **Status:** ✓ **RESOLVED 2026-06-20, cycle-1 (md-cli v0.8.0, MINOR — behavioral typed-reject vs silent-collapse on a non-empty input class; published to crates.io).**
- **Tier:** `funds-safety` / `cross-repo` (m-format lexer-parity mirror).
- **Companion:** `mnemonic-toolkit` `design/FOLLOWUPS.md::h13-hardened-multipath-reject` (the toolkit half — `bundle --descriptor` lexer in `parse_descriptor.rs`; shipped as toolkit v0.61.0). Cross-cites this md-cli entry; the two are independent lexers shipped in parity in the same cycle-1 wave (no publish-before-pin gate — the toolkit fix compiles against the unchanged `md-codec = "0.37"` pin).

### `md-cli-synthetic-xpub-secretkey-not-zeroized` — bare `secp256k1::SecretKey` placeholder scalar (NON-secret) left un-zeroized on the stack

- **Surfaced:** 2026-06-21, constellation secret-keymat hygiene sweep (`mnemonic-toolkit/design/agent-reports/sweep-keymat-descriptor-mnemonic.md`, sole Low candidate). The sweep CONFIRMED md-codec/md-cli are **public-key-only** at the memory level — `Descriptor<DescriptorPublicKey>` throughout, `--key @i=XPUB` intake is xpub-version-gated so an `xprv` is structurally rejected, address derivation is `Xpub::derive_pub` over public TLV bytes, and there is no passphrase/PIN/seed-phrase intake anywhere. This is the **only** site in either crate where a `secp256k1::SecretKey` is materialized in production, and it carries no other secret-residue surface.
- **Where:** `crates/md-cli/src/parse/template.rs:634` (`let secret = SecretKey::from_slice(&seed.to_byte_array())…` inside `fn synthetic_xpub_for`, range 623–643; source `seed` bytes at line 632). Verified exact against current `main`.
- **What:** to make miniscript's parser accept a placeholder `@i`, the helper hashes a domain-separated compile-time-constant tag (`b"md-v0.15"‖i‖depth`) to 32 bytes, wraps them in a bare `SecretKey`, and multiplies to get a PUBLIC point; only the 33-byte public key is emitted. The transient `secret` (and the `seed` hash it came from) sit un-zeroized on the stack and drop un-scrubbed.
- **Why deferred / WONTFIX rationale:** the value is a fully deterministic, domain-separated **PUBLIC placeholder scalar** with NO entropy and NO user seed — reproducible by anyone reading the source — used solely to satisfy miniscript's curve-membership parser. It is **not wallet key material**: disclosing these bytes reveals nothing about any real key, so there is no funds-loss or secret-residue risk. The entry exists only to **hold the no-bare-`SecretKey` line** — so a future reader does not mistake this for real secret material, and so any future change that makes this path carry a genuine secret (or that copies the bare-`SecretKey` pattern into a real-key path) is caught and forced to add zeroize-on-drop. Legitimately WONTFIX-leaning as filed.
- **Status:** `resolved` (2026-06-21, md-cli 0.9.2) — defensive transient-scrub shipped in `synthetic_xpub_for`: `SecretKey::non_secure_erase()` (secp256k1 0.29.1 in-place scalar wipe, no new dependency) after the public-key multiply, plus `seed_bytes.fill(0)` on the 32-byte source array. The scalar **remains a fully deterministic PUBLIC placeholder** (no entropy / no user seed) — this is a no-bare-`SecretKey` UNIFORMITY wrap, not protection of real secret material; it guards nothing real. Emitted xpub is byte-identical (golden `synthetic_xpub_goldens_are_stable` pins all three pre/post values). md-codec NO-BUMP.
- **Tier:** `hardening` (defense-in-depth / hygiene-completeness).
- **Companion:** surfaced by the 2026-06-21 constellation secret-keymat sweep; the sibling `mnemonic-key`/mk was likewise found **public-only / clean**. The real secret-residue findings from that sweep land in `mnemonic-toolkit`, `mnemonic-secret`, and `mnemonic-gui` (not here — md is public-only).

### `musig-bip390-encode-support` — md-codec cannot represent MuSig2 / BIP-390 `musig()` (no miniscript support + no md1 tag)

- **Companion of:** `mnemonic-toolkit/design/FOLLOWUPS.md::musig-bip390-encode-support` (the toolkit-parser leg + the proven exit-2 engrave refusal against v0.73.3).
- **Surfaced:** 2026-06-24, the constellation "find a real wallet we can't encode" probe — winner: MuSig2 / BIP-390 `musig()` descriptors, e.g. `tr(musig(xpubA,xpubB)/<0;1>/*)` (emitted by Ledger's "moosig" app; Bitcoin Core parses it as of v30.0 PR #31244).
- **WHAT:** md-codec pins `miniscript = "13"` (resolved 13.0.0/13.1.0), which has **NO** BIP-390 `musig()` support — rust-miniscript has not implemented it (latest is **13.1.0**; no 14.x; `musig`/`combo`/`addr`/`raw`/`rawtr` are Core-side descriptor features rust-miniscript lacks). So md-codec cannot parse/encode a `tr(musig(...))` descriptor via `to_miniscript`, AND the md1 v0.30 tag-tree has **no node** for a MuSig2 aggregate internal key.
- **Fix (upstream-gated):** (a) rust-miniscript implements BIP-390 (does not exist yet); (b) a new md1 v0.30 tag-tree node for the MuSig2 aggregate key. Then the toolkit-parser leg.
- **Status:** `open`, UPSTREAM-GATED on rust-miniscript BIP-390 support. **Tier:** `feature` / upstream-blocked. **Sources:** BIP-390; Bitcoin Core v30.0 PR #31244 (parse) + v31.0 PR #29675 (sign).
- **Upstream check 2026-09-24:** rust-miniscript PR #954 ("Add BIP390 `musig()` descriptor key expressions", starius, opened 2026-05-18, +1571/-147) was **concept-NACKed** by apoelstra on 2026-05-21: key aggregation must live in `secp256k1`, not inline in miniscript. Stable rust-secp256k1 0.31.1 has no MuSig2; 0.32.0-beta.2 does, and a backport is "not trivial" (C linker + semver). No activity since. Tracking issues #182 (`musig()` combinator) and #427 open. BIP-388 wallet policies merged upstream (#898); its musig vectors sit commented out (`// TODO: uncomment if BIP-390 is ever supported`) at md's pinned rev `ff4732e5`. Chain: MuSig2 in a stable secp256k1 that rust-bitcoin supports → a slimmer rust-miniscript `musig()` PR → md1 wire node (normative, vectors first). Re-check upstream before starting.
- **Operator target vector (2026-09-24):** a 3-party MuSig2 wallet with a timelocked recovery key — internal key `musig(Alice,Bob)`, leaves `pk(musig(Alice,Carol))`, `pk(musig(Bob,Carol))`, `and_v(v:pk(Recovery),older(52560))`. The operator wrote it with per-participant derivation (`musig(xpubA/<0;1>/*,…)`); the BIP-388 form derives after aggregation (`musig(@0,@1)/**`), and the commented upstream vectors list `tr(musig(@0/**,@1/**))` among the policies to reject. Template to test when support lands: `tr(musig(@0,@1)/**,{pk(musig(@0,@2)/**),{pk(musig(@1,@2)/**),and_v(v:pk(@3/**),older(52560))}})`.

### `canonical-payload-bytes-for-word-card` — additive `Descriptor::canonical_payload_bytes()` accessor (landed NO-BUMP; PATCH+publish at toolkit P6)

- **Surfaced:** 2026-06-25, **P0** of the toolkit's **Word-Card encoding** feature (BIP-39-word ECC re-encoding of `mk1`/`md1` payloads). **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md::word-card-encoding-finish-plan-and-implement` + plan `design/IMPLEMENTATION_PLAN_word_card_encoding.md` §2/§7-P0.
- **WHAT:** two additive `pub fn`s on `Descriptor` (`crates/md-codec/src/encode.rs`): `canonical_payload_bytes(&self) -> Result<(Vec<u8>, usize), Error>` (the **deterministic packed payload** — returns `total_bits` because the payload is bit-aligned; the decoder absorbs ≤7 trailing zero pad-bits, so the exact bit count is load-bearing) + `from_canonical_payload_bytes(&[u8], usize) -> Result<Descriptor, Error>`. Pure facades over the already-`pub` `encode_payload`/`decode_payload`; no visibility widening, no wire/behavior change. KATs `tests/canonical_payload.rs` (5). `main@93f59d8c`; per-phase R0 GREEN (`mnemonic-toolkit/design/agent-reports/word-card-p0-r0-round-1.md`).
- **Status:** ✓ **RELEASED 2026-06-26 — `md-codec 0.39.1` published to crates.io** (`main@a802b2ea`, tag `md-codec-v0.39.1`; CHANGELOG `md-codec [0.39.1]`; sibling `md-cli` pin bumped `=0.39.1`). The toolkit (`mnemonic-toolkit-v0.74.0`) now pins `md-codec = "0.39.1"` and consumes the accessor in its `mnemonic word-card` CLI. **Tier:** `feature` (cross-repo companion). **DONE.**

### `vendor-freshness-pr-gate` — no PR-time guard that `vendor/` satisfies `Cargo.lock` (companion to mnemonic-toolkit)

This repo commits a `vendor/` tree consumed by the `--offline --locked` reproducible build, but has NO leading PR-time check that it stays in sync with `Cargo.lock` — the same latent bug that broke `mnemonic-toolkit` **v0.74.0**'s reproducible release (a codec dep bump without `cargo vendor` → the tag-triggered repro build could not resolve, caught only at the release tag).

- **Status:** ✓ **RESOLVED (2026-06-28)** — ported `ci/repro/vendor-freshness.sh` + `.github/workflows/vendor-freshness.yml` (TWO-block fork-free form; defensive git-source tripwire added so a future git dep fails closed rather than silently mis-resolving). Empirically verified FRESH→exit 0, STALE→exit 1 (vendor restored byte-clean); workflow runs on PR + push to the default branch, path-filtered. **Tier:** `ci`. **Companion:** `mnemonic-toolkit` `design/FOLLOWUPS.md::vendor-freshness-pr-gate` (RESOLVED there 2026-06-26) + `docs/verify-reproducibility.md`.

### `md-codec-descriptor-to-template-renderer` — host the canonical descriptor→template renderer (companion to mnemonic-toolkit)

The descriptor→`@N`-template renderer lived only in `md-cli` (`format/text.rs::render_node`), unreachable from library consumers (the `mnemonic` toolkit depends on md-codec, not md-cli). The toolkit needed it for `mnemonic inspect`'s new `template:` line.

- **Status:** ✓ **RESOLVED (md-codec 0.40.0 + md-cli 0.11.3, 2026-06-28; published to crates.io).** Lifted the ten renderer fns into a new `md_codec::render` module — `pub fn descriptor_to_template(&Descriptor) -> Result<String, RenderError>` (pure AST string-walking, no miniscript/`derive` dep — unconditional; the shared NUMS H-point moved to an internal `nums` module). md-cli now delegates (`text::descriptor_to_template` → `md_codec::descriptor_to_template`) and deleted its copy; `md` output byte-identical (round-trip goldens unchanged; 14-card drift-guard KAT freezes it). **Tier:** `feature` (cross-repo companion). **Companion:** `mnemonic-toolkit` `mnemonic-inspect-md1-template-output` (RESOLVED v0.75.0). **DONE.**

### `roundtrip-testing-keyless-and-pathless-descriptors` — md-codec corpus round-trip coverage for keyless (`@N` template) AND pathless (no-canonical-path) descriptors

- **Surfaced:** 2026-07-10, user request during the cross-repo BIP-alignment cycle (companion to the toolkit entry of the same slug). The md1 BIP-alignment SPEC R0 (round 3, Fable) live-verified that `md encode` mints un-decodable "dead cards" for the whole `canonical_origin=None` class (`tr`+tree, `sh(sortedmulti)`, bare `wsh`, raw miniscript) with no `--path` — `encode` exits 0, `decode` rejects — and the corpus MANIFEST holds only canonical shapes (`sh_wpkh`/`tr_with_leaf` intentionally omitted; the `Vector` struct has no `path` field). Distinct from the resolved `v0.17.1-from-policy-round-trip-integration` (that was two specific fixtures).
- **Scope (md-codec leg):** systematic corpus round-trip coverage — **(a)** every KEYLESS `@N` template wrapper shape via the new `Vector.path: Option<&str>` machinery landing in the BIP-alignment cycle Phase 3 (un-omit `sh_wpkh`/`tr_with_leaf`, add NUMS-taproot); **(b)** PATHLESS/non-canonical shapes: until the toolkit's `pathless-wallet-backup-partial-decode` brainstorm settles the encode-advisory + decoder-partial-decode-with-placeholders contract, pin the current fail-closed `MissingExplicitOrigin` reject as a regression-locked negative vector.
- **Status:** OPEN. Partly advanced by the BIP-alignment cycle's `Vector.path` corpus-machinery + the new keyless vectors (Phase 3); the pathless partial-decode contract is downstream of the toolkit brainstorm.
- **Tier:** `test` (cross-repo). **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md` → `roundtrip-testing-keyless-and-pathless-descriptors` (toolkit bundle/verify leg) + the parked `pathless-wallet-backup-partial-decode` brainstorm.

### `md-mk-k-of-n-shares-plan` — plan K-of-N share encoding for md1 and mk1 (kept, not retired)

- **Surfaced:** 2026-11-28 incomplete-CLI survey (`/mnt/project-files/incomplete-cli-2026-11-28/md-mk-ms.md` finding 9): the CLAUDE.md files promise "K-of-N share encoding is planned across the family in v0.2+, ms1 first", but no spec, plan, FOLLOWUP or BIP text tracked it. ms1 ships K-of-N (`ms split`/`combine`, `mnemonic ms-shares`); md1 and mk1 do not.
- **What:** write the design for splitting an md1 policy card and an mk1 key card into K-of-N shares (threshold, share index and set id in the header; BCH stays the per-format fork), then the codec and CLI verbs (`split`/`combine`, matching `ms`).
- **Ruling:** Brian, 2026-11-28: "I don't want to retire either. If they don't work right, warn and don't exit 0." So the feature stays planned; until it ships, any path that meets something it cannot handle correctly warns and exits nonzero, never 0.
- **Status:** OPEN (planning; no design yet).
- **Tier:** `feature` / cross-repo.
- **Companion:** `mnemonic-key/design/FOLLOWUPS.md` → `md-mk-k-of-n-shares-plan` (mk1 leg).

### `impl-bch-erasure-decoding-md-mk` — port erasure-aware BCH decoding to md1 (+ mk1 companion), then re-upgrade the BIP MUST

- **Surfaced:** 2026-07-10, cross-repo BIP-alignment cycle. Consolidated bug list `mnemonic-toolkit/design/BUGLIST_bip_alignment_cycle_2026-07-10.md` (downgrade-ledger DG-1); md1 SPEC `design/SPEC_md1_bip_alignment_and_code_honesty.md` §B-I5. The md1 BIP specified erasure-aware BCH decoding ("correct up to 8 erasures / 13–15 consecutive") as a MUST. Ground-truth check (this cycle): that capability does NOT exist in md-codec — `md repair` (`chunk.rs::decode_with_correction`) implements BCH **substitution**-error correction only (BM+Forney, t=4). Erasure decoding exists ONLY in the separate `wc-codec` word-card RS layer (`recover_up_to_m_erasures`), not in md-codec's bech32 BCH layer. This cycle downgraded the BIP MUST → SHOULD/informative (code-distance note) rather than ship a normative claim the reference decoder doesn't meet.
- **Why:** the code distance (n−k parity) supports erasure correction in principle; the shipped decoder just doesn't implement it. Port erasure-marking + erasure-aware decoding to the md-codec BCH layer (`bch.rs`), then re-upgrade the BIP §Chunking/§Checksum text back to MUST. wc-codec's RS erasure-puncturing (`rs.rs`) is the nearest prior art to adapt — different code (RS vs BCH) but the same erasure-marking discipline.
- **Status:** OPEN.
- **Tier:** `feature` / cross-repo.
- **Companion:** `mnemonic-key/design/FOLLOWUPS.md` → `impl-bch-erasure-decoding-md-mk` (mk1 leg; mk-codec's `mk repair` has the identical substitution-only gap — same fix shape, HRP/target differ).

### `impl-guided-recovery-md-mk` — implement guided/constrained-radius recovery search for md1 (+ mk1 companion), then re-upgrade the BIP

- **Surfaced:** 2026-07-10, cross-repo BIP-alignment cycle (`mnemonic-toolkit/design/BUGLIST_bip_alignment_cycle_2026-07-10.md` DG-2; md1 SPEC `design/SPEC_md1_bip_alignment_and_code_honesty.md` §B-I5). The md1 BIP specified guided/constrained-radius (radius-12) structure-elicited recovery search as REQUIRED. Ground truth: `md repair` performs BCH correction only — it does not do structure-elicited candidate search over the decoded AST. This cycle downgraded REQUIRED → SHOULD.
- **Why:** `wc-codec`'s single-deletion candidate-search machinery (`sync.rs`, word-card feature) is the nearest prior art — a bounded, refuse-on-ambiguity candidate generator over a different (word-based) codec layer. Implementing a mirrored guided search over md1's chunk/TLV structure would let the BIP re-upgrade to REQUIRED.
- **Status:** OPEN.
- **Tier:** `feature` / cross-repo.
- **Companion:** `mnemonic-key/design/FOLLOWUPS.md` → `impl-guided-recovery-md-mk` (mk1 leg).

### `impl-confidence-tier-reporting-md-mk` — implement 4-tier confidence/outcome/method reporting for md1 repair (+ mk1 companion), then re-upgrade the BIP

- **Surfaced:** 2026-07-10, cross-repo BIP-alignment cycle (`mnemonic-toolkit/design/BUGLIST_bip_alignment_cycle_2026-07-10.md` DG-3; md1 SPEC `design/SPEC_md1_bip_alignment_and_code_honesty.md` §B-I5). The md1 BIP specified a 4-tier confidence/outcome/method reporting ladder for recovery as MUST. Ground truth: `md repair` reports the corrections it makes but no confidence tiers/outcome classification. Downgraded MUST → SHOULD this cycle.
- **Why:** keep the honest substitution-correction reporting md-codec already does; ledger the tier ladder as future work. No prior art in-repo for the tier taxonomy itself (distinct from the toolkit's own tri-state BLESS/REJECT/UNVERIFIED classification shipped for the m* repair engines — `bch-repair-miscorrection-set-level-reverify`, toolkit `design/FOLLOWUPS.md` — which is a related but separate cross-chunk-reassembly-level classification, not this BIP's per-chunk confidence-tier concept).
- **Status:** OPEN.
- **Tier:** `feature` / cross-repo.
- **Companion:** `mnemonic-key/design/FOLLOWUPS.md` → `impl-confidence-tier-reporting-md-mk` (mk1 leg).

### `reconsider-md1-long-code` — reconsider reinstating the md1 long BCH code for bigger single-string cards

- **Surfaced:** 2026-07-10, cross-repo BIP-alignment cycle (`mnemonic-toolkit/design/BUGLIST_bip_alignment_cycle_2026-07-10.md` DG-4 / MD1-C3 / A3; SPEC `design/SPEC_md1_bip_alignment_and_code_honesty.md` §F-A3/B-C3). The md1 long BCH code (BCH(108,93,8), 96–108-char single strings) was excised from the BIP this cycle — the shipped codec is regular-only (≤80 data symbols / ≤93 codeword symbols HRP-excluded / ≤400 bits payload, chunk above). `md encode --force-long-code` previously was a silent no-op (byte-identical output with/without the flag); this cycle made it a hard error ("the long BCH code was removed in v0.12.0; md1 is regular-code-only") while keeping the flag in the clap surface (no flag-NAME removal, so the manual flag-coverage lint stays green).
- **Why:** a long code gives bigger single-string cards before chunking is needed — fewer plates/strings to engrave and reassemble for a large payload. Reinstating is a real feature (BCH(108,93,8) parameters + the associated decoder threshold logic), not a BIP-text fix; deferred as its own cycle.
- **Status:** OPEN.
- **Tier:** `feature`.

### `canonical-origin-sh-wpkh-toolkit-mirror-divergence` — md-codec's new `sh(wpkh)`→49' canonical-origin arm makes several toolkit comments stale (mirror-divergence, not a bug)

- **Surfaced:** 2026-07-10, cross-repo BIP-alignment cycle. md-codec F-A1 (`design/SPEC_md1_bip_alignment_and_code_honesty.md` §F-A1/Part-2 B-C2) added an arm to `canonical_origin()` (`crates/md-codec/src/canonical_origin.rs`): `sh(wpkh(@0))` now resolves to `Some(m/49'/0'/0')` (was `None`) — this FIXES the sh(wpkh) elided-origin self-rejecting-card bug (`md encode` used to mint a card `md decode` then refused).
- **Why this is filed:** several `mnemonic-toolkit` comments and one refusal-rationale doc-comment assert or rely on the OLD invariant "`canonical_origin(&tree).is_some()` ⟺ the admissible keyless-template set" (pkh/wpkh/tr-keypath only) and explicitly call out bip49 `sh(wpkh)` as an example of the `None`/refused case. Once the toolkit re-pins to md-codec 0.41.0+ (tracked separately, see Companion), those comments become factually wrong even though the CODE (the separate `cli_template_from_tree` gate, `synthesize.rs`) already independently pins the template-admissible set to exactly `{pkh, wpkh, tr-keypath}` and correctly keeps refusing bip49 regardless of what `canonical_origin` returns. Affected sites (toolkit repo, cite at authoring): `synthesize.rs:349-368` (`cli_template_from_tree` doc, "Mirrors `canonical_origin`") + `:50-52` (`Md1Form` doc, "REQUIRES `canonical_origin(&tree).is_some()`") + `:1092-1112` (`template_admissible`, bip49-pinned-refused rationale); `restore.rs:303` (comment lists 3 admission clauses, code has 4 — the omitted `cli_template_from_tree` conjunct is the ONLY thing keeping an elided sh(wpkh) md1 out of the single-sig restore route); `cli_bundle_md1_template_form.rs:239` (`template_form_refuses_bip49_nested_segwit` test's inline rationale comment); `error.rs:343-349` (`TemplateFormUnsupportedShape` doc defines the refused class as "`canonical_origin` is `None` … e.g. bip49" — post-re-pin this becomes actively wrong, since bip49's `canonical_origin` is `Some`); `cmd/gui_schema.rs:1317-1320` (`gui-schema --classify-descriptor 'sh(wpkh(...))'` verdict flips `non-canonical`→`canonical` — semantically correct, needs a new test cell, not a code fix).
- **Fix (comment-only — do NOT fix the mirror):** KEEP the bip49 template refusal pinned (it is intentional and correct — bip49 nested-segwit is multi-purpose-ambiguous for the byte-shareable keyless template, unrelated to whether it has a canonical default path). Update each comment above to state the divergence is now INTENTIONAL: `canonical_origin(&tree).is_some()` is necessary-but-not-sufficient for template-admissibility; `cli_template_from_tree` is the actual (narrower) gate. Do NOT "simplify" by making `cli_template_from_tree` include `sh(wpkh)`, or by changing `canonical_origin` for `sh(wpkh)` back to `None` — either would reverse a funds-relevant pinned refusal or reopen the self-rejecting-card bug.
- **Status:** OPEN. Blocked on / lands alongside the toolkit re-pin (see Companion) — the comments are stale only once the toolkit consumes md-codec 0.41.0+; until then this is a forward-looking heads-up, not yet an active drift.
- **Tier:** `hygiene` / cross-repo.
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md` → `canonical-origin-sh-wpkh-toolkit-mirror-divergence` (same slug; the toolkit-side entry is the one that actually lands the comment fix, bundled with `toolkit-repin-sh-wpkh-canonical-flip`).

### `toolkit-repin-sh-wpkh-canonical-flip` — companion: the toolkit's deferred re-pin to md-codec 0.41.0+ carries a wallet-changing descriptor-mode flip

- **Surfaced:** 2026-07-10, cross-repo BIP-alignment cycle (`mnemonic-toolkit/design/BUGLIST_bip_alignment_cycle_2026-07-10.md`; SPEC `design/SPEC_md1_bip_alignment_and_code_honesty.md` §Ripple/lockstep tier-(B) DECISION). This repo's F-A1 fix (`canonical_origin(sh(wpkh))`: `None`→`Some(m/49'/0'/0')`) is correct and ships in md-codec 0.41.0 on its own merits (fixes the sh(wpkh) self-rejecting-card bug). But `mnemonic-toolkit` consumes `canonical_origin` directly in its descriptor-mode canonicity probes (`bundle.rs`/`verify_bundle.rs`), so when the toolkit eventually re-pins to 0.41.0+, its `mnemonic bundle --descriptor "sh(wpkh(...))"` default use-site origin silently flips from a buggy `m/48'/0'/0'/1'` to the canonical `49'` — same command, different wallet (not seed-unsafe; old bundles keep explicit inline origins).
- **Why filed here too:** md-codec is the ORIGIN of the flip even though the fix/tests/release land entirely in the toolkit repo; this companion entry lets a future md-codec release-cutter see that a downstream re-pin is pending and avoid assuming F-A1 is a fully "closed loop" change.
- **Status:** OPEN / DEFERRED — no action needed on the md-codec side; tracked here for visibility only. The full scope (re-pin, tests, docs) lives in the toolkit entry.
- **Tier:** `cross-repo` (informational; no md-codec-side work).
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md` → `toolkit-repin-sh-wpkh-canonical-flip` (canonical/full entry — the actual re-pin work).

### `pathless-wallet-backup-partial-decode` — companion: redesign pathless/non-canonical wallet backup as an encode-time advisory + decoder partial-decode-with-placeholders

- **Surfaced:** 2026-07-10, cross-repo BIP-alignment cycle, user redirect (`mnemonic-toolkit/design/BUGLIST_bip_alignment_cycle_2026-07-10.md` A1b; SPEC `design/SPEC_md1_bip_alignment_and_code_honesty.md` §F-A1b). R0 verified `md encode` mints un-decodable "dead cards" for EVERY `canonical_origin=None` shape without `--path` (tr+tree, `sh(sortedmulti)`, bare `wsh`, raw miniscript) — `encode` exits 0, `decode` rejects `MissingExplicitOrigin`. The originally-planned fix (a hard encode-time refusal, "F-A1b") was DROPPED per user redirect mid-cycle.
- **What redesign needs (md-codec/md-cli side):** (1) an encode-time advisory (warn on stderr, still emit the card) for the pathless/non-canonical case — calibrate alongside the existing F-A4 footgun-advisory model (bare `sh(multi)`/`sh(sortedmulti)` warning) so the two advisories don't collide or duplicate; (2) a decoder change so `MissingExplicitOrigin` becomes a PARTIAL-decode outcome (render the template with placeholders for unsupplied keys/paths) instead of a hard `Err` — this needs a new render/decode API shape (distinct from today's all-or-nothing `Descriptor`/`Error` result) and a placeholder convention consistent with the existing `@N` keyless-template rendering (`descriptor_to_template`, shipped this cycle as `md_codec::render::descriptor_to_template`).
- **Why deferred out of the BIP-alignment cycle:** both halves need their own design pass (this cycle's SPEC explicitly says: "do NOT name the candidate mechanism in the public BIP — that design has not converged"). The md1 BIP was left non-committal on this case rather than locking a MUST-reject/MUST-refuse rule, specifically to leave room for this brainstorm.
- **Status:** OPEN / PARKED — brainstorm not yet started.
- **Tier:** `feature` / cross-repo, own brainstorm→spec→R0→plan→R0→impl pipeline.
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md` → `pathless-wallet-backup-partial-decode` (canonical/full entry — also covers the toolkit `bundle`/`restore`/`verify-bundle` call-site ripple).

### `md-corpus-tlv-shapes-in-manifest-export` — the T3-b TLV/origin wire goldens are direct-construction tests, not in the `md vectors --out` corpus export

- **Surfaced:** 2026-07-10, test-hardening T3-b (#4). The T3-b wire goldens (wallet-policy/embedded-pubkey, use-site-override, origin-override `Divergent`) are constructed DIRECTLY in `crates/md-codec/tests/wire_golden.rs` via public-API `Descriptor` struct literals + frozen `.bytes.hex`, because adding these shapes to the `MANIFEST`/`md vectors --out` corpus export would require PRODUCTION changes: the `Vector` struct (`src/test_vectors.rs:13-43`) has no field for divergent origins / use-site overrides / embedded pubkeys, and the generator hardcodes `parse_template(v.template, &[], &fps)` (`md-cli/src/cmd/vectors.rs:38`, `keys` never read). So these shapes are NOT in the exported `md vectors` corpus / `vectors_output_matches_committed_corpus` drift gate.
- **Fix (if pursued):** extend `Vector` with `#[non_exhaustive]`-additive fields for the three shapes + plumb them through the `cmd/vectors.rs` generator (behavior-preservation criterion: all existing 15 vectors' emitted files byte-identical), so `md vectors --out` also exports them and the corpus drift gate covers them. That is a published-API change (SemVer-additive, but a version bump) → its own cycle, NOT the NO-BUMP T3.
- **Status:** OPEN. **Tier:** `hardening` / md-codec + md-cli. The T3-b `wire_golden.rs` frozen-hex goldens already provide the independent-oracle coverage for these shapes; this FOLLOWUP is only about ALSO surfacing them in the CLI-exported corpus.

### `md-cli-non-chunked-single-string-repair-demote` — companion: `md repair` (this repo's standalone CLI) has NOT adopted the toolkit's v0.86.0 non-chunked md1 demote

- **Surfaced:** 2026-07-11, `mnemonic-toolkit`'s `toolkit-v0860-demote` (v0.86.0) I3. That cycle demoted `mnemonic repair --md1 <non-chunked>` — a touched correction on the single-string (non-chunked, chunked-flag bit clear) md1 form — from exit `5` to exit `4`, because that shape's `md_codec::decode_with_correction` delegate bypasses `reassemble`'s content-id check entirely (`vendor/md-codec/src/chunk.rs:615-631` upstream in THIS repo), leaving no cross-chunk/content-id oracle to trust a >4-error correction with. The toolkit fix touches ONLY toolkit code (`crates/mnemonic-toolkit/src/repair.rs`) — this repo's `md-cli`'s own `repair` command was deliberately left UNCHANGED and still reports exit `5` unconditionally for every md1 correction (D26 "md1 always exit 5" prose in `md-cli/src/main.rs`'s `after_long_help`). The two CLIs now disagree on the exit code for the identical non-chunked md1 correction.
- **Why filed here too:** the toolkit's `docs/manual/src/40-cli-reference/42-md.md` (this repo's md-cli chapter, hosted in the toolkit's manual) now carries a qualification note pointing at this divergence; this companion entry lets a future md-cli release-cutter see the pending parity gap.
- **Fix (if pursued, this repo):** port the same demote predicate into `md-cli`'s `repair` command — read the corrected single string's chunked-flag bit (bit 0 of the first data-part 5-bit symbol, `chunk.rs:622`); demote to a new VERIFY-ME exit code iff the bit is clear AND the correction touched the card. Needs a rewrite of the D26 "md1 always exit 5" prose + exit-code table + `crates/md-cli/tests/cli_repair.rs` goldens, and a decision on whether `md repair --json`'s `RepairJson` gains a `verdict` field to match the toolkit's superset shape (`42-md.md` notes `mnemonic`'s envelope is already a strict superset for this exact reason). Own R0-gated cycle, not a quick patch.
- **Status:** resolved 1a7063c (2026-11-26, the constellation exit-code cutover, mnemonic-engrave `design/SPEC_constellation_exit_codes.md` §7a): `md repair` exits 20 (REPAIRED + UNVERIFIED) on a non-chunked single-string correction, 16 on a chunk set verified by reassembly. `RepairJson` gained no `verdict` field. **Tier:** `cross-repo` funds-adjacent / md-cli.
- **Companion:** `mnemonic-toolkit/design/FOLLOWUPS.md` → `md-cli-non-chunked-single-string-repair-demote` (canonical/full entry — the actual v0.86.0 toolkit-side fix + rationale).

### `sibling-gui-schema-v5-default-value-emission` — `md gui-schema` emits version-1 JSON (no `default_value`), so mnemonic-gui cannot two-side its `md` defaults drift gate (companion)

- **Surfaced:** 2026-07-11, mnemonic-gui FOLLOWUP-burndown batch (S2 / constellation-eval #6 extension). mnemonic-gui's `tests/schema_mirror_defaults_drift.rs` gates the toolkit (`mnemonic`, whose `gui-schema` is version 5 — per-flag `default_value` populated) two-sidedly (`default_value` + `choices`), but `md gui-schema` is still **version 1**: it OMITS the `default_value` key on every flag (R0-verified live at pinned `descriptor-mnemonic-md-cli-v0.11.0` — 0/35 flags carry it). The GUI batch could therefore only extend the gate to `md` **CHOICES-only** (5 `md` dropdown flags) plus a SELF-ARMING one-sided guard ("IF the JSON ever carries a non-null `default_value` it must equal the hand mirror"), vacuously green until `md` emits v5. A true two-sided `md` defaults gate (catching a silent mirror omission the way `mnemonic`'s does) is infeasible until then.
- **Fix (if pursued):** bump `md-cli`'s `gui-schema` emitter to v5 parity with the toolkit (populate each flag's `default_value` from its clap-derive default), release, then mnemonic-gui bumps its `pinned-upstream.toml` `md` pin + re-points the S2 one-sided guard to a full two-sided gate. Needs an `md-cli` release + a GUI pin bump — a future cross-repo cycle. The `md` mirror-defaults that would populate (6 of the 7 cross-repo backfills; the 7th is `ms encode --language`): `md encode --network`, `md verify --network`, `md address --network`, `md address --chain`, `md address --index`, `md address --count`.
- **Status:** OPEN. **Tier:** `cross-repo` (producer side: `md gui-schema` emitter; consumer side: mnemonic-gui re-points the gate once the pin bumps). **Companion:** `mnemonic-gui/FOLLOWUPS.md` (primary) + `mnemonic-secret` + `mnemonic-key` `design/FOLLOWUPS.md` `sibling-gui-schema-v5-default-value-emission`.

### `stub-keyed-wallet-binding-at-mint` — companion: the converter's CE-1 limitation lifts when mk mints keyed-wallet-bound stubs (pre-v1.0: no compat burden)

- **Surfaced:** 2026-08-30, this repo's wallet-form-converter R0 r1 C1
  (measured: keyless-mint stubs are shape-only; two wallets shared
  `a235ee75`). Primary entry: `mnemonic-key/design/FOLLOWUPS.md` →
  `stub-keyed-wallet-binding-at-mint` — the mint-time change is mk's.
- **This repo's leg (updated r3):** the converter spec's A1/B1 stub
  model is three-disposition (wallet-confirmed / shape-confirmed /
  unconfirmed-WARNING — a hard mismatch refusal was falsified by the
  fixture's own legitimate keyed-mint card, r3 C3), and CE-1's
  accepted-limitation row is scoped to cards that are not
  wallet-confirmed. When the mk mint-time upgrade lands (WITH its
  canonical-origin-treatment obligation — see the primary entry's r3 M4
  note), B1's unconfirmed tier tightens and the rows flip TOGETHER, in
  lockstep with mk AND mnemonic-toolkit (three repos mint/read these
  stubs — r3 I4).
- **Operator ruling 2026-08-30, verbatim: "there are no engraved plates
  besides test plates and backward compatibility will not matter until
  v1.0 is launched."** Landed pre-v1.0, the tightening refuses no real
  backup — the window in which this is a cheap change.
- **Status:** OPEN. **Tier:** `feature` / cross-repo.
- **Companion:** `mnemonic-key/design/FOLLOWUPS.md` → `stub-keyed-wallet-binding-at-mint` (primary, mint-side).

### `md-repeated-placeholder-inverts-bip388` — md accepts the BIP-388-forbidden same-path repetition and refuses the BIP-388-legal disjoint form (repo: **descriptor-mnemonic**; owning phase: **dedicated post-converter md admission mini-cycle — decide both directions with vectors** (re-tagged 2026-08-30 by the converter plan §6: the converter cycle may not own it, by the entry's own no-side-effect rule) — ✓ CLOSED P2+P3, 2026-08-30)

Filed 2026-08-30 from the wallet-form-converter cycle; reground the
same day by the operator's refinement (verbatim): "Bad ideas can be
valid, but we don't want to support BIP forbidden wallets." BIP 388's
"Additional rules" (verified against bitcoin/bips master): keys in the
key information vector must be pairwise distinct (security footnote:
miniscript pubkey-reuse insecurity), and two KEY expressions on the
same placeholder must have disjoint multipath sets — its
invalid-example list includes `sh(multi(1,@0/**,@0/**))` ("Repeated
keys with the same path expression"). Measured 2026-08-30: md INVERTS
both halves — `md descriptor --template
"wsh(sortedmulti(2,@0/<0;1>/*,@0/<0;1>/*))"` composes clean (the
forbidden shape; also r4 M4 measured `md encode` accepting it), while
the BIP-legal `wsh(multi(2,@0/<0;1>/*,@0/<2;3>/*))` is refused ("@0
appears with inconsistent path/multipath/hardening"). Decide both
directions deliberately (a normative md change, own gate + vectors):
refuse the same-path repetition, and either admit or by-design-refuse
the disjoint form; do not change either as a converter side effect.

**✓ CLOSED by P2+P3 (2026-08-30).** P2 (final commit `83885768`) built
the N1 taxonomy classifier and decided both directions with vectors,
replacing the forbidden-vs-legal corpus entries. P3 (final commit
`f9cfde94`) added card-input refusals, read-side warnings on the
forbidden shape, and unified the door-check across entry points.

### `md-decompose-rejects-double-wildcard-input` — `md decompose` cannot read a descriptor written with BIP-389's `/**` shorthand, though `md encode` accepts `@0/**` (repo: **descriptor-mnemonic**; owning phase: **post-converter md-cli mini-cycle — C4 CONSIDERED AND DECLINED 2026-08-30 — ✓ CLOSED P6, 2026-08-30**)

Filed 2026-08-30 from the wallet-form-converter cycle, phase C3
(`md decompose`). Severity **Minor**: the remedy is in the operator's
hands and the refusal names the accepted spellings.

Measured 2026-08-30 against the C3 tree:

```
$ md decompose "wpkh([73c5da0a/48'/0'/0'/2']xpub6DkFAXWQ2dHxq…/**)"
md: decompose: this is not a descriptor md can parse: at derivation index
'**': invalid child number format. …multipath (`<0;1>`) or fixed-path…
exit 1
```

The cause is upstream, not md: rust-miniscript at the pinned rev
`ff4732e` does not parse BIP-389's `/**` shorthand at all, so nothing
reaches decompose's own code. md is ASYMMETRIC as a result — its own
template parser desugars the shorthand
(`crates/md-cli/src/parse/template.rs::desugar_double_wildcard`, and
`tests/cli_bip388_double_wildcard.rs` pins it), so `md encode
"wpkh(@0/**)"` works while `md decompose "wpkh(<key>/**)"` does not.
Wallets that export the `/**` spelling therefore need a manual rewrite
to `/<0;1>/*` before decompose will read them.

The fix is small and local — apply the same desugar to decompose's
input before handing it to rust-miniscript — but it is a widening of
the D-row input boundary that SPEC P3 did not state, so C3 filed it
rather than taking it. Decide deliberately: desugar on input (and say
so in `--help`), or keep the refusal and name `/**` in its text as a
recognised spelling with its rewrite.

**C4 considered it and DECLINED (2026-08-30), for the reason C3 filed
it.** The entry's own heading offered C4 the option; C4 is the
acceptance-and-close-out phase, and taking this would WIDEN the D-row
input boundary SPEC P3 states — a spec change smuggled in under a
close-out commit, past the R0 loop that ruled on that boundary. The
remedy also stays in the operator's hands (rewrite `/**` to `/<0;1>/*`)
and the refusal already names the accepted spellings, so nothing is
unreachable meanwhile. It keeps its owning phase: the post-converter
md-cli mini-cycle, where the two options above get decided together
with vectors.

**✓ CLOSED by P6 (2026-08-30), commit `3aa38764`.** `md decompose`
now desugars `/**` via the same shared core `md encode` uses, before
handing the descriptor to rust-miniscript.

### `md-decompose-has-no-json-output` — `md decompose` emits text only, unlike every other reading verb (repo: **descriptor-mnemonic**; owning phase: **post-converter md-cli mini-cycle — PARKED P7, 2026-08-30**)

Filed 2026-08-30 from the wallet-form-converter cycle, phase C3.
Severity **Nit**.

`decode`, `inspect`, `bytecode`, `descriptor`, `address` and `repair`
all carry `--json`; `decompose` does not, because SPEC P3 and the
implementation plan specify only the text emissions (template, key
lines, fingerprint flags, descriptor, commands) and C3 declined to
invent a JSON envelope no consumer had asked for. A GUI or front-end
doing the `listdescriptors`-extraction job SPEC P3 leaves to "a future
front-end" would want one — that is the moment to design it, since the
envelope should carry the per-slot origin/fingerprint/key structure
rather than the rendered text blocks.

**Parked by the mini-cycle walk ruling 2026-08-31 (operator; see
BRAINSTORM_mdcli_mini.md rider 8): the trigger recorded above stands
— the first front-end consumer designs the envelope.**

### `md-verify-against-flag-for-cross-form-comparison` — SPEC B2's split-vs-keyed comparison has no operator-reachable command; the obvious two-command substitute reports a FALSE difference (repo: **descriptor-mnemonic**; owning phase: **post-converter md-cli mini-cycle — ✓ CLOSED P6, 2026-08-30**)

Filed 2026-08-30 from the wallet-form-converter cycle, phase C4, closing
the question C2's report left open ("`md descriptor --from-mk1` cannot be
handed a keyed card as a cross-check oracle … Owning phase: C4").
Severity **Minor**. **The flag is NOT added by C4** — the phase brief
scoped C4 to the acceptance walk, and adding a surface at close-out
would ship a flag no R0 round reviewed.

**C4's decision, and the evidence for it.** The comparison is not
inexpressible today — but the FORM an operator would reach for first is
wrong, which is why it wants a flag rather than a documentation line.
Measured on the pathological vault, both forms of the same wallet:

```
$ md descriptor <6 keyless md1> --from-mk1 <30 mk1>  > split.txt   # 1,901 chars
$ md descriptor <22 keyed md1>                       > keyed.txt   # 1,648 chars
$ diff split.txt keyed.txt
Files split.txt and keyed.txt differ                               # exit 1
```

The two descriptors are the SAME WALLET and `diff` says otherwise. The
split form carries each slot's `[fingerprint/path]` origin (11 × 23 = 253
characters) and the keyed form declares none, and the BIP-380 checksum is
computed over the differing text, so the strings differ in 253 characters
while the script content is identical (1,901 − 1,648 = 253 = 11 × 23; the
entry said 254, corrected per REVIEW-converter-whole-diff-r1's sweep). That is precisely SPEC Acceptance
1's reason for having TWO relations: spend-equality excludes origins,
round-trip-equality does not.

What DOES work today, with the two-command surface:

```
$ md address <6 keyless md1> --from-mk1 <30 mk1>
bc1qkuknuy6dsm0fq44cyyhzqy9wl3ex2n6ed39zxhx867l9wlh4yhlsejms64
$ md address <22 keyed md1>
bc1qkuknuy6dsm0fq44cyyhzqy9wl3ex2n6ed39zxhx867l9wlh4yhlsejms64
```

Equal addresses are a sound practical oracle (and `--count` widens it),
so the operator is not blocked. But the comparison they reach for first
reports a false negative on a correct restore — the worst direction for a
funds-shaped check, since it invites re-cutting plates that are fine.

`seat::compose::spend_equal` — the checker SPEC P2 requires — already
ships and is row-pinned four ways; it carries an `#[allow(dead_code)]`
whose stated reason is exactly this missing channel. A
`--verify-against <md1|FILE>` flag on `md descriptor` would wire it, and
should: state SPEND-EQUAL vs NOT, name which half failed (structure,
values, use-sites), and say plainly that origin metadata is excluded and
why. Vector rows: an equal cross-form pair, a one-xpub-off negative, and
an origins-differ pair that must still report EQUAL.

**✓ CLOSED by P6 (2026-08-30), commit `1a1983d7`.** `--verify-against
<md1|FILE>` on `md descriptor` wires `seat::compose::spend_equal`:
exit 0 spend-equal, exit 5 not spend-equal, exit 1-2 on errors, and
origin metadata is stated as excluded per SPEC Acceptance 1's two
relations.

### `md-cannot-mint-a-keyed-card-from-a-split-set` — the S → keyed-card bridge is blocked by `md encode --key`'s depth-3/4 admission rule (repo: **descriptor-mnemonic**; owning phase: **post-converter md-cli mini-cycle — ✓ CLOSED P5, 2026-08-30**)

Filed 2026-08-30 from the wallet-form-converter cycle, phase C4, while
flipping plan §1's matrix. Severity **Minor** — a missing surface, not a
wrong result, and it is now stated in the matrix cell itself rather than
left as a silent gap. **This is the one cell C4 did NOT flip to ✓.**

A descriptor composed from mk1 cards carries DEPTH-0 extended keys: md's
`Pubkeys` TLV holds 65 bytes (chain code ‖ compressed point) with no
depth or child number, so md-codec rebuilds a depth-0 xpub. `md encode
--key` admits only an account-level xpub. So the bridge refuses from
either end. Measured 2026-08-30:

```
$ md encode "wsh(sortedmulti(2,@0/48'/0'/0'/2'/<0;1>/*,…))" --key "@0=<the composed xpub>"
md: --key @0: expected an account-level xpub at depth 3 or 4 (this
script context conventionally uses 4), got 0

$ md decompose "<the descriptor composed from the split set>" --emit template
md: decompose: key @0 is depth-inconsistent IN THE INPUT: the extended
key states depth 0, but its origin path `[73c5da0a/48'/0'/0'/2']` has 4
component(s) — depth 4. …
```

**The information is not lost — only the surface is missing.** A keyed
card needs exactly the 65 bytes each mk1 card already carries, so
minting one from a seated composition is a data-preserving operation;
what is absent is a command that does it without round-tripping through
a descriptor string whose depth md then refuses. The natural shape is a
`--out <FILE>` / `--emit md1` on `md descriptor --from-mk1` (mint the
keyed card directly from the seating result), NOT a relaxation of the
depth rule, which exists to catch a genuinely wrong key being pasted at
an account slot.

Related but distinct: `stub-keyed-wallet-binding-at-mint` (mk's mint-side
stub semantics) and `md-decompose-rejects-double-wildcard-input` (D-row
input spelling). Neither is this.

**✓ CLOSED by P5 (2026-08-30), commit `cd7785a2`.** `--emit md1` on
`md descriptor --from-mk1` mints the keyed card directly from the
seating result, byte-identical to `md encode`'s mint; the S →
keyed-card matrix cell flips to ✓ in all four homes (plan §1's
matrix).

### `phase-gate-omits-cargo-doc` — the converter cycle's per-phase gate ran nextest + clippy + fmt and never rustdoc, so CI's `doc` job was RED for two phases undetected (repo: **descriptor-mnemonic**; owning phase: **the next plan that writes a phase gate — ✓ CLOSED P1 (mdcli-mini), 2026-08-30**)

Filed 2026-08-30 from the wallet-form-converter cycle, phase C4.
Severity **Minor** (the defect it hid was itself minor; the GAP is the
finding). Fixed in-cycle at commit `d75214f7`, filed so the gate is
widened rather than the incident merely closed.

`design/IMPLEMENTATION_PLAN_wallet_form_converter.md` §3 C0 defines "the
gate" as `cargo nextest run --locked` + `cargo clippy --locked
--all-targets -- -D warnings` + `cargo fmt --check`, and every phase
quoted those three. None of them runs rustdoc. `.github/workflows/ci.yml`
has a fourth job — `cargo doc --workspace --no-deps
--document-private-items` with `RUSTDOCFLAGS: "-D warnings"` — and C2's
`--seat` help text broke it:

```
error: unclosed HTML tag `chunk-set-id`
   --> crates/md-cli/src/main.rs:336:56
error: could not document `md-cli`
```

C2 closed green, C3 closed green, and both were red on a required-adjacent
CI job the whole time. Verified pre-existing by stashing C4's work and
re-running against the bare C3 tip. **A phase gate that is narrower than
CI is a gate that reports green for a tree CI will reject** — the next
plan's gate definition should name every CI job, or name the command that
runs them all.

**✓ CLOSED by P1 (2026-08-30), commit `400a2f77`.** `scripts/phase-gate.sh`
— the phase gate for this plan, `design/IMPLEMENTATION_PLAN_mdcli_mini.md`
— names every runnable CI job (`cargo nextest run --locked --all-features`,
`cargo test --workspace --doc`, `cargo clippy --locked --all-targets
--all-features -- -D warnings`, `cargo fmt --check`, `cargo doc --workspace
--no-deps --document-private-items --all-features`, the vectors-checksum
check) and states its own blind spot (freebsd/musl/windows/macos CI legs)
in its output, satisfying the "next plan" this entry's heading anticipated.

### `push-ritual-not-discoverable-from-claude-md` — `scripts/push-via-staging.sh` exists but nothing an agent reads first points at it (repo: **descriptor-mnemonic**; owning phase: **operator's call — a one-line CLAUDE.md edit**)

Filed 2026-08-30 from the wallet-form-converter cycle, phase C4, with the
script it refers to. Severity **Nit**.

Measured behaviour, from `design/agent-reports/push-2026-08-30-converter-spec.md`:
a push agent checked for a staging ritual by grepping `README.md` and
`CLAUDE.md`, found nothing, used a plain `git push origin main`, and got
`remote: Bypassed rule violations for refs/heads/main: - 2 of 2 required
status checks are expected.` C4 committed `scripts/push-via-staging.sh`,
which closes the capability gap — but not the DISCOVERY gap, because the
next agent will grep the same two files.

The fix is one bullet under `CLAUDE.md` → "Other repo-specific notes":
push `main` with `scripts/push-via-staging.sh`, never a plain `git push`,
and freeze the branch for the window. C4 did not make that edit: an
implementer editing the instructions it is itself operating under is a
change the operator should make deliberately, not a side effect of a
close-out phase.

### `descriptor-key-bracket-path-as-a-last-resort-source` — should an origin-notated `--key`'s bracket path become a PATH SOURCE when nothing else supplies one? (repo: **descriptor-mnemonic**; owning phase: **post-converter md-cli mini-cycle — operator decision — ✓ CLOSED P4, 2026-08-30**)

Filed 2026-08-30 from the wallet-form-converter cycle, folding
REVIEW-converter-whole-diff-r1 I1. Severity **Minor** (the defect I1
named is closed; what remains is a widening, not a gap).

SPEC P1 rules the bracket path a CHECK and never a source: paths come
from the inline template origin, else the shared `--path`. I1 measured
what that leaves the operator with on the most natural journey —
`md decode` prints a template with no inline origins (they go to a
stderr note), and the key material is in the `[fp/path]xpub` form both
`md decompose --emit keys` and `mk encode --keys` use. For a wallet
whose slots sit at DIFFERENT accounts (`48'/0'/0'/2'`, `48'/0'/1'/2'`,
`48'/0'/2'/2'`) the shared `--path` cannot express it at all, and the
inline origin is not in the operator's hand. So the T row cannot
compose that wallet.

**The fold made this a REFUSAL, not a source**, because that was the
change the review's finding earned: md was emitting an origin it knew
was incomplete, and refusing is strictly better than that. Turning the
bracket into a last-resort source is a different decision — it widens
what md accepts, and the md1 narrow-paths ruling (F-417, operator
2026-08-28) is that widening the accepted surface for a use-site path
is the operator's call, not an implementer's.

**The shape of the decision, so it is cheap to take.** Precedence would
become: inline template origin > `--path` > `--key` bracket. Agreement
checks are unchanged (the bracket would only fill a slot where nothing
else spoke). Cost is one arm in
`resolve_keys_fingerprints_and_precedence` plus a per-slot override in
`apply_path_override_per_slot`, which already takes a per-slot set.
The alternative that needs no ruling at all is a documentation line
telling the operator to paste the origins into the template inline —
`md decode`'s stderr note already prints them.

Reproduction (refuses today, by design):

```
$ md descriptor --template "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*))" \
    --key "@0=[73c5da0a/48'/0'/0'/2']<xpub0>" \
    --key "@1=[73c5da0a/48'/0'/1'/2']<xpub1>" \
    --key "@2=[73c5da0a/48'/0'/2'/2']<xpub2>"
md: MISMATCH: @0: origin-notated --key states path `48'/0'/0'/2'`, but nothing
supplies a path for @0 …
```

**✓ CLOSED by P4 (2026-08-30), commit `d72ede51`.** The operator ruled
YES in the brainstorm walk (2026-08-31): the `--key` bracket path is
now a last-resort PATH SOURCE, with precedence inline template origin
> `--path` > `--key` bracket, exactly as sketched above.

### `all-features-suite-is-red-and-ungated-by-ci` — `cargo test --all-features` has one failing test that CI never runs (repo: **descriptor-mnemonic**; owning phase: **post-converter md-cli mini-cycle — ✓ CLOSED P1, 2026-08-30**)

Filed 2026-08-30 from the wallet-form-converter cycle, folding
REVIEW-converter-whole-diff-r1 M5. Severity **Minor**. **Pre-existing**,
not introduced by the converter diff.

Measured 2026-08-30 at the fold tip:

```
$ cargo nextest run --locked --all-features --no-fail-fast
     Summary  1106 tests run: 1105 passed, 1 failed, 2 skipped
        FAIL  md-cli::bin/md compile::tests::
              upstream_display_is_still_broken_delete_local_renderer_when_this_fails
```

The test is at `crates/md-cli/src/compile.rs` and it is a TRIPWIRE that has
fired, doing exactly its job:

```
left:  "tr(@4,{{pk(@3),pk(@2)},{pk(@1),pk(@0)}})"
right: "tr(@4,{{pk(@3),pk(@2),pk(@1),pk(@0)}})"
```

Upstream miniscript's `Display` no longer flattens a depth-2 taptree, so the
local `render_tr_template` workaround the test names should be DELETED and the
upstream renderer used directly.

**Why nothing caught it.** `.github/workflows/ci.yml:48` runs
`cargo test --workspace --all-targets` with no `--all-features`, and `compile`
sits behind `#[cfg(feature = "cli-compiler")]`. So the whole compiler surface
is unrun in CI. That is the more interesting half of this entry: the fix is one
deletion, but the reason it went unnoticed for the life of the feature is a
gate that does not cover a feature flag.

Two pieces, and they are separable: (a) delete `render_tr_template` and its
test, letting upstream `Display` render; (b) add `--all-features` to the CI test
job, which is what stops the next one. Do (b) even if (a) slips.

**✓ CLOSED by P1 (2026-08-30).** Both pieces landed: (a)
`render_tr_template` and its test deleted, Tap rendering routed
through upstream `Display` (commit `1b36bf6b`); (b) CI widened to
`--all-features`, and `scripts/phase-gate.sh` added as the per-phase
gate (commit `400a2f77`).

### `md-decompose-does-not-read-stdin` — every other reading verb takes `-`, `decompose` does not (repo: **descriptor-mnemonic**; owning phase: **post-converter md-cli mini-cycle — ✓ CLOSED P6, 2026-08-30**)

Filed 2026-08-30 from the wallet-form-converter cycle, folding
REVIEW-converter-whole-diff-r1 M6. Severity **Minor**.

Measured 2026-08-30:

```
$ echo 'md15zfdsssjjtvyyw2fdssj54qqxppcgsc97v883w6pfw0za5z5u79mg9qp3wxzvhhu3l6n' | md decode -
wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*))                    # exit 0

$ echo '<descriptor>' | md decompose - --emit template
md: decompose: this is not a descriptor md can parse: unrecognized name '-'.
decompose takes ONE concrete output descriptor — …                       # exit 1
```

The `-` convention was deliberately generalised across the reading verbs in
THIS cycle's P3 §6b (`cmd/mod.rs:20-33`, hoisting `read_md1_strings` out of
`cmd::repair` so `decode`/`verify`/`inspect`/`bytecode` all gained it), and
`decompose` is the one reading verb that did not get it. `--in FILE` exists and
is by design, so nothing is unreachable — a pipe becomes
`md decompose --in /dev/stdin`.

Two parts, the second cheaper and worth doing regardless: (a) accept `-` on the
positional; (b) the refusal above does not mention `--in`, so an operator who
tries the pipe is told what `-` is not, and not what to use instead.

**✓ CLOSED by P6 (2026-08-30), commit `3aa38764`.** `-` is now
accepted on `decompose`'s positional; the refusal for anything else
names both `--in` and `-` as the accepted spellings.

### `sibling-toolkit-md-manual-lockstep-for-the-converter` — `bg002h/mnemonic-toolkit`'s `md` CLI reference has not been checked against this cycle's new surface (repo: **mnemonic-toolkit**; owning phase: **operator's call — a cross-repo docs pass**)

**CLOSED 2026-08-31 by the mini-cycle's P7 docs pass:** commit
`95e3723d` on branch `mdcli-mini-docs` in mnemonic-toolkit updates
`42-md.md` for both cycles' surface, verified against the built
binary; `tests/lint.sh` all six steps green locally (the CI pin gap is
filed as `toolkit-manual-gate-pinned-to-stale-md-release`). The
toolkit branch awaits merge in its own repo.

Filed 2026-08-30 from the wallet-form-converter cycle, folding
REVIEW-converter-whole-diff-r1 N2. Severity **Nit**.

`CLAUDE.md:35` requires `docs/manual/src/40-cli-reference/42-md.md` in
`bg002h/mnemonic-toolkit` to be updated in lockstep with any flag or API
change, gated there by `tests/lint.sh flag-coverage`. This cycle adds one
subcommand (`md decompose`) and, measured at the fold tip, these flags on
`md descriptor` / `md address`: `--from-mk1`, `--from-mk1-file`, `--seat`, plus
`--key`'s origin-notated form and `--path` on both verbs; `md decompose` adds
`--emit` and `--in`.

That file is in another repository and outside this worktree, so its state
could not be verified here. The obligation is recorded rather than discharged;
whoever next opens the toolkit repo should run its `flag-coverage` lint.

**Still OPEN (2026-08-30).** The docs pass this entry calls for is
running in `bg002h/mnemonic-toolkit` as part of this cycle's P7 (plan
step 2: `docs/manual/src/40-cli-reference/42-md.md` catching up on
`--verify-against`, `--emit md1`, bracket-source, `-` on decompose,
`/**`, R9 arity; `tests/lint.sh flag-coverage` green there). Closure
will cite that repo's commit once the pass lands — not discharged from
this worktree.

### `from-mk1-arity-spills-card-strings-into-the-md1-positional` — `--from-mk1` takes ONE string per occurrence, so the natural paste sends the rest to the md1 positional and fails with a bare codec error (repo: **descriptor-mnemonic**; owning phase: **post-converter md-cli mini-cycle — discovered in its own brainstorm walk — ✓ CLOSED P4, 2026-08-30**)

Filed 2026-08-31 from the mini-cycle brainstorm walk, while measuring
the operator's same-key-two-paths question. Severity **Minor** — the
F-420 class (a refusal must never be the bare codec error), sitting on
the converter's most-trodden entrance.

`md descriptor` declares `from_mk1: Vec<String>` with no `num_args`
(`crates/md-cli/src/main.rs:400`), so clap takes ONE value per
`--from-mk1` occurrence. The natural spelling of the measured S-row
journey — the followups ledger itself writes it as
`md descriptor <6 keyless md1> --from-mk1 <30 mk1>` — therefore
consumes the first string and hands every later one to the md1
POSITIONAL, which fails inside the md1 codec:

```
$ md descriptor md15pfdsss… --from-mk1 mk1qpd8cwpqqsq… mk1qpd8cwpp806… …
md: codec error: wire-format version mismatch: got 10, expected 4
exit 1
```

Nothing names the actual mistake: the input IS a valid mk1 string, the
diagnostic points at the md1 wire layer, and the "10" is noise from
reading mk1 bytes as md1. An operator pasting a full card set (30
strings on the pathological vault) gets this on the first try; the
working spellings — one `--from-mk1` per string, or `--from-mk1-file`
— are discoverable only from `--help`.

Two remedies, composable: (a) `num_args = 1..` on `--from-mk1` so the
natural paste works (check the positional/greedy-flag interaction
deliberately); (b) the md1 positional refuses an `mk1…`-prefixed
string BY NAME ("this is an mk1 card string; pass it via --from-mk1"),
which also catches a card string arriving there by any other route.
(b) is worth doing even if (a) lands.

**✓ CLOSED by P4 (2026-08-30), commit `d593218c`.** Both remedies
landed together: (a) `num_args = 1..` on `--from-mk1` on both verbs,
with the `ArgGroup` widened so `phrases + from_mk1` (the S row) stays
legal and a bare `--from-mk1` with nothing else still trips
`required(true)`; (b) `cmd::build::check_from_mk1_arity`, called first
in both `cmd::descriptor::run` and `cmd::address::run`, names an
`mk1`-prefixed string on the policy positional and an `md1`-prefixed
string among `--from-mk1`'s values by name, symmetrically on both
verbs.

### `emit-md1-has-no-transcribe-ready-form` — the S→K mint prints bare md1 strings with no engraving-card output (repo: **descriptor-mnemonic**; owning phase: **operator's call — a small surface addition, own decision — ✓ CLOSED, 2026-08-31**)

Filed 2026-08-31 from REVIEW-mdcli-mini-whole-diff-r1 M2 (deferred from
the fold by design: a new output surface is not fold material).
`md descriptor … --emit md1` mints the keyed card the S→K bridge
exists for, but offers no `--out`, `--group-size`, `--separator`, and
prints no engraving card — the transcribe-ready form `md encode`
supplies, on the one card `md encode` cannot mint (the depth rule).
An operator minting for a plate today pipes and formats by hand.

**✓ CLOSED (2026-08-31), commit `c8c3a4fd`.** `--out`, `--group-size`
and `--separator` now mirror `md encode`'s contract byte for byte on
`--emit md1`, single-sourced through the same `mint_md1_cards` /
`emit_engraving_card` (now `pub(crate)`) functions `md encode` uses —
no second renderer. All three flags are `requires = "emit"`, refused
rather than silently discarded without `--emit md1`. 6 new
differential rows in `n2_emit_md1.rs` (default shape, `--group-size`,
`--separator`, `--out`, and the `requires = "emit"` refusal),
TDD red-then-green against the pre-fix source; no existing P5 row
pinned the old bare-strings default. Gate green
(`design/agent-reports/IMPL-emit-md1-form.md`).

### `toolkit-manual-gate-pinned-to-stale-md-release` — mnemonic-toolkit's manual CI installs md-cli v0.11.2, so the flag-coverage gate is not CI-live for the mini-cycle surface (repo: **mnemonic-toolkit**; owning phase: **the next md-cli publish**)

Filed 2026-08-31 from DOCS-mdcli-mini-toolkit-pass (the docs agent ran
the gate locally against the mdcli-mini binary — green — but
`manual.yml` installs the released tag). Until a release carrying this
cycle ships, the manual gate cannot regress-test the new surface in
CI. On the next publish: bump the pin, confirm flag-coverage green in
toolkit CI. Related residue found same pass, same repo: `md
gui-schema` and several `--in`/`--out` flags remain undocumented.

### `md-address-help-summary-is-blank` — `md address`'s subcommand summary line is empty at the source level (repo: **descriptor-mnemonic**; owning phase: **opportunistic — one doc-comment line — ✓ CLOSED, 2026-08-31**)

Filed 2026-08-31 from DOCS-mdcli-mini-toolkit-pass, measured against
the mdcli-mini binary's own `--help`.

**✓ CLOSED (2026-08-31), commit `3e3e5903`.** The summary line was not
merely missing: `git blame` traced it to the SAME original commit
(`9e122530f`, 2026-05-03) that added the `Address` variant itself — the
line existed, worded correctly for `address` ("Derive bitcoin addresses
from a wallet-policy-mode descriptor."), but had landed on the *next*
variant's (`Descriptor`'s) doc comment instead, where it produced a
second defect nobody had filed: `md descriptor`'s own `--help` summary
opened with a sentence about addresses, not descriptors. Moved the line
to `Address`; `Descriptor`'s doc comment already had its own accurate
second sentence ("Emit the CONCRETE output descriptor…"), which now
stands alone as its summary. Verified against the built binary's
`--help`: both subcommands now show accurate, distinct one-line
summaries.

### `whole-diff-r1-nit-residue` — five nits from the cycle's whole-diff review, each larger than a wording touch (repo: **descriptor-mnemonic**; owning phase: **post-release residue, batch with the next cleanup pass — 4 of 5 ✓ CLOSED, 2026-08-31; N2 OPEN**)

Filed 2026-08-31. The five are itemized with reasoning in
`design/agent-reports/FOLD-mdcli-mini-whole-diff-r1.md` (nits section):
cross-file rendered-string consistency, a CI/script behavior nit, an
error-context plumbing nit, missing test-fixture nits, and the
session-date-vs-git-date convention question in the brainstorm.

**N2 (the date convention) RULED and CLOSED 2026-08-31 — operator
chose "B", verbatim option: the page wins.** THE CONVENTION: a design
document's stated date is the cycle's working-day LABEL; git's
timestamp is the clock; disagreement of up to a day between them is
expected and is not an error, never backdating. Nothing is re-dated
retroactively; when a citation needs precision, cite the commit SHA,
not a date. With the other four nits closed by `close-out-nits`
(commit 2b935f19), this entry is now fully CLOSED.

**4 of 5 ✓ CLOSED (2026-08-31), commit `2b935f19`.** N1 (cross-file
rendered-string consistency): fetched the real `bip-0388.mediawiki` —
its "Additional rules" section has no bullet/ordinal numbering at all,
so the repo's own invented "rule (1)"/"rule (2)" labels were both off
by one against the BIP's actual paragraph order, and renumbering only
the flagged line would have collided with the OTHER label. Dropped the
invented ordinals everywhere (20 occurrences, 9 live files) in favor of
naming each rule; updated the one pinned rendered string this touches.
N3 (CI/script behavior): `.github/workflows/ci.yml` and
`scripts/phase-gate.sh` both now run `cargo test --workspace --doc
--all-features`, matching the other three all-features gate steps. N4
(error-context plumbing): `resolve_verify_against` now records which
branch (file vs. literal string) it took and names it in the decode
error (`CliError::VerifyAgainstUnreadable`); added a test constructing
the actual filename collision the nit described. N5 (missing test
fixtures): `count_occurrences`'s `Body::Tr` internal-key arm had no
CARD-path exercise; minted a new frozen fixture
(`tests/fixtures/n1/r-n1a-tr-internal-key.txt`) from the same b8a64938
pre-refusal baseline `r-n1a-keyed.txt` used, plus three tests. Gate:
1195 tests passed (2 skipped), clippy clean, fmt clean.
**N2 (session-date-vs-git-date convention) is OPEN, unchanged** — it
awaits an operator ruling per the original fold's own finding (treating
`2026-08-31` as correct conflicts with git history, and the fold
declined to unilaterally reverse it); this entry stays open for that
item only.

### `push-staging-script-watches-an-order-dependent-run` — `push-via-staging.sh` selects `gh run list --commit … '.[0]'`, which grabbed the wrong workflow when three fire on one SHA (repo: **descriptor-mnemonic**; owning phase: **before the next push — a one-line script fix — ✓ CLOSED, 2026-08-31**)

Filed 2026-08-31 from the mdcli-mini final push (full record:
`design/agent-reports/push-2026-08-31-mdcli-mini.md`). Three workflows
now fire per SHA (`CI`, `fuzz-smoke`, `bitcoind-differential`); the
script's `.[0].databaseId` selection is list-order-dependent and
watched `bitcoind-differential` (33364380344) while the required
contexts lived only in `CI` (33364380379) — it would have burned its
full 1800s budget and FATAL'd "last: absent" despite CI being green
the whole time. Never pushed anything wrong; the defect is a
30-minute false alarm, found because the push agent verified
per-job conclusions independently instead of trusting the watch. Fix
direction: filter by workflow name (`gh run list --workflow CI …`) or
select the run whose job set contains the required contexts. The
first staging run (2026-08-30) was clean only because nothing else
fired on that SHA.

**✓ CLOSED (2026-08-31), commit `df0e893e`.** `gh run list` is now
filtered to `--workflow "$CI_WORKFLOW" --branch ci/staging`
(`CI_WORKFLOW` defaults to `CI`, overridable like `REQUIRED_CONTEXTS`).
Workflow name alone turned out NOT to be sufficient, discovered by
running the verification rather than assuming it: `gh run list
--repo bg002h/descriptor-mnemonic --workflow CI --commit
bdb031a4cb54a9f57510af98db81386c360e9b70` returns TWO `CI`-workflow
runs today (`33365618376` on `main`, `33364380379` on `ci/staging`) —
because this SHA's own eventual push to `main` (this script's last
step) triggers a second same-workflow run, so `--workflow` alone stops
being unique the moment the ritual completes. Adding `--branch
ci/staging` isolates exactly `33364380379` — the run the script's own
staging push triggers, so it is the semantically correct selector, not
merely a disambiguator. Fail-closed behavior unchanged: the retry loop
and the "no run appeared" FATAL are unaffected, just filtered.

### `release-musl-legs-fail-on-stale-miniscript-rev` — the v0.14.0 tag release shipped without its static musl binaries; `man-pages.yml`'s reproducibility gate pins a `miniscript_rev` that predates the 2026-08-20 fork pin (repo: **descriptor-mnemonic**; owning phase: **before or with the next tag release**)

Filed 2026-08-31 from the v0.14.0 release (full record:
`design/agent-reports/release-2026-08-31-md-cli-0.14.0.md`). Pushing
`descriptor-mnemonic-md-cli-v0.14.0` triggered `man-pages.yml` — the
release brief's "no tag-triggered workflows" premise was the
CONTROLLER's unverified claim, wrong: the pipeline fires on every
long-form tag and simply never ran for v0.13.0's short-form-only tag.
The man-pages job succeeded (GitHub Release created with the bundle);
the reproducibility gate's musl legs failed on a pre-existing
misconfiguration — the workflow's `miniscript_rev` was not updated
when `Cargo.toml` pinned the git-sourced miniscript fork on
2026-08-20 — so v0.14.0 currently lacks its static musl binaries.
Fix the rev (and consider deriving it from Cargo.lock so it cannot
drift again), then re-run or re-tag per that workflow's own rules.

**PARTIAL 2026-08-31:** the rev-drift half is FIXED and pushed —
`man-pages.yml` now derives the rev from `Cargo.lock` (commit
`0ce18660`, both required contexts green). Still open: v0.14.0's
missing musl binaries — the workflow must re-run for that tag (next
md-cli tag, or a manual dispatch per the workflow's own rules).

### `md-codec-derive-feature-depends-on-unpublished-miniscript-apis` — the crate cannot be published: its default `derive` feature calls three APIs that exist only in the git-fork miniscript pin (repo: **descriptor-mnemonic**; owning phase: **blocks the next md-codec publish — resolve before re-attempting F-424's chain**)

Filed 2026-08-31 from the halted 0.43.0 publish (full record:
`design/agent-reports/publish-2026-08-31-md-codec-0.43.0.md`; the
drafted version-bump and CHANGELOG text are preserved there for
reuse). `cargo publish --dry-run` failed to compile: `derive`
(a DEFAULT feature) calls `Descriptor::derive_at_index`,
`Descriptor::into_definite` and `Terminal::SortedMultiA`, which exist
in the workspace's `[patch.crates-io]` git-fork rev and in NO
published miniscript — so a published md-codec would not build for
any consumer. Verified a fresh regression against the
`md-codec-v0.42.0` tag's own source; introduced by `5b4d20ad`,
`3bc2239e`, `75032c2f`. `--no-default-features` compiles clean,
isolating the defect. Options, undecided: (a) wait for an upstream
miniscript release carrying the APIs and raise the registry
requirement; (b) rework `derive` to avoid them; (c) demote `derive`
from the default set (a breaking surface change). **F-424 (publish
≥0.43.0, bump `me`, drop the host mirror) is BLOCKED on this** — the
me-side mirror stays in place until it clears.

### `seat-merged-group-auto-partition` — resolve small chunk-set collisions instead of refusing

- **Surfaced:** 2026-08-31, chunk_set_id wording walk W15 (mnemonic-key
  `design/WALK_chunk_set_id_2026-08-31.md`): the merged-cards refusal
  paralyzed the operator into planning up to 12 trial commands. The
  tool can do that work: for a merged group, the piece-number/total
  headers bound the partition space to a handful of candidates, and
  the 4-byte cross-chunk hash verifies the right one — turning the
  refusal into a seated success plus a note, for the accidental-
  collision case.
- **Ruling needed:** this changes the seat pipeline's normative
  refusal behavior (A3-adjacent); do NOT implement without an operator
  ruling. Interaction with the csid-mismatch warning (both partitions
  verified but ids pinned) needs a vector row.
- **Owning phase:** scheduled — **operator ruled PURSUE 2026-08-31**
  (reversing the earlier defer), to start once the me-cli-csid-warning
  review closes green. Risk-set: changes normative seat refusal
  behaviour, so it gets the full gate — walk WITH the operator (when is
  auto-resolving a collision SAFE vs. when must it still refuse?) →
  spec → R0 → plan → R0 → implement → whole-diff. The csid-mismatch
  interaction (both partitions verify but ids are pinned) needs a
  vector row, per the original entry.
- **Status:** DONE 2026-09-01 — SHIPPED on main (merge 2e6dd5ba). Full
  gate: walk AP1-AP3 -> spec GREEN after 5 R0 rounds -> plan GREEN after
  3 -> P0+P1 TDD -> whole-diff review (0C/3I fold, Sigma-vs-Pi budget
  bug caught) -> re-review GREEN 0C/0I. Same-id collisions now untangle
  and seat (V=k, fail-closed); ambiguity hard-refuses; #k ordinals; 13
  acceptance rows at unit+e2e. Reports in design/agent-reports/
  (R0-seat-auto-partition-*, impl-seat-ap-*, whole-diff-seat-ap-*).
  **Tier:** `ux` / converter leg / risk-set.

### `md-cli-seat-warning-corpus-binding` — bind the seat warning text to the corpus, not a hand-copy

- **Surfaced:** 2026-08-31, chunk_set_id whole-diff review (Minor 1,
  `mnemonic-key/design/agent-reports/whole-diff-csid-review.md`): md-cli's
  seat mismatch warning (P3) is a SECOND hand-maintained copy of the R2
  wording — byte-identical to mk-cli and the corpus `warning_text` TODAY
  (verified), but nothing tests it against the corpus, so a future edit to
  either copy drifts silently. Spec Acceptance wants the (declared,derived)
  pair + remedy asserted against the corpus row.
- **What:** same cross-repo binding mechanism as the Go leg
  (`go-mk-vector-corpus-ingestion`) — vendor/ingest the mk extension corpus
  `warning_text` and assert md-cli's rendered warning matches it. Interim
  cheap guard: a same-repo test pinning md-cli's warning to a literal
  constant shared with the R5 messages, so an edit breaks a test.
- **Owning phase:** post-cycle burndown of the chunk_set_id cycle (with the
  Go ingestion leg — same F-425 vendoring pattern).
- **Status:** DONE 2026-08-31 (interim guard shipped): the wording is
  pinned against independent literals in-repo, so an md-cli-only edit
  fails a test. The mechanical cross-repo corpus binding stays optional
  future work; the fork leg (go-mk-vector-corpus-ingestion) shipped its
  vendored seam the same day. **Tier:** `test-infra` / R6-drift guard.

### `md-older-zero-time-units-not-refused` — `older(0x400000)` (bit 22 set, 16-bit value ZERO) encodes to a card whose "lock" enforces nothing; md-codec's BIP-68 mask guard lacks the zero-value clause the toolkit gate has (repo: **descriptor-mnemonic**; owning phase: **next md-codec patch — Rust first, vector, then the Go port** ) `#funds-safety` `#codec`

Filed 2026-09-01 from the mnemonic-engrave wallet-policy composer brainstorm
(`design/BRAINSTORM_wallet_policy_composer.md` ruling C20), while sourcing the
admitted `older()`/`after()` ranges.

**Measured on md 0.14.0 (`~/.cargo/bin/md`):**
```
$ md encode "wsh(and_v(v:pkh(@0/<0;1>/*),older(4194304)))"      # 0x400000
md1yqpqqxpye5kuqpqqqqqvkwqu7r50qu85
$ md encode "wsh(and_v(v:pkh(@0/<0;1>/*),older(65536)))"
md: codec error: older(65536) is not what consensus enforces: BIP-68 reads only the low 16 bits ...
```
**Why it is a wrong result, not a nit.** BIP-68 l.46: "A relative time-based
lock-time of zero indicates an input which can be included in any block." So
`older(0x400000)` is a time-based lock of ZERO 512-second units — the path is
spendable immediately, while the template TEXT says a lock exists and the
device's structural summary would describe a timelocked path. A silently
weakened spend condition on a funds-bearing card.

**Cause.** `crates/md-codec/src/validate.rs:218-225`:
`CONSENSUS_BITS = 0xFFFF | (1 << 22)` and the guard is only
`if v & !consensus_bits != 0` — it catches bits 16-21 and 23-30 (masked to a
different value) but not a zero 16-bit value under the type flag.
rust-miniscript admits it upstream (`primitives/relative_locktime.rs:73`:
`is_relative_lock_time() && seq != Sequence::ZERO`; `0x400000 != 0`), so
nothing refuses it. The toolkit's authoring gate already has the right
predicate — `mnemonic-toolkit/design/SPEC_older_timelock_mask_gate.md` l.19-24:
**reject iff `(n & !0x0040_FFFF) != 0 || (n & 0x0000_FFFF) == 0`**, with the
comment that the `== 0` clause "is load-bearing" and exists for exactly
`older(0x400000)`.

**Fix.** Add the `(v & 0xFFFF) == 0` disjunct to `walk_older`, reuse
`Error::RelativeTimelockTruncated` or add a sibling whose message says "locks
for 0 units — no lock at all", add the vector `older(4194304)` → refused (plus
`older(4194305)` → accepted as the boundary), and bump md-codec (PATCH; a
refusal widening on an unreachable-by-honest-tooling value).

**Go port (fork `seedhammer/md`), measured 2026-09-01:** NO mirror of the
mask guard exists — `grep -n -i -E 'mask|0xffff|truncat' md/*.go` hits only the
bit-stream helpers in `md/bits.go` (`errTruncated`, a byte `mask`), nothing in
timelock handling, and `script_emit.go:404-410` emits whatever `older` value
the wire carries. The
port relies on md having refused the card at mint. Per the Rust-primary rule
the Go side gets the convergence port AFTER this lands, and the composer's
on-device lock entry (mnemonic-engrave ruling C11/C20) enforces the ranges
itself so the emitter never depends on this guard.

- **Status:** OPEN. **Tier:** `funds-safety` / PATCH.

### `md-descriptor-depth0-xpub-ledger-registration` — `md descriptor` re-serialises every key as a DEPTH-0 xpub under a depth-4 origin; Core, Liana and Sparrow accept it, Ledger's BIP-388 registration likely does not (repo: **descriptor-mnemonic**; owning phase: **recon — settle on Speculos; then decide whether to carry depth/child-number**)

Filed 2026-09-01 from the mnemonic-engrave composer recon
`design/agent-reports/composer-recon-same-fingerprint-two-accounts-import.md`
§6(b), controller-verified where marked.

**The fact.** md1's `Pubkeys` TLV holds 65 bytes per key (chain code ‖ compressed
point) and no depth, parent fingerprint or child number, so `md descriptor`
rebuilds each xpub as depth 0 (`xpub661MyMwAqRbc…` prefix) while its origin says
`[fp/48'/0'/1'/2']` — a 4-step origin on a depth-0 record.

**Measured 2026-09-01 (controller re-ran):** Bitcoin Core v25 imports such
descriptors with `success: true` (single-chain form; multipath needs v25+ BIP-389
which the local build lacks); Liana's `LianaDescriptor::from_str` accepts them and
shows the contradiction in its parse (`depth: 0, parent_fingerprint: 00000000` with
`origin: Some((73c5da0a, 48'/0'/1'/2'))`); Sparrow's drongo accepts the keystores.
None objects.

**The risk — UNVERIFIED, Ledger-specific.** `app-bitcoin-new/src/handler/register_wallet.c`
decides "is this key mine" by `memcmp` of the WHOLE serialized 78-byte xpub against
one re-derived on-device at the declared origin. A depth-0 record cannot equal a
device-derived depth-4 one, so every key would classify as external and a policy
with no internal key is refused (`EC_REGISTER_WALLET_POLICY_HAS_NO_INTERNAL_KEY`).
Inference from the 82-byte base58 decode and the BIP-32 record layout, not a
measurement — the struct definition was not located and no Speculos run exists.

**What to do.** (1) Recon: run Ledger's app under Speculos with an md-produced
descriptor; confirm or refute. (2) If confirmed: either carry depth + child number
on the md1 wire (an additive TLV, F-417's extension seam, with a criticality story)
or have `md descriptor` accept `--key` inputs at export time to re-serialise with
true headers — the host has the account xpubs when it exports. Cross-ref
mnemonic-engrave F-449 (unspendable-xpub form), which touches the same export.

**PARTIALLY ADDRESSED 2026-09-18 — depth and child number now carried, WITHOUT a
new TLV.** Remedy (2)'s first branch priced this as an additive wire extension.
It did not need one: the card already carries the key ORIGIN, and an origin's
component count IS the depth while its terminal component IS the child number.
`to_miniscript::assemble_origin_and_xkey` built the origin and the header from
two independent values, which is the whole defect; it now derives both from one
`origin_path_to_derivation` call. `md descriptor` emits depth-4 keys under
depth-4 origins, and the 44-file conformance corpus was regenerated — the diff is
176 `"descriptor"` lines and **zero** address or id lines, so no wire byte, no
wallet id and no address moved.

**THE LEDGER RISK IS NOT CLOSED, and this entry stays OPEN for it.**
`register_wallet.c` is reported to `memcmp` the WHOLE 78-byte serialized record,
and the third header field — `parent_fingerprint` — is `hash160` of the PARENT
point, which md1 genuinely does not carry and no origin can recover. It is still
emitted as `00000000`, so a device-derived record still cannot compare equal. The
fix narrows the contradiction (the origin and the depth beside it now agree) but
does not remove it. Remedy (2)'s SECOND branch — re-serialising from `--key`
inputs at export time, where the host holds the true xpubs — remains the only
route that closes the memcmp, and the Speculos recon in (1) is still what decides
whether any of it is needed.

Measured the same day, with Bitcoin Core v25 as an independent oracle: the three
keys `restore` printed and the three on the mk1 cards had byte-identical chain
codes and public keys, differing ONLY in the header, and Core derived the same
address from both spellings. That is why every gate in four repos stayed green
while the strings were wrong — nothing downstream reads the header.

- **Status:** OPEN — Ledger/Speculos recon and the parent-fingerprint half.
  Depth + child number shipped in md-codec 0.44.0. **Tier:** `recon` / `interop`.

### `md-encode-keyless-template-sigless-path-not-gated` — a `wsh` template whose spend path needs no signature (`and_v(v:sha256(H),after(N))`) encodes with exit 0 and no warning, KEYED OR UNKEYED, while the same shape under `tr` is refused without `--experimental` (repo: **descriptor-mnemonic**; owning phase: **composer Stage 0, Task 8 of `IMPLEMENTATION_PLAN_composer_S0_md_compose.md`, alongside `md compose`** ) `#admission` `#experimental`

Filed 2026-09-01 from the mnemonic-engrave wallet-policy composer Stage 0 plan
(`design/IMPLEMENTATION_PLAN_composer_S0_md_compose.md`), while verifying that
compose-shaped unkeyed templates with inline origins encode.

**Measured on `target/debug/md` at `3b0944fb`:**
```
$ md encode "wsh(or_d(multi(2,@0/48'/0'/0'/2'/<0;1>/*,@1/48'/0'/1'/2'/<0;1>/*,@2/48'/0'/2'/2'/<0;1>/*),and_v(v:sha256(a8a8…a8),after(1383520))))"
chunk-set-id: 0x3ee58
md1f8mjcqs9qjtvyyy5jmpprjjtvyy49gqpsfsxpzrye4m29g4z52329g4q6xvdgtdqavtat
md1f8mjcqs252329g4z52329g4z52329g4z52329g4z52329gdsq9guvq2q8uaha9yndk0
group size: 5 … note: stdout is a keyless descriptor template (no keys)
$ echo $?
0
$ md encode --experimental "<same>"
warning: --experimental relaxed the signature rule. This descriptor has at least one spend path that needs NO key … THE PLATE IS BEARER ACCESS. …
```
**Correction, same day:** the KEYED wsh form encodes too (measured: `--key @0..@2`
+ `--fingerprint`, exit 0, no warning). The gate is per WRAPPER, not per key
state: `Descriptor::from_str` runs the sanity check for `tr` only (the
`parse_template_ext` comment calls it "`from_str`'s tr-only sanity gate"), and
`parse_template_ext` never calls `sanity_check()` itself, so `wsh` and `sh(wsh)`
are never gated. The `tr` form of the same shape IS refused: "template parse
error: miniscript parse failed: All spend paths must require a signature". A
template is not funds-bearing, but it is the artifact the composer hands to the
seating step, and the spec's EXPERIMENTAL gate (composer spec C16, §4b) assumes
the host refuses the shape unless asked. `md compose` (Stage 0) gates it in the
library (`Experimental::KeylessPath`) and in the CLI; `md encode` should agree
on the unkeyed input: same refusal wording, same `--experimental` relaxation,
same warning. Rust first; the fork's `sysw`/`md` admission mirrors it later.

### `md-descriptor-address-template-lack-experimental` — `md descriptor --template` and `md address --template` parse under the minting disposition and now refuse a signature-free spend path, but have no `--experimental` opt-out (repo: **descriptor-mnemonic**; owning phase: **next md-cli patch after the composer's Stage 0 merge; does NOT gate the composer** ) `#admission` `#experimental` `#cli`

Filed 2026-09-02 from the composer Stage 0 whole-diff execution review
(mnemonic-engrave `design/agent-reports/composer-S0-exec-review-r0.md`, I-1).
Measured OLD (`b19dca7b`) vs NEW (`9820e618`): the template `md compose
--experimental --wrapper wsh --path 2of3 --path keyless,sha256=<H>,after=1383520`
prints derives an address with OLD `md address --template … --key …` and is
refused by NEW with "All spend paths must require a signature";
`--experimental` is "unexpected argument" on both verbs (it exists on `encode`,
`verify` and `compose` only). The card-input routes (`md address <chunks>`,
`md descriptor <chunks>`, `md decode`) are unaffected, so nothing engraved is
unreadable — which is why this is a follow-up, not a blocker. **Fix:** thread
`--experimental` through `cmd/build.rs::build_descriptor` (shared by
`descriptor.rs` and `address.rs`) to `parse_template_ext`, with the same loud
bearer-access warning `encode` prints; keep the default refusal.

### `md-codec-unpublishable-while-patched-to-miniscript-master` — crates.io is stuck at 0.42.0 / 0.13.0

- **Surfaced:** 2026-09-17, surveying the constellation for a release while
  preparing a demo. Operator asked whether outdated members could be published.
- **What is true, measured not assumed:**
  - `cargo publish --dry-run -p md-codec` **fails to compile**: no
    `derive_at_index`, no `into_definite`, no `Terminal::SortedMultiA`.
  - The workspace carries `[patch.crates-io] miniscript = { git =
    "rust-bitcoin/rust-miniscript", rev = "ff4732e" }`, and **a `[patch]` never
    carries into a published crate**. A published md-codec would declare
    `miniscript = "13.0.0"` and not build for anyone.
  - Those APIs are still unreleased: crates.io's latest miniscript was
    **13.1.0 (2026-06-09)**, checked 2026-09-17. **Re-checked 2026-11-03:
    the highest is 13.2.0 (2026-10-17); its source still has no
    `derive_at_index`, no `into_definite` and no `Terminal::SortedMultiA`, so
    the conclusion stands.** 13.2.0 does carry the #953 Display fix (as #1039),
    but #910/#915/#911/#929 are still missing. Kept by decision 2026-11-03
    (architect miniscript-13-2): no 13.x port; drop the pin when one release
    carries all four; the toolkit tripwire watches for it.
  - So crates.io is frozen at **md-codec 0.42.0 / md-cli 0.13.0** while the tree
    is at 0.43.0 / 0.15.0.
- **This is NOT merely a packaging nit.** The pin exists for PR #953, which fixes
  `Descriptor`'s `Display` flattening a non-caterpillar taptree —
  `tr(K,{{pk(A),pk(B)},pk(C)})` rendered as `tr(K,{{pk(A),pk(B),pk(C)}})`, which
  **Bitcoin Core rejects**. Dropping the patch to make a publish compile would
  ship a crate that emits descriptors no other wallet can parse. Not publishing
  is the SAFE outcome here, and that is worth stating plainly so a future reader
  does not "fix" it by loosening the pin.
  **Update 2026-11-03:** the Display half of this paragraph is overtaken: 13.2.0
  carries the #953 fix (as #1039), so a crate built on 13.2.0 would emit parseable
  descriptors. Not publishing is still forced, but by the API gap (#910/#915/#911/
  #929 absent from 13.2.0), under which the crate does not compile at all.
- **What is NOT at risk:** the published md-cli 0.13.0 has neither `compose` nor
  `descriptor` (both are newer), so the vulnerable `Display` path is not
  reachable from its CLI surface at all. Verified byte-identical output between
  published 0.13.0 and local 0.15.0 for `decode`, `repair` and `inspect`,
  including on a nested `tr(K,{{pk,pk},pk})` — md-codec renders TEMPLATES with
  its own renderer, and only the CONCRETE descriptor path goes through
  miniscript.
- **Options, in the order I would take them:**
  1. **Wait for an upstream release** carrying #953. Cleanest; not in our control.
  2. **Render the concrete descriptor ourselves**, as md-codec already renders
     templates. Removes the #953 coupling and a standing "upstream changed
     Display" risk. Does NOT fully free the crate on its own: rev ff4732e also
     carries #915, which moved `sortedmulti` into a `Terminal`, so the tree is
     coupled to unreleased upstream INTERNALS in a second way.
  3. Publish a renamed miniscript fork — puts this project on the hook for
     maintaining a consensus-adjacent library. Avoid.
  4. Do not publish md-codec/md-cli; ship git installs and release binaries.
     Status quo, and respectable.
- **THE REAL FIX IS A BINARY RELEASE, NOT CRATES.IO** (added 2026-09-17 after
  the operator asked whether the merged PR or the GitHub release covered it):
  - **Publishing against the merged PR is impossible**, tested directly rather
    than remembered: a crate declaring a `git` dependency fails
    `cargo publish --dry-run` with *"the `git` specification will be removed
    from the dependency declaration"*. crates.io strips it. "Merged upstream"
    does nothing until it is RELEASED.
  - **A GitHub release binary sidesteps the whole problem**, because it is
    compiled HERE, where `[patch]` applies — so a released `md` binary carries
    #953. The constraint was only ever about crates.io.
  - But **this repo has no release workflow at all** — only `man-pages.yml`,
    which is why `descriptor-mnemonic-md-cli-v0.14.0` ships nothing but
    `md-man.tar.gz`. Measured across the constellation:

    | release | binaries |
    | --- | --- |
    | `mnemonic-engrave` v0.9.0 | linux amd64/arm64, **macos amd64/arm64**, windows, SHA256SUMS + minisig |
    | `mnemonic-secret` ms-cli-v0.18.0 | linux musl x86_64/aarch64 only |
    | `descriptor-mnemonic` md-cli-v0.14.0 | **man pages only** |

  - **Proposed:** model a release workflow on `mnemonic-engrave`'s
    `.github/workflows/release.yml`, whose 3-runner matrix is already proven —
    ubuntu builds native x86_64 plus cross aarch64, `macos-latest` builds both
    Apple targets via `rustup target add`, windows builds msvc. Add macOS
    targets to `ms` while there. That removes "install Rust first" for every
    user and makes the crates.io freeze cosmetic.
- **Status:** open.
- **Tier:** release-engineering. Not blocking anything shipped; blocks only
  `cargo install md-cli` being current — and a binary release would make even
  that moot.

### `encode-time-policy-reaches-decode-via-the-encoding-id` — a new admission rule retroactively makes older cards UNREADABLE (repo: **descriptor-mnemonic**; owning phase: next md-codec cycle — treat as blocking for any new encode-side refusal)

**Filed 2026-09-19**, found while adopting md-codec 0.44 in the toolkit.

**The chain, traced not guessed:**

```
chunk::reassemble  ->  compute_md1_encoding_id  ->  encode_payload  ->  validate_*
   (DECODE)                 (identity.rs:40)          (encode.rs:118)
```

`reassemble` recomputes the md1 encoding id to verify the chunk set, and that
recomputation goes through the full ENCODE path — including every admission
validator. So an encode-time POLICY refusal added today makes every previously
engraved card of that shape **stop decoding**, retroactively.

**This is not hypothetical.** 0.43's `OriginKeyContradiction` did exactly that to
any multi-chunk card carrying two WIF slots (`[00000000/m]` on both). The
specific instance is fixed in 0.44.1 by exempting the absent-fingerprint
sentinel — but the CLASS is still open, and it will recur the next time an
encode-side rule is added, which this codec has done three times in two
releases (`DuplicateKeySlots`, `OriginKeyContradiction`,
`RelativeTimelockTruncated`).

**Why it matters more here than in most codecs.** The artifact is stamped in
metal. A refusal that fires at MINT is a service — it stops a bad plate being
made. The same refusal firing at READ is the opposite: the plate already exists,
the operator is holding it, and the tool now says the backup is invalid. Several
of this codec's own refusal messages promise the opposite ("The engraved card
remains a faithful backup").

**Shape of the fix.** Identity computation over an EXISTING card must not apply
admission policy — it needs a serialization-only path (`encode_payload_unchecked`
or an `EncodeOpts { validate: false }`), used by `compute_md1_encoding_id` and
anything else on a read path. Admission stays where minting happens. A test that
mints a card under today's rules, adds a new refusal, and asserts the card still
READS would pin it.

**Care required:** the read path must stay byte-identical, since the id is a
hash of the payload — this is a change to WHICH checks run, never to what is
produced.

**RESOLVED 2026-09-19, md-codec 0.44.2.** `compute_md1_encoding_id` serialises
through a new `encode_payload_for_identity`, which applies no admission policy.
Hashing a card that already exists is not minting one. The bytes are unchanged —
every admission check is a pure refusal — so no id, address or wire byte moved.
`tests/mint_policy_does_not_reach_decode.rs` pins the CLASS with a control
(minting is still refused) beside the point (hashing still succeeds), so the
next encode-side rule cannot re-break reads.

- **Status:** ✓ RESOLVED (md-codec 0.44.2). **Tier:** `correctness` / `funds-adjacent` (a backup that
  cannot be read).

### `md-descriptor-network-regtest-renders-mainnet-xpub` — `md descriptor --network regtest` still prints `xpub` keys, which a regtest Core refuses (repo: **descriptor-mnemonic**; owning phase: next md-cli output pass; tier: ux)

**Filed 2026-09-20**, composer fable review r0, lens 3 N-2
(`mnemonic-engrave/design/agent-reports/composer-fable-r0-steel-restore.md`).
Core regtest answers `Multi: key 'xpub6DXuQW…' is not valid`; every Core check
in that review re-versioned the keys by hand. The device is mainnet-only, so
the operator journey is unaffected; a test/regtest journey is. Render the
network's version bytes when `--network` is not mainnet, or refuse the flag.

### `f600-readback-has-no-reachable-input` — the md-cli compose read-back is defence in depth with no live test (repo: **descriptor-mnemonic**; owning phase: whenever the lowering changes; tier: test-infra)

**Filed 2026-09-20** from the fold-A implementation report
(`composer-fable-r0-fold-rust-implementation.md`, §residue). Once md-codec
0.45.0's `validate()` refuses a second key-less path, the F-600 read-back in
`crates/md-cli/src/cmd/compose.rs` — which caught exactly that shape after
lowering — has no known reachable input: mixed absolute lock kinds, 32-slot
`wsh`/`tr`, eight single-key paths, nine-key paths and unsorted variants all
compose cleanly. It stays as the guard for resource limits, repeated keys and
timelock mixing should the lowering ever change, but no CLI input exercises it.
If every gate must have a live test, manufacture one (a synthetic lowering that
exceeds a resource limit) or record that this one is intentionally latent.

### `refugium-q17-unadmitted-split` — md-codec has no chunked form of re-emitting a card that mint policy now refuses (repo: **descriptor-mnemonic**; owning phase: md-codec 0.48.4, mr plan P0)

- **Surfaced:** 2026-09-28, Refugium SPEC §9 Q17 (closed by the owner 2026-09-28): an `mr1` card that already exists must always be readable and printable, including the (0,0) md1 card it carries, even when md's mint policy would refuse that md1. Plan: `design/IMPLEMENTATION_PLAN_split_unadmitted.md` (phase P0 of `bg002h/mnemonic-refugium` `design/IMPLEMENTATION_PLAN_mr_v0_1.md`).
- **Where:** `crates/md-codec/src/chunk.rs` (`split`, `split_unadmitted`, `split_with`); `crates/md-codec/src/encode.rs` (`encode_payload_unadmitted` doc).
- **What:** the single-string unadmitted form already existed (`codex32::wrap_payload(encode_payload_unadmitted(d))`), but `chunk::split` calls the admitting `encode_payload`, so a multi-chunk md1 of a refused shape (F-217, F-218, SPEC §6) could not be re-emitted. md-codec 0.48.4 adds `chunk::split_unadmitted` (re-exported at the root), byte-identical to `split` on every descriptor `split` accepts. Both doc comments now state the rule: re-emitting a card that already exists is not minting, and the mint gate is the caller's job (`mr create` mints through `split`; only its re-emit paths use `split_unadmitted`). Extends the policy of `encode-time-policy-reaches-decode-via-the-encoding-id`. Tests: `crates/md-codec/tests/split_unadmitted.rs`.
- **Why deferred:** not deferred; filed as the md1-side companion of a cross-repo item.
- **Status:** `resolved (md-codec 0.48.4)`
- **Tier:** `cross-repo`
- **Companion:** `bg002h/mnemonic-refugium` `design/FOLLOWUPS.md` entry `mr-md-codec-unadmitted-split` (the primary; the mr work adds it in its M1, with a `Companion:` line back to this entry).

### `refugium-liana-key-per-member` — md-codec's Liana unspendable internal key stays `<0;1>`; the `mr` tool derives per-member keys itself (repo: **descriptor-mnemonic**; note, no md-codec change)

- **Surfaced:** 2026-09-28, Refugium "Build process" thread, while planning md-codec 0.48.4 (`design/IMPLEMENTATION_PLAN_split_unadmitted.md` Change §4).
- **Where:** `crates/md-codec/src/to_miniscript.rs:521-528` (`build_liana_internal_key` doc: "ALWAYS the `<0;1>` derivation, regardless of the wallet's own use-site path", per SPEC §2 step 6).
- **What:** md-codec's kind-1 (Liana unspendable) internal key always derives at `<0;1>`, by md-codec's own spec, independent of any use-site path. The `mr` tool's per-member key derivation is therefore done in `mr` itself, not by changing md-codec.
- **Why deferred:** nothing to change in md-codec; recorded so a later reader does not "fix" `<0;1>` to serve `mr`.
- **Status:** `wont-fix — md-codec's <0;1> is by spec; mr derives per-member keys itself`
- **Tier:** `cross-repo`
- **Companion:** none (a note, not an action item); the mr side is recorded as decision D11 in `bg002h/mnemonic-refugium` `design/IMPLEMENTATION_PLAN_mr_v0_1.md`.

### `fuzz-oracle-unadmitted-nits` — two Nits from the fuzz re-encode oracle review (repo: **descriptor-mnemonic**; owning phase: none, ownerless residue)

- **Surfaced:** 2026-10-11, review of `bb1d63c1` (`design/agent-reports/fuzz-oracle-unadmitted-review.md`), 0C/0I/0M/2N.
- **Where:** `fuzz/fuzz_targets/md1_decode_payload.rs:49-55` and twins in `md1_decode_string.rs` / `md1_reassemble.rs`.
- **What:** (1) the "admitted == unadmitted" assertions can only fire after a future codec change — intended, they guard the documented "same bytes" claim; (2) `(bytes2.clone(), tb2)` allocates on every admitted input; compare by reference instead.
- **Status:** `deferred-minor`
- **Tier:** `nit`

### `m1-miniscript-docs-review-minors` — M1 review Minors/Nits, deferred unfixed (repo: **descriptor-mnemonic**; owning phase: next md patch release, no later than toolkit T3)

- **Surfaced:** 2026-11-03, class D review of PR 45 (`design/agent-reports/review-m1-miniscript-docs.md`): 0C/0I/5M/7N.
- **What:** M1 Cargo.toml "#929 has no clean source marker" sentence (marker `into_plan` exists; md never calls the plan API); M2 `ci.yml` comment dates (vestigial since 2026-04-30, `5350f8a7`) and its "registry-miniscript" sentence; M3 `release.yml:11-16`, `fuzz/Cargo.toml:27-29` and the `md-codec-unpublishable-while-patched-to-miniscript-master` Options item 1 still name #953 as the pin's reason; M4 `to_miniscript.rs:869-889` stale "unimplemented (R5)" error text (full entry text in the report); M5 make the depth-gate text in `upstream-miniscript-taptree-depth2-display-asymmetry` self-contained; N1-N7 as listed in the report (N3: `musig-bip390-encode-support` "latest is 13.1.0", replacement text in the report). Each fix text is in the report, applied and checked in a scratch copy by the reviewer.
- **Status:** `deferred-minor`.

### `md-output-sink-fix-r1-m1-every-binary-scan-misses-plant-g` — every_binary_includes_the_out_module passes plant G (grinder exits 0 with output lost)

- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-md-output-sink-r1.md` M1 (Minor).
- **Where:** `crates/md-cli/tests/output_errors.rs` `every_binary_includes_the_out_module` (section 4 rows).
- **What:** Plant G (the grinder exits 0 with its output lost) passes every row, while section 2 row 8 says the scan pins "0, or 1 with the line". The reviewer's fix also asserts `t.contains("ExitCode::from(out::exit_code(")` (RED on plant G with `... does not take its print macros and its exit code from out.rs`, rc 100; GREEN 9 of 9 on the then-fixed tree); the review's diff is `/scratch/cache/review-fix-md-output-sink/fixg.diff`. Folding it changes the rows' sha256 in section 4.
- **Status:** `deferred-minor`. **Owner:** `md-output-sink-followups`.

### `md-output-sink-fix-r1-m2-ci-workspace-test-line-in-section-7` — section 7 lacks the CI `test` job's own workspace command as a third GREEN line

- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-md-output-sink-r1.md` M2 (Minor).
- **Where:** `design/FIX_md_output_sink.md` section 7 and the gate script.
- **What:** Review ruling on the suite scope: keep the two `-p md-cli` bars and add the CI `test` job's own command `cargo nextest run --locked -j 8 --workspace --all-targets --all-features --no-fail-fast` as a third GREEN line. The reviewer measured **1619 tests run: 1619 passed, 6 skipped** on the tree before the read-only ruling; the count on the folded tree (one more row) is not measured here. Not folded in the r1 fold: the brief files Minors, and the figure needs re-measuring.
- **Status:** `deferred-minor`. **Owner:** `md-output-sink-followups`.

### `md-output-sink-fix-r1-m3-windows-leg-text-cannot-confirm` — "the Windows leg must confirm std's closed-pipe mapping" cannot be confirmed by a leg with no row

- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-md-output-sink-r1.md` M3 (Minor).
- **Where:** `design/FIX_md_output_sink.md` section 9 (Windows item).
- **What:** A CI leg with no row cannot confirm the mapping. Replace with: "std maps `ERROR_BROKEN_PIPE` and `ERROR_NO_DATA` to `BrokenPipe` (`library/std/src/sys/pal/windows/mod.rs`, `decode_error_kind`); the Windows leg shows only that the crate builds and `out::tests` passes."
- **Status:** `deferred-minor`. **Owner:** `md-output-sink-followups`.

### `md-output-sink-fix-r1-m4-closed-reader-rows-linux-only` — the closed-pipe rows are `cfg(target_os = "linux")` though they need only `libc::pipe`

- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-md-output-sink-r1.md` M4 (Minor).
- **Where:** `crates/md-cli/tests/output_errors.rs:14` `#![cfg(target_os = "linux")]`.
- **What:** The macOS legs (ci.yml `cargo test (macos-latest)`, release.yml) run none of the behaviour; a `cfg(unix)` split for the closed-reader rows would cover them. Reviewer: deferrable.
- **Status:** `deferred-minor`. **Owner:** `md-output-sink-followups`.

### `md-output-sink-fix-r1-m5-toolkit-companion-paragraph-above-dangles` — toolkit companion "What" says "(the paragraph above)", which dangles in the toolkit file

- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-md-output-sink-r1.md` M5 (Minor).
- **Where:** `design/FIX_md_output_sink.md` section 8, toolkit companion "What".
- **What:** Delete "(the paragraph above)"; the pointer to section 8 of the document is otherwise equivalent (the paragraph was checked verbatim against the grade's md substitution).
- **Status:** `deferred-minor`. **Owner:** `md-output-sink-followups`.

### `md-output-sink-fix-r1-n1-no-closed-fd-1-row-in-section-2` — section 2 has no `>&-` row

- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-md-output-sink-r1.md` N1 (Nit).
- **Where:** `design/FIX_md_output_sink.md` section 2.
- **What:** std reopens a closed fd 1 on `/dev/null` (`sys/pal/unix/mod.rs` `sanitize_standard_fds`), so the output is dropped and the verb's code returned (matrix column `>&-`); one sentence would record it.
- **Status:** `deferred-minor`. **Owner:** `md-output-sink-followups`.

### `md-output-sink-fix-r1-n2-flush-plant-passes-every-row` — a plant dropping `.and_then(|()| o.flush())` in `stdout_write` passes every row

- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-md-output-sink-r1.md` N2 (Nit).
- **Where:** `crates/md-cli/src/out.rs` `stdout_write`.
- **What:** All md output ends in `\n`, so LineWriter writes it; harmless today.
- **Status:** `deferred-minor`. **Owner:** `md-output-sink-followups`.

### `md-output-sink-fix-r1-n3-manual-paragraph-omits-version` — the manual paragraph says "from a verb or `--help`" and not `--version`

- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-md-output-sink-r1.md` N3 (Nit).
- **Where:** `design/FIX_md_output_sink.md` section 8 (the manual paragraph).
- **What:** True but partial; the text is the grade's and was not changed.
- **Status:** `deferred-minor`. **Owner:** `md-output-sink-followups`.

### `md-output-sink-fix-r1-n4-md-output-sink-entry-lacks-why-deferred` — the `md-output-sink` FOLLOWUPS entry omits the template's `Why deferred` field

- **Surfaced:** 2026-11-13, coordinator `agent-reports/review-fix-md-output-sink-r1.md` N4 (Nit).
- **Where:** `design/FOLLOWUPS.md` `md-output-sink` (block 3.5).
- **What:** The entry is resolved in its own PR, so none applies; acceptable.
- **Status:** `deferred-minor`. **Owner:** `md-output-sink-followups`.

### `md-output-sink-wd-m1-fix-document-whole-set-command-lacks-no-fail-fast` — the FIX document's printed whole-set nextest commands lack `--no-fail-fast`

- **Surfaced:** 2026-11-13, coordinator `agent-reports/whole-diff-md-output-sink-s2.md` M1 (Minor; Check 3).
- **Where:** `design/FIX_md_output_sink.md` section 7 (third bullet) and section 4 (whole-set RED count).
- **What:** As printed the command stops early (`8/11 tests run: 1 passed, 7 failed` on the RED commit); with `--no-fail-fast` it gives `11 tests run: 2 passed, 9 failed`. The gate script passes the flag; a builder following the document gets a wrong count, not a wrong act. Fix: add `--no-fail-fast` after `-j 8` in those commands.
- **Status:** `deferred-minor`. **Owner:** `md-output-sink-followups`.

### `md-output-sink-wd-n1-flush-and-closed-early-return-unobservable` — the flush in `stdout_write` and the `CLOSED` early-return are unobservable today

- **Surfaced:** 2026-11-13, coordinator `agent-reports/whole-diff-md-output-sink-s2.md` N1 (Nit; Check 2).
- **Where:** `crates/md-cli/src/out.rs` `stdout_write`.
- **What:** Plants removing either pass every row: every `print!` in md-cli ends its text with a newline, and `WRITE_ERROR` keeps the first error. Defence in depth, not behaviour.
- **Status:** `deferred-minor`. **Owner:** `md-output-sink-followups`.

### `md-output-sink-wd-m2-file-over-ulimit-f-kills-md-with-sigxfsz` — a stdout file over `ulimit -f` kills md with SIGXFSZ

- **Surfaced:** 2026-11-13, coordinator `agent-reports/whole-diff-ms-output-sink-s1.md` M-2 (Minor), run on this head and it holds.
- **Where:** `crates/md-cli/src/out.rs` (the sink), process start.
- **What:** `bash -c 'ulimit -f 4; md address ... --count 1000 > f'` dies by signal (rc 153) with 4096 bytes written; unchanged by this diff and fails closed (non-zero). Possible fix: ignore SIGXFSZ at start so a file-size limit is a write error like the others.
- **Status:** `deferred-minor`. **Owner:** `md-output-sink-followups`.

### `vendor-freshness-shared` — one shared vendor-freshness gate for five repos

- **Spec:** mnemonic-toolkit `design/SPEC_vendor_freshness_shared.md`.
- **Status:** resolved -- shipped by this PR
- Companion: mnemonic-toolkit design/FOLLOWUPS.md::vendor-freshness-shared

### `md-output-sink` — a stdout or stderr write error panicked (exit 101); `--help`/`--version` exited 0 with the text lost (repo: **descriptor-mnemonic**; owning phase: this PR)

- **Surfaced:** 2026-11-13, the crash sweep's F1 family rule (coordinator `agent-reports/grade-mk-crash-sweep-1.md` Q4) and the md triage (`agent-reports/triage-md-output-errors.md`); graded in `agent-reports/grade-ms-md-output-errors.md`: full stdout, closed reader (`md address … --count 1000 | head -3` panicked 10 of 10), stderr write error and `--help`/`--version` all Important.
- **Where:** every `print!`/`println!`/`eprintln!` of `crates/md-cli/src` and `src/bin/gen_ap2_grind.rs`; clap's `Cli::parse()` in `main.rs`.
- **What:** One stdout path, `src/out.rs` (macros that shadow std's; `gen_ap2_grind` includes the same file): a closed pipe stops the output and keeps the verb's code; any other stdout error prints `md: cannot write the output: <error>` and turns 0, 4 and 5 into 1, keeping 1 and 2; a stderr error is ignored. Rows: `tests/output_errors.rs` and `out::tests`.
- **Companion:** mnemonic-toolkit `design/FOLLOWUPS.md::md-manual-when-stdout-fails` (the `42-md.md` section; it lands with the toolkit PR that pins the first md-cli release carrying this fix).
- **Status:** `resolved d1ba957`
- **Tier:** `cross-repo`

### `md-gen-ap2-grind-installed` — the fixture grinder `gen_ap2_grind` installs with `md` (repo: **descriptor-mnemonic**; owning phase: next md-cli release)

- **Surfaced:** 2026-11-13, md output-error triage section 5 (`agent-reports/triage-md-output-errors.md`).
- **Where:** `crates/md-cli/src/bin/gen_ap2_grind.rs` (auto-discovered: `crates/md-cli/Cargo.toml` declares only `[[bin]] md` and no `autobins = false`).
- **What:** `cargo install … md-cli` (the README's commands and the toolkit's `scripts/install.sh`, which passes no `--bin`) installs this maintainer tool, a 2^32 SHA-256 grind that regenerates `tests/fixtures/seating/v-ap2.txt`, next to `md` in the holder's bin directory. The release archives carry only `md`. Take it out of the default build (`[[bin]] name = "gen_ap2_grind"` with `required-features = ["maintainer-tools"]`, and the fixture's regeneration note updated), and keep `tests/output_errors.rs::every_binary_includes_the_out_module` for whatever stays in `src/bin`.
- **Why deferred:** not a defect in any output (Minor); the output-sink PR routes it through `out.rs` as it ships today.
- **Status:** `open`, Minor.
- **Tier:** `v1+`

### `md-remedies-review-m1` — a serde-free build accepts `--json` and silently prints text (repo: **descriptor-mnemonic**; owning phase: md-cli Minors after md-remedies)

- **Surfaced:** 2026-11-14, coordinator `agent-reports/review-md-remedies-diff.md` M-1.
- **Where:** every md-cli verb with `--json`, in a build without default features.
- **What:** serde-free build: `--json` accepted, listed and silently ignored (exit 0, text output) on every verb that has it. Two unusual conditions: a non-default build plus `--json`. It fails closed for a JSON consumer, which cannot parse the text. Fix shape: refuse `--json` with exit 2 naming the missing feature, as `compile` does for cli-compiler.
- **Status:** `deferred-minor`, Minor.
- **Tier:** `v1+`

### `md-remedies-review-m3` — `md compile`'s README row and `--help` omit the `or` depth bound (repo: **descriptor-mnemonic**; owning phase: md-cli Minors after md-remedies)

- **Surfaced:** 2026-11-14, coordinator `agent-reports/review-md-remedies-diff.md` M-3.
- **Where:** `crates/md-cli/README.md:55` (compile row) and `md compile --help`.
- **What:** both describe compile with no `or` bound. Add to the README row: "A policy nesting more than 8 `or`s (for `--context tap`, inside one taproot leaf) is refused with exit 1; write the alternatives as one `thresh(1,...)`." The toolkit-manual paragraph rides the md pin bump.
- **Status:** `deferred-minor`, Minor.
- **Tier:** `v1+`

### `md-remedies-fold-review-m1` — the origin-less-key row never puts the bare key after an originated one (repo: **descriptor-mnemonic**; owning phase: md-cli Minors after md-remedies)

- **Surfaced:** 2026-11-14, coordinator `agent-reports/review-md-remedies-fold.md` M-1.
- **Where:** `crates/md-cli/tests/printed_remedy_runs.rs:437-448` (`c2_origin_less_key_printed_line_runs`).
- **What:** every origin-less case has the bare key first or alone, so a regression that checks only the first key's origin passes all 21 rows yet prints a failing `--emit commands` line for `sortedmulti(2,<originated>,<bare>)`. The code (`any` over `find_iter`) is right; the row is thin. Fix: add the case `format!("wsh(sortedmulti(2,{B0}/<0;1>/*,{bare_tpub}/<0;1>/*))")` after the existing sortedmulti entry (reviewer's diff, run both ways: `/scratch/cache/review-md-remedies-fold/fix/row-origin-not-first.diff`).
- **Status:** `deferred-minor`, Minor.
- **Tier:** `v1+`

### `gapb-review-m1` — `decode_regular_errors_corrects_a_three_error_word` does not check the correction (repo: **descriptor-mnemonic**; owning phase: md Minors after GAP-B)

- **Surfaced:** 2026-11-17, `design/agent-reports/review-harden-baseline-gapb.md` M1.
- **Where:** `crates/md-codec/tests/baseline_gapb.rs`, `decode_regular_errors_corrects_a_three_error_word`.
- **What:** asserts only `pos.len()==3` and `mag.len()==3`. It kills the :268 mutants, but does not check the correction is right. Fix text: after the asserts, apply the magnitudes at `pos` to a codeword-residue check, or at minimum assert `pos` are distinct and each `< 66`... (the kills do not depend on it).
- **Status:** `deferred-minor`, Minor.
- **Tier:** `v1+`

### `gapb-review-m2` — `inspect_prints_the_three_ids_in_full` takes expected ids from md-codec, not pinned constants (repo: **descriptor-mnemonic**; owning phase: md Minors after GAP-B)

- **Surfaced:** 2026-11-17, `design/agent-reports/review-harden-baseline-gapb.md` M2.
- **Where:** md-cli `inspect_prints_the_three_ids_in_full`.
- **What:** takes expected ids from md-codec's compute_* fns, not pinned hex constants; a regression in the md-codec id derivation would be invisible here (covered by md-codec's own vectors).
- **Status:** `deferred-minor`, Minor.
- **Tier:** `v1+`
- [md-descriptor-keyed-card-network-silent] status=open grade=M kind=funds owner=none filed=2026-11-20 src=coordinator/agent-reports/review-fix-md-address-names-network.md#m4 repo=descriptor-mnemonic :: md descriptor on a keyed md1 card renders xpub/tpub from --network (default mainnet) with no note naming the network; a signet card prints a mainnet xpub descriptor at exit 0.
- [md-address-network-note-template-path-wording] status=open grade=M kind=ux owner=none filed=2026-11-20 src=coordinator/agent-reports/review-fix-md-address-names-network.md#m1 repo=descriptor-mnemonic :: md address network note says "an md1 card does not record its network" on the --template/--key path, where no card is read and --key is version-checked; wording point for the owner.
- [md-bh4-route2-step4-seat-run] status=owed-to-build grade=I kind=funds owner=md-bh-criticals filed=2026-11-22 src=design/agent-reports/review-fix-md-bh4-r3.md#i1 :: FIX 2.3 step 4 and the 2.4 reason list name cmd::build::build_descriptor, which has no from_mk1 and does not seat; the route-2 data proof calls crate::seat::run(&SeatingRequest{phrases: md half strings, from_mk1: step-3 strings, seats: &[], network, cmd: "descriptor"}) as cmd/descriptor.rs:133 does, then renders seating.descriptor with to_miniscript_descriptor_multipath_with_network and compares under N.
- [md-bh4-hardened-alt-row] status=owed-to-build grade=M kind=test owner=md-bh-criticals filed=2026-11-22 src=design/agent-reports/review-fix-md-bh4-r3.md#m1 :: add a FIX row for hardened multipath alts (/<0h;1h>/*) under --emit template: now refused by the 2.0 lexer-error branch, base printed it with a note.
- [md-pre-fix-baseline-override-cards] status=open grade=M kind=input owner=none filed=2026-11-22 src=design/FIX_bh1119_md_placeholder_order.md#2 repo=md :: A card minted before FIX_bh1119_md_placeholder_order from an out-of-order spelling carries a use-site override keyed on @0 and never decodes; its bits still name the wallet (override wins), but no tool reads or re-mints it.
- [md-proptest-use-site-overrides] status=open grade=M kind=test owner=none filed=2026-11-22 src=design/FIX_bh1119_md_placeholder_order.md#3 repo=md :: The md-codec proptest strategies never generate use_site_path_overrides, so no property checks that every slot numbering of a template mints the first-occurrence spelling's card.
- [md-spend-equal-sortedmulti-slot-binding] status=open grade=M kind=ux owner=none filed=2026-11-22 src=design/FIX_bh1119_md_placeholder_order.md#2 repo=md :: md descriptor --verify-against exits 5 (VALUES) for a sortedmulti wallet whose keys are bound to different slot numbers on the two sides, though the wallet is the same.
- [md-decompose-all-doc] status=open grade=M kind=docs owner=none filed=2026-11-22 src=agent-reports/review-fix-md-bh4-r2.md#M4 refs=none repo=md :: `Emit::All` doc and manual `all` text do not say `all` (the default) refuses fixed-path descriptors.
- [md-decompose-mk-admission-mirror] status=open grade=M kind=tooling owner=none filed=2026-11-22 src=design/FIX_bh1119_md_decompose_routes.md#9 refs=mk-record-admission-mirrored-in-md repo=md :: md decompose mirrors two mk-cli key-record rules (no derivation path; depth-1 parent fingerprint) to prove route 2; if mk-codec opens for F-C, consider exporting that admission and calling it instead.
- [md-bh5-r3-i1] status=owed-to-build grade=I kind=tooling owner=md-bh-criticals filed=2026-11-22 src=coordinator/agent-reports/review-fix-md-bh5-r3.md#i1 repo=md :: FIX_bh1119_md_placeholder_order.md section 8: step-2 filters use nextest module paths, count via oneline list, step 4 diffs against merge-base, CI set printed in full; builder commits the gate wrapper with both catalog rows; closed by the GREEN commit that adds scripts/fix-bh1119-md-placeholder-order-gate.sh.
- [md-bh5-erows-hardcoded-scratch] status=open grade=M kind=tooling owner=md-bh-criticals filed=2026-11-22 src=coordinator/agent-reports/review-fix-md-bh5-r2.md#m1 repo=md :: scripts/fix-bh1119-md-placeholder-order-gate-erows.sh:9 uses mktemp -d -p /scratch/cache and exits 2 on a machine without it, e.g. CI; use mktemp -d (honours TMPDIR).
- [md-bh5-erows-no-catalog-row] status=open grade=M kind=tooling owner=md-bh-criticals filed=2026-11-22 src=coordinator/agent-reports/review-fix-md-bh5-r2.md#m2 repo=md :: The erows script has no catalog row; section 8 gives a row only to the wrapper.
- [md-bh5-erows-unused-vars] status=open grade=N kind=tooling owner=md-bh-criticals filed=2026-11-22 src=coordinator/agent-reports/review-fix-md-bh5-r2.md#n1 repo=md :: Unused variables M0 and K2 in the erows script (lines 13-14), copied from red.sh.
- [md-bh5-step0-order-unstated] status=open grade=N kind=docs owner=md-bh-criticals filed=2026-11-22 src=coordinator/agent-reports/review-fix-md-bh5-r2.md#n2 repo=md :: R1 step 0 and R3's Divergent length check both sit after the identity fast path; the order between them for an input with both defects is unstated, so say step 0 first.
- [md60-nextest-count] status=open grade=M kind=test owner=md-bh4 filed=2026-11-22 src=agent-reports/review-md60-s1.md :: finisher quotes 1720 tests, plain "cargo nextest run --locked --workspace" gives 1672; record the exact command.
- [md-decompose-route-reason-double-period] status=open grade=M kind=ux owner=md-bh4 filed=2026-11-22 src=agent-reports/architect-md60-i1-referral.md :: md decompose --emit commands "no mint route" refusal prints ".." after a route reason that ends in "."; fix the join and re-pin d10 and c2_no_mint_route_prints_template_line_only.
- [md-single-print-stale-card-doc-comments] status=open grade=M kind=docs owner=md-build-fold filed=2026-11-22 src=coordinator/agent-reports/review-single-print-md-s1.md#m-1 :: crates/md-cli/src/cmd/mod.rs:29 and :37 doc comments still say "a card copied off the stderr engraving card" though no such card exists; reword to "a card copied from a grouped `--group-size` output".
- [md-ident-hash-depth127-row] status=open grade=M kind=test owner=none filed=2026-11-22 src=coordinator/agent-reports/review-md62.md#minor repo=md :: no row pins that compute_md1_encoding_id of a depth-127 descriptor stays Ok; K3 covers only encode_payload_unadmitted, so a gate on the identity path is caught only via K3's sibling entry.
- [md-bip-reemit-wording] status=open grade=N kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-md62.md#nit repo=md :: BIP "Re-emitting ... does not run this check" is loose: md bytecode re-encodes through the gated encode_payload; say "hashing or comparing".
- [md-encode-typecheck-gate] status=open grade=I kind=funds owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-md-encoder-admission-r1.md#i-2 refs=md-encode-depth-guard repo=md :: encode_payload of a hand-built type-invalid miniscript tree (and_v over two pk) passes the self-decode gate and md decode exits 0, but restore refuses (typecheck); the gate does not type-check.
- [md-encode-admission-review-minors] status=open grade=M kind=docs owner=fix-bh1119-md-encoder-admission filed=2026-11-22 src=coordinator/agent-reports/review-fix-md-encoder-admission-r1.md repo=md :: r1 Minors M-1..M-4 (BIP anchor and insertion point, rustdoc strict caveat, section 4 decompose row, R7/R8 override rows).
- [md-encode-admission-r2-minors] status=open grade=M kind=docs owner=fix-bh1119-md-encoder-admission filed=2026-11-22 src=coordinator/agent-reports/review-fix-md-encoder-admission-r2.md repo=md :: r2 M-1 (name R7/R8 helper dependencies at FIX L156) and N-1..N-4 (mixed run heads L145, long CHANGELOG line L96, "§" for a bold paragraph L65, "rebased" vs merged L205); r1 M-3/N-1 remain open per md-encode-admission-review-minors.
- [md-seat-partition-legacy-mk1] status=open grade=M kind=funds owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mkc-keycard-validation-r1.md#m-4 repo=descriptor-mnemonic :: At the mk-codec 0.6 pin bump, seat/partition.rs:250 order_and_seat returns NoPartition for a decoded legacy mk1 card that breaks R2-R4 (encode_bytecode refuses it; the :241-244 "unreachable" comment becomes false); key the order on KeyCard::canonical_payload_bytes.
- [md-varint-noncanonical-accepted] status=open grade=N kind=input owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B056.md repo=descriptor-mnemonic :: read_varint (md-codec varint.rs:46-57) accepts non-minimal LP4-ext encodings; decode-only wire malleability, no wrong value.
- [md-path-shortcut-coin-type-mainnet] status=open grade=M kind=funds owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B056.md repo=descriptor-mnemonic :: named --path shortcuts (bip44/48/49/84/86, md-cli parse/path.rs:146-150) hardcode coin type 0'; `md encode ... --network testnet --path bip84` records m/84'/0'/0' (md inspect); test networks only.
- [md-chunk-set-id-20-bit] status=open grade=N kind=crypto owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B056.md repo=descriptor-mnemonic :: reassemble verifies a 20-bit content-derived chunk_set_id (chunk.rs:453-462); mk-codec uses a 32-bit cross-chunk hash. Accidental-mix bound 2^-20; widening is a wire change.
- [md-tap-leaf-validator-root-only] status=open grade=N kind=input owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B056.md repo=descriptor-mnemonic :: validate_tap_script_tree (validate.rs:253-279) checks only each leaf's root tag and does not recurse; the doc overstates; node_to_miniscript<Tap> is the real check.
- [md-compile-or-chain-width-unbounded] status=wontfix@architect-md-remedies-review-stops grade=M kind=perf owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B008.md :: md compile bounds one or-chain's depth (MAX_OR_DEPTH 8, compile.rs:49) but not the sum of chains: thresh(2, 4 x 8-deep chains) ran 131 s at rc 0; output correct; the architect ruled no width bound (comment and CHANGELOG only).
- [md-chunk-pad-bits-unchecked] status=open grade=M kind=input owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B012.md :: md1 chunk decode discards the trailing symbol-padding bits unchecked (chunk.rs:408), so a string with non-zero pad bits and a valid checksum is accepted (non-canonical card; same payload, no wrong result).
- [md-kind1-noncanonical-use-site-decodes] status=open grade=M kind=input owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B029.md refs=md-chunk-pad-bits-unchecked :: a kind-1 card at a non-<0;1> use-site is refused at encode (UnspendableUseSiteNotCanonical) but decodes; measured 2026-11-23 at e2c99fca2: md address equals rust-miniscript's derivation of md's rendered tr(xpub/<0;1>/*,{.../<2;3>/*}) at chains 0 and 1, so there is no wrong address, only a non-canonical card accepted.
- [md-compile-lib-unspendable-key-unchecked] status=open grade=N kind=input owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B038.md :: compile_policy_to_template (md-cli compile.rs:109) accepts any unspendable internal key string; only the CLI guard validate_unspendable_key_nums_only (main.rs:943) restricts it to NUMS, and both callers are guarded today.
- [md-descriptor-network-regtest-renders-mainnet-xpub] status=closed@ffe758e0 grade=M kind=ux owner=none filed=2026-09-20 :: md descriptor --network regtest printed xpub keys; now renders tpub and bcrt1p (2026-11-23: closed, GONE at ffe758e0; security sweep step 3 grade).
- [alpha-ci-m1-md] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m1 repo=md :: concurrency group text deviates from the ruling's ${{ github.workflow }}-${{ github.ref }}; many groups use github.run_id so they never cancel on a re-push (harmless; rw/mr/tk push-vs-schedule cases were fixed under I2).
- [alpha-ci-m3-md] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m3 repo=md :: cron table not matched: bitcoind is 17 5 and fuzz is 13 7 (table 15 7); confirm these extras are intended.
- [alpha-ci-m6-md] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m6 repo=md :: bitcoind-differential, cross-tool and fuzz workflows on a default-branch push start a run whose every job is skipped (cosmetic run noise).
- [alpha-ci-m7-md] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m7 repo=md :: fuzz-smoke smoke job has a redundant if (schedule || dispatch) && (schedule || (dispatch && full)), equivalent to the plain gate; simplify.
- [alpha-ci-m8-md] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m8 repo=md :: skipped matrix jobs show unresolved names (test (${{ matrix.os }}), test-nightly); cosmetic.
- [alpha-ci-m6-skipped-run-noise] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=coordinator/agent-reports/review-alpha-ci-1124.md#m6 repo=md :: In md/ms/mk/mt/tk the bitcoind-differential, cross-tool and fuzz workflows on a master push start a run whose every job is skipped (cosmetic run noise); dispatching with full false on the default branch has no downside.
- [alpha-ci-m3-md] status=wontfix@architect-followups-decisions-1124 grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m3 repo=md :: cron table not matched: bitcoind is 17 5 and fuzz is 13 7 (table 15 7); confirm these extras are intended. (2026-11-24: intended: the cron table applies only to a file with no cron; bitcoind 17 5 (122ad7e4) and fuzz 13 7 (e0d0b12b) predate it)
- [md60-nextest-count] status=wontfix@architect-followups-decisions-1124 grade=M kind=test owner=md-bh4 filed=2026-11-22 src=agent-reports/review-md60-s1.md :: finisher quotes 1720 tests, plain "cargo nextest run --locked --workspace" gives 1672; record the exact command. (2026-11-24: the only in-repo count names its command (FIX_bh1119_md_encoder_admission.md:23); the 1720 quote is in a past agent report, a record)
- [md-encode-admission-review-minors] status=wontfix@architect-followups-decisions-1124 grade=M kind=docs owner=fix-bh1119-md-encoder-admission filed=2026-11-22 src=coordinator/agent-reports/review-fix-md-encoder-admission-r1.md repo=md :: r1 Minors M-1..M-4 (BIP anchor and insertion point, rustdoc strict caveat, section 4 decompose row, R7/R8 override rows). (2026-11-24: FIX doc text of a merged FIX (R7 bh_md_i5_at0_use_site_override_refused at head); M-1, M-2, M-4 folded in r2; M-3 decompose text unchanged)
- [md-encode-admission-r2-minors] status=wontfix@architect-followups-decisions-1124 grade=M kind=docs owner=fix-bh1119-md-encoder-admission filed=2026-11-22 src=coordinator/agent-reports/review-fix-md-encoder-admission-r2.md repo=md :: r2 M-1 (name R7/R8 helper dependencies at FIX L156) and N-1..N-4 (mixed run heads L145, long CHANGELOG line L96, "§" for a bold paragraph L65, "rebased" vs merged L205); r1 M-3/N-1 remain open per md-encode-admission-review-minors. (2026-11-24: FIX doc wording of a merged FIX; no code, test or printed text changes)
- [md-bughunt-06-comparison-form-mint-policy] status=open grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m1 repo=md :: comparison_form (seat/compose.rs:169) uses the mint-admission accessor, so --verify-against of a pre-F-218 duplicate-slot card exits 1 DuplicateKeySlots; use the unadmitted serializer and un-ignore compose_bughunt.rs:12 (2026-11-24: regraded M, fails closed).
- [md-bughunt-13-dedupe-display-separators] status=open grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m2 repo=md :: dedupe_strings (seat/input.rs:157) strips whitespace only, so a hyphen-grouped duplicate chunk survives and seating exits 1 with length 109; normalise with strip_display_separators and un-ignore input_bughunt.rs:7 (2026-11-24: regraded M, fails closed).
- [md-remedies-review-m1] status=open grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m3 repo=md :: a --no-default-features build accepts md encode --json and exits 0 with plain text (main.rs:183, encode.rs JSON path cfg-gated); refuse --json centrally when the json feature is off (2026-11-24: regraded M).
- [md-gen-ap2-grind-installed] status=open grade=M kind=supply owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m4 repo=md :: cargo install md-cli also installs the maintainer binary gen_ap2_grind (auto-discovered src/bin; Cargo.toml:18-20 declares only md); set autobins=false or move it to xtask (2026-11-24: regraded M).
- [md-encode-context-ignored] status=open grade=M kind=ux owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m6 repo=md :: md encode TEMPLATE --context tap exits 0 and ignores --context (main.rs:139-140 has no requires=from_policy); make --context require --from-policy, manual 42-md.md in lockstep.
- [md-mk1-file-uppercase-hrp] status=open grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m7 repo=md :: --from-mk1-file refuses an all-uppercase mk1 set as "not an mk1 string" while --from-mk1 accepts it (seat/mod.rs:260 case-sensitive prefix); match the HRP case-insensitively.
- [md-codec-bit-limit-precondition] status=open grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#prior-reports-and-exclusions repo=md :: decode_payload/wrap_payload with total_bits > bytes.len()*8 panic (bitstream.rs:114 debug_assert, slice index in release) instead of returning Err; harden or document (product call open).
- [md-nokey-warning-says-preimage] status=open grade=M kind=funds owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#i8 repo=md :: the --experimental no-key warning (encode.rs:136, decode.rs:113) says "preimage" for a timelock-only branch, and decode --json omits it; base the text on the branch and emit it before decode.rs:62.
- [md-encode-keyed-nokey-says-cannot-spend] status=open grade=M kind=ux owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-md70.md#m-a repo=md :: md encode --experimental on a keyed card with a no-key path prints the no-key warning and then the watch-only "cannot spend" note.
- [md-nokey-warning-before-refusal-false-older] status=open grade=M kind=ux owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-md70.md#m-c repo=md :: the keyless warning prints before the encoder refuses older(N>65535); it states N blocks where consensus reads N&0xffff.
- [md-outw-windows-no-identity] status=open grade=M kind=ux owner=none filed=2026-11-24 src=coordinator/agent-reports/fold-md71-wd-1124.md#1 repo=md :: md --out failure prints no "is unchanged." on Windows (no identity check off unix); add a len+modified() Snap off unix if a Windows holder needs the sentence.
- [md-outw-fix-r2-text-stale] status=open grade=N kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/fold-md71-wd-1124.md#2 repo=md :: FIX_bh1119 R2 rule text says a hop starts with /dev/ or /proc/ but the code also tests each hop's canonical parent joined with its name; reword R2 as whole-diff-md71-s1 M1 proposed.
- [md-outw-gate-step-label] status=open grade=N kind=tooling owner=none filed=2026-11-24 src=coordinator/agent-reports/fold-md71-wd-1124.md#3 repo=md :: the gate script labels the vendor-freshness step 3 while FIX section 7 calls it (2h) (whole-diff-md71-s1 N2); align the label.
- [md-outw-gate-catalog-row] status=open grade=N kind=tooling owner=none filed=2026-11-24 src=coordinator/agent-reports/fold-md71-wd-1124.md#4 repo=md :: the coordinator catalog has no row for scripts/fix-bh1119-md-out-writes-gate.sh (whole-diff-md71-s1 N3); add the catalog row in the coordinator.
- [md-outw-skip-reports-pass] status=open grade=N kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/fold-md71-wd-1124.md#5 repo=md :: o4 and o9 return silently when root or no /dev/full and report PASS (whole-diff-md71-s2 N1); print a skip line.
- [md-outw-gate-notes-only] status=open grade=N kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/fold-md71-wd-1124.md#6 repo=md :: whole-diff-md71-s2 M4 and N2 are notes only (relative CARGO_TARGET_DIR in the gate; the 40-hop bound); no action unless wanted.
- [md-outw-o15d-comment] status=open grade=N kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/rereview-md71-fold-1124.md#nit repo=md :: o15d's comment claims it pins the canonical-parent branch but only o16 does (the hop walk also catches it); reword the comment.
- [md-alias-row-doc-skips-off-linux] status=open grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-md72.md#m1 repo=descriptor-mnemonic :: bh1119_md_out_writes.rs alias_row doc says "Skips off Linux" but only checks /dev/stdout exists; on FreeBSD without fdescfs o15b/o15d/o16 can fail; say "Skips where /dev/stdout is absent".
- [md-proc-branch-unpinned-off-linux] status=open grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-md72.md#m2 repo=descriptor-mnemonic :: the /proc/ prefix branch of names_standard_stream is pinned only on Linux (o15c); a unit test of names_standard_stream("/proc/self/fd/1") would pin it everywhere (optional).
- [md-o15c-comment-cites-run-id] status=open grade=N kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-md72.md#nit repo=descriptor-mnemonic :: the o15c cfg comment cites CI run 45538430838, which will expire.
- [md74-fix-base-column-stale] status=open grade=M kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-md74.md#m1 repo=descriptor-mnemonic :: design/FIX_bh1119_md_out_names_input.md section 4 "base" column is stale against base 38e744ed (rc agree, content does not): n2, n5, n23, n24, n25, n26 differ in file content because #9 is on 38e744ed but the FIX measured 5aab2405. Fix wording: add one sentence under the table, "base column measured at 5aab2405; on main 38e744ed (#9 merged) rows n2, n5, n23-n26 differ in file content, not in exit code; the tests assert the fixed column only."
- [md74-p3-decline-test-name] status=open grade=M kind=test owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-md74.md#m3 repo=descriptor-mnemonic :: cli_p3_decline.rs test fn name still says "exactly_one_crate_item_and_declines_the_other_ten" while it now allows three adopted names; the FIX keeps the name deliberately. Left.
- [md74-p3-decline-doc-width] status=open grade=N kind=docs owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-md74.md#n1 repo=descriptor-mnemonic :: cli_p3_decline.rs module-doc lines 9-10 exceed 100 columns (comments are not reflowed by rustfmt; fmt passes).
- [bh1125-r1-m1-verify-mismatch-no-reason] status=open grade=M kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#m1 repo=descriptor-mnemonic :: md verify now reports MISMATCH (1144 vs 1116 bits) on an existing keyed elided card minted before md#1, with no reason; only --path m passes. Suggestion: when keyed_slots_without_origin(&decoded) is non-empty, hint that the card predates md#1, its origin is not on the card, and md verify --path m compares it as minted.
- [bh1125-r1-m2-named-path-coin-off-mainnet] status=open grade=M kind=funds owner=Brian filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#m2 repo=descriptor-mnemonic :: off mainnet the no-path default writes coin 1' (48'/1'/0'/2') but --path bip48 writes coin 0', so two md-blessed cards with different ids exist for one testnet wallet, and verify misfires the F-582 fingerprint hint. BIP-44/48 say coin 1' for testnets; owner ruled 'use BIP-defined paths' on 2026-11-25. Changing named --path coin off mainnet alters an existing default; awaiting owner.
- [bh1125-r1-m3-changelog-policy-id-off-mainnet] status=resolved 9ecf5b0c grade=M kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#m3 repo=descriptor-mnemonic :: CHANGELOG said the wallet-policy id is unchanged; it changes off mainnet (coin 1'). Reworded to "unchanged on mainnet".
- [bh1125-r1-m4-fill-unannounced] status=open grade=M kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#m4 repo=descriptor-mnemonic :: the canonical-origin fill writes an origin the user never typed, and md#2 checks only the child number at the key's depth (a BIP-49 account key in wpkh with no path passes and the card states 84'/0'/0'). Suggestion: one stderr note per filled slot naming the origin written (the toolkit half prints an info: line).
- [bh1125-r1-m5-render-verbs-refuse-card-wording] status=open grade=M kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#m5 repo=descriptor-mnemonic :: md#3 (and since r1 A2 the bare-@N refusal) also refuses md address --template and md descriptor --template, where nothing is minted, but the message says "a card minted from this template"; the PR body says refusals run only when minting. Align the message wording and the PR body with the code.
- [bh1125-r1-m6-fill-parity-untested] status=open grade=M kind=test owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#m6 repo=descriptor-mnemonic :: the canonical-origin fill in decompose/prove.rs route 1 is untested and changes nothing observable; the md verify fill is covered only incidentally. Add a direct row (a no-path keyed card verifies OK on mainnet and testnet) and either a route-1 row or drop the route-1 parity code.
- [bh1125-r1-m7-bip-must-not-enforced-in-codec] status=open grade=M kind=funds owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#m7 repo=descriptor-mnemonic :: the BIP now says an encoder MUST NOT write a depth-0 origin on a keyed card and a reader MUST NOT present the key at the canonical origin, but md-codec encode_payload still mints keyed depth-0 cards (the toolkit bundle --descriptor and refugium path) and still hashes a keyed depth-0 origin as the canonical one in the wallet-policy id, which the new warning contradicts. Needs a codec-level mint gate (mint-time only; existing cards keep decoding and hashing as today), the Go port, and the toolkit manual 42-md.md printed text. Companion: mnemonic-toolkit design/FOLLOWUPS.md (bundle --descriptor keyed depth-0 origin; 42-md.md printed text) and mnemonic-refugium design/FOLLOWUPS.md (mr-codec mints through md-codec encode_payload); both to be filed citing this entry.
- [bh1125-r1-m8-descriptor-renders-legacy-empty-origin] status=open grade=M kind=funds owner=Brian filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#m8 repo=descriptor-mnemonic :: md descriptor still renders a legacy keyed no-origin key as [fp]xpub661... (depth-0 master header); the warning is on stderr only. Owner direction (NOTES 2026-11-25): keep the render plus a loud warning, consistent with toolkit default #3. The reviewer recommends refusing md descriptor on such a card and pointing to md address. Awaiting owner if that direction should change.
- [bh1125-r1-n1-md6-not-on-descriptor-bytecode] status=open grade=N kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#n1 repo=descriptor-mnemonic :: the md#6 fingerprint note is not printed by md descriptor (which prints [fp/...] origins) nor md bytecode; the missing-origin warning is not printed by md bytecode.
- [bh1125-r1-n2-keyless-decode-shows-m] status=open grade=N kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#n2 repo=descriptor-mnemonic :: for a keyless elided card md decode/md inspect still print "@0: m", though the amended BIP says a depth-0 origin is not the master node. Predates the branch; also the NOTES item "keyless decode still shows @0: m".
- [bh1125-r1-n3-md2-skips-on-expand-error] status=open grade=N kind=code owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#n3 repo=descriptor-mnemonic :: refuse_key_origin_contradiction returns Ok(()) for every slot on any expand_per_at_n error; today only a non-canonical empty origin, which refuse_unrestorable_card refuses later, but a future expansion error would skip md#2 silently.
- [bh1125-r1-n4-reheadered-fixture-labels] status=open grade=N kind=test owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#n4 repo=descriptor-mnemonic :: the re-headered fixtures in cmd_verify, cli_unseatable_template_advisory, h13_* and m5_* carry a child number they were not derived at; label them "synthetic header, not derivable" so nobody reuses them as BIP-48 vectors.
- [bh1125-md3-bare-placeholder-mints-wildcard] status=resolved 6604c88c grade=M kind=funds owner=Brian filed=2026-11-25 src=NOTES 2026-11-25 repo=descriptor-mnemonic :: a bare @N minted as @N/* with a note (md#3). Superseded by the owner ruling of 2026-11-25 (r1 A2): refused at mint, asking for /<0;1>/*; existing cards decode unchanged.
- [bh1125-r1-a1-thresh-k-below-n-skeleton-key] status=resolved a940c035 grade=I kind=funds owner=Brian filed=2026-11-25 src=scratchpad/reviews/seedhammer-review-fable.md#I-1 repo=descriptor-mnemonic :: policy_shape collect treated thresh(k<n) as a conjunction. Superseded by the "any k of n" design (DESIGN_thresh_summary.md, R0/R1 GREEN): in-scope thresh is one any-of entry and KEEPS its SkeletonKey; out-of-scope thresh is refused. Decided by Brian 2026-11-25 22:27Z: design approved with all four recommendations (wording 1-3 as written; 13 hashlocks out; 14 one list for k==n; 5 and(pk,thresh) out); the parked dm-A1 patch was not applied. Must land before seedhammer#29.
- [md-thresh-remedy-compound-alternatives] status=open grade=M kind=ux owner=Brian filed=2026-11-25 src=scratchpad/DESIGN_thresh_summary.md#7a repo=descriptor-mnemonic :: md compile's printed remedy ("Write the alternatives as one thresh(1,...)", crates/md-cli/src/compile.rs:83; toolkit manual 42-md.md) leads to a thresh(1,...) that, when an alternative is compound such as and(pk,older(n)), gets no on-device summary and no coordinator verdict since md-codec 0.49.0. Decide whether the remedy should say so. Companion: none yet (toolkit manual text if changed).
- [md-thresh-hashlock-children] status=open grade=M kind=funds owner=Brian filed=2026-11-25 src=scratchpad/DESIGN_thresh_summary.md#q13 repo=descriptor-mnemonic :: thresh children with a hashlock (the compiler's sjtv:sha256(H), which md encode mints) are refused ("cannot fully display") by choice, not necessity: s:/a: over jtv:<hash> is Wdu and non-malleable. Adding them needs the wording ("1 hashlock" in the inventory, counted like a timelock for "at least m keys"; "anyone who learns the preimage") and an audit of Liana rule L8. The decision is isolated in policy_shape.rs key_b/lock_b/thresh_conditions (a hashlock child is simply not on the list). Decided by Brian 2026-11-25 22:27Z: (a) out now; this entry stays open for later support.
- [md-thresh-multi-children-and-under-and] status=open grade=M kind=funds owner=Brian filed=2026-11-25 src=scratchpad/DESIGN_thresh_summary.md#q5 repo=descriptor-mnemonic :: out of scope in 0.49.0 and so refused: (1) a thresh with multi/sortedmulti/multi_a children (unit-safe: multi is Bdu; e.g. wsh(thresh(2,multi(1,@0,@1),a:multi(1,@2,@3))) lost its key, open question 14); proposed wording "any k of these n: N keys, M groups (each 'any j of m keys')"; (2) a thresh(k<n) under and_v/and_b or as andor X/Y, which the compiler emits for and(pk,thresh(...)); proposed wording "N key(s), and any k of these n: ..." as one entry. Each needs its own type derivation, vectors and the Go port. The summary it lost was false (a conjunction for a threshold); only the key is a real loss. Decided by Brian 2026-11-25 22:27Z: out in 0.49.0, k == n uses the one list (question 14), and(pk,thresh) out (question 5); this entry stays open for later support.
- [md-thresh-measure-in-harnesses] status=open grade=M kind=test owner=none filed=2026-11-25 src=scratchpad/DESIGN_thresh_summary.md#q7 repo=descriptor-mnemonic :: how Liana, Nunchuk and Core read a thresh policy is inferred, not measured. Measure the section 6 vectors (fixtures/policy_shape/cases.json) in the three harnesses and add evidence rows; until then no thresh line reads "imports". Includes R0 N-2 (L13 does not treat an all-keys any-of as a second unlocked threshold) and whether Liana refuses mixed entries the clauses now skip (L3, L12, L13).
- [md-older-units-zero-mints] status=open grade=M kind=funds owner=none filed=2026-11-25 src=scratchpad/reviews/thresh-design-R1.md#N-2 repo=descriptor-mnemonic :: md encode mints older(4194304) (bit 22 set, 0 units: no delay at all), e.g. wsh(thresh(2,pk,s:pk,sln:older(4194304))), while validate_relative_timelocks refuses older(65536). The thresh summary counts it as a timelock (min keys unaffected; pinned in policy_shape_thresh.rs and cases.json as thresh_zero_delay_units_lock). Consider refusing a zero-delay relative lock at mint (mint-time only; existing cards unchanged).
- [bh1125-r2-i1-untyped-tree-summarised] status=resolved ca48a05e grade=I kind=funds owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r2.md#i-1 repo=descriptor-mnemonic :: policy_shape/skeleton summarised and keyed a tree that is not typed miniscript (wsh(or_b(pk(@0),thresh(2,…))), wsh(or_b(pk,pk))), which spends with no signature. Fixed: policy_type_checks (rust-miniscript's type checker in context) gates complete and the key (SkeletonError::NotMiniscript). The type rule is normative for ports: documented on policy_type_checks and recorded per case as `typed` in tests/fixtures/policy_shape/cases.json (17 untyped_* cases). The seedhammer Go port has no type checker and must implement BIP-379's B/V/K/W + z/o/n/d/u rules for md's fragment set (companion: the seedhammer Go port's policy-shape item; Rust leads per the Rust-primary rule). The encoder side stays md-encode-typecheck-gate.
- [bh1125-r2-m1-verify-bare-placeholder-ok] status=open grade=M kind=ux owner=Brian filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r2.md#m-1 repo=descriptor-mnemonic :: md verify (Warn disposition, crates/md-cli/src/cmd/verify.rs:53-59) prints OK for --template 'wpkh(@0)' against a /* card, the pair r1 A2 calls different wallets; the md#3 note explaining the implied /* was deleted, not moved to verify. Suggested: print that note on stderr (exit unchanged) when a template placeholder has no tail. Keeping verify readable for legacy plates is the owner's call.
- [bh1125-r2-m2-true-arm-empty-entry] status=open grade=M kind=funds owner=Brian filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r2.md#m-2 repo=descriptor-mnemonic :: a `1` alternative is an empty entry like a `0` one, so the well-typed anyone-can-spend wsh(or_i(1,thresh(2,…))) is complete and keyed, no "path with no key" clause fires, and the device cannot tell it from the unsatisfiable arm of l:/u:/and_n. Predates the thresh PR (keyless_gated doc: "A `1` branch is missed"); md mints it only with --experimental. Suggested: mark an always-satisfiable arm, or refuse it (complete = false).
- [bh1125-r2-n1-seat-network-temp-race] status=resolved b27d1f7d grade=N kind=test owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r2.md#n-1 repo=descriptor-mnemonic :: crates/md-cli/tests/seat_network.rs named its temp file c8b-<pid>-<tag>.txt, so address_from_mk1_file and descriptor_from_mk1_file (same tag, parallel threads) removed each other's file: the 6 known "No such file or directory" failures. Test-only hygiene fix: the verb is in the name.
- [bh1125-r2-n2-cases-json-parity-only] status=resolved ca48a05e grade=N kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r2.md#n-2 repo=descriptor-mnemonic :: cases.json `shape` is Rust's own output, so the Go port compares against Rust, not the design table. Said so in the generator's header (tests/policy_shape_cases.rs); the independent expectations stay policy_shape_thresh.rs and the verdict test.
- [bh1125-r3-i1-tap-leaf-root-not-b] status=resolved f8b4a675 grade=I kind=funds owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r3.md#i-1 repo=descriptor-mnemonic :: a tap leaf whose root is not B (tr(NUMS,v:pk(@0)), a:/s: leaves, tr(NUMS,{pk(@0),v:pk(@1)}); card md1fajunqq9qpcu49cqps8xjsgqjcysy6hxsr3) was typed, complete and keyed, yet that leaf can never be spent. Fixed: tree_type_checks applies top_level_type_check to every script root, each tap leaf included; 7 untyped_tap_*/tr_* vectors and the card are in cases.json. md encode already refused these templates ("non-T miniscript"), so no mint-side change was needed.
- [bh1125-r3-i1-address-for-unspendable-leaf] status=resolved fcefa832 grade=M kind=funds owner=Brian filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r3.md#i-1 repo=descriptor-mnemonic :: to_miniscript/derive_address (md address, md descriptor) still give an address for a hand-built card with a non-B tap leaf (tr(NUMS,v:pk(@0)) with pubkeys gives bc1pahged8v…), because the conversion wraps a leaf with no top-level check. Predates r2; refusing changes address behaviour for existing cards, so it is the owner's call. DECIDED by Brian 2026-11-26 00:25Z: md address and md descriptor refuse such a card by default and render it only with --allow-invalid-miniscript, with a loud stderr warning (resolved with bh1125-r4-i1-address-for-existing-unspendable-tr).
- [bh1125-r3-m1-rule-doc-narrower-than-rust] status=resolved f8b4a675 grade=M kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r3.md#m-1 repo=descriptor-mnemonic :: policy_type_checks's doc said "BIP-379 types" while Rust also refuses timelock ranges, placement, script size and satisfaction limits. The doc now lists all six rule classes, each with an untyped_* vector, and the NotMiniscript sentence says "(it fails a miniscript type, timelock or script-limit rule)" instead of "(it does not type-check)".
- [bh1125-r3-m2-device-companion] status=open grade=M kind=funds owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r3.md#m-2 repo=descriptor-mnemonic :: the device side of the r2/r3 rule: the seedhammer Go walk mirrors the Rust walk and still shows a summary for an untyped card. Being ported now on bg002h/seedhammer#29 (Rust-first done here, at md-codec 0.49.0); close when #29 lands with the `typed` vectors of cases.json. Companion: the Go-port item on seedhammer#29 (file it in mnemonic-engrave's FOLLOWUPS if #29 does not).
- [bh1125-r3-m3-local-validity] status=resolved f8b4a675 grade=M kind=funds owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r3.md#m-3 repo=descriptor-mnemonic :: tree_type_checks did not run the satisfaction-time checks (at most 201 executed ops and others). It now calls within_resource_limits (check_local_validity) on every script; vector untyped_ops_over_201. Side effect, measured: rust-miniscript counts a thresh with a never-satisfiable child as never satisfiable, so thresh_neg_ori_two_zero is now typed: false (it was already incomplete).
- [bh1125-r3-n2-double-type-check] status=open grade=N kind=code owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r3.md#nit repo=descriptor-mnemonic :: skeleton() calls policy_type_checks and then policy_shape, which calls it again: two rounds of n master-key derivations. Cheap; left as is.
- [bh1125-r4-i1-unsatisfiable-tap-leaf] status=resolved 5ad5a9b2 grade=I kind=funds owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r4.md#i-1 repo=descriptor-mnemonic :: rule 6 (some satisfaction exists) was not checked for tap leaves (rust-miniscript's Tap check_local_consensus_validity reads sat_data only when present), so md encode minted tr(NUMS,and_v(v:pk(@0),0)) and md keyed it. Fixed: the type rule requires Tap::max_satisfaction_size per leaf, and md encode (minting parse only) refuses any never-satisfiable leaf. Chosen: one such leaf among satisfiable leaves is refused too (each leaf is a script, the wsh rule per script), and so is tr(@0,0) although its key path spends.
- [bh1125-r4-i1-address-for-existing-unspendable-tr] status=resolved fcefa832 grade=I kind=funds owner=Brian filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r4.md#i-1 repo=descriptor-mnemonic :: md address / md descriptor still render an address for an EXISTING card whose tap leaves can never be satisfied (or are not B, bh1125-r3-i1-address-for-unspendable-leaf): funds sent there are lost when no other path exists. Waits on Brian's decision card. Decode of existing cards is unchanged; the no-key warning on decode/bytecode was briefly silenced for a card with a dead leaf and a no-key leaf and is restored (bh1125-r5-i1-dead-leaf-silences-no-key-warning). DECIDED by Brian 2026-11-26 00:25Z: refuse by default, render only with the explicit override --allow-invalid-miniscript plus a loud stderr warning that funds may be unspendable or spendable without a signature. Implemented: build::gate_invalid_miniscript (md-codec policy_type_checks) runs in md address and md descriptor on every input (card, seating, template); refusal is CliError::Unsupported, exit 1, nothing on stdout. Reading verbs unchanged.
- [bh1125-r4-i1-dead-branch-shown] status=open grade=M kind=funds owner=Brian filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r4.md#i-1 repo=descriptor-mnemonic :: only whole-script satisfiability is checked, so a never-satisfiable alternative inside a satisfiable script (wsh(or_d(pk(@0),0))) is still shown as a path and keyed. Options: drop or refuse never-satisfiable branches in the walk. Stated in policy_type_checks's doc.
- [bh1125-r4-m1-thresh-off-by-one] status=resolved 5ad5a9b2 grade=M kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r4.md#m-1 repo=descriptor-mnemonic :: the doc misdescribed rust-miniscript's thresh satisfaction analysis. It now states the actual rule (min(k+1, n) satisfiable children; upstream off-by-one at extra_props.rs `if i <= k`), and cases.json pins both sides (thresh_neg_ori_two_zero_2of4 typed, _3of4 not).
- [bh1125-r4-m2-worst-satisfaction] status=resolved 5ad5a9b2 grade=M kind=docs owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r4.md#m-2 repo=descriptor-mnemonic :: the doc now says the op, witness-item and stack limits apply to the worst satisfaction, so a script with one path over a limit is refused whole.
- [bh1125-r5-i1-dead-leaf-silences-no-key-warning] status=resolved 3807b8c2 grade=I kind=funds owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r5.md#i-1 repo=descriptor-mnemonic :: the r4 dead-leaf mint rule also ran in keyless_advisory::needs_no_key's two probe parses, so md decode / decode --json / bytecode on an existing card with a dead leaf and a no-key leaf (md1yqfdsssj5qqcr32v6238qqqqqq587m7pw4u7l9p3) dropped the "spend with NO key" warning, and the keyed variant read "watch-only — cannot spend". Fixed: needs_no_key uses parse_template_signature_probe, the minting parse without the dead-leaf rule; regression tests with both cards. Other read-side callers of the Refuse parse, checked: md decompose (a descriptor, not a card): on a dead-leaf descriptor it now prints the note "`md encode` may not accept this template as printed: … remove it", and `--emit commands` refuses ("no mint route reproduces this descriptor"), both true, since md encode refuses it; measured on tr(@0,and_v(v:older(5),0)). A descriptor that also has a no-key leaf was already refused by decompose's own parse. verify uses Warn (rule not reached); vectors, compile and format/text call the parse only on md's own templates or in tests. needs_no_key was the only path from an existing card.
- [bh1125-r5-m1-changelog-existing-cards-line] status=resolved 3807b8c2 grade=M kind=docs owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r5.md#m-1 repo=descriptor-mnemonic :: the CHANGELOG and FOLLOWUPS said existing cards decode and render as before while the no-key warning was lost; both lines now say what holds.
- [bh1125-r5-n2-refusal-tail] status=resolved 3807b8c2 grade=N kind=ux owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r5.md#n-2 repo=descriptor-mnemonic :: the dead-leaf refusal ended "a wallet with no other path cannot be spent", wrong for tr(@0,0) and a dead leaf beside good leaves; it now ends "it is not a spend path, and md refuses a taproot wallet with any such leaf; remove it".
- [bh1125-r5-dup-slot-summarised-as-k-of-n] status=open grade=M kind=funds owner=Brian filed=2026-11-26 src=seedhammer review (coordinator, r5 fold) repo=descriptor-mnemonic :: one placeholder at two slots of one fragment (multi(2,@0,@0,@1), sortedmulti(2,@0,@0)) is valid miniscript (policy_type_checks does not refuse duplicate keys), so policy_shape summarises it as "2-of-3"/"2-of-2" and skeleton keys it, while the holder of @0 alone signs twice and spends. Mintable today: no. md encode/compose refuse it (N1 R-N1a: "@0 appears at 2 use sites … with the same path expression"; measured on wsh(multi(2,@0/<0;1>/*,@0/<0;1>/*,@1/<0;1>/*))), and two slots holding one key are refused at the codec floor for a keyed card (validate_no_duplicate_key_slots). Reachable: yes, from EXISTING cards. A shipped binary before N1 minted wsh(sortedmulti(2,@0/<0;1>/*,@0/<0;1>/*)) (crates/md-cli/tests/fixtures/n1/r-n1a-keyed.txt, frozen); it decodes, and md shape-key keys it as `wsh(sortedmulti(2,@0/<0;1>/*,@0/<0;1>/*))␟[[]][[0]]␟NotTaproot`. Hand-built cards reach it too. Also a template-only card whose two slots a user later fills with one key (seating refuses cross-slot key reuse; check the device). Options: count distinct placeholders in a multi/thresh entry (k-of-distinct) or refuse the summary when a fragment repeats a slot. Companion: the seedhammer Go port's policy-shape item (seedhammer#29), which raised it.
- [md-address-allow-invalid-miniscript-manual] status=open grade=M kind=docs owner=none filed=2026-11-26 src=Brian decision 2026-11-26 00:25Z repo=descriptor-mnemonic :: new md-cli flag --allow-invalid-miniscript on md address and md descriptor. The toolkit manual chapter docs/manual/src/40-cli-reference/42-md.md needs the flag row and one sentence (exact text drafted in the project's scratchpad, followups/md-address-override-manual.md); the manual's lint.sh flag-coverage fails without it. Companion: mnemonic-toolkit design/FOLLOWUPS.md manual-cli-surface-mirror (primary), to be filed there with the toolkit PR.
- [md-address-allow-invalid-miniscript-gui-schema] status=open grade=M kind=code owner=none filed=2026-11-26 src=Brian decision 2026-11-26 00:25Z repo=descriptor-mnemonic :: the same flag must be added to mnemonic-gui's md schema mirror (address and descriptor subcommands) and its pinned-upstream tag moved when md-cli 0.21.2 is pinned. Companion: mnemonic-gui FOLLOWUPS.md mnemonic-gui-schema-mirror.
- [bh1125-r6-m1-gate-before-keyless-check] status=open DO-FIRST grade=M kind=ux owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r6.md#m-1 repo=descriptor-mnemonic :: on a KEYLESS card the invalid-miniscript gate (cmd/address.rs and cmd/descriptor.rs, build::gate_invalid_miniscript) runs before the is_wallet_policy "keyless TEMPLATE" check: md address on an untyped keyless card (e.g. untyped_review_or_b_thresh) now exits 1 advising --allow-invalid-miniscript, and following that advice prints the WARNING and then the old exit-2 keyless refusal, rendering nothing. All 59 untyped keyless cases.json cards, both verbs. No funds at risk. Fix: move the gate below the is_wallet_policy check in both verbs (a keyless card is never rendered), with a test pinning the order on an untyped keyless card.
- [bh1125-r6-m2-flag-mirrors-owed] status=open grade=M kind=docs owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r6.md#m-2 repo=descriptor-mnemonic :: the toolkit manual row for --allow-invalid-miniscript landed in mnemonic-toolkit #227 at 077f79f with an unreleased marker (md-address-allow-invalid-miniscript-manual: close when #227 merges and the marker drops); the mnemonic-gui md schema mirror is still owed (md-address-allow-invalid-miniscript-gui-schema).
- [bh1125-r6-m3-type-rule-doc-addresses] status=open grade=M kind=docs owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r6.md#m-3 repo=descriptor-mnemonic :: policy_shape.rs:468-469 (policy_type_checks doc, which the Go port reads as the rule's contract) still says "decode, ids, addresses and re-encoding never consult it". True of md-codec's derive_address, but md-cli's address/descriptor now refuse a card that fails it unless --allow-invalid-miniscript (Brian, 2026-11-26). Add that sentence.
- [bh1125-r6-n1-flag-help-lists-fewer-rules] status=open grade=N kind=docs owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r6.md#n-1 repo=descriptor-mnemonic :: the --allow-invalid-miniscript help (main.rs, address and descriptor) lists only untyped trees, non-B leaves and dead tap leaves; the gate also refuses timelock-range, placement and script/satisfaction-limit failures, as the refusal text and the toolkit manual row (#227) already say. Say "for example" or give the full list.
- [bh1125-r6-n2-unsupported-doc-never-invalid] status=open grade=N kind=docs owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r6.md#n-2 repo=descriptor-mnemonic :: CliError::Unsupported's doc (error.rs:79-91) says an unsupported shape is never called "invalid", but the new gate's message reads "unsupported: this card's policy is not valid miniscript". The variant is the one Brian named and the text is accurate; widen the doc or leave it.
- [bh1125-fable-m1-compile-emits-refused-c-wrap] status=open grade=M kind=ux owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-fable.md#m-1 repo=descriptor-mnemonic :: md compile 'or(pk(@0/<0;1>/*),or(pk(@1/<0;1>/*),pk(@2/<0;1>/*)))' --context segwitv0 prints, at exit 0, wsh(t:or_c(pk(@0/..),vc:or_i(pk_h(@1/..),pk_h(@2/..)))), which md encode refuses ("wraps a fragment other than a single key in c:", encode.rs:596-609). Not a regression in what can be backed up (before md#4 the card minted and could never render), but a plain any-one-of-three policy dead-ends between two md verbs. Add a compile-side note, and make the refusal's advice name thresh(1,...) (which compiles to multi(1,...)) instead of or_i(pk(..),pk(..)).
- [bh1125-fable-m2-seating-ignores-elided-keyless-origin] status=open grade=M kind=ux owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-fable.md#m-2 repo=descriptor-mnemonic :: the amended BIP says a decoder MUST resolve a keyless card's depth-0 origin through the canonical origin, and md encode still elides it by default for a keyless canonical wrapper, but md descriptor <card> --from-mk1 does not: wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*)) minted without --path, seated with the two mk1 cards of fixtures/seating/v-ap-row1-e2e.txt (m/48'/0'/0'/2'), refuses "Unfilled slots — @0 [] (no fingerprint declared)"; the --path bip48 mint seats. crates/md-cli/src/seat/ has no reference to the canonical origin. Fails closed and predates the branch; the default keyless mint is a card md's own seating cannot fill. Sits beside bh1125-r1-n2-keyless-decode-shows-m.
- [bh1125-fable-m3-pr-tests-not-ci-features] status=open grade=M kind=process owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-fable.md#m-3 repo=descriptor-mnemonic :: every run the PR body quoted was default-features, while CI runs cargo nextest --workspace --all-targets --all-features (and release builds ship --features cli-compiler), which is how Fable I-1 (11 cli-compiler failures) went unseen. The fold's first --all-features md-cli run was fail-fast and stopped at cmd_compile, so it missed tests/compile.rs::compiler_golden_table (r7 I-A, I-B); after the r7 fold the PR body quotes the complete run (cargo test --locked -j 2 -p md-cli --all-features --no-fail-fast: 1238 passed, 0 failed, 3 ignored, 93 result lines) and the md-codec --no-default-features check; close when the combined end pass's workspace counts (--all-features and default) are quoted there.
- [bh1125-fable-n1-legacy-render-wording] status=open grade=N kind=docs owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-fable.md#n-1 repo=descriptor-mnemonic :: the PR body said the md#1 legacy keyed render in md descriptor "needs Brian's decision", while bh1125-r1-m8-descriptor-renders-legacy-empty-origin records the owner direction (keep the render plus the loud warning). The direction is recorded, not pending; the PR body now says so. Close when the PR opens with that wording.
- [bh1125-r7-mA-toolkit-manual-compile-examples] status=open grade=M kind=docs owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r7.md#m-a repo=descriptor-mnemonic :: since bc0db771 md compile prints BIP 388's canonical tail on a bare policy placeholder (pk(@0) tap -> tr(@0/<0;1>/*)), but mnemonic-toolkit docs/manual/src/40-cli-reference/42-md.md:409-435 still shows bare outputs (# tr(@0), multi_a(2,@0,@1,@2)). The manual-md lint checks flags, not printed text, so nothing catches it. Companion owed in mnemonic-toolkit (fold into the toolkit PR this branch already needs for its printed-text changes).
- [bh1125-r7-nA-canonical-tails-malformed-text] status=open grade=N kind=ux owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r7.md#n-a repo=descriptor-mnemonic :: compile.rs canonical_tails matches @N anywhere, so malformed input is rewritten before it is refused: pk(@0abc) -> @0/<0;1>/*abc ("derivation steps after the multipath group"), pk(foo@0) -> foo@0/<0;1>/* ("base58 encoding error"). Every case fails closed and none mints; only the error message names text the user did not type.
- [bh1125-r7-nB-md-codec-tests-need-derive] status=open grade=N kind=build owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r7.md#n-b repo=descriptor-mnemonic :: cargo check -p md-codec --no-default-features --tests fails: five integration test files already did at c8cde234 (bughunt, compose_crosscheck, coordinator, liana_unspendable, skeleton_key_conformance use derive-only to_miniscript/descriptor_route ungated), and four new on this branch join them (coordinator_thresh, policy_shape_cases, policy_shape_thresh, policy_shape_thresh_props). The lib and its tests build and CI's new step uses --lib. Fix: #![cfg(feature = "derive")] on each such file, then add --tests to the CI check.
- [bh1125-r7-code-docs-check-fix-bh1119] status=open grade=N kind=ci owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r7.md#out-of-scope repo=descriptor-mnemonic :: bash ci/code-docs-check.sh exits 1 on scripts/fix-bh1119-md-out-names-input-gate.sh:32-33, which read design/FIX_bh1119_md_out_names_input/red.sh and expected.txt (docs files under ci/docs-only-paths.txt). Pre-existing: the same two hits and exit 1 at base c8cde234 (checked in a scratch worktree, 2026-11-26); this branch does not touch ci/ or scripts/. Resolve per the script's header: a '- ' rule protecting that design dir, or an exempt entry with the reason.
- [compose-json-preset-key-names-scheme] status=open grade=N kind=api owner=Brian filed=2026-11-26 src=cli-review/scheme-origin-path-plan-2026-11-26.md (project folder) repo=descriptor-mnemonic :: md compose --preset became --scheme (hidden alias --preset kept), but compose --json still names the resolved scheme under the key "preset" ({"name","params"}; cmd/compose.rs, docs/json-schema-v1.md). JSON keys were held in this round as a contract with the GUIs and the toolkit. Rename to "scheme" (or emit both for a release) when the constellation's JSON key round is decided; mnemonic-gui and the toolkit read it.
- [compose-preset-shape-error-prefix] status=resolved-in-this-PR grade=N kind=ux owner=none filed=2026-11-26 src=cli-review/scheme-origin-path-plan-2026-11-26.md (project folder) repo=descriptor-mnemonic :: md-codec's ComposeError::PresetShape displays "preset: <why>" (compose/mod.rs), which md compose --scheme prints as-is (e.g. "preset: decaying tiers must unlock progressively later ..."), while md-cli's own refusals now say "scheme <name>". It names the library concept, not the flag, ; changed to "scheme: <why>" in the same PR after review r1 (md-codec 0.49.0 is unreleased; no consumer matches the string).
- [compose-scheme-flag-mirrors-owed] status=open grade=M kind=docs owner=none filed=2026-11-26 src=cli-review/scheme-origin-path-plan-2026-11-26.md (project folder) repo=descriptor-mnemonic :: md compose --scheme (was --preset, now a hidden alias) needs the toolkit manual chapter docs/manual/src/40-cli-reference/42-md.md and mnemonic-gui's md schema mirror (src/schema/md.rs) updated; both are done in those repos' own PRs of the same round. md gui-schema now lists --scheme. Close when both land. Companions: mnemonic-toolkit manual-cli-surface-mirror, mnemonic-gui mnemonic-gui-schema-mirror.
- [md78-followups-line-edited-in-place] status=open grade=N kind=docs owner=none filed=2026-11-29 src=agent-reports/rv-md78-1129.md#m2 repo=descriptor-mnemonic :: PR #78 edits the compose-preset-shape-error-prefix line in place with status=resolved-in-this-PR and a stray ", ;"; restore it and append a closed@<sha> line after merge.
- [md78-changelog-mdcli-shape-refusal] status=open grade=N kind=docs owner=none filed=2026-11-29 src=agent-reports/rv-md78-1129.md#m1 repo=descriptor-mnemonic :: md-cli 0.21.2 CHANGELOG entry does not mention that decaying-multisig shape refusals now print "scheme: <why>"; only the md-codec entry does.
- [md76-r7-skeleton-doc-derive] status=open grade=M kind=docs owner=none filed=2026-11-29 src=agent-reports/rv-md76-r7folds-1129.md#m1 repo=descriptor-mnemonic :: skeleton.rs:111-113 NotMiniscript rustdoc says every tree gets it without derive; KeysDoNotExpand comes first (README/CHANGELOG fixed in 42d87dd0, rustdoc not).
- [md76-r7-nd-keysdontexpand-test] status=open grade=M kind=test owner=none filed=2026-11-29 src=agent-reports/rv-md76-r7folds-1129.md#m2 repo=descriptor-mnemonic :: add a no-derive test that a card whose keys do not expand returns KeysDoNotExpand, backing the new README sentence.
- [md79-m1] status=open grade=M kind=docs owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-md79-1129.md#m1 repo=md :: docs/verify-reproducibility.md §4 snippet assigns `MINISCRIPT_REV` without `export`, so the §8 toolkit scripts (double-build.sh:109) see it unset and silently use the toolkit's rev; change the §4 line to `export MINISCRIPT_REV=...` or write "`export MINISCRIPT_REV`" in §8.
- [md79-m2] status=open grade=M kind=test owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-md79-1129.md#m2 repo=md :: crates/md-codec/src/readme_doctests.rs i11 checks only `md-codec-v{major}.{minor}.`; a patch bump leaves README pointing at an older tag and the test stays green.
- [md79-n1] status=open grade=N kind=docs owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-md79-1129.md#n1 repo=md :: bip/bip-mnemonic-descriptor.mediawiki:280 still refers to §"Auto-dispatch and v0.x rejection" while the heading at :307 is "Auto-dispatch and safe rejection".
- [md-release-smoke-pin-stale] status=open grade=I kind=tooling owner=md-0221 filed=2026-11-30 src=agent-reports/triage-md-release-0220-1130.md#f1 repo=md :: release.yml:240 pins the --from-policy md1 from before bc0db771 (canonical /<0;1>/* tail, md-cli 0.22.0); release run 46400225659 failed on 4 targets; fix = new pin md1yppqqxpxpgnxj4cqqqqzgq2x0uunlr8zfkk in md release.yml:240 AND mnemonic-engrave scripts/release-workflows/emit.py:110.
- [md-n9-macos-dev-stdout] status=open grade=I kind=input owner=md-0221 filed=2026-11-30 src=agent-reports/triage-md-release-0220-1130.md#f2 refs=md-release-smoke-pin-stale repo=md :: macOS: io-lib same_file stats the path /dev/stdout and sees no regular file, so `md encode --in F --out /dev/stdout >>F` is not refused (n9 red, rc 0 not 8); choose test cfg(target_os=linux) (option A) or an fd test of /dev/stdout and /dev/fd/1 in cmd/mod.rs:200 (option B); the shared fix is in mnemonic-io-lib path_identity (mk/ms/mt share the limit, untested there).
- [md-macos-not-in-push-ci] status=open grade=M kind=tooling owner=md-0221 filed=2026-11-30 src=agent-reports/triage-md-release-0220-1130.md#process refs=md-n9-macos-dev-stdout repo=md :: md ci.yml runs macOS and Windows tests only in test-nightly and release.yml only on tags, so a tag is the first run of the macOS suite and the 5-target smoke; add a pre-tag release.yml workflow_dispatch (tag empty, plus sign_dry_run=true) and ci.yml full=true rehearsal to cut-release.sh, or run macOS on push.
- [md-aarch64-smoke-skipped] status=open grade=N kind=tooling owner=none filed=2026-11-30 src=agent-reports/triage-md-release-0220-1130.md#f1 repo=md :: linux-aarch64 is cross-built and its smoke step is skipped (release.yml:219), so its green means only that it compiled; run the smoke under qemu-user or say so in the job name.
- [md-from-policy-pin-untested] status=open grade=N kind=test owner=none filed=2026-11-30 src=agent-reports/triage-md-release-0220-1130.md#f1 repo=md :: no md test pins the --from-policy md1 output (only the release smoke does); add a cli-compiler-feature test of `encode --from-policy` for the or(pk,and(pk,older)) policy.
- [md-x3-stream-alias-macos] status=open grade=M kind=input owner=none filed=2026-11-30 src=design/FIX_md_macos_out_stdio_alias.md#2 refs=md-n9-macos-dev-stdout repo=md :: macOS: md encode --json --out /dev/stdout >F is not refused by X3 (Linux refuses: the path stat of /dev/stdout is F), because X3 still compares Endpoint::Path(--out); the output is the JSON and the card both in F, so whether to refuse there needs a ruling under expressive-output-permissive-input before any change.
- [md-input-stream-alias-macos] status=open grade=M kind=input owner=none filed=2026-11-30 src=design/FIX_md_macos_out_stdio_alias.md#2 refs=md-n9-macos-dev-stdout repo=md :: macOS: an input spelled as a stream (md encode --in /dev/stdin --out X <X, --from-mk1-file /dev/fd/3 3<K with stdout or --out onto K) is not matched by X1 or X2, because io-lib reduces a Path input by path stat; Linux refuses these; the fix is the io-lib path_identity change (mnemonic-engrave io-lib-stdio-alias-identity).
- [md-release-smoke-pin-stale] status=closed@8e38172b0a4dce1936883745f5ffed8d1c8cb3ae grade=I kind=tooling owner=md-0221 filed=2026-11-30 src=agent-reports/triage-md-release-0220-1130.md#f1 repo=md :: release.yml:240 pins the --from-policy md1 from before bc0db771 (canonical /<0;1>/* tail, md-cli 0.22.0); release run 46400225659 failed on 4 targets; fix = new pin md1yppqqxpxpgnxj4cqqqqzgq2x0uunlr8zfkk in md release.yml:240 AND mnemonic-engrave scripts/release-workflows/emit.py:110. (2026-12-01: closed by md#83, 8e38172)
- [md-n9-macos-dev-stdout] status=closed@c1d7ceb1576bff74f22e4d9c7a6b1f6ea739e10d grade=I kind=input owner=md-0221 filed=2026-11-30 src=agent-reports/triage-md-release-0220-1130.md#f2 refs=md-release-smoke-pin-stale repo=md :: macOS: io-lib same_file stats the path /dev/stdout and sees no regular file, so md encode --in F --out /dev/stdout >>F is not refused; closed by md#84 option B (fd test of /dev/stdout and /dev/fd/1); the shared fix stays under io-lib-stdio-alias-identity. (2026-12-01: closed by md#84, c1d7ceb)
- [md-windows-gen-man-nonexistent-path-test] status=open grade=N kind=test owner=alpha-residue filed=2026-12-01 src=crates/md-cli/tests/exit_codes.rs:153 repo=md :: io_and_missing_features_are_32 expects gen-man --out /proc/nonexistent/man to exit 32; on Windows it exits 0 (the path is created as a relative directory); nightly-only (ci.yml full=true, run 46436618558); make the path invalid on Windows or gate the row to unix. (reports: fix-md-direct-1130.md)
- [md-windows-policy-shape-cases-json-fresh] status=open grade=N kind=test owner=alpha-residue filed=2026-12-01 src=crates/md-codec/tests/policy_shape_cases.rs:405 repo=md :: policy_shape_cases_json_is_fresh fails on Windows (nightly full=true run 46436618558); cause not investigated, probably CRLF line endings in the compared file; normalise newlines or pin eol in .gitattributes. (reports: fix-md-direct-1130.md)
- [md-prs-get-no-ci] status=open grade=N kind=tooling owner=alpha-residue filed=2026-12-01 src=.github/workflows/ci.yml repo=md :: ci.yml triggers only on pushes to main and ci/** (no pull_request trigger), so a PR gets no checks and md#88 was gated locally only (release-md-0221b-1130.md:33); alpha mode allows this, so decide whether to keep it before v1. (reports: release-md-0221b-1130.md)
- [md-deadcode-readset-digests-bitreader-exhausted] status=open grade=M kind=tooling owner=none filed=2026-12-01 src=crates/md-codec/src/coordinator/mod.rs:178 repo=md :: md-15 is only partly done: ReadSet::DIGESTS (coordinator/mod.rs:178) and BitReader::is_exhausted (bitstream.rs:169) stay because they are pub md-codec API; decide whether the public surface shrinks.
- [md-install-surface-test-text-based] status=open grade=M kind=test owner=none filed=2026-12-01 src=crates/md-cli/tests/install_surface.rs:12 repo=md :: md_is_the_only_installed_binary reads Cargo.toml as text; a cargo metadata check on the target list would be sturdier.
- [md-seat-input-redundant-closure] status=open grade=N kind=tooling owner=none filed=2026-12-01 src=crates/md-cli/src/seat/input.rs:109 repo=md :: `.map(|s| crate::format::text::hex(s))` could be `.map(crate::format::text::hex)` if the types match; clippy passes as is.
- [md-repair-hidden-exit16-note-test] status=open grade=M kind=test owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-repair-hide-md-1201.md:29 repo=md :: the hidden-repair tests never pin the exit-16 (correction applied) path with the note, so a change to only the corrected-path exit would pass; add a row with one corrupted char expecting Some(16) and repair_note::strip(&err).
- [md-fix-dc-g3-gate-list-partial] status=open grade=M kind=docs owner=none filed=2026-12-01 src=refugium-coordinator/coordinator/agent-reports/rv-fix-dc-md-1201.md#m-2 repo=md :: design/FIX_md_deadcode_g3.md section 7 says every ci.yml job but omits RUSTFLAGS=-D warnings (ci.yml:17), the shared-ci and code-docs steps (:121-126), test-nightly, freebsd-compile-gate, musl-check and fuzz-smoke.
- [md-fix-dc-g3-caller-table-mr-vendor] status=open grade=M kind=docs owner=none filed=2026-12-01 src=refugium-coordinator/coordinator/agent-reports/rv-fix-dc-md-1201.md#m-3 repo=md :: design/FIX_md_deadcode_g3.md 1.1 caller table omits mnemonic-refugium vendor/md-codec/src/encode.rs:350 (vendored copy, not a caller).
- [md-fix-dc-g3-red-cells-private-lines] status=open grade=N kind=docs owner=none filed=2026-12-01 src=refugium-coordinator/coordinator/agent-reports/rv-fix-dc-md-1201.md#n-1 repo=md :: design/FIX_md_deadcode_g3.md R1/R2 RED cells cite lines :20/:36 of the author's uncommitted test file.
- [md-fix-dc-g3-v0120-crate-name] status=open grade=N kind=docs owner=none filed=2026-12-01 src=refugium-coordinator/coordinator/agent-reports/rv-fix-dc-md-1201.md#n-2 repo=md :: design/FIX_md_deadcode_g3.md T2 says removed in md-cli v0.12.0 and T3 says md-codec v0.12.0; one wording.
- [md-fix-dc-g3-u4-regenerate] status=open grade=N kind=docs owner=none filed=2026-12-01 src=refugium-coordinator/coordinator/agent-reports/rv-fix-dc-md-1201.md#n-3 repo=md :: design/FIX_md_deadcode_g3.md U4 hand-deletes from expected_gui_schema_inventory.json, which tests/extract_gui_schema.py regenerates; say regenerate and expect only that object gone.
- [md-fix-dc-g3-m1-deprecated-early] status=open grade=N kind=docs owner=none filed=2026-12-01 src=refugium-coordinator/coordinator/agent-reports/rv-fix-dc-md-1201.md#n-4 repo=md :: design/FIX_md_deadcode_g3.md M1 labels render_codex32_grouped deprecated in a toolkit PR that can land before the md-codec release carrying the attribute.
- [md-compile-fail-any-error] status=open grade=N kind=test owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/whole-diff-md91-1201.md#n-1 repo=md :: The render_codex32_grouped compile_fail doc-test passes on any compile error (a typo planted in the block left it ok); the plain companion test covers a rename or removal of the real function, so the guard holds today; optional hardening.
- [md-walk-root-doc-desugar-grouping] status=open grade=M kind=docs owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-docs-g4-md-1201.md#m1 :: crates/md-cli/src/parse/template.rs:1456-1458 walk_root doc groups the `/**` desugar with the toolkit "walker", but in the toolkit the desugar is expand_literal_double_star (parse_descriptor.rs:450), outside walk_root, and md-cli's is desugar_double_wildcard (template.rs:89); name the two desugar functions.
- [md-bch-exhaustive-sweep-doc-line-length] status=open grade=N kind=docs owner=alpha-residue filed=2026-12-01 src=coordinator/agent-reports/rv-docs-g4-md-1201.md#n1 :: crates/md-codec/tests/bch_exhaustive_sweep.rs:22 module-doc line is over-long and wraps awkwardly beside its neighbours; cosmetic.
- [md-windows-gen-man-nonexistent-path-test] status=closed@f254b873 grade=N kind=test owner=alpha-residue filed=2026-12-01 src=crates/md-cli/tests/exit_codes.rs:153 repo=md :: io_and_missing_features_are_32 now blocks gen-man --out under a regular file in a tempdir (exit 32 on every OS) (2026-12-01: fixed by md#93 head f254b873, merged on main as 6ceb9409).
- [md-windows-policy-shape-cases-json-fresh] status=closed@f254b873 grade=N kind=test owner=alpha-residue filed=2026-12-01 src=crates/md-codec/tests/policy_shape_cases.rs:405 repo=md :: policy_shape_cases_json_is_fresh now normalises CRLF to LF before comparing; a content change still fails (2026-12-01: fixed by md#93 head f254b873, merged on main as 6ceb9409).
- [cli-consistency-r9-mr-gui-help-erratum] status=open grade=N kind=docs owner=cli-consistency-revision filed=2026-12-01 src=coordinator/handoffs/coordinator-continuity.md#r9-erratum repo=md :: CLI-Consistency-2026-11-25.md:674 (Part B, identical in all 8 repos' copies) says mr-gui has no -h/--help; it has one (refugium-wallet crates/mr-gui/src/args.rs:90, Mode::Help); -V is still missing. Fix in all 8 copies at the next revision of the standard, not in one repo (coordinator ruling 2026-12-01; owner token is a phase slug for that revision, no existing phase fits).
- [md-fuzz-lock-lags-crate-version] status=open grade=N kind=tooling owner=none filed=2026-12-07 src=coordinator/reports/serde-json-bumps-a-1207.md :: fuzz/Cargo.lock on origin/main (501476e5) has md-codec 0.49.0 while crates/md-codec/Cargo.toml is 0.49.1, so the gate rewrites the tracked lock in the worktree; regenerate and commit it
- [md-file-content-echo] status=closed@8462208a grade=I kind=secret owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-tools-clap-echo-1208.md repo=md :: closed by design/SPEC_v0_15_cli.md R5 (2026-12-08: file and stdin text scrubbed; the mk1-file quote dropped).
- [md-scrub-packaged-words] status=open grade=M kind=ux owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-tools-clap-echo-1208.md repo=md :: md-cli's build.rs reads ../md-codec/src for MD_WORDS; a crates.io or vendored build without it hides more of md-codec's own words as "(not echoed)" (fails closed); confirm the packaged text before the next md-cli publish.
- [md-scrub-hex64-hidden] status=open grade=N kind=ux owner=none filed=2026-12-08 src=coordinator/agent-reports/architect-tools-clap-echo-1208.md repo=md :: MDE-W5 hides a 64-hex value (x-only key, hash) an error shares with an argument, since it has the shape of 256-bit entropy; revisit if users report it.
- [md-scrub-short-values-hidden] status=open grade=N kind=ux owner=none filed=2026-12-08 src=design/SPEC_v0_15_cli.md#r4 repo=md :: a short non-plain argument word an error quotes (older=xu) is now "(not echoed)" (joined-span rule); revisit if users report it.
- [md-echo-slots-split-spaces] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-md97-1208.md repo=md :: tests/no_argv_echo.rs:99 splits each SLOTS row on spaces, so a spaced token is several argv words; build args with {T} as one element.
- [md-mk1-file-scrub-untested] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fold-md97-i1-1208.md repo=md :: tests/no_argv_echo.rs file_and_stdin_text_is_never_printed_back covers --in and stdin but not `descriptor <card> --from-mk1-file`, whose refusal quotes a line; add a row once a card fixture reaches that read.
- [md-in-dash-r18-scrub-token-unasserted] status=open grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-in-dash-stdin-md-1208.md repo=md :: R18 (crates/md-cli/tests/in_dash_stdin.rs:299-307) never asserts the scrubbed text `(not echoed)` that the doc row names, so it passes whenever no echo appears; fix: add `assert!(all.contains("(not echoed)"), "{all}")` (confirm the exact scrub token first).
- [md-in-dash-nine-vs-ten-flags] status=open grade=N kind=docs owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-in-dash-stdin-md-1208.md repo=md :: FIX_in_dash_stdin.md section 3.2/4 and PR #98 body say "nine flags" but the diff changes ten doc-comment sites (decode, verify, inspect, bytecode, repair, encode, decompose `--in`; descriptor and address `--from-mk1-file`; `--verify-against`); fix the doc wording to "ten".
- [md-decode-dash-dash-read-once] status=closed@01ae7ad9 grade=M kind=input owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=mk-md-decode-dash-twice-silent repo=md :: md decode/verify/inspect/bytecode/repair - - read stdin once at exit 0, decompose - - and descriptor --from-mk1-file - --verify-against - failed at 2; refused at 64 with the §6j J2 text (2026-12-09: fixed).
- [md-silent-tty-wait] status=closed@01ae7ad9 grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=constellation-silent-tty-waits repo=md :: every md stdin read at a terminal prints the §6j J3 line; the constellation item stays open for the other tools (2026-12-09: fixed).
- [md-decode-bom-refused] status=closed@01ae7ad9 grade=M kind=input owner=none filed=2026-12-08 src=design/FIX_stdio_contract.md repo=md :: one leading UTF-8 BOM is removed from every md file and stdin read (§6j J4) (2026-12-09: fixed).
- [md-out-dash-is-file] status=closed@01ae7ad9 grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=constellation-out-dash-is-file repo=md :: md encode and md descriptor --emit md1 --out - is stdout, encode --json --out - refused at 64 (§6j J6); the constellation item stays open for the other tools (2026-12-09: fixed).
- [md-out-replace-notice] status=closed@01ae7ad9 grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md refs=constellation-out-replace-notice-unbuilt repo=md :: md prints md: replaced <path> when --out replaces a file, and stdin through - is never the same file as --out (§6j J8) (2026-12-09: fixed).
- [md-manual-same-file-exit-2] status=open grade=M kind=docs owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md#7 repo=mnemonic-toolkit :: 42-md.md lines 30 and 229 say the --out same-file refusal is exit 2; md exits 8 (R69); the §7 lockstep texts fix it in the tk PR.
- [md-descriptor-dash-positional-101] status=open grade=M kind=input owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=md :: md descriptor - --from-mk1-file c.txt < m.txt exits 101 (internal) with md: codec error: chunk set is empty; descriptor and address take - as a literal md1 (stripped to nothing as a separator), not stdin; md descriptor - alone exits 2 does not start with HRP md1.
- [md-encode-stdin-multiline-unnamed] status=open grade=M kind=ux owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md repo=md :: md encode --in - with two template lines on stdin fails with a BIP-388 disjointness text, and a template wrapped over two lines with invalid character; §6j J4's one-record notice was left out of this fix (md does not join lines), so the holder is not told stdin held several lines.
- [md-replace-notice-dev-shm-silent] status=open grade=M kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#m-1 repo=md :: D13 gates md: replaced on names_standard_stream, so replacing a regular file under /dev/shm or /proc/self/cwd is silent; gate on stdio_alias_of being None.
- [md-out-help-stdin-never-counts] status=open grade=M kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#m-2 repo=md :: encode --out help and 42-md.md line 30 say stdin through - never counts, but --out /dev/stdin or /dev/fd/0 against --in - still refuses at 8.
- [md-in-dev-stdin-same-file-unpinned] status=open grade=M kind=test owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#m-3 repo=md :: md encode --in /dev/stdin --out F < F stays exit 8 while --in - replaces F; state it in D12 and pin it.
- [md-in-dash-dash-clap-text] status=open grade=M kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#m-4 repo=md :: md decode --in - - (named a J2 case in §6j J1) keeps clap's 64 conflict text, not the J2 text; log as a narrowing and pin.
- [md-replace-notice-w5-encode] status=open grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#n-1 repo=md :: W5 names only descriptor; encode's chunk-set-id and --experimental advisory also print before md: replaced.
- [md-manual-reading-stdin-indent] status=open grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#n-2 repo=mnemonic-toolkit :: FIX §7 Reading stdin paragraph is printed with list indentation; it starts at column 0 in 42-md.md.
- [md-bom-strip-in-place] status=open grade=N kind=secret owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#secret repo=md :: strip the BOM in place on the read buffer so no second unzeroized copy of the text is made.
- [md-in-dash-dash-clap-placeholder] status=open grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/rereview-fold-md-stdio-1209.md#m-1 repo=md :: D1's `--in - -` narrowing names clap's `[STRINGS]...` text for repair/decompose, which print `[MD1_STRINGS]...` / `[DESCRIPTORS]...`; widen the sentence (doc-only, fold into the FIX PR).
- [md-in-dash-dash-clap-placeholder] status=closed@2e148c29 grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/rereview-fold-md-stdio-1209.md#m-1 repo=md :: D1's `--in - -` narrowing named clap's `[STRINGS]...` text for repair/decompose, which print `[MD1_STRINGS]...` / `[DESCRIPTORS]...`; sentence widened (2026-12-09: fixed).
- [md-repair-dash-dash-deprecation-note] status=open grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/build-stdio-contract-md-1209.md repo=md :: FIX_stdio_contract R5 says `md repair - -` is "as R1", but the standing repair deprecation note prints after the J2 line; the doc row should say so (test pins it).
- [md-fix-doc-nested-backticks-md038] status=open grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/build-stdio-contract-md-1209.md repo=md :: FIX_stdio_contract section 7 quotes `Give `-` once.` with nested single backticks, which markdownlint MD038 rejects; the tk PR uses double-backtick spans.
- [md-shell-word-c1-bidi] status=open grade=M kind=ux owner=none filed=2026-12-10 src=coordinator/agent-reports/review-md99-s2-1209.md#m2 repo=md :: shell_word (and me's) prints C1 controls and bidi overrides in the md: replaced line; treat Unicode Cc and U+202A-202E, U+2066-2069 as unprintable.
- [md-stdio-rows-pty-timeouts] status=open grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/review-md99-s2-1209.md#m3 repo=md :: pty rows R20-R29 use timeout 2/3; raise to 5 so a loaded gate cannot produce a false RED.
- [md-fixdoc-r5-note] status=open grade=N kind=docs owner=none filed=2026-12-10 src=coordinator/agent-reports/review-md99-s2-1209.md#n1 repo=md :: FIX_stdio_contract.md R5 GREEN says as R1, but md repair's standing deprecation note follows the J2 line.
- [md-docs-bip-readme-per-stage-diagnostics] status=open grade=M kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-refresh-md-1212.md#m1 repo=md :: bip/README.md:~22 "Encode and decode pipelines with per-stage diagnostics" has no match for "diagnostic" in crates/md-codec/src; likely a stale pre-v0.30 claim; verify or reword.
- [md-docs-bip-readme-python-bch-claim] status=open grade=M kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-refresh-md-1212.md#m2 repo=md :: bip/README.md:~23 "BCH known-vectors verified against an independent Python implementation" is supported only by CHANGELOG:3573 (v0.3 repin); no Python BCH script in tree and the root README repeats the claim; verify or reword both.
- [md-docs-migration-missing-recent-sections] status=open grade=M kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/docs-refresh-md-1212.md#migration-gap repo=md :: MIGRATION.md newest section covers md-codec 0.43 to 0.48.x and md-cli 0.15 to 0.21.x; it lacks sections for md-cli 0.22.0 (BREAKING exit codes, CHANGELOG:121), md-cli 0.23.0 and md-codec 0.49.0/0.49.1 (Branch non_exhaustive, SkeletonError::NotMiniscript, ComposeError::PresetShape display); author them.
- [md-docs-bip-readme-per-stage-diagnostics] status=closed@ab77281a grade=M kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-refresh-md-1212.md#m1 repo=md :: bip/README.md:~22 "Encode and decode pipelines with per-stage diagnostics" has no match for "diagnostic" in crates/md-codec/src; likely a stale pre-v0.30 claim; verify or reword. (2026-12-12: fixed in the merged docs followups PR, merge ab77281a)
- [md-docs-bip-readme-python-bch-claim] status=closed@ab77281a grade=M kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-refresh-md-1212.md#m2 repo=md :: bip/README.md:~23 "BCH known-vectors verified against an independent Python implementation" is supported only by CHANGELOG:3573 (v0.3 repin); no Python BCH script in tree and the root README repeats the claim; verify or reword both. (2026-12-12: fixed in the merged docs followups PR, merge ab77281a)
- [md-docs-migration-missing-recent-sections] status=closed@ab77281a grade=M kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/docs-refresh-md-1212.md#migration-gap repo=md :: MIGRATION.md newest section covers md-codec 0.43 to 0.48.x and md-cli 0.15 to 0.21.x; it lacks sections for md-cli 0.22.0 (BREAKING exit codes, CHANGELOG:121), md-cli 0.23.0 and md-codec 0.49.0/0.49.1 (Branch non_exhaustive, SkeletonError::NotMiniscript, ComposeError::PresetShape display); author them. (2026-12-12: fixed in the merged docs followups PR, merge ab77281a)
- [md-docs-migration-closed-stdout-windows-caveat] status=open grade=M kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-followups-md-1212.md#m1 repo=md :: MIGRATION.md closed-stdout bullet (`md ... >&-` exits 32) omits the CHANGELOG 0.22.0 caveat that Windows and other non-Unix platforms still lose the output and return the verb's own code; a Windows reader is misled.
- [md-docs-migration-repair-exit-22-new] status=open grade=M kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-followups-md-1212.md#m2 repo=md :: MIGRATION.md repair bullet `(it was 5)` reads as covering exit 22 too; 22 is new (a corrected single string that still does not decode), only 16 and 20 replace 5; incomplete sets and lone chunks (2 -> 16/0) are not mentioned.
- [md-docs-migration-policy-shape-losers-compound] status=open grade=M kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-followups-md-1212.md#m3 repo=md :: MIGRATION.md policy_shape losers list omits the CHANGELOG's last entry, a thresh(1,...) with a compound alternative such as and(pk,older(n)), which is the shape md compile's own remedy text suggests.
- [md-docs-migration-omits-0-22-0-items] status=open grade=N kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-followups-md-1212.md#n1 repo=md :: MIGRATION section omits two CHANGELOG 0.22.0 items (fingerprint privacy warnings; coordinator-note no-verdict text for non-miniscript and thresh policies); deliberate selection is fine, the intro points to the CHANGELOG.
- [md-docs-changelog-not-tagged-wrong] status=open grade=M kind=docs owner=none filed=2026-12-12 src=coordinator/agent-reports/review-docs-followups-md-1212.md#i1 repo=md :: CHANGELOG.md lines 71 and 269 say md-codec 0.49.0 and md-cli 0.22.0 are Not tagged (or published), but tags md-codec-v0.49.0 and descriptor-mnemonic-md-cli-v0.22.0 exist (both peel to e4b37cb1); MIGRATION.md was corrected in the fold, the CHANGELOG lines were not.
- [external-pr-1-hash-terminals] status=closed@5b4d20ad grade=M kind=supply owner=none filed=2026-04-27 src=coordinator/agent-reports/grade-daybreak-miniscript-1213.md#mini-06 repo=descriptor-mnemonic :: rust-bitcoin/rust-miniscript#935 merged as c2b0445 on 2026-05-14; the workspace [patch] pins upstream ff4732e (5b4d20ad, 2026-08-20), which contains #935 and #953; no local fork redirect remains (2026-12-13: closed per Daybreak MINI-06; the pre-#935 translate_hash_fail! methods panicked, measured at 126ecab, so the earlier "graceful WalletPolicyError" correction above was wrong)
- [stdio-runner-relative-bindir] status=open grade=M kind=test owner=none filed=2026-12-13 src=coordinator/agent-reports/review-fixdoc-mini-md-mt-1213.md#m-1 :: design/FIX_stdio_contract.run-rows.sh (md, mk, mt, ms, mr, me) cd's into the row dir before PATH="$bindir:$PATH", so a relative BIN_DIR (e.g. target/debug) names nothing and every row silently runs the installed binary from PATH; absolutize it (`bindir=$(cd "$2" && pwd) ... || exit 2`) so a wrong or relative BIN_DIR runs the build or stops
- [stdio-fixture-bash-func-export] status=closed@3a9a92c5 grade=I kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mini-mdmkmt-s1-1214.md repo=descriptor-mnemonic :: closed for descriptor-mnemonic by the Daybreak miniscript PR (fixture drops BASH_FUNC_* and pins SHELL/BASH_ENV; runner unset -f); still open for me, mr, ms (2026-12-14: per-repo record).
- [stdio-runner-bash-env-preamble] status=open grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mini-mdmkmt-s1-1214.md#m-1 refs=stdio-runner-relative-bindir,stdio-fixture-bash-func-export :: design/FIX_stdio_contract.run-rows.sh (md, mk, mt at the mini heads) runs the caller's BASH_ENV in its own shell before `unset -f`, so a BASH_ENV that exports and `readonly -f`-locks a function named like the binary, or enables expand_aliases and aliases `env`, makes every row run the installed binary (false PASS); re-exec without BASH_ENV first and fail closed on `unset -f`
- [stdio-pins-no-self-test] status=open grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-mini-mdmkmt-s2-1214.md#m1 repo=descriptor-mnemonic :: no committed row asserts the stdio fixture/runner pins: under bash with no BASH_ENV (CI) deleting any one pin still passes every row; a self-test that sets fish SHELL, BASH_ENV and an exported function in its own process and checks the row env is in the report (run on mt: GREEN at head, rc 100 per deleted pin).
- [md-advisory-private-line-parity-daybreak] status=open grade=N kind=ux owner=none filed=2026-12-13 src=coordinator/agent-reports/author-fix-daybreak-ms-callers-1213.md#f-3 repo=descriptor-mnemonic :: md-cli output_advisory.rs:30 PrivateKeyMaterial line (never constructed) and tests/cli_output_class.rs byte_parity_advisory_lines keep the pre-Daybreak text after tk-1 and ms-1 change it; re-sync the copy
- [daybreak-md12-macos-native-run] status=closed@94e6cfee grade=I kind=input owner=daybreak-md-d1 filed=2026-12-14 src=coordinator/agent-reports/grade-daybreak-mdmk-1213.md#n2 refs=md-x3-stream-alias-macos,md-input-stream-alias-macos repo=md :: the three MD-12 rows (encode --in /dev/stdin --out t.txt <t.txt; descriptor --from-mk1-file /dev/fd/3 --out c.txt 3<c.txt; encode --json --out /dev/stdout >f.txt) refuse with rc 8 on Linux base and fix (stdio R77-R79, bh1119 md12a/b/c); close the two macOS trackers only after a ci.yml full=true dispatch shows the tests-only commit 6468dfea RED and the fix head GREEN on macOS. (2026-12-14: macOS RED run 49291053908 fails md12a/b/c on macOS and passes ubuntu; GREEN 49252170645 passes both; closed by md#104 merge.)
- [daybreak-md-same-destination-retire] status=open grade=N kind=tooling owner=none filed=2026-12-14 src=coordinator/agent-reports/grade-daybreak-mdmk-1213.md#md-12 refs=io-lib-stdio-alias-identity repo=md :: md-cli keeps its own stream-alias identity check (same_destination and fd_dev_ino in src/cmd/mod.rs); drop both when io-lib routes stdio_alias_of to fd identity.
- [daybreak-md-descriptor-path-help] status=open grade=N kind=input owner=none filed=2026-12-14 src=coordinator/agent-reports/build-md-d1-1214.md#open-points refs=none repo=md :: `md descriptor --path` also follows the network for named forms but its clap help (main.rs, Descriptor) lacks the N3 sentence "Named forms use coin type 0' on mainnet and 1' on testnet, signet and regtest." that the gui mirror now has; decide whether to add it. (2026-12-14: review-md104 M2 rules the CLI should carry it; CHANGELOG.md:11 also lists only encode, verify and address.)
- [daybreak-md18-noecho-scan-cut] status=open grade=M kind=secret owner=none filed=2026-12-14 src=coordinator/agent-reports/review-md104-1214.md repo=md :: no_argv_echo.rs every_file_and_stdin_read_goes_through_no_echo stops at each file's first #[cfg(test)], hiding seat/mod.rs:81-291 and about 1000 other lines; cut at the first inline test module instead (fix text in the report, S1)
- [daybreak-md-cli-0240-label] status=open grade=N kind=docs owner=none filed=2026-12-14 src=coordinator/agent-reports/review-md104-1214.md repo=md :: md#104 writes "md-cli 0.24.0" into the N1 note, its tests, CHANGELOG and the manual; the release commit must cut exactly md-cli 0.24.0 or reword every copy
- [daybreak-md-r76-retire] status=open grade=N kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-md104-1214.md repo=md :: stdio_contract.rs:574 R76 comment says macOS exits 0, false after MD-12; drop R76's linux cfg and comment, or R76 itself (R77 runs the same command), once the macOS run is green
- [daybreak-md-changelog-typecheck] status=open grade=N kind=docs owner=none filed=2026-12-14 src=coordinator/agent-reports/review-md104-1214.md repo=md :: CHANGELOG says md encode now refuses an untyped policy; 0.23.0 already refused it at parse (rc 2)
- [daybreak-md-zero-delay-tap-thresh-row] status=open grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-md104-1214.md#m3 repo=md :: MD-08 zero-delay gate has no row for a tap leaf or a thresh: plants P19a (Body::Tr => None in validate.rs zero_delay_value) and P19b (drop Body::Variable from its recursion) pass the whole suite; add the review M3 row refuse_zero_wait_inside_a_tap_leaf_and_a_thresh to bh1125_md_mint_refusals.rs (run RED under P19a and P19b).
- [daybreak-md-authoring-truncated-wait-row] status=open grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-md104-1214.md#m4 repo=md :: authoring::encode_payload calls validate_relative_timelocks (authoring.rs:77) but no row sees it (plant P20 passes the whole suite; adopters tk, me, mr would lose the refusal); add the review M4 row a_new_backup_cannot_carry_a_truncated_wait in md-codec tests/authoring.rs mod checked (run RED under P20).
- [daybreak-md-descriptor-network-note-row] status=open grade=M kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/review-md104-1214.md#m5 repo=md :: the md descriptor network note has no row (plants P11a and P11b pass the whole suite; only cmd_address.rs:550 pins the address note); add the review M5 row descriptor_names_the_network_it_rendered_for to bh1125_md_mint_refusals.rs (run RED under P11a and P11b).
- [md-shape-incomplete-reason] status=open grade=M kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/review-md106-1214.md#q5 repo=descriptor-mnemonic :: policy_shape gives one bool, so a port cannot tell a conditionless entry (a 1 anyone can spend) from an unknown fragment; consider a reason field in cases.json and the API.
- [md-tr-nums-no-tree-complete] status=open grade=M kind=funds owner=none filed=2026-12-14 src=coordinator/agent-reports/review-md106-1214.md#m-4 repo=descriptor-mnemonic :: policy_shape calls tr(NUMS) with no taptree complete with zero entries; check whether md mints it and whether the summary should say no spend path exists.
- [bh1125-r2-m2-true-arm-empty-entry] status=closed@8b988d4f grade=M kind=funds owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r2.md#m-2 repo=descriptor-mnemonic :: a `1` alternative is an empty entry like a `0` one, so the well-typed anyone-can-spend wsh(or_i(1,thresh(2,…))) is complete and keyed, no "path with no key" clause fires, and the device cannot tell it from the unsatisfiable arm of l:/u:/and_n. Predates the thresh PR (keyless_gated doc: "A `1` branch is missed"); md mints it only with --experimental. Suggested: mark an always-satisfiable arm, or refuse it (complete = false). (2026-12-14: fixed by md#106, MD-09.)
- [bh1125-r4-i1-dead-branch-shown] status=closed@8b988d4f grade=M kind=funds owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r4.md#i-1 repo=descriptor-mnemonic :: only whole-script satisfiability is checked, so a never-satisfiable alternative inside a satisfiable script (wsh(or_d(pk(@0),0))) is still shown as a path and keyed. Options: drop or refuse never-satisfiable branches in the walk. Stated in policy_type_checks's doc. (2026-12-14: fixed by md#106, MD-09.)
- [md09-dead-conjunct-path-shown] status=open grade=M kind=funds owner=none filed=2026-12-15 src=coordinator/agent-reports/review-daybreak-sh-B1-s1-1215.md#m2 refs=bh1125-r4-i1-dead-branch-shown repo=descriptor-mnemonic :: policy_shape still shows a never-satisfiable path that carries a key: wsh(or_d(pk(@0),and_v(v:pk(@1),0))) and wsh(andor(pk(@0),0,pk(@1))) are typed, minted by split(), complete, and print a 1-key path that cannot spend; the 8b988d4f rule only refuses entries with no conditions. Ports (seedhammer md/policy_shape.go) mirror it.
- [md-refusal-strings-duplicated] status=open grade=M kind=test owner=none filed=2026-12-20 src=coordinator/agent-reports/review-md109-1220.md repo=descriptor-mnemonic :: the three same-file refusal strings (SAME_AS_IN, SAME_AS_MK1, SAME_AS_STDOUT) are duplicated between md-cli tests/stdio_contract.rs and tests/bh1119_md_out_writes.rs; share one definition so the two cannot drift.
- [md-wire-version-set-misstated] status=open grade=M kind=docs owner=none filed=2026-12-22 src=build-md-mt-reader-tests-1222#2 repo=descriptor-mnemonic :: SPEC_v0_30 2.4, the BIP draft and header.rs say the usable versions are 4, 8, 12; the stated reasons leave 6, 10, 14 free too.
- [md-repair-version-6-called-dead] status=open grade=M kind=ux owner=none filed=2026-12-22 src=build-md-mt-reader-tests-1222#2 repo=descriptor-mnemonic :: md repair says no md release reads wire version 6; installed copies will keep saying it if 6 is ever assigned.
- [md-t3-before-set-id] status=open grade=M kind=ux owner=md filed=2026-12-22 src=coordinator/agent-reports/review-versioning-A-s1-1222.md repo=md :: reassemble says "unknown field" before it compares the set id; compare first (text in the report)
- [md-policy-shape-old-versions] status=open grade=M kind=docs owner=md filed=2026-12-22 src=coordinator/agent-reports/review-versioning-A-s1-1222.md repo=md :: policy_shape.rs:127 still describes wire versions 4 and 8
- [md-codex32-test-37-bits] status=open grade=N kind=test owner=md filed=2026-12-22 src=coordinator/agent-reports/review-versioning-A-s1-1222.md repo=md :: codex32.rs:233 test uses the old 37-bit header
- [md-t3-after-later-tlv-fault] status=open grade=N kind=ux owner=md filed=2026-12-22 src=coordinator/agent-reports/review-versioning-A-s1-1222.md repo=md :: an unknown field followed by a broken one is refused with the broken one's text, not T3
- [md-cmd-decode-old-text-comment] status=open grade=N kind=docs owner=versioning filed=2026-12-22 src=coordinator/agent-reports/fold-versioning-A-1222.md repo=md :: tests/cmd_decode.rs:80 quotes the old "wire-format version mismatch" text, which the R66 search finds
- [md-gen-corpus-fails-on-base] status=open grade=M kind=test owner=none filed=2026-12-22 src=coordinator/agent-reports/build-versioning-A-1222.md repo=md :: The fuzz corpus generator gen_corpus fails on the base (before versioning), so its seeds cannot all be regenerated.
- [md-fuzz-seed-overlong-single] status=open grade=N kind=test owner=none filed=2026-12-22 src=coordinator/agent-reports/build-versioning-A-1222.md repo=md :: Fuzz seed wsh_multi_wallet_policy_chunked.md1 is one 238-symbol single string that no reader accepts.
- [md-two-unknown-fields-untested] status=open grade=M kind=test owner=md filed=2026-12-22 src=coordinator/agent-reports/review-versioning-A-s2-1222.md#M-1 repo=md :: no test that a showing command prints a line for each of two unknown fields
- [md-old-cards-row-weak] status=open grade=M kind=test owner=md filed=2026-12-22 src=coordinator/agent-reports/review-versioning-A-s2-1222.md#M-2 repo=md :: versioning_md_old_cards_refused stays green with the version check off
- [md-show-callers-variable] status=open grade=M kind=test owner=md filed=2026-12-22 src=coordinator/agent-reports/review-versioning-A-s2-1222.md#M-3 repo=md :: show-callers test sees only literal true settings of allow_unknown_fields
- [md-kind0-version-precondition] status=open grade=N kind=test owner=md filed=2026-12-22 src=coordinator/agent-reports/review-versioning-A-s2-1222.md#N-3 repo=md :: wire_version()==1 precondition in the kind-0 liana test cannot fail
- [md-o4-tmpdir-hidden-word] status=open grade=N kind=test owner=md filed=2026-12-22 src=coordinator/agent-reports/review-versioning-A-fold-1222.md repo=md :: o4_read_only_dir test fails when TMPDIR shares four letters with "denied"
- [md-readme-command-table-exit-22] status=open grade=N kind=docs owner=md filed=2026-12-22 src=coordinator/agent-reports/fold2-versioning-A-1222.md repo=md :: md-cli README command table still says exit 22 is for "a corrected single string", not a string or set
- [md-old-card-no-keep-note] status=open grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/grade-gui-journey-b-1224.md#old-md1-card-reads-as-bad repo=descriptor-mnemonic :: md 0.25.0 refuses an earlier release's card with the version sentence only; add the toolkit's "keep the card" note
- [md-bh4-route2-step4-seat-run] status=closed@ce7986fa grade=I kind=funds owner=md-bh-criticals filed=2026-11-22 src=design/agent-reports/review-fix-md-bh4-r3.md#i1 :: FIX 2.3 step 4 and the 2.4 reason list name cmd::build::build_descriptor, which has no from_mk1 and does not seat; the route-2 data proof calls crate::seat::run(&SeatingRequest{phrases: md half strings, from_mk1: step-3 strings, seats: &[], network, cmd: "descriptor"}) as cmd/descriptor.rs:133 does, then renders seating.descriptor with to_miniscript_descriptor_multipath_with_network and compares under N. (2026-12-24: decompose/prove.rs:278 runs crate::seat::run; d5_depth2_route1_withheld asserts route 2 printed.)
- [md-repair-refuses-pathless-liana] status=open grade=M kind=ux owner=none filed=2026-12-24 src=design/FOLLOWUPS.md#19731 repo=descriptor-mnemonic :: F-645: md repair refuses or calls unreadable a card md decode reads partially
- [md-checksum-synthetic-text] status=open grade=I kind=input owner=none filed=2026-12-24 src=design/FOLLOWUPS.md#19752 repo=descriptor-mnemonic :: F-646: @i templates verify the checksum over substituted text, so the checksum of the typed text is refused
- [md-derive-address-520-panic] status=open grade=M kind=input owner=none filed=2026-12-24 src=design/FOLLOWUPS.md#19811 repo=descriptor-mnemonic :: F-651: derive_address on sh(sortedmulti) with 16 keys panics in miniscript instead of returning an error
- [render-bare-constant-sugar] status=open grade=M kind=ux owner=none filed=2026-12-24 src=design/FOLLOWUPS.md#308 repo=descriptor-mnemonic :: md still prints bare 0/1 constants (crates/md-codec/src/render.rs:350-357); Coldcard EDGE refuses to import such a text; script and addresses unchanged.
- [md-mk1-file-scrub-untested] status=closed@94e6cfee grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-fold-md97-i1-1208.md repo=md :: tests/no_argv_echo.rs file_and_stdin_text_is_never_printed_back covers --in and stdin but not `descriptor <card> --from-mk1-file`, whose refusal quotes a line; add a row once a card fixture reaches that read. (2026-12-24: 94e6cfee test on md main; backlog-secret-list)
- [netrule-rest-r1-m1-srun-mixed-loop] status=open grade=M kind=ux owner=spec-network-rule-codecs-gui filed=2026-12-24 src=coordinator/agent-reports/review-spec-netrule-rest-r1-1224.md repo=descriptor-mnemonic :: M-1: S-RUN on a keyed md1 with paths at both coin types: its remedy (--network signet) leads to a second refusal that names --network mainnet; for such a card print only the flag sentence.
- [netrule-rest-r1-m5-md-json-refusal] status=open grade=M kind=docs owner=spec-network-rule-codecs-gui filed=2026-12-24 src=coordinator/agent-reports/review-spec-netrule-rest-r1-1224.md repo=descriptor-mnemonic :: M-5: spec rest §3.2 does not say what md address --json prints on the refusal; md's network refusals are plain text on stderr today (measured), mk's are an envelope. Say "plain text, as today".
- [netrule-rest-r3-n1-encode-checks-as-address] status=open grade=N kind=docs owner=spec-network-rule-md filed=2026-12-24 src=coordinator/agent-reports/review-spec-netrule-rest-r3-1224.md#n1 repo=descriptor-mnemonic :: spec rest §3.2 line 94 "md encode with --key checks as md address does" reads against the table, which gives md encode another path source (--path replaces the template); the table and R8d.16 are right.
- [md-bh5-r3-i1] status=closed@d76e7dc9 grade=I kind=tooling owner=md-bh-criticals filed=2026-11-22 src=coordinator/agent-reports/review-fix-md-bh5-r3.md#i1 repo=md :: (2026-12-24: gate wrapper present on origin; proofs/md-bh5-r3-i1.sh)
- [md-encode-typecheck-tr-parse-allowance] status=open grade=M kind=funds owner=none filed=2026-12-24 src=coordinator/agent-reports/review-md-116-s2-1224.md refs=md-encode-typecheck-gate repo=md :: encode_typecheck.rs assert_restores excuses AnalysisError for tr, so a written tr card with a signature-less, malleable or repeated-key leaf that the text parser refuses still passes "whatever is written restores"; confirm toolkit restore rebuilds such a card.
- [md-encode-parser-error-debug-dump] status=open grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-md-116-s2-1224.md repo=md :: md encode 'wsh(v:pk(@0/<0;1>/*))' prints the Debug form of a placeholder key in its template parse error; same on base 5184e2c4.
- [md-cli-typecheck-refusal-untested] status=open grade=N kind=test owner=none filed=2026-12-24 src=coordinator/agent-reports/review-md-116-s2-1224.md repo=md :: No md-cli test goes red with the codec type check removed, and no template tried here reaches the refusal text the md-cli CHANGELOG describes.
- [md-test-common-stale-typecheck-comment] status=open grade=N kind=docs owner=none filed=2026-12-24 src=coordinator/agent-reports/review-md-116-s2-1224.md repo=md :: crates/md-codec/tests/common/mod.rs:1649 still says the encoder does not type-check.
- [md-encode-hardened-wildcard-codec] status=open grade=M kind=funds owner=none filed=2026-12-24 src=coordinator/agent-reports/review-md-116-s1-1224.md refs=md-encode-typecheck-gate repo=md :: md-codec's writers and authoring::validate accept a hardened wildcard use-site (/*h) on a card with xpubs; derive_address then refuses it and toolkit restore refuses it. Older than #116; toolkit bundle prints an advisory. Decide whether the authoring writers refuse it.
- [md-sortedmulti-a-nested-text-stale] status=open grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-md-116-s1-1224.md refs=md-encode-typecheck-gate repo=md :: to_miniscript.rs:983-1005 says sortedmulti_a as a tap leaf "is unimplemented (R5)"; it is implemented, and #116 now shows this text to users of the writers. Only the nested case reaches it. Proposed: "sortedmulti_a must be a whole tap leaf (BIP-387); it cannot appear inside another miniscript fragment"; the comment above it needs the same correction.
- [md-decode-silent-on-untyped-tree] status=open grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/md-encode-typecheck-1224.md refs=md-encode-typecheck-gate repo=md :: md decode, inspect and bytecode print a card whose tree is not valid miniscript without saying so; pinned by reading_verbs_are_unchanged. Needs Brian's ruling and a wording.
- [md-encode-typecheck-gate] status=closed@ee9e3dab2f3ad6dc9d3c4af2c1a24c2a635bc7d0 grade=I kind=funds owner=none filed=2026-11-22 src=coordinator/agent-reports/md-encode-typecheck-1224.md refs=md-encode-depth-guard repo=md :: Every writer of a new card runs policy_type_checks and refuses with Error::NotMiniscript (2026-12-24: fixed in md-codec 0.52.0; pull request 116).
- [md-checksum-marker-path-test] status=open grade=M kind=test owner=none filed=2026-12-24 repo=descriptor-mnemonic :: the tests stay green with strip_typed_checksum removed from parse_template_impl; the marker-template checksum path has no test.
- [md-r8d-rows-signet-and-same-card] status=open grade=M kind=test owner=none filed=2026-12-24 repo=descriptor-mnemonic :: r8d_12 does not assert the signet address tb1qpa7l8h7, r8d_15 does not assert that the card minted with the flag is the same card.
- [md-checksum-refusal-not-echoed] status=open grade=M kind=ux owner=none filed=2026-12-24 repo=descriptor-mnemonic :: a template checksum that is right but typed in capitals or with a trailing space is refused with "expected (not echoed)"; say that the checksum is 8 lowercase characters with nothing after them.
- [md-seat-remedy-test-uses-flag] status=open grade=N kind=test owner=none filed=2026-12-24 repo=descriptor-mnemonic :: seat_network the_printed_remedies_seat adds --accept-coin-type-mismatch to the printed remedy; cards at coin type 0h would keep the remedy tested bare.
- [md-readme-coin-type] status=open grade=N kind=docs owner=none filed=2026-12-24 repo=descriptor-mnemonic :: md-cli README "Network selection" does not name the coin-type refusal or --accept-coin-type-mismatch.
- [md-h2-mainnet-wallet-no-remedy] status=open grade=N kind=ux owner=none filed=2026-12-24 repo=descriptor-mnemonic :: The key-version refusal says only "if the wallet is too, rerun with --network ..."; for a wallet that is not on the key's network (a signer left on the wrong network) it does not say to export the key again. Spec Amendment 8 H2 words; `crates/md-cli/src/parse/keys.rs:118`.
- [md-checksum-synthetic-text] status=closed@7a8fb7fe85c190d5b95e201a186c7cb8f8182f42 grade=I kind=input owner=none filed=2026-12-24 src=design/FOLLOWUPS.md#19752 repo=descriptor-mnemonic :: F-646: @i templates verify the checksum over substituted text, so the checksum of the typed text is refused (2026-12-24: fixed, pull request 117, landed by pull request 118)
- [md-descriptor-keyed-card-network-silent] status=closed@140cb37a grade=M kind=funds owner=none filed=2026-11-20 src=coordinator/agent-reports/review-fix-md-address-names-network.md#m4 repo=descriptor-mnemonic :: md descriptor on a keyed md1 card renders xpub/tpub from --network (default mainnet) with no note naming the network; a signet card prints a mainnet xpub descriptor at exit 0. (2026-12-24: text mode prints a note naming the network, cmd/descriptor.rs:353-362.)
- [md-bh4-hardened-alt-row] status=closed@ce7986fa grade=M kind=test owner=md-bh-criticals filed=2026-11-22 src=design/agent-reports/review-fix-md-bh4-r3.md#m1 :: add a FIX row for hardened multipath alts (/<0h;1h>/*) under --emit template: now refused by the 2.0 lexer-error branch, base printed it with a note. (2026-12-24: row d3h_hardened_multipath_alt_template, tests/bh1119_md_decompose_routes.rs.)
- [md-pre-fix-baseline-override-cards] status=wontfix@SPEC_versioning_v0_1 grade=M kind=input owner=none filed=2026-11-22 src=design/FIX_bh1119_md_placeholder_order.md#2 repo=md :: A card minted before FIX_bh1119_md_placeholder_order from an out-of-order spelling carries a use-site override keyed on @0 and never decodes; its bits still name the wallet (override wins), but no tool reads or re-mints it. (2026-12-24: md1 version 1 reads no earlier card, 3f2e8ea7; no prior users.)
- [md-bip-reemit-wording] status=closed@ec8d8d6b grade=N kind=docs owner=none filed=2026-11-22 src=coordinator/agent-reports/review-md62.md#nit repo=md :: BIP "Re-emitting ... does not run this check" is loose: md bytecode re-encodes through the gated encode_payload; say "hashing or comparing". (2026-12-24: md bytecode now uses encode_payload_unadmitted, so the BIP sentence holds.)
- [md-seat-partition-legacy-mk1] status=closed@c491e776 grade=M kind=funds owner=none filed=2026-11-22 src=coordinator/agent-reports/review-fix-bh-mkc-keycard-validation-r1.md#m-4 repo=descriptor-mnemonic :: At the mk-codec 0.6 pin bump, seat/partition.rs:250 order_and_seat returns NoPartition for a decoded legacy mk1 card that breaks R2-R4 (encode_bytecode refuses it; the :241-244 "unreachable" comment becomes false); key the order on KeyCard::canonical_payload_bytes. (2026-12-24: the order is keyed on canonical_payload_bytes.)
- [md-path-shortcut-coin-type-mainnet] status=closed@140cb37a grade=M kind=funds owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B056.md repo=descriptor-mnemonic :: named --path shortcuts (bip44/48/49/84/86, md-cli parse/path.rs:146-150) hardcode coin type 0'; `md encode ... --network testnet --path bip84` records m/84'/0'/0' (md inspect); test networks only. (2026-12-24: named forms follow --network, parse/path.rs:146-180.)
- [alpha-ci-m6-skipped-run-noise] status=wontfix@dup-of-alpha-ci-m6-md grade=M kind=tooling owner=none filed=2026-11-24 src=coordinator/agent-reports/review-alpha-ci-1124.md#m6 repo=md :: In md/ms/mk/mt/tk the bitcoind-differential, cross-tool and fuzz workflows on a master push start a run whose every job is skipped (cosmetic run noise); dispatching with full false on the default branch has no downside. (2026-12-24: duplicate of alpha-ci-m6-md for md; ms, mk, mt and tk were not checked, so each needs its own line if it has none.)
- [md-bughunt-06-comparison-form-mint-policy] status=closed@140cb37a grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m1 repo=md :: comparison_form (seat/compose.rs:169) uses the mint-admission accessor, so --verify-against of a pre-F-218 duplicate-slot card exits 1 DuplicateKeySlots; use the unadmitted serializer and un-ignore compose_bughunt.rs:12 (2026-11-24: regraded M, fails closed). (2026-12-24: comparison_form uses encode_payload_unadmitted.)
- [md-bughunt-13-dedupe-display-separators] status=closed@140cb37a grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m2 repo=md :: dedupe_strings (seat/input.rs:157) strips whitespace only, so a hyphen-grouped duplicate chunk survives and seating exits 1 with length 109; normalise with strip_display_separators and un-ignore input_bughunt.rs:7 (2026-11-24: regraded M, fails closed). (2026-12-24: seat/input.rs:160 uses strip_display_separators.)
- [md-gen-ap2-grind-installed] status=closed@77c73c7c grade=M kind=supply owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#m4 repo=md :: cargo install md-cli also installs the maintainer binary gen_ap2_grind (auto-discovered src/bin; Cargo.toml:18-20 declares only md); set autobins=false or move it to xtask (2026-11-24: regraded M). (2026-12-24: autobins=false, gen_ap2_grind is an example, test install_surface.rs.)
- [md-nokey-warning-says-preimage] status=closed@d40559b1 grade=M kind=funds owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#i8 repo=md :: the --experimental no-key warning (encode.rs:136, decode.rs:113) says "preimage" for a timelock-only branch, and decode --json omits it; base the text on the branch and emit it before decode.rs:62. (2026-12-24: the text follows the branch and the JSON path emits it.)
- [md-encode-keyed-nokey-says-cannot-spend] status=closed@d40559b1 grade=M kind=ux owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-md70.md#m-a repo=md :: md encode --experimental on a keyed card with a no-key path prints the no-key warning and then the watch-only "cannot spend" note. (2026-12-24: no watch-only note on such a card.)
- [bh1125-r1-m1-verify-mismatch-no-reason] status=closed@140cb37a grade=M kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#m1 repo=descriptor-mnemonic :: md verify now reports MISMATCH (1144 vs 1116 bits) on an existing keyed elided card minted before md#1, with no reason; only --path m passes. Suggestion: when keyed_slots_without_origin(&decoded) is non-empty, hint that the card predates md#1, its origin is not on the card, and md verify --path m compares it as minted. (2026-12-24: the note is printed, cmd/verify.rs:83-97.)
- [md-older-units-zero-mints] status=closed@140cb37a grade=M kind=funds owner=none filed=2026-11-25 src=scratchpad/reviews/thresh-design-R1.md#N-2 repo=descriptor-mnemonic :: md encode mints older(4194304) (bit 22 set, 0 units: no delay at all), e.g. wsh(thresh(2,pk,s:pk,sln:older(4194304))), while validate_relative_timelocks refuses older(65536). The thresh summary counts it as a timelock (min keys unaffected; pinned in policy_shape_thresh.rs and cases.json as thresh_zero_delay_units_lock). Consider refusing a zero-delay relative lock at mint (mint-time only; existing cards unchanged). (2026-12-24: md encode refuses it, exit 8, run.)
- [bh1125-r3-m2-device-companion] status=closed@cfe57cd grade=M kind=funds owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r3.md#m-2 repo=descriptor-mnemonic :: the device side of the r2/r3 rule: the seedhammer Go walk mirrors the Rust walk and still shows a summary for an untyped card. Being ported now on bg002h/seedhammer#29 (Rust-first done here, at md-codec 0.49.0); close when #29 lands with the `typed` vectors of cases.json. Companion: the Go-port item on seedhammer#29 (file it in mnemonic-engrave's FOLLOWUPS if #29 does not). (2026-12-24: sha is in seedhammer; md/policy_shape.go treeTypeChecks, TestPolicyTypeChecksAgreesWithRustCases.)
- [bh1125-r6-m2-flag-mirrors-owed] status=closed@91bd87c grade=M kind=docs owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r6.md#m-2 repo=descriptor-mnemonic :: the toolkit manual row for --allow-invalid-miniscript landed in mnemonic-toolkit #227 at 077f79f with an unreleased marker (md-address-allow-invalid-miniscript-manual: close when #227 merges and the marker drops); the mnemonic-gui md schema mirror is still owed (md-address-allow-invalid-miniscript-gui-schema). (2026-12-24: sha is in mnemonic-gui; the toolkit row has no unreleased marker.)
- [bh1125-fable-m2-seating-ignores-elided-keyless-origin] status=closed@9f0a6317 grade=M kind=ux owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-fable.md#m-2 repo=descriptor-mnemonic :: the amended BIP says a decoder MUST resolve a keyless card's depth-0 origin through the canonical origin, and md encode still elides it by default for a keyless canonical wrapper, but md descriptor <card> --from-mk1 does not: wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*)) minted without --path, seated with the two mk1 cards of fixtures/seating/v-ap-row1-e2e.txt (m/48'/0'/0'/2'), refuses "Unfilled slots — @0 [] (no fingerprint declared)"; the --path bip48 mint seats. crates/md-cli/src/seat/ has no reference to the canonical origin. Fails closed and predates the branch; the default keyless mint is a card md's own seating cannot fill. Sits beside bh1125-r1-n2-keyless-decode-shows-m. (2026-12-24: seating fills the canonical origin; the case in this line seats with exit 0, run.)
- [bh1125-fable-n1-legacy-render-wording] status=wontfix@bh1125-r1-m8 grade=N kind=docs owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-fable.md#n-1 repo=descriptor-mnemonic :: the PR body said the md#1 legacy keyed render in md descriptor "needs Brian's decision", while bh1125-r1-m8-descriptor-renders-legacy-empty-origin records the owner direction (keep the render plus the loud warning). The direction is recorded, not pending; the PR body now says so. Close when the PR opens with that wording. (2026-12-24: PR body wording only; the PR is long merged.)
- [md79-m1] status=closed@82a3c9ac grade=M kind=docs owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-md79-1129.md#m1 repo=md :: docs/verify-reproducibility.md §4 snippet assigns `MINISCRIPT_REV` without `export`, so the §8 toolkit scripts (double-build.sh:109) see it unset and silently use the toolkit's rev; change the §4 line to `export MINISCRIPT_REV=...` or write "`export MINISCRIPT_REV`" in §8. (2026-12-24: the line exports it.)
- [md79-n1] status=wontfix@3f2e8ea7 grade=N kind=docs owner=none filed=2026-11-30 src=coordinator/agent-reports/rv-md79-1129.md#n1 repo=md :: bip/bip-mnemonic-descriptor.mediawiki:280 still refers to §"Auto-dispatch and v0.x rejection" while the heading at :307 is "Auto-dispatch and safe rejection". (2026-12-24: neither the reference nor the heading exists now.)
- [md-x3-stream-alias-macos] status=closed@94e6cfee grade=M kind=input owner=none filed=2026-11-30 src=design/FIX_md_macos_out_stdio_alias.md#2 refs=md-n9-macos-dev-stdout repo=md :: macOS: md encode --json --out /dev/stdout >F is not refused by X3 (Linux refuses: the path stat of /dev/stdout is F), because X3 still compares Endpoint::Path(--out); the output is the JSON and the card both in F, so whether to refuse there needs a ruling under expressive-output-permissive-input before any change. (2026-12-24: md12 rows green on macOS, see daybreak-md12-macos-native-run.)
- [md-input-stream-alias-macos] status=closed@94e6cfee grade=M kind=input owner=none filed=2026-11-30 src=design/FIX_md_macos_out_stdio_alias.md#2 refs=md-n9-macos-dev-stdout repo=md :: macOS: an input spelled as a stream (md encode --in /dev/stdin --out X <X, --from-mk1-file /dev/fd/3 3<K with stdout or --out onto K) is not matched by X1 or X2, because io-lib reduces a Path input by path stat; Linux refuses these; the fix is the io-lib path_identity change (mnemonic-engrave io-lib-stdio-alias-identity). (2026-12-24: md12 rows green on macOS, see daybreak-md12-macos-native-run.)
- [md-manual-same-file-exit-2] status=closed@b7362c9d grade=M kind=docs owner=none filed=2026-12-09 src=design/FIX_stdio_contract.md#7 repo=mnemonic-toolkit :: 42-md.md lines 30 and 229 say the --out same-file refusal is exit 2; md exits 8 (R69); the §7 lockstep texts fix it in the tk PR. (2026-12-24: sha is in mnemonic-toolkit; the manual says exit 8.)
- [md-replace-notice-dev-shm-silent] status=closed@01ae7ad9 grade=M kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#m-1 repo=md :: D13 gates md: replaced on names_standard_stream, so replacing a regular file under /dev/shm or /proc/self/cwd is silent; gate on stdio_alias_of being None. (2026-12-24: gated on stdio_alias_of, cmd/mod.rs:133-137.)
- [md-out-help-stdin-never-counts] status=closed@01ae7ad9 grade=M kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#m-2 repo=md :: encode --out help and 42-md.md line 30 say stdin through - never counts, but --out /dev/stdin or /dev/fd/0 against --in - still refuses at 8. (2026-12-24: help and manual now say so; manual in mnemonic-toolkit b7362c9d.)
- [md-in-dev-stdin-same-file-unpinned] status=closed@6468dfea grade=M kind=test owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#m-3 repo=md :: md encode --in /dev/stdin --out F < F stays exit 8 while --in - replaces F; state it in D12 and pin it. (2026-12-24: pinned by md12a and stdio R77.)
- [md-in-dash-dash-clap-text] status=closed@01ae7ad9 grade=M kind=ux owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#m-4 repo=md :: md decode --in - - (named a J2 case in §6j J1) keeps clap's 64 conflict text, not the J2 text; log as a narrowing and pin. (2026-12-24: logged in FIX_stdio_contract.md and run by stdio_contract.rs R13.)
- [md-replace-notice-w5-encode] status=closed@172a6cde grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#n-1 repo=md :: W5 names only descriptor; encode's chunk-set-id and --experimental advisory also print before md: replaced. (2026-12-24: W5 covers md encode.)
- [md-manual-reading-stdin-indent] status=closed@172a6cde grade=N kind=docs owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#n-2 repo=mnemonic-toolkit :: FIX §7 Reading stdin paragraph is printed with list indentation; it starts at column 0 in 42-md.md. (2026-12-24: the paragraph starts at column 0; sha is in descriptor-mnemonic.)
- [md-bom-strip-in-place] status=closed@01ae7ad9 grade=N kind=secret owner=none filed=2026-12-09 src=coordinator/agent-reports/review-fixdoc-md-stdio-1209.md#secret repo=md :: strip the BOM in place on the read buffer so no second unzeroized copy of the text is made. (2026-12-24: strip_leading_bom drains in place.)
- [md-fixdoc-r5-note] status=wontfix@dup-of-md-repair-dash-dash-deprecation-note grade=N kind=docs owner=none filed=2026-12-10 src=coordinator/agent-reports/review-md99-s2-1209.md#n1 repo=md :: FIX_stdio_contract.md R5 GREEN says as R1, but md repair's standing deprecation note follows the J2 line. (2026-12-24: duplicate line.)
- [daybreak-md-descriptor-path-help] status=closed@140cb37a grade=N kind=input owner=none filed=2026-12-14 src=coordinator/agent-reports/build-md-d1-1214.md#open-points refs=none repo=md :: `md descriptor --path` also follows the network for named forms but its clap help (main.rs, Descriptor) lacks the N3 sentence "Named forms use coin type 0' on mainnet and 1' on testnet, signet and regtest." that the gui mirror now has; decide whether to add it. (2026-12-14: review-md104 M2 rules the CLI should carry it; CHANGELOG.md:11 also lists only encode, verify and address.) (2026-12-24: the help carries the sentence.)
- [daybreak-md-cli-0240-label] status=closed@309a6f0b grade=N kind=docs owner=none filed=2026-12-14 src=coordinator/agent-reports/review-md104-1214.md repo=md :: md#104 writes "md-cli 0.24.0" into the N1 note, its tests, CHANGELOG and the manual; the release commit must cut exactly md-cli 0.24.0 or reword every copy (2026-12-24: md-cli 0.24.0 was cut and tagged.)
- [md-wire-version-set-misstated] status=wontfix@3f2e8ea7 grade=M kind=docs owner=none filed=2026-12-22 src=build-md-mt-reader-tests-1222#2 repo=descriptor-mnemonic :: SPEC_v0_30 2.4, the BIP draft and header.rs say the usable versions are 4, 8, 12; the stated reasons leave 6, 10, 14 free too. (2026-12-24: md1 version 1 replaced that version set; the v0.30 spec is historical.)
- [md-repair-version-6-called-dead] status=wontfix@3f2e8ea7 grade=M kind=ux owner=none filed=2026-12-22 src=build-md-mt-reader-tests-1222#2 repo=descriptor-mnemonic :: md repair says no md release reads wire version 6; installed copies will keep saying it if 6 is ever assigned. (2026-12-24: the text is gone.)
- [md-t3-after-later-tlv-fault] status=closed@5db3f180 grade=N kind=ux owner=md filed=2026-12-22 src=coordinator/agent-reports/review-versioning-A-s1-1222.md repo=md :: an unknown field followed by a broken one is refused with the broken one's text, not T3 (2026-12-24: T3 is returned; versioning_md_unknown_field_before_a_later_fault.)
- [bh1125-fable-m3-pr-tests-not-ci-features] status=wontfix@d28d9074 grade=M kind=tooling owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-fable.md#m-3 repo=descriptor-mnemonic :: (2026-12-24: the line was a condition on the body of PR #76, which is merged.)
- [bh1125-r1-m2-named-path-coin-off-mainnet] status=closed@140cb37a grade=M kind=funds owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#m2 repo=descriptor-mnemonic :: (2026-12-24: named --path forms write coin 1' off mainnet; run with --path bip48 --network signet.)
- [bh1125-r1-m8-descriptor-renders-legacy-empty-origin] status=wontfix@NOTES-2026-11-25 grade=M kind=funds owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#m8 repo=descriptor-mnemonic :: (2026-12-24: the recorded owner direction keeps the render with a loud warning; no change is owed.)
- [bh1125-r2-m1-verify-bare-placeholder-ok] status=closed@140cb37a grade=M kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r2.md#m-1 repo=descriptor-mnemonic :: (2026-12-24: verify now warns that it used an implied trailing /*; run, and test bh1125_md_empty_origin.rs:231.)
- [bh1125-r5-dup-slot-summarised-as-k-of-n] status=closed@534de037 grade=M kind=funds owner=none filed=2026-11-26 src=seedhammer-review-r5-fold repo=descriptor-mnemonic :: (2026-12-24: a duplicate-slot multi gets no k-of-n in either codec; test md-codec/tests/policy_shape.rs:581; seedhammer md/policy_shape.go:450-456.)
- [bh1125-r6-m1-gate-before-keyless-check] status=open grade=N kind=test owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r6.md#m-1 repo=descriptor-mnemonic :: (2026-12-24: behaviour fixed in a47e04a7, the gate returns early for a keyless card. Left: no test pins that order on an untyped keyless card.)
- [bh1125-r7-ma-toolkit-manual-compile-examples] status=open grade=M kind=docs owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r7.md#m-a repo=descriptor-mnemonic :: toolkit 42-md.md:451-484 shows bare `md compile` outputs such as tr(@0); md prints tr(@0/<0;1>/*). (2026-12-24: still true. The old id spelled mA is not lowercase; this is the same item as bh1125-r7-mA-toolkit-manual-compile-examples.)
- [compose-scheme-flag-mirrors-owed] status=closed@18da39a grade=M kind=docs owner=none filed=2026-11-26 src=cli-review/scheme-origin-path-plan-2026-11-26.md repo=descriptor-mnemonic :: (2026-12-24: the GUI mirror is in (18da39a) and the toolkit manual row too (87758c5e).)
- [md-address-allow-invalid-miniscript-gui-schema] status=closed@91bd87c grade=M kind=ux owner=none filed=2026-11-26 src=owner-decision-2026-11-26-0025Z repo=descriptor-mnemonic :: (2026-12-24: mnemonic-gui has the flag on address and descriptor and pins md-cli v0.25.0.)
- [md-address-allow-invalid-miniscript-manual] status=closed@6e39f3f9 grade=M kind=docs owner=none filed=2026-11-26 src=owner-decision-2026-11-26-0025Z repo=descriptor-mnemonic :: (2026-12-24: toolkit 42-md.md:215 carries the flag row.)
- [md-thresh-hashlock-children] status=open grade=M kind=funds owner=none filed=2026-11-25 src=scratchpad/DESIGN_thresh_summary.md#q13 repo=descriptor-mnemonic :: a thresh with a hashlock child gets no summary (policy_shape.rs:910-935); kept for later support by ruling of 2026-11-25. (2026-12-24: still true.)
- [md-thresh-multi-children-and-under-and] status=open grade=M kind=funds owner=none filed=2026-11-25 src=scratchpad/DESIGN_thresh_summary.md#q5 repo=descriptor-mnemonic :: a thresh with multi children, or under and/andor, gets no summary; kept for later support by ruling of 2026-11-25. (2026-12-24: still true.)
- [md-thresh-remedy-compound-alternatives] status=open grade=M kind=ux owner=none filed=2026-11-25 src=scratchpad/DESIGN_thresh_summary.md#7a repo=descriptor-mnemonic :: md compile advises writing the alternatives as one thresh(1,...) (compile.rs:83, toolkit 42-md.md:445), which gets no device summary when an alternative is compound; awaiting owner on whether the advice should say so. (2026-12-24: still true.)
- [bh1125-r1-n3-md2-skips-on-expand-error] status=open grade=N kind=tooling owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#n3 repo=descriptor-mnemonic :: refuse_key_origin_contradiction returns Ok on any expand_per_at_n error (cmd/encode.rs:363-365). (2026-12-24: still true.)
- [bh1125-r3-n2-double-type-check] status=open grade=N kind=perf owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r3.md#nit repo=descriptor-mnemonic :: skeleton() type-checks twice (skeleton.rs:230 and :236). (2026-12-24: still true.)
- [bh1125-r7-code-docs-check-fix-bh1119] status=closed@62afc338 grade=N kind=tooling owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r7.md#out-of-scope repo=descriptor-mnemonic :: (2026-12-24: the design folder is protected by a rule at ci/docs-only-paths.txt:21; the check script was not run.)
- [bh1125-r7-na-canonical-tails-malformed-text] status=open grade=N kind=ux owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r7.md#n-a repo=descriptor-mnemonic :: canonical_tails rewrites @N anywhere, so `md compile "pk(@0abc)"` exits 0 with tr(@0/<0;1>/*abc), which md encode then refuses in words about text the user did not type. (2026-12-24: run. Same item as bh1125-r7-nA-canonical-tails-malformed-text.)
- [bh1125-r7-nb-md-codec-tests-need-derive] status=open grade=N kind=tooling owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r7.md#n-b repo=descriptor-mnemonic :: nine md-codec integration test files lack cfg(feature = "derive"), and CI does not check --tests without default features. (2026-12-24: still true by reading; not built. Same item as bh1125-r7-nB-md-codec-tests-need-derive.)
- [compose-json-preset-key-names-scheme] status=open grade=N kind=ux owner=none filed=2026-11-26 src=cli-review/scheme-origin-path-plan-2026-11-26.md repo=descriptor-mnemonic :: compose --json still names the scheme under "preset" (cmd/compose.rs:828); rename when the JSON key round is decided, awaiting owner. (2026-12-24: still true.)
- [bh1125-r1-m4-fill-unannounced] status=open grade=C kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#m4 refs=bh1125-e3-originless-implied-path repo=descriptor-mnemonic :: md encode fills in a derivation path the user never typed and says nothing: a BIP-49 account tpub in wpkh() with no --path makes a card that states m/84'/1'/0'. Name every filled path on stderr, or ask for one. (2026-12-24: regraded M to C: run on signet with md 0.25.0, exit 0 and no word; the seed at the card's stated path gives another, empty wallet; code unchanged at 01e46cd4.)
- [bh1125-r1-m4-fill-unannounced] status=closed@2dd45914 grade=C kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#m4 refs=bh1125-e3-originless-implied-path repo=descriptor-mnemonic :: md encode, verify, compose and seating name every path md fills in, on stderr and in --json. (2026-12-24: PR 119.)
- [bh1125-r1-n2-keyless-decode-shows-m] status=closed@c2102a77 grade=N kind=ux owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#n2 repo=descriptor-mnemonic :: md decode and md inspect say that the card states no path and name the standard one. (2026-12-24: PR 119.)
- [md-codec-unspendable-multisig-read-without-word] status=closed@de8831ff grade=I kind=funds owner=none filed=2026-12-24 src=coordinator/agent-reports/fold-fix-ci3-md-1224.md repo=descriptor-mnemonic :: decode refuses a multisig of over 20 keys, over 15 under a bare sh, when no spend can avoid it (md-codec 0.53.0). (2026-12-24: PR 119.)
- [md-template-descriptor-fp-no-path] status=open grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-fix-ci3-md-1224.md repo=descriptor-mnemonic :: md descriptor --template with --fingerprint and no path prints [fp]xpub on a depth-3 key, which reads as the master key, with no word (as before PR 119).
- [md-sh-over-520-bytes-read-without-word] status=open grade=M kind=funds owner=none filed=2026-12-24 src=coordinator/agent-reports/review-fold-md-119-1224.md repo=descriptor-mnemonic :: a bare sh card over 520 bytes with no multisig over 15 keys, such as and_v(v:pk,multi of 15), cannot be spent and is read with no word.
- [md-repair-drops-correction-over-key-limit] status=open grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-fold-md-119-1224.md repo=descriptor-mnemonic :: md repair corrects a damaged chunked card over the key limit, then exits 2 without the string or a word that it was corrected.
- [md-refusal-advice-keeps-path-flag] status=open grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-fold-md-119-1224.md repo=descriptor-mnemonic :: the contradiction and empty-origin refusals say to write the path in the template, not to leave --path off; keeping it gives the same refusal.
- [md-json-no-replaced-origins] status=open grade=N kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-fold-md-119-1224.md repo=descriptor-mnemonic :: md encode --json has no member for a stated path that --path replaced.
- [md-descriptor-dash-positional-101] status=closed@8f8ca71b grade=M kind=input owner=none filed=2026-12-09 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch (1f18f125, 8f8ca71b); held in review.
- [bh1125-r1-m5-render-verbs-refuse-card-wording] status=closed@8412d5fb grade=M kind=docs owner=none filed=2026-11-25 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [bh1125-r6-m3-type-rule-doc-addresses] status=closed@7f78c008 grade=M kind=docs owner=none filed=2026-11-26 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-decompose-all-doc] status=closed@3ebc8371 grade=M kind=docs owner=none filed=2026-11-22 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-docs-changelog-not-tagged-wrong] status=closed@4ce0bd2e grade=M kind=docs owner=none filed=2026-12-12 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-docs-migration-closed-stdout-windows-caveat] status=closed@c8b50204 grade=M kind=docs owner=none filed=2026-12-12 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-docs-migration-policy-shape-losers-compound] status=closed@e6dea9ac grade=M kind=docs owner=none filed=2026-12-12 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-docs-migration-repair-exit-22-new] status=closed@9dfb5c05 grade=M kind=docs owner=none filed=2026-12-12 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-fix-dc-g3-caller-table-mr-vendor] status=closed@dd0e1650 grade=M kind=docs owner=none filed=2026-12-01 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-policy-shape-old-versions] status=closed@19663770 grade=M kind=docs owner=md filed=2026-12-22 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-single-print-stale-card-doc-comments] status=closed@1f395241 grade=M kind=docs owner=md-build-fold filed=2026-11-22 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-walk-root-doc-desugar-grouping] status=closed@6295fa72 grade=M kind=docs owner=alpha-residue filed=2026-12-01 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md74-fix-base-column-stale] status=closed@7af34519 grade=M kind=docs owner=none filed=2026-11-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md76-r7-skeleton-doc-derive] status=closed@41130990 grade=M kind=docs owner=none filed=2026-11-29 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-mk1-file-uppercase-hrp] status=closed@1f18f125 grade=M kind=input owner=none filed=2026-11-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [bh1125-r1-m6-fill-parity-untested] status=closed@445c9e5a grade=M kind=test owner=none filed=2026-11-25 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch (7fc2cfa0, 445c9e5a); held in review.
- [daybreak-md-authoring-truncated-wait-row] status=closed@b023add6 grade=M kind=test owner=none filed=2026-12-14 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [daybreak-md-descriptor-network-note-row] status=closed@96997e1d grade=M kind=test owner=none filed=2026-12-14 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [daybreak-md-zero-delay-tap-thresh-row] status=closed@b023add6 grade=M kind=test owner=none filed=2026-12-14 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-alias-row-doc-skips-off-linux] status=closed@7e0a1544 grade=M kind=test owner=none filed=2026-11-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-checksum-marker-path-test] status=closed@3aa677f5 grade=M kind=test owner=none filed=2026-12-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-ident-hash-depth127-row] status=closed@0ed7ac09 grade=M kind=test owner=none filed=2026-11-22 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-install-surface-test-text-based] status=closed@f81fa6d6 grade=M kind=test owner=none filed=2026-12-01 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-old-cards-row-weak] status=closed@0c53be0b grade=M kind=test owner=md filed=2026-12-22 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-proc-branch-unpinned-off-linux] status=closed@0cc04bb8 grade=M kind=test owner=none filed=2026-11-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-proptest-use-site-overrides] status=closed@d9ff7880 grade=M kind=test owner=none filed=2026-11-22 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-r8d-rows-signet-and-same-card] status=closed@7fc2cfa0 grade=M kind=test owner=none filed=2026-12-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-refusal-strings-duplicated] status=closed@399cb987 grade=M kind=test owner=none filed=2026-12-20 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-repair-hidden-exit16-note-test] status=closed@8e51d99b grade=M kind=test owner=alpha-residue filed=2026-12-01 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch (81169de3, 8e51d99b); held in review.
- [md-show-callers-variable] status=closed@0ddd9e4f grade=M kind=test owner=md filed=2026-12-22 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-two-unknown-fields-untested] status=closed@08c8e839 grade=M kind=test owner=md filed=2026-12-22 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md74-p3-decline-test-name] status=closed@5f596c49 grade=M kind=test owner=none filed=2026-11-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md76-r7-nd-keysdontexpand-test] status=closed@aff8d31b grade=M kind=test owner=none filed=2026-11-29 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): already fixed before her branch; checked by reading; held in review.
- [md79-m2] status=closed@9fd4ee42 grade=M kind=test owner=none filed=2026-11-30 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-bh5-erows-hardcoded-scratch] status=closed@2d4c4d5a grade=M kind=tooling owner=md-bh-criticals filed=2026-11-22 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [bh1125-fable-m1-compile-emits-refused-c-wrap] status=closed@3bdd1a0e grade=M kind=ux owner=none filed=2026-11-26 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-address-network-note-template-path-wording] status=closed@9523a301 grade=M kind=ux owner=none filed=2026-11-20 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-decompose-route-reason-double-period] status=closed@001a7cc5 grade=M kind=ux owner=md-bh4 filed=2026-11-22 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-encode-context-ignored] status=closed@33365524 grade=M kind=ux owner=none filed=2026-11-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-encode-stdin-multiline-unnamed] status=closed@71af802a grade=M kind=ux owner=none filed=2026-12-09 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-nokey-warning-before-refusal-false-older] status=closed@33365524 grade=M kind=ux owner=none filed=2026-11-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-old-card-no-keep-note] status=closed@162b6263 grade=M kind=ux owner=none filed=2026-12-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-remedies-review-m1] status=closed@33365524 grade=M kind=ux owner=none filed=2026-11-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-sortedmulti-a-nested-text-stale] status=closed@131afd78 grade=M kind=ux owner=none filed=2026-12-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-thresh-remedy-compound-alternatives] status=closed@540fe25d grade=M kind=ux owner=none filed=2026-11-25 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [netrule-rest-r1-m1-srun-mixed-loop] status=closed@0108508f grade=M kind=ux owner=spec-network-rule-codecs-gui filed=2026-12-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [bh1125-r6-n1-flag-help-lists-fewer-rules] status=closed@33365524 grade=N kind=docs owner=none filed=2026-11-26 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [bh1125-r6-n2-unsupported-doc-never-invalid] status=closed@6c4b8456 grade=N kind=docs owner=none filed=2026-11-26 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [daybreak-md-changelog-typecheck] status=closed@c5050382 grade=N kind=docs owner=none filed=2026-12-14 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-bch-exhaustive-sweep-doc-line-length] status=closed@29617a6c grade=N kind=docs owner=alpha-residue filed=2026-12-01 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-bh5-step0-order-unstated] status=closed@0962128d grade=N kind=docs owner=md-bh-criticals filed=2026-11-22 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-cmd-decode-old-text-comment] status=closed@aea24ec5 grade=N kind=docs owner=versioning filed=2026-12-22 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-docs-migration-omits-0-22-0-items] status=closed@c010a597 grade=N kind=docs owner=none filed=2026-12-12 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-fix-dc-g3-m1-deprecated-early] status=closed@a9ba0a6e grade=N kind=docs owner=none filed=2026-12-01 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-fix-dc-g3-red-cells-private-lines] status=closed@14f6c5b0 grade=N kind=docs owner=none filed=2026-12-01 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-fix-dc-g3-u4-regenerate] status=closed@20769a2e grade=N kind=docs owner=none filed=2026-12-01 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-fix-dc-g3-v0120-crate-name] status=closed@6243641c grade=N kind=docs owner=none filed=2026-12-01 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-fix-doc-nested-backticks-md038] status=closed@4fb35147 grade=N kind=docs owner=none filed=2026-12-09 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-in-dash-nine-vs-ten-flags] status=closed@a2b201f3 grade=N kind=docs owner=none filed=2026-12-08 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-o15c-comment-cites-run-id] status=closed@532738fe grade=N kind=docs owner=none filed=2026-11-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-outw-fix-r2-text-stale] status=closed@2e29fc84 grade=N kind=docs owner=none filed=2026-11-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-readme-coin-type] status=closed@c8cb9319 grade=N kind=docs owner=none filed=2026-12-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-readme-command-table-exit-22] status=closed@17788d17 grade=N kind=docs owner=md filed=2026-12-22 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-repair-dash-dash-deprecation-note] status=closed@5f53ade8 grade=N kind=docs owner=none filed=2026-12-09 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-test-common-stale-typecheck-comment] status=closed@7bd821b3 grade=N kind=docs owner=none filed=2026-12-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md74-p3-decline-doc-width] status=closed@5f983dbe grade=N kind=docs owner=none filed=2026-11-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md78-changelog-mdcli-shape-refusal] status=closed@f0967480 grade=N kind=docs owner=none filed=2026-11-29 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [bh1125-r3-n2-double-type-check] status=closed@c87eebdd grade=N kind=perf owner=none filed=2026-11-25 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [bh1125-r1-n4-reheadered-fixture-labels] status=closed@57bdf772 grade=N kind=test owner=none filed=2026-11-25 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [bh1125-r6-m1-gate-before-keyless-check] status=closed@c770f103 grade=N kind=test owner=none filed=2026-11-26 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [daybreak-md-r76-retire] status=closed@86ebaf9b grade=N kind=test owner=none filed=2026-12-14 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-cli-typecheck-refusal-untested] status=closed@c5fd3c7c grade=N kind=test owner=none filed=2026-12-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-codex32-test-37-bits] status=closed@bb2d5801 grade=N kind=test owner=md filed=2026-12-22 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-compile-fail-any-error] status=closed@d60b0688 grade=N kind=test owner=alpha-residue filed=2026-12-01 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-from-policy-pin-untested] status=closed@540fe25d grade=N kind=test owner=none filed=2026-11-30 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-kind0-version-precondition] status=closed@8b2e5e7a grade=N kind=test owner=md filed=2026-12-22 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-outw-o15d-comment] status=closed@532738fe grade=N kind=test owner=none filed=2026-11-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-outw-skip-reports-pass] status=closed@532738fe grade=N kind=test owner=none filed=2026-11-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-seat-remedy-test-uses-flag] status=closed@f0606b28 grade=N kind=test owner=none filed=2026-12-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [bh1125-r7-nb-md-codec-tests-need-derive] status=closed@6b0a9801 grade=N kind=tooling owner=none filed=2026-11-26 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-bh5-erows-unused-vars] status=closed@3a3021b6 grade=N kind=tooling owner=md-bh-criticals filed=2026-11-22 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-outw-gate-step-label] status=closed@3eb5616d grade=N kind=tooling owner=none filed=2026-11-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [bh1125-r1-n1-md6-not-on-descriptor-bytecode] status=closed@bd7a4851 grade=N kind=ux owner=none filed=2026-11-25 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [bh1125-r1-n2-keyless-decode-shows-m] status=closed@aff8d31b grade=N kind=ux owner=none filed=2026-11-25 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed by #119, not by her branch; held in review.
- [md-h2-mainnet-wallet-no-remedy] status=closed@8f5d298d grade=N kind=ux owner=none filed=2026-12-24 src=review-astra-b06-b08-md-1224 :: Closed (2026-12-24): fixed in the Astra B06-B08 branch; held in review.
- [md-encode-in-file-multiline-note] status=open grade=N kind=ux owner=none filed=2026-12-24 src=review-astra-b06-b08-md-1224 repo=descriptor-mnemonic :: md encode names the one-line rule for a multi-line template on --in - but not for --in FILE (main.rs:1197).
- [md-keep-card-note-coverage] status=open grade=N kind=ux owner=none filed=2026-12-24 src=review-astra-b06-b08-md-1224 repo=descriptor-mnemonic :: the keep-the-card note is not printed by md repair, nor for a card of this version that carries an unknown field (main.rs:1024).
- [md-cli-tests-need-json] status=open grade=N kind=tooling owner=none filed=2026-12-24 src=review-astra-b06-b08-md-1224 repo=descriptor-mnemonic :: tests/fix_ci3_filled_paths.rs uses serde_json without a json feature guard, so md-cli tests do not compile without default features, and no CI job runs encode_json_requires_support.
- [md-codec-tests-fail-without-derive] status=open grade=N kind=tooling owner=none filed=2026-12-24 src=review-astra-b06-b08-md-1224 repo=descriptor-mnemonic :: md-codec tests compile without derive, but 264 of 589 fail when run, because encoding refuses without the type check.
- [md-path-flag-fills-pathless-slots-without-word] status=open grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/land-release-md-0261-1224.md repo=descriptor-mnemonic :: --path on a template with no paths puts one path on every key; with a fingerprint per slot md encode says nothing about it.
- [md-coin-type-both-cards-multisig] status=open grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-astra-b09-b14-engrave-1224.md refs=me-bundle-both-cards-multisig-stub repo=descriptor-mnemonic :: md-cli coin_type.rs (Source::Mk1Card, about line 165) still says "make both cards again, md1 and mk1"; in a multisig a new md1 needs every mk1 card made again. Take the me text: the md1 if it has the wrong path too, and then every mk1 card for the new md1; else only this mk1 card.
- [md-printed-path-unquoted-marks] status=open grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/fix-hunt-tk-2-1224.md repo=descriptor-mnemonic :: md decode prints "md address ... --path m/84'/0'/0'" without quotes; a shell takes the marks out; print h.
- [md-encode-hardened-wildcard-codec] status=closed@8f780a9e grade=M kind=funds owner=none filed=2026-12-24 src=coordinator/agent-reports/review-md-116-s1-1224.md refs=md-encode-typecheck-gate repo=md :: md-codec's writers and authoring::validate accept a hardened wildcard use-site (/*h) on a card with xpubs; derive_address then refuses it and toolkit restore refuses it. Older than #116; toolkit bundle prints an advisory. Decide whether the authoring writers refuse it. (2026-12-25: fixed in merge 8f780a9e, commits 00af62c3, 07139b05.)
- [md09-dead-conjunct-path-shown] status=closed@8f780a9e grade=M kind=funds owner=none filed=2026-12-15 src=coordinator/agent-reports/review-daybreak-sh-B1-s1-1215.md#m2 refs=bh1125-r4-i1-dead-branch-shown repo=descriptor-mnemonic :: policy_shape still shows a never-satisfiable path that carries a key: wsh(or_d(pk(@0),and_v(v:pk(@1),0))) and wsh(andor(pk(@0),0,pk(@1))) are typed, minted by split(), complete, and print a 1-key path that cannot spend; the 8b988d4f rule only refuses entries with no conditions. Ports (seedhammer md/policy_shape.go) mirror it. (2026-12-25: fixed in merge 8f780a9e, commit 6865839f.)
- [md-codec-bit-limit-precondition] status=closed@8f780a9e grade=M kind=input owner=none filed=2026-11-24 src=design/agent-reports/bug-hunt-2026-11-19.md#prior-reports-and-exclusions repo=md :: decode_payload/wrap_payload with total_bits > bytes.len()*8 panic (bitstream.rs:114 debug_assert, slice index in release) instead of returning Err; harden or document (product call open). (2026-12-25: fixed in merge 8f780a9e, commits 562abf97, aa8a4b79.)
- [md-in-dash-r18-scrub-token-unasserted] status=closed@8f780a9e grade=M kind=test owner=none filed=2026-12-08 src=coordinator/agent-reports/review-build-in-dash-stdin-md-1208.md repo=md :: R18 (crates/md-cli/tests/in_dash_stdin.rs:299-307) never asserts the scrubbed text `(not echoed)` that the doc row names, so it passes whenever no echo appears; fix: add `assert!(all.contains("(not echoed)"), "{all}")` (confirm the exact scrub token first). (2026-12-25: fixed in merge 8f780a9e, commit e303a623.)
- [md-checksum-refusal-not-echoed] status=closed@8f780a9e grade=M kind=ux owner=none filed=2026-12-24 repo=descriptor-mnemonic :: a template checksum that is right but typed in capitals or with a trailing space is refused with "expected (not echoed)"; say that the checksum is 8 lowercase characters with nothing after them. (2026-12-25: fixed in merge 8f780a9e, commit 1e39d0df.)
- [md-encode-parser-error-debug-dump] status=closed@8f780a9e grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-md-116-s2-1224.md repo=md :: md encode 'wsh(v:pk(@0/<0;1>/*))' prints the Debug form of a placeholder key in its template parse error; same on base 5184e2c4. (2026-12-25: fixed in merge 8f780a9e, commit 4532f261.)
- [md-compile-lib-unspendable-key-unchecked] status=closed@8f780a9e grade=N kind=input owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B038.md :: compile_policy_to_template (md-cli compile.rs:109) accepts any unspendable internal key string; only the CLI guard validate_unspendable_key_nums_only (main.rs:943) restricts it to NUMS, and both callers are guarded today. (2026-12-25: fixed in merge 8f780a9e, commit d1c8b5e4.)
- [md-tap-leaf-validator-root-only] status=closed@8f780a9e grade=N kind=input owner=none filed=2026-11-23 src=coordinator/reports/security-sweep/judge-B056.md repo=descriptor-mnemonic :: validate_tap_script_tree (validate.rs:253-279) checks only each leaf's root tag and does not recurse; the doc overstates; node_to_miniscript<Tap> is the real check. (2026-12-25: fixed in merge 8f780a9e, commits c8d0751e, ae7aeb62.)
- [md-o4-tmpdir-hidden-word] status=closed@8f780a9e grade=N kind=test owner=md filed=2026-12-22 src=coordinator/agent-reports/review-versioning-A-fold-1222.md repo=md :: o4_read_only_dir test fails when TMPDIR shares four letters with "denied" (2026-12-25: fixed in merge 8f780a9e, commit 2500a1bd.)
- [bh1125-r1-n3-md2-skips-on-expand-error] status=closed@8f780a9e grade=N kind=tooling owner=none filed=2026-11-25 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r1.md#n3 repo=descriptor-mnemonic :: refuse_key_origin_contradiction returns Ok on any expand_per_at_n error (cmd/encode.rs:363-365). (2026-12-24: still true.) (2026-12-25: fixed in merge 8f780a9e, commit f51f4313.)
- [md-aarch64-smoke-skipped] status=closed@8f780a9e grade=N kind=tooling owner=none filed=2026-11-30 src=agent-reports/triage-md-release-0220-1130.md#f1 repo=md :: linux-aarch64 is cross-built and its smoke step is skipped (release.yml:219), so its green means only that it compiled; run the smoke under qemu-user or say so in the job name. (2026-12-25: fixed in merge 8f780a9e, commits e1bd634e, 07139b05.)
- [bh1125-r7-na-canonical-tails-malformed-text] status=closed@8f780a9e grade=N kind=ux owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r7.md#n-a repo=descriptor-mnemonic :: canonical_tails rewrites @N anywhere, so `md compile "pk(@0abc)"` exits 0 with tr(@0/<0;1>/*abc), which md encode then refuses in words about text the user did not type. (2026-12-24: run. Same item as bh1125-r7-nA-canonical-tails-malformed-text.) (2026-12-25: fixed in merge 8f780a9e, commits 9fdfd6cd, 07139b05.)
- [md-advisory-private-line-parity-daybreak] status=closed@8f780a9e grade=N kind=ux owner=none filed=2026-12-13 src=coordinator/agent-reports/author-fix-daybreak-ms-callers-1213.md#f-3 repo=descriptor-mnemonic :: md-cli output_advisory.rs:30 PrivateKeyMaterial line (never constructed) and tests/cli_output_class.rs byte_parity_advisory_lines keep the pre-Daybreak text after tk-1 and ms-1 change it; re-sync the copy (2026-12-25: fixed in merge 8f780a9e, commit 08121296.)
- [alpha-ci-m1-md] status=closed@8f780a9e grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m1 repo=md :: concurrency group text deviates from the ruling's ${{ github.workflow }}-${{ github.ref }}; many groups use github.run_id so they never cancel on a re-push (harmless; rw/mr/tk push-vs-schedule cases were fixed under I2). (2026-12-25: fixed in merge 8f780a9e, commit 1ab1d950.)
- [alpha-ci-m6-md] status=closed@8f780a9e grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m6 repo=md :: bitcoind-differential, cross-tool and fuzz workflows on a default-branch push start a run whose every job is skipped (cosmetic run noise). (2026-12-25: fixed in merge 8f780a9e, commit e9c5c37c.)
- [alpha-ci-m7-md] status=closed@8f780a9e grade=M kind=tooling owner=none filed=2026-11-24 src=C/agent-reports/review-alpha-ci-1124.md#m7 repo=md :: fuzz-smoke smoke job has a redundant if (schedule || dispatch) && (schedule || (dispatch && full)), equivalent to the plain gate; simplify. (2026-12-25: fixed in merge 8f780a9e, commit b5ec1780.)
- [daybreak-md18-noecho-scan-cut] status=closed@8f780a9e grade=M kind=secret owner=none filed=2026-12-14 src=coordinator/agent-reports/review-md104-1214.md repo=md :: no_argv_echo.rs every_file_and_stdin_read_goes_through_no_echo stops at each file's first #[cfg(test)], hiding seat/mod.rs:81-291 and about 1000 other lines; cut at the first inline test module instead (fix text in the report, S1) (2026-12-25: fixed in merge 8f780a9e, commit af521386.)
- [md-fix-dc-g3-gate-list-partial] status=closed@8f780a9e grade=M kind=docs owner=none filed=2026-12-01 src=refugium-coordinator/coordinator/agent-reports/rv-fix-dc-md-1201.md#m-2 repo=md :: design/FIX_md_deadcode_g3.md section 7 says every ci.yml job but omits RUSTFLAGS=-D warnings (ci.yml:17), the shared-ci and code-docs steps (:121-126), test-nightly, freebsd-compile-gate, musl-check and fuzz-smoke. (2026-12-25: fixed in merge 8f780a9e, commits b550dd39, bc68caf5.)
- [md-fuzz-seed-overlong-single] status=closed@8f780a9e grade=N kind=test owner=none filed=2026-12-22 src=coordinator/agent-reports/build-versioning-A-1222.md repo=md :: Fuzz seed wsh_multi_wallet_policy_chunked.md1 is one 238-symbol single string that no reader accepts. (2026-12-25: fixed in merge 8f780a9e, commit 0230004f.)
- [md-gen-corpus-fails-on-base] status=closed@8f780a9e grade=M kind=test owner=none filed=2026-12-22 src=coordinator/agent-reports/build-versioning-A-1222.md repo=md :: The fuzz corpus generator gen_corpus fails on the base (before versioning), so its seeds cannot all be regenerated. (2026-12-25: fixed in merge 8f780a9e, commit 0230004f.)
- [md-stdio-rows-pty-timeouts] status=closed@8f780a9e grade=M kind=test owner=none filed=2026-12-10 src=coordinator/agent-reports/review-md99-s2-1209.md#m3 repo=md :: pty rows R20-R29 use timeout 2/3; raise to 5 so a loaded gate cannot produce a false RED. (2026-12-25: fixed in merge 8f780a9e, commit ca5f66a8.)
- [md-dead-conjunct-wrapped-zero] status=open grade=M kind=funds owner=none filed=2026-12-25 src=coordinator/agent-reports/review-astra-md-1225.md#m-3 refs=md09-dead-conjunct-path-shown repo=md :: policy_shape refuses a required 0 only when it is a direct child; wsh(or_d(pk(@0),and_b(pk(@1),a:0))), and_v(v:pk(@1),n:0), and_v(v:pk(@1),or_i(0,0)) and andor(pk(@0),or_i(0,0),pk(@1)) are still complete and show @1 as a signer who can spend. Judge a child by "can never be satisfied": 0 yes; a wrapper as its child; and_v and and_b when one child is; or_* when all are; andor(X,Y,Z) when Z is and X or Y is. Change Rust and the Go port (seedhammer md/policy_shape.go) together, with shared cases.
- [md-encode-typecheck-tr-parse-allowance] status=open grade=M kind=funds owner=none filed=2026-12-24 src=coordinator/agent-reports/review-md-116-s2-1224.md refs=md-encode-typecheck-gate repo=md :: encode_typecheck.rs assert_restores excuses AnalysisError for tr. Confirmed: the toolkit does not restore such a card. md encode --experimental mints tr(@0/<0;1>/*,older(5)) with a key, md address reads it, and mnemonic restore 0.115.0 ends 2 with "--md1 descriptor parse: All spend paths must require a signature" (checked_md1_descriptor in restore.rs parses the text again). Say so at the mint, or let restore read it. (2026-12-25: run; Astra's "not a bug" does not hold.)
- [md-encode-inner-type-error-made-up-keys] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-astra-md-1225.md refs=md-encode-parser-error-debug-dump repo=md :: a type error below the top level still prints made-up xpubs in place of @N: md encode 'wsh(and_v(pk(@0/<0;1>/*),pk(@1/<0;1>/*)))' says "fragment and_v(pk(xpub6DX...". Put @N back before printing.
- [md-origin-prefix-advice-h-spelling] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-astra-md-1225.md repo=md :: md encode 'wpkh([73c5da0a/84h/0h/0h]@0/<0;1>/*)' says to write @0/84h/0h/0h/..., and md then refuses that for its h. Print the path with the ' spelling (parse/template.rs lex_placeholders).
- [md-wrapped-false-conjunct-shown] status=open grade=M kind=funds owner=none filed=2026-12-25 src=coordinator/agent-reports/review-astra-sh-1225.md refs=md09-dead-conjunct-path-shown repo=descriptor-mnemonic :: policy_shape sees only a bare 0 under and_v/and_b: and_b(pk,a:0), and_v(v:0,pk) and and_v(v:pk,l:0) are still complete and show a 1-key path that cannot spend; look through the wrappers and or_i(0,0) in Rust, its oracle and the shared vectors, then in seedhammer md/policy_shape.go and md/recursive_ref_test.go.
- [netrule-rest-r1-m5-md-json-refusal] status=closed@79f3279b grade=M kind=docs owner=spec-network-rule-codecs-gui filed=2026-12-24 src=coordinator/agent-reports/review-spec-netrule-rest-r1-1224.md repo=descriptor-mnemonic :: M-5: spec rest §3.2 does not say what md address --json prints on the refusal; md's network refusals are plain text on stderr today (measured), mk's are an envelope. Say "plain text, as today". (2026-12-25: mended in mnemonic-toolkit by 79f3279b, merged by ea75722b.)
- [bh1125-r7-ma-toolkit-manual-compile-examples] status=closed@062a3882 grade=M kind=docs owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-r7.md#m-a repo=descriptor-mnemonic :: toolkit 42-md.md:451-484 shows bare `md compile` outputs such as tr(@0); md prints tr(@0/<0;1>/*). (2026-12-25: mended in mnemonic-toolkit by 062a3882, merged by ea75722b.)
- [md-keyless-warning-silent-mixed-locks] status=closed@2c9500c0 grade=I kind=funds owner=none filed=2026-12-24 src=coordinator/agent-reports/fix-me-one-wallet-1224.md repo=descriptor-mnemonic :: md decode and md address print no keyless-path warning when another branch of the card mixes height and time locks, because the policy cannot be lifted. (2026-12-24: every branch and leaf is looked at alone; it was silent for every card that md encode refuses for another reason, and that is mended too.)
- [md-keyless-warning-older-wrong-wait] status=closed@2c9500c0 grade=M kind=funds owner=none filed=2026-12-24 src=coordinator/agent-reports/fix-me-one-wallet-1224.md repo=descriptor-mnemonic :: the keyless-path warning gives older(n) as n blocks although the chain reads only the low 16 bits and bit 22. (2026-12-24: the wait that the chain enforces is printed.)
- [md-seat-ids-not-echoed] status=open grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/review-tie-step3-1224.md repo=descriptor-mnemonic :: With --seat given for four or more cards and more cards than places, the list of cards in the refusal can read "(not echoed)": no_echo hides a run of ids that were also typed. The ids come from cards that md has read and could be shown.
- [md-seat-out-over-720-orders] status=open grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/fold-tie-step3-1224.md repo=descriptor-mnemonic :: After a wrong --seat the refusal says to leave --seat out; with more than 720 possible orders (7 or more places at one path without fingerprints) md then refuses and asks for --seat. Both exit 2.
- [md-keyless-warning-says-experimental] status=open grade=N kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/fold-tie-step3-1224.md repo=descriptor-mnemonic :: The no-key warning of a card ends "It was minted with --experimental", also for a card that md encode does not mint with that flag either, so another program made it. mnemonic-engrave's no_key.rs has the same words.
- [md-decompose-experimental-advice-mixed-locks] status=open grade=M kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-tie-fold3-1225.md repo=descriptor-mnemonic :: md decompose says "pass --experimental here to encode it" for a descriptor with a path without a key, also when height and time locks in one path make md encode --experimental refuse the same template (exit 2).
- [md-keyless-fallback-decode-dead] status=open grade=N kind=tooling owner=none filed=2026-12-25 src=coordinator/agent-reports/review-tie-fold3-1225.md repo=descriptor-mnemonic :: keyless_advisory.rs fallback(Verb::Decode) can no longer be printed since 2c9500c0; only two unit tests reach it.
- [md-tie-twin-not-tried] status=open grade=M kind=funds owner=none filed=2026-12-25 src=coordinator/agent-reports/fix-tie-step3-two-addresses-1225.md repo=descriptor-mnemonic :: With two keys, two equal addresses still happen by chance in one of four multi/sortedmulti mix-ups; md could itself try the sortedmulti twin and the other key orders against the cards' ties and name the policy card as the wrong one.
- [md-tie-v1-x3-one-address] status=closed@36e456fe grade=M kind=funds owner=none filed=2026-12-25 src=coordinator/agent-reports/fix-tie-step3-two-addresses-1225.md repo=descriptor-mnemonic :: The V1 warning for a card that names another wallet and the X3 refusal still ask for the first address only; multi and sortedmulti of the same keys can share it.
- [md-tie-mismatch-one-address] status=closed@36e456fe grade=I kind=funds owner=none filed=2026-12-25 src=coordinator/agent-reports/review-tie-step4-1225.md repo=descriptor-mnemonic :: md address (md descriptor has the same flag) asks for one address after a tie mismatch (refusals, --accept-tie-mismatch, its help); multi and sortedmulti of the same keys can share address 0, so a wrong policy card passes. Ask for the first two and print address 1, as in V3; spec 5.2 V2 rows and the me row change with it.
- [md-experimental-type-error-no-row] status=open grade=N kind=test owner=none filed=2026-12-25 src=coordinator/agent-reports/review-tie-step3c-1225.md repo=descriptor-mnemonic :: The top-level type error of md encode --experimental prints no synthetic key, but only the normal path has a test row (top_level_type_error_does_not_dump_synthetic_key).
- [md-tie-several-orders-advice] status=closed@57b75ca1 grade=I kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/build-tie-step3-1224.md repo=descriptor-mnemonic :: The refusal "in none of the <n> orders ..." advises --accept-tie-mismatch, which then ends in the several-orders refusal; it should name --seat with the flag, also when a wrong --seat caused it.
- [md-tie-counts-singular] status=closed@57b75ca1 grade=N kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/build-tie-step3-1224.md repo=descriptor-mnemonic :: X1 and X3 say "1 places" and "try 1 cards at a time" for a policy with one key.
- [md-template-fill-changes-key-header-of-other-slots] status=open grade=M kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-md-deep-read-1225.md repo=descriptor-mnemonic :: md descriptor --template with a fingerprint on one slot fills the standard path for every slot, so a slot without one prints an xpub header its key does not have; the comment in cmd/build.rs says otherwise.
- [md-descriptor-mixed-marks-silent] status=open grade=M kind=input owner=none filed=2026-12-25 src=coordinator/agent-reports/review-md-deep-read-1225.md repo=descriptor-mnemonic :: md descriptor prints [fp/84/0/0'] for --path m/84/0/0h or a bracket with that path without a warning; md encode refuses the same --path. Warn, do not refuse.
- [md-descriptor-template-json-no-filled-origins] status=open grade=M kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-md-deep-read-1225.md repo=descriptor-mnemonic :: md descriptor --template --json has no filled_origins member when md wrote the standard path; only stderr says so.
- [md-descriptor-contradiction-says-on-the-card] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-md-deep-read-1225.md repo=descriptor-mnemonic :: the refusal of a key that contradicts its path says "on the card" under md descriptor --template, which makes no card.
- [md-zero-delay-warning-names-no-lock] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-md-deep-read-1225.md repo=descriptor-mnemonic :: the "Zero delay" warning does not say which older() it means when a wallet has several.
- [md-sysw-pack-hint-unquoted-blanks] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/review-md-deep-read-1225.md repo=descriptor-mnemonic :: the me sysw pack hints in parse/reuse.rs and parse/template.rs print unquoted <...> blanks.
- [md-origin-command-same-wallet-check-unpinned] status=open grade=N kind=test owner=none filed=2026-12-25 src=coordinator/agent-reports/review-md-deep-read-1225.md repo=descriptor-mnemonic :: no test goes red when origin_command skips its check that the printed command rebuilds the same tree.
- [md-template-descriptor-fp-no-path] status=closed@aae01cce grade=I kind=funds owner=none filed=2026-12-24 src=coordinator/agent-reports/build-md-deep-read-1225.md repo=descriptor-mnemonic :: md descriptor --template writes the standard path beside a fingerprint or refuses (2026-12-25: regraded M to I and fixed).
- [md-printed-path-unquoted-marks] status=closed@4465b703 grade=I kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/build-md-deep-read-1225.md repo=descriptor-mnemonic :: the md address command that md decode prints runs in a shell (2026-12-25: regraded M to I and fixed).
- [md-compile-prints-private-key-as-keyless] status=closed@7a516807 grade=I kind=secret owner=none filed=2026-12-25 src=coordinator/agent-reports/build-md-deep-read-1225.md repo=descriptor-mnemonic :: md compile takes only @N keys and hex hashes and repeats neither.
- [md-legacy-card-fingerprint-no-path-reads-as-master] status=closed@3cfc5d61 grade=I kind=funds owner=none filed=2026-12-25 src=coordinator/agent-reports/build-md-deep-read-1225.md repo=descriptor-mnemonic :: a card with a fingerprint and no origin path gets no bare [fp] unless the fingerprint is the key's own.
- [md-corpus-bare-fingerprint-on-account-key] status=open grade=M kind=funds owner=none filed=2026-12-25 src=coordinator/agent-reports/build-md-deep-read-1225.md repo=descriptor-mnemonic :: the conformance records keyed_wpkh and keyed_tr_keyonly print [73c5da0a] before an account key with no path; md descriptor no longer does.
- [md-no-path-warning-wording-beside-own-fingerprint] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/build-md-deep-read-1225.md repo=descriptor-mnemonic :: the no-path warning says the key is not the master key even where its own fingerprint is printed as [fp].
- [md-bare-key-no-path-depth-zero-header] status=open grade=M kind=funds owner=none filed=2026-12-25 src=coordinator/agent-reports/build-md-deep-read-1225.md repo=descriptor-mnemonic :: a key with no origin path is rendered with a depth-0 xpub661 header, because md1 holds no depth.
- [md-address-descriptor-markless-path-text] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/build-md-deep-read-1225.md repo=descriptor-mnemonic :: md address and md descriptor refuse --path m/84/0/0 with the depth and child text, which does not say that the shell ate the quotes.
- [md-truncated-lock-one-blocks] status=open grade=N kind=ux owner=none filed=2026-12-25 src=coordinator/agent-reports/build-md-deep-read-1225.md repo=descriptor-mnemonic :: the md-codec refusal for older(65537) says "1 blocks".
- [md-wrapped-false-conjunct-shown] status=wontfix@md-dead-conjunct-wrapped-zero grade=M kind=funds owner=none filed=2026-12-25 src=coordinator/agent-reports/review-astra-sh-1225.md refs=md09-dead-conjunct-path-shown repo=descriptor-mnemonic :: policy_shape sees only a bare 0 under and_v/and_b: and_b(pk,a:0), and_v(v:0,pk) and and_v(v:pk,l:0) are still complete and show a 1-key path that cannot spend; look through the wrappers and or_i(0,0) in Rust, its oracle and the shared vectors, then in seedhammer md/policy_shape.go and md/recursive_ref_test.go.
- [stub-keyed-wallet-binding-at-mint] status=closed@7ea8fb28df285323432e6b977dfdad01270e3a72 grade=I kind=funds owner=none filed=2026-12-24 src=design/FOLLOWUPS.md#2350 repo=descriptor-mnemonic :: companion (converter leg) of the mnemonic-key item of the same id: a key card minted from a keyless md1 template could seat a foreign wallet. (2026-12-26: mk1 version 1 wallet tie; o3-proof prints GONE with md 0.28.0, mk 0.24.0, mnemonic 0.116.0; closed at the toolkit merge.)
- [md-derive-address-520-panic] status=closed@5a279a9a grade=M kind=input owner=none filed=2026-12-24 src=design/FOLLOWUPS.md#19811 repo=descriptor-mnemonic :: F-651: derive_address on sh(sortedmulti) with 16 keys panics in miniscript instead of returning an error (2026-12-25: to_miniscript.rs:765 checks the redeem script; test tie_too_many_keys_under_sh.)
- [md-macos-not-in-push-ci] status=closed@cc2cd980 grade=M kind=tooling owner=md-0221 filed=2026-11-30 src=agent-reports/triage-md-release-0220-1130.md#process refs=md-n9-macos-dev-stdout repo=md :: md ci.yml runs macOS and Windows tests only in test-nightly and release.yml only on tags, so a tag is the first run of the macOS suite and the 5-target smoke; add a pre-tag release.yml workflow_dispatch (tag empty, plus sign_dry_run=true) and ci.yml full=true rehearsal to cut-release.sh, or run macOS on push. (2026-12-25: release.yml runs on every push to main with a macos-latest suite and both macOS builds; run 51818548085 passed them.)
- [md-fuzz-lock-lags-crate-version] status=closed@749c0c10 grade=N kind=tooling owner=none filed=2026-12-07 src=coordinator/reports/serde-json-bumps-a-1207.md :: fuzz/Cargo.lock on origin/main (501476e5) has md-codec 0.49.0 while crates/md-codec/Cargo.toml is 0.49.1, so the gate rewrites the tracked lock in the worktree; regenerate and commit it (2026-12-25: fuzz/Cargo.lock and crates/md-codec/Cargo.toml both say 0.54.0.)
- [md-seat-input-redundant-closure] status=wontfix@list-sort-1225 grade=N kind=tooling owner=none filed=2026-12-01 src=crates/md-cli/src/seat/input.rs:109 repo=md :: `.map(|s| crate::format::text::hex(s))` could be `.map(crate::format::text::hex)` if the types match; clippy passes as is. [moot: the closure is needed; map(hex) over [u8; 4] fails to compile with E0631, tried with rustc 2026-12-25]
- [md-dead-conjunct-wrapped-zero] status=open grade=M kind=funds owner=none filed=2026-12-25 src=coordinator/agent-reports/review-astra-md-1225.md#m-3 refs=md09-dead-conjunct-path-shown repo=md :: policy_shape refuses a required 0 only when it is a direct child; wsh(or_d(pk(@0),and_b(pk(@1),a:0))), and_v(v:pk(@1),n:0), and_v(v:pk(@1),or_i(0,0)) and andor(pk(@0),or_i(0,0),pk(@1)) are still complete and show @1 as a signer who can spend. Judge a child by "can never be satisfied": 0 yes; a wrapper as its child; and_v and and_b when one child is; or_* when all are; andor(X,Y,Z) when Z is and X or Y is. Change Rust and the Go port (seedhammer md/policy_shape.go) together, with shared cases. (2026-12-25: md-wrapped-false-conjunct-shown merged here; also change the Rust test oracle and seedhammer md/recursive_ref_test.go; cases and_v(v:0,pk) and and_v(v:pk,l:0) included.)
- [md-decompose-mk-admission-mirror] status=open grade=M kind=tooling owner=none filed=2026-11-22 src=design/FIX_bh1119_md_decompose_routes.md#9 refs=mk-record-admission-mirrored-in-md repo=md :: md decompose mirrors two mk-cli key-record rules (no derivation path; depth-1 parent fingerprint) to prove route 2; if mk-codec opens for F-C, consider exporting that admission and calling it instead. (2026-12-25: one record with mk-record-admission-mirrored-in-md. Places: md-cli decompose/prove.rs:206-250 mirrors mk-cli keyfile.rs parse_key_record and the provable-fingerprint loop in cmd/encode.rs; until mk exports that admission, a change in either mk place updates the md mirror in lockstep.)
- [md-thresh-hashlock-children] status=open grade=M kind=funds owner=none filed=2026-11-25 src=scratchpad/DESIGN_thresh_summary.md#q13 repo=descriptor-mnemonic :: a thresh with a hashlock child gets no summary (policy_shape.rs:910-935); kept for later support by ruling of 2026-11-25. (2026-12-24: still true.) (2026-12-25: one record with md-thresh-multi-children-and-under-and: give a summary for a thresh with a hashlock child, with multi children, or under and/andor, in md-codec policy_shape.rs.)
- [md-thresh-multi-children-and-under-and] status=wontfix@list-sort-1225 grade=M kind=funds owner=none filed=2026-11-25 src=scratchpad/DESIGN_thresh_summary.md#q5 repo=descriptor-mnemonic :: a thresh with multi children, or under and/andor, gets no summary; kept for later support by ruling of 2026-11-25. (2026-12-24: still true.) [merged into md-thresh-hashlock-children]
- [md-outw-gate-catalog-row] status=open grade=M kind=tooling owner=none filed=2026-11-24 src=coordinator/agent-reports/fold-md71-wd-1124.md#4 repo=md :: the coordinator catalog has no row for scripts/fix-bh1119-md-out-writes-gate.sh (whole-diff-md71-s1 N3); add the catalog row in the coordinator. (2026-12-25: one record with md-bh5-erows-no-catalog-row: coordinator/scripts/catalog/descriptor-mnemonic.tsv has no row for scripts/fix-bh1119-md-out-writes-gate.sh, fix-bh1119-md-placeholder-order-gate.sh or its -erows.sh.)
- [md-bh5-erows-no-catalog-row] status=wontfix@list-sort-1225 grade=M kind=tooling owner=md-bh-criticals filed=2026-11-22 src=coordinator/agent-reports/review-fix-md-bh5-r2.md#m2 repo=md :: The erows script has no catalog row; section 8 gives a row only to the wrapper. [merged into md-outw-gate-catalog-row]
- [md-decode-silent-on-untyped-tree] status=closed@1a05c2fb grade=M kind=ux owner=none filed=2026-12-24 src=coordinator/agent-reports/md-encode-typecheck-1224.md refs=md-encode-typecheck-gate repo=md :: md decode, inspect and bytecode print a card whose tree is not valid miniscript without saying so; pinned by reading_verbs_are_unchanged. Needs Brian's ruling and a wording. Closed 2026-12-26: the reading verbs now warn that the policy is not valid miniscript.
- [md-keyed-vectors-vendored-copies-old] status=open grade=M kind=test owner=none filed=2026-12-25 src=agent-reports/build-md-batch-1225.md#5 repo=md :: 17 keyed vectors of md-codec hold other keys since this branch; the copies in seedhammer md/testdata/vectors, mnemonic-engrave, mnemonic-toolkit vendor and mnemonic-refugium vendor must be taken anew
- [md-nokey-after-text-path-open] status=closed@395d5d12 grade=N kind=ux owner=none filed=2026-12-25 src=agent-reports/build-md-batch-1225.md#3 repo=md :: the no-key warning says of one after() "that path is open today" or "that path is open"; another condition can stand beside the lock; say "this lock"
- [md-chain-label-not-branch-number] status=open grade=N kind=ux owner=none filed=2026-12-25 src=agent-reports/build-md-batch-1225.md#9 repo=md :: for <1;0> and <2;3> the address labels say chain 0 and 1, the place in the brackets, and not the branch numbers
- [md-decompose-long-line-slow] status=open grade=N kind=perf owner=none filed=2026-12-25 src=agent-reports/build-md-batch-1225.md#9 repo=md :: `md decompose --in` of one line of 2 MB runs over 60 seconds; bound the length of a descriptor before it is parsed
- [md-verdict-wpkh-called-legacy] status=open grade=N kind=ux owner=none filed=2026-12-25 src=agent-reports/build-md-batch-1225.md#9 repo=md :: the coordinators note says "Liana 8.0-15.0: refuses (legacy wrapper)" of wpkh, which is no legacy wrapper; needs a reason of its own in the generated table
- [md-address-no-in-flag] status=open grade=N kind=input owner=none filed=2026-12-25 src=agent-reports/build-md-batch-1225.md#9 repo=md :: address, descriptor and shape-key read a card file only through standard input; decode, inspect, bytecode and verify have --in
- [md-template-branch-twice-still-rendered] status=open grade=M kind=input owner=none filed=2026-12-25 src=coordinator:agent-reports/review-md-batch-1225.md repo=descriptor-mnemonic :: address and descriptor --template take <0;0> without a word, and descriptor prints a form that BIP 389 forbids and Bitcoin Core refuses; encode refuses it
- [md-dead-path-beside-good-not-said] status=open grade=M kind=funds owner=none filed=2026-12-25 src=coordinator:agent-reports/review-md-batch-1225.md repo=descriptor-mnemonic :: a card with a good path and a path that can never be met (blocks and time mixed) gets no word about the dead path, which can be the backup path
- [md-windows-deep-read-dead-code] status=closed@616be327 grade=I kind=test owner=none filed=2026-12-26 repo=md :: the nightly windows job could not compile the deep_read_1225 test: items only unix uses (pull request 125).
- [md-windows-crlf-tests] status=closed@616be327 grade=I kind=test owner=none filed=2026-12-26 repo=md :: four tests read files with LF line ends assumed and failed on a Windows checkout; .gitattributes keeps those files LF (pull request 125).
- [md-history-steps-cmdhist-off] status=open grade=M kind=secret owner=none filed=2026-12-26 repo=md :: with shopt -u cmdhist the printed history steps remove only the line that names the command.
- [md-history-steps-cmdhist-off] status=closed@d991cde6 grade=M kind=secret owner=none filed=2026-12-26 repo=md :: with shopt -u cmdhist the printed history steps remove only the line that names the command. (2026-12-26: the text now says to delete every line of the command; pull request 126.)
- [md-encode-one-key-two-depths] status=closed@47cf9a3e87aded336ccc8a1e31de850b41968dbe grade=M kind=funds owner=none filed=2026-12-25 src=coordinator:agent-reports/review-fold-sh-1225.md refs=me-descriptor-one-key-two-depths repo=descriptor-mnemonic :: md encode refuses two slots that give one public key at the same address, whatever the steps below the keys. (2026-12-26: mended; pull request 127.)
- [md-shape-key-repair-no-same-key-warning] status=open grade=N kind=ux owner=none filed=2026-12-26 src=coordinator:agent-reports/review-hosts-same-key-1226.md repo=descriptor-mnemonic :: md repair and md shape-key say nothing about a card in which two seats are one key; neither makes or shows a wallet.
- [toolkit-duplicate-key-slots-words] status=open grade=N kind=ux owner=none filed=2026-12-26 src=coordinator:agent-reports/build-hosts-same-key-1226.md repo=mnemonic-toolkit :: friendly.rs says of DuplicateKeySlots "the SAME key at the SAME use-site"; since md-codec's same_key rule the steps may differ.
- [md-decompose-path-exact-rows] status=open grade=M kind=test owner=none filed=2026-12-30 repo=descriptor-mnemonic :: the test of decompose's --path-exact rule has no row for purposes 44, 45, 49, 86 and 87; taking 44, 49, 86 and 87 out of mk_needs_path_exact turns no test red.
- [md-decompose-path-exact-unsaid] status=open grade=M kind=ux owner=none filed=2026-12-30 repo=descriptor-mnemonic :: decompose --emit commands adds --path-exact for a path that lost a mark in the middle and does not say why; mk then makes the card with a warning where it refused before.
- [md-lost-marks-path-not-echoed] status=open grade=N kind=ux owner=none filed=2026-12-30 repo=descriptor-mnemonic :: for some five-step 270028 paths typed with h and with marks lost, the refusal prints (not echoed) in place of the probable path.
- [md-verify-parent-line-zero-text] status=open grade=N kind=ux owner=none filed=2026-12-30 repo=md :: `md verify` explains `00000000` also when the card does not state it.
- [md-keyless-note-one-slot] status=open grade=N kind=ux owner=none filed=2026-12-30 repo=md :: The keyless note counts a stated `00000000` as a fingerprint and is silent when one slot lacks one.
- [md-old-card-called-keyless] status=open grade=N kind=ux owner=none filed=2026-12-30 repo=md :: `md decode` and `md inspect` of a card with field 0x02 say `no keys` above the refusal.
- [md-fuzz-tests-not-in-ci] status=open grade=N kind=test owner=none filed=2026-12-30 repo=md :: CI and the local gate build only the fuzz targets; the tests of the fuzz crate (fuzz/tests/gen_corpus.rs) are compiled and run by no job, so they can break unseen.
- [md-decompose-assert-ne-vacuous] status=open grade=M kind=test owner=none filed=2026-12-30 repo=md :: The assert_ne in cmd_decompose_roundtrip.rs passes only because of the checksum; its comment and message still say the keys come back at depth 0.
- [md-verdict-harness-zero-parent-text] status=open grade=N kind=docs owner=none filed=2026-12-30 repo=md :: The comment on the Liana fixtures in cli_coordinator_verdict.rs says md descriptor prints a zero parent fingerprint.
- [md-corpus-bare-fingerprint-on-account-key] status=closed@de76243b grade=M kind=funds owner=none filed=2026-12-25 src=coordinator/agent-reports/build-md-deep-read-1225.md repo=descriptor-mnemonic :: The conformance records printed a fingerprint before an account key with no path (2026-12-31: fixed, both source vectors carry their account paths).
- [md-dead-conjunct-wrapped-zero] status=closed@a887be3f grade=M kind=funds owner=none filed=2026-12-25 src=coordinator/agent-reports/review-astra-md-1225.md#m-3 refs=md09-dead-conjunct-path-shown repo=md :: policy_shape showed a wrapped impossible branch as a path that can spend (2026-12-31: fixed, never_met judges wrappers and nested branches, test a_complete_summary_has_no_path_that_can_never_be_met).
- [final-owner-mixed-chunks-no-next-step] status=open grade=M kind=ux owner=none filed=2026-12-31 src=agent-reports/review-final-owner-1231.md repo=descriptor-mnemonic :: Strings of two md1 cards mixed: "chunks in the set disagree on version, chunk-set-id, or count" does not say that they are of two cards nor what to do; mt says "chunk set id mismatch: expected 0x81f1d, chunk 2 carries 0x96fe1", also with no next step. mk's text ("chunks of two cards mixed") is the model.
- [md-decode-no-keys-of-keyed-card] status=open grade=N kind=docs owner=none filed=2026-12-31 src=review-final-attacker-1231 repo=descriptor-mnemonic :: md decode of a card that carries keys ends with "stdout is a keyless descriptor template (no keys)"; true of stdout, but it does not say that the card has keys (md inspect does).
- [md-mk-codec-pin-comment] status=closed@2273dfda92a867d66f7cc439a944cc2bfed1c917 grade=N kind=docs owner=none filed=2026-12-30 src=agent-reports/rereview-drafts-K-1230.md#n-2 repo=descriptor-mnemonic :: `crates/md-cli/Cargo.toml:66` says the pin is "at the merge of" PR 74; it is that branch's head, 217ee0b1. After a merge commit it is in main all the same; a squash would lose it, so 74 must be merged by a merge commit. (2026-12-31: the pin is now the merge commit, so the comment holds.)
- [md-own-stream-alias-helpers] status=open grade=N kind=tooling owner=none filed=2026-12-31 src=coordinator/agent-reports/raise-io-lib-020-1231.md refs=io-lib-stdio-alias-identity repo=md :: md keeps its own copy of the stream-alias helpers, while mnemonic-io-lib 0.2.0 offers names_stdio_stream and also asks the kernel about symlinks.
- [md-seat-advice-seven-cards-few-orders] status=closed@72b47941b4ed4c2f2371af4d8a4cec67e4e0ad72 grade=M kind=ux owner=none filed=2026-12-31 src=coordinator/agent-reports/review-c13-md-ms-1231.md repo=md :: seat/disposition.rs:69 chooses the seat advice by the number of cards (7 or more), not by the number of possible orders. With seven cards on different paths and few orders (wallet_tie set 57) the holder no longer hears that leaving --seat out lets md take the order a key card names. The text printed instead is true and md still refuses. (2027-01-01: mended.)
- [md-decompose-note-double-period] status=closed@50b79cb065cc83054c53891d939669a0c972e024 grade=N kind=ux owner=none filed=2026-12-31 src=coordinator/agent-reports/review-c13-md-ms-1231.md repo=md :: md decompose of a sigless policy prints "resource limit violations.. The decomposition itself is sound": the new --experimental text ends with a period and decompose/mod.rs:594 adds one. (2027-01-01: mended.)
- [md-version-disagrees-advice] status=open grade=N kind=ux owner=none filed=2026-12-31 src=review-c16-md-mk-ms-1231 repo=md :: main.rs print_keep_card_note: VersionDisagrees says to use a version of md that reads the card, but no version accepts strings and content of different versions; print only "Keep the card." and add a test. (2027-01-01: still printed at e82fb8eb; the coordinator ruled that VersionDisagrees keeps the one keep-card line.)
- [md-keyless-note-one-slot-plural] status=open grade=N kind=ux owner=none filed=2026-12-31 src=review-c16-md-mk-ms-1231 repo=md :: encode note for one slot without a fingerprint says "those keys"; use "that key".
- [md-decompose-limit-text] status=open grade=N kind=ux owner=none filed=2026-12-31 src=review-c16-md-mk-ms-1231 repo=md :: decompose's 65536-byte refusal calls any input a descriptor and gives no next step; say that the input is too long to be one descriptor and to check the file.
