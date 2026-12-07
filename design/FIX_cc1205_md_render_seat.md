# FIX_cc1205_md_render_seat: no "cannot spend" on a no-key card, template renders refuse a contradicted origin, seating resolves an elided keyless origin, a NOT-equal verdict withholds `--out`, `--key` errors stop echoing the argument (cc1205 md#1 to md#5)

Small-fix track. Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-05. Repo descriptor-mnemonic, branch
`fix/cc1205-md-render-seat`, cut from `origin/main` 14a8fa40 (the default branch is `main`). Crate `md-cli` only: no
md-codec change, no wire change, no flag added or removed. Lockstep: the toolkit CLI manual `42-md.md` (section 3).
The mnemonic-gui md schema mirror does not change (no flag changes; `md gui-schema` carries no help text, measured:
its JSON has no `help` key).

Binding source: coordinator `agent-reports/grade-codex-constellation-1205.md` (rows md#1 to md#5 of "Grades and
routes", the reasons, "Verb placement", FIX document 3, rulings R1, R2, R3). Evidence: the md triage
`agent-reports/triage-codex-constellation-md-1205.md` and its scratch `/scratch/cache/triage-cc1205-md/`; the grader's
scratch `/scratch/cache/grade-cc1205/` (`md3-compose-fill.diff`). The audit: `reports/codex-constellation-1205/md.md`.

Toolchain: `$HOME/.cargo/bin` first in PATH; cargo 1.85.0 (`rust-toolchain.toml`); `--locked`; nextest; never
`--release`; environment per coordinator `briefs/cargo-env-standard-1124.md`. Test data only: the public signet tpub
`KA` (`crates/md-cli/tests/bh1119_md_output_advisories.rs`), the fixture keys of
`crates/md-cli/tests/fixtures/pathological/keys.txt` and `fixtures/seating/`, and testnet key cards minted from the
two public BIP-39 test phrases `abandon x11 about` and `legal winner thank year wave sausage worth useful legal winner
thank yellow` (section 4.3). The `--key` secret rows use the synthetic sentinel `SENTINELxprvNOTAREALKEY123`.

Every `file:line` below is at 14a8fa40 unless it names another sha.

## 1. The defects still hold at 14a8fa40

`git fetch` on 2026-12-05: `origin/main` = 14a8fa40, the sha the grading cites. Each cited line was re-read:

- **md#1** (I). The five unconditional watch-only notes the ruling names are at `crates/md-cli/src/cmd/descriptor.rs:311,322,518`
  and `crates/md-cli/src/cmd/address.rs:121,139` (the `OutputClass::WatchOnly` argument lines of
  `emit_output_class_advisory`). The rule they skip, `keyless_advisory::emit_card_advisories`, is at
  `crates/md-cli/src/keyless_advisory.rs:173-197`. The encode half (`md-encode-keyed-nokey-says-cannot-spend`,
  `design/FOLLOWUPS.md:3599`) is `crates/md-cli/src/cmd/encode.rs:222-227` (`--json`) and `:309-314` (text), which print
  the watch-only note after the `--experimental` warning of `:141-147`. **Wider than the ruling's five sites
  (measured):** `md inspect` (`cmd/inspect.rs:83-88` `--json`, `:171-176` text) and `md repair` (`cmd/repair.rs:128-133`)
  print the same note for the same card. Probe (`/scratch/cache/cc1205-md/probe1.sh`, a signet card minted from
  `wsh(or_d(pk(@0/<0;1>/*),after(100)))` with `--key @0=KA --path bip84 --experimental`): `md descriptor`,
  `descriptor --json`, `address`, `address --json`, `inspect`, `inspect --json` and `repair` each print
  `note: stdout is watch-only — public keys only, cannot spend`, rc 0; `md decode`, `decode --json` and `bytecode`
  print `warning: this card can be spent with NO key when: after(100). ...`. Decision D1 (section 9) brings inspect and
  repair into this fix.
- **md#2** (I). `crates/md-cli/src/cmd/build.rs:118` (`refuse_key_reuse_across_slots`) then `:119` returns the
  template-branch descriptor with no call to `cmd::encode::refuse_key_origin_contradiction` (`cmd/encode.rs:349`,
  called by encode at `:169` and decompose at `decompose/prove.rs:193`). `md descriptor --template 'wpkh(@0/<0;1>/*)'
  --network signet --key "@0=[aabbccdd/84'/1'/5']KA"` prints `wpkh([aabbccdd/84'/1'/5']tpubDC2Q4xK4XH72VGttp6K9U9ABT...)#aqxzcp6f`,
  rc 0 (KA is depth 3, child 0'). The same holds for a template-declared origin: `md descriptor --template
  "wpkh(@0/84'/1'/5'/<0;1>/*)" --network signet --key @0=KA` prints `wpkh(tpubDC2Q4xK4XH72VGtt...)#xfksqg6g`, rc 0,
  while `md encode` of the same template and key refuses (rc 2, the text in section 2.2).
- **md#3** (KNOWN, `bh1125-fable-m2-seating-ignores-elided-keyless-origin`, `design/FOLLOWUPS.md:3661`).
  `crates/md-cli/src/seat/satisfy.rs:98-108` `slot_declarations` reads the expanded origin as is (empty for an elided
  one); `seat/mod.rs:170` calls it; `seat/mod.rs:193` composes and does not fill. `check_card_network_kinds` is called
  at `seat/mod.rs:154` (the function is at `:201`; the grading's `:150` is off by four). `fill_canonical_origins` is
  `cmd/encode.rs:459-513`. BIP: `bip/bip-mnemonic-descriptor.mediawiki:188-194` ("A keyed card ... MUST carry every
  key's origin explicitly ... An encoder MUST NOT write a depth-0 origin on a keyed card.") and `:222-225` ("On a
  keyless Template Card, a decoder MUST resolve a depth-0 origin ... through the corresponding canonical origin before
  deriving keys."). Measured: the default `md encode 'wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))'` card
  (`md1yppqqxppcg2zwgjsnaf20fmv`, identical to the `--path m` mint) seated with its own mainnet or testnet mk1 cards
  refuses, rc 2, `2 slot(s) unfilled, 2 card(s) left over` (rows S3a, S3b, section 4).
- **md#4** (I). `crates/md-cli/src/cmd/descriptor.rs:226-235`: with `--emit md1`, `emit_md1_card` (`:474`) writes
  `--out` through `cmd::write_artifact` (`:500`) whatever the verdict; the verdict only overrides the exit code
  (`:235`). The existing test `c5_verify_against_md1_string_is_not_an_input`
  (`crates/md-cli/tests/bh1119_md_out_names_input.rs:754-776`) pins that a NOT-equal run writes `--out`
  (`design/FIX_bh1119_md_out_names_input.md:170`, row c5).
- **md#5** (M, secret, non-gating). `crates/md-cli/src/parse/keys.rs:75` (`--key expects @i=XPUB, got: {arg}`),
  `:725-727` (`--key expects @i=XPUB or @i=[fp/path]XPUB, got: {arg}`), `:746` (`` `[{rest}` is missing its closing
  `]` ``). The grep of every value-carrying parse error is section 2.5.

## 2. Spec delta and holder-visible texts

### 2.1 md#1 (ruling R3): the card advisories rule on every verb that prints a keyed card

Rule, stated once: a verb that prints (or mints) a KEYED descriptor or card prints, after its other stderr lines, what
`md decode --json` prints for that card: the no-key warning in `md decode`'s wording when the card's policy has a
spend path that needs no key, **instead of** the watch-only note; otherwise the watch-only note. No new text.

- Production sites that change: `cmd/descriptor.rs:310-313`, `:321-324`, `:517-520`; `cmd/address.rs:120-123`,
  `:138-141`; `cmd/inspect.rs:83-88`, `:171-176`; `cmd/repair.rs:128-133`. Each calls
  `keyless_advisory::emit_card_advisories(&descriptor, &mut stderr)`. On a keyless card (inspect, repair) that
  function prints the template note exactly as today (`keyless_advisory.rs:190-196`), so keyless output is unchanged.

  On `md descriptor --template` and `md address --template` (the input is a template plus `--key`, not a card) the
  four sites use the same rule with `md encode`'s wording: `keyless_advisory` gains
  `emit_card_advisories_as(descriptor, verb, w)` (the body of `emit_card_advisories`, with `verb` in place of
  `Verb::Decode`), and `emit_card_advisories(d, w)` becomes `emit_card_advisories_as(d, Verb::Decode, w)`;
  descriptor.rs:310-313, :321-324 and address.rs:120-123, :138-141 pass `if args.template.is_some() { Verb::Encode }
  else { Verb::Decode }`. The printed line is then existing text: `warning: --experimental relaxed the signature rule.
  This descriptor can be spent with NO key when: after(100). ... Malleability, resource limits, repeated keys and
  timelock mixing were still checked.` `--emit md1` (descriptor.rs:517-520) is seating-only
  (`check_emit_md1_input_mode`) and keeps Decode.
- The encode half (`cmd/encode.rs:222-227`, `:309-314`): encode has already printed its own `--experimental` warning
  (`cmd/encode.rs:141-147`, `Verb::Encode` wording); the class note after a mint follows the same rule without
  printing a second warning: a keyed card whose policy needs no key gets **no** class note; a keyed card otherwise gets
  the watch-only note; a keyless card gets the template note. (D2.)
- Texts printed, unchanged in wording (`keyless_advisory.rs:110-150`, `Verb::Decode`). For the three TRACE templates
  (measured with `md decode --json` at 14a8fa40, `/scratch/cache/cc1205-md/logs/decode-warnings.txt`):
  - `after(100)`: `warning: this card can be spent with NO key when: after(100). A path there needs no secret at all: once its timelock condition is met, anyone who has this policy and its public keys can spend it. after(100) is block height 100, not 100 blocks from now; md cannot see the chain, so if the chain is already past height 100, that path is open today. It was minted with --experimental; the card carries no record of that, so this is derived from the policy itself.`
  - `1`: `warning: this card can be spent with NO key, NO secret and NO timelock: anyone who has this policy and its public keys can spend it now. It was minted with --experimental; the card carries no record of that, so this is derived from the policy itself.`
  - `sha256(H)`: `warning: this card can be spent with NO key when: sha256(6c60f404f8167a38fc70eaf8aa17ac351023bef86bcb9d1086a19afe95bd5333). Whoever learns a preimage named there can spend that path without a key once any timelock beside it is met. If such a preimage is engraved, THE PLATE IS BEARER ACCESS. It was minted with --experimental; the card carries no record of that, so this is derived from the policy itself.`
- Spec text. `design/SPEC_v0_15_1_address_and_network.md:76`, old: `stdout is the address list alone. An md1 card
  carries no network, so text mode first prints on` ... (paragraph unchanged), new paragraph appended after `:78`
  (`network` field names it.): ``On a card whose policy has a spend path that needs no key, the last stderr line is
  md decode's no-key warning instead of the watch-only note (`md encode`'s wording on `--template` input).``
- CHANGELOG (`## md-cli [Unreleased]`, `### Fixed`): `- **A keyed card with a spend path that needs no key is no
  longer called watch-only.** \`md descriptor\` (text, \`--json\`, \`--emit md1\`), \`md address\` (text, \`--json\`),
  \`md inspect\` (text, \`--json\`) and \`md repair\` printed \`note: stdout is watch-only — public keys only, cannot
  spend\` for a card that anyone can spend; they now print \`md decode\`'s no-key warning instead, and \`md encode
  --experimental\` no longer prints the note after its own warning on such a card (cc1205 md#1).`

### 2.2 md#2: template renders run encode's origin-contradiction refusal

`cmd/build.rs` `build_descriptor`, template branch: after `refuse_key_reuse_across_slots(&descriptor, args.cmd)?`
(`:118`) add `crate::cmd::encode::refuse_key_origin_contradiction(&descriptor, &parsed_keys, &[])?`. It covers both
`md descriptor --template` and `md address --template` (both build through `build_descriptor`) and both origin
sources (a bracket `@i=[fp/path]XPUB` and a template-declared `@i/path/...`). Exit 2 (`CliError::BadXpub`, as encode).
Text: encode's, unchanged (`cmd/encode.rs:395-412`). For the TRACE row (KA, origin `m/84'/1'/5'`), stderr is exactly:

`md: --key @0: the extended key states depth 3 and child number 0', but the origin this card declares for @0 is `m/84'/1'/5'`, whose step 3 is 5'. An md1 card does not carry a key's depth or child number: a restore rebuilds both from the declared origin, so this card would restore a different xpub under an origin this key was not derived at (`md decompose` and `mk encode` refuse the same record). Declare the origin this key was derived at, in the template or with --path.`

stdout is empty. The positional-card and seating branches are untouched (a decoded card is never re-admitted: CLAUDE.md
"Admission versus existing cards").

CHANGELOG (`### Fixed`): `- **\`md descriptor --template\` and \`md address --template\` refuse a key whose own depth
or child number contradicts its slot's origin** (exit 2, \`md encode\`'s message), instead of printing the xpub
re-headered under that origin (cc1205 md#2).`

### 2.3 md#3 (ruling R2): seating resolves an elided keyless origin, and the composed descriptor writes it

- `seat/satisfy.rs` `slot_declarations(policy, network)`: the signature gains `network: bitcoin::Network`; the caller
  `seat/mod.rs:170` passes `req.network` (`--network`, the only source; `check_card_network_kinds` at `:154` has
  already refused cards of the other kind). A slot whose expanded origin is empty AND that has no
  `OriginPathOverrides` entry declares the wrapper's canonical origin, coin `0'` on mainnet and `1'` on any other
  network (BIP `:190-192`). A wrapper with no canonical origin keeps the empty declaration (unchanged behaviour).
- One shared helper resolves the canonical origin for a network and is called by both `slot_declarations` and
  `fill_canonical_origins` (`cmd/encode.rs:467-480` becomes a call to it); the override test (`:474-482`) is shared the
  same way. (Placement and names: D3.)
- `seat/mod.rs:193`: after `compose::compose(...)`, call `crate::cmd::encode::fill_canonical_origins(&mut descriptor,
  req.network)` (the grader's `md3-compose-fill.diff`), so the keyed result never keeps a depth-0 origin (BIP
  `:193-194`).
- Holder-visible results: the seat succeeds (rows S3a, S3b), the rendered origins are explicit, `--emit md1` mints a
  card that re-renders byte-identical, and the refusal's "Unfilled slots" list names the resolved origin
  (`@1 [48'/0'/0'/2'] (no fingerprint declared)`, row S3c) where it printed `@0 []` before. The keyless refusal's
  advice at `cmd/descriptor.rs:156-163` ("Supply the matching mk1 key cards with --from-mk1 ... and they will be
  seated") becomes true for the default mint; its text is unchanged.
- Spec text. `design/SPEC_wallet_form_converter.md`, A2 paragraph: after `:203` (`... inherits that choice rather than
  overriding it.**`) add the new paragraph: `**A2 elided origin (cc1205 md#3, BIP lines 222-225).** A slot whose
  declaration has an empty origin path and no OriginPathOverrides entry, on a wrapper shape with a canonical origin,
  declares that canonical origin, with coin type 0' when --network is mainnet and 1' otherwise. The composed keyed
  descriptor writes that origin explicitly; it never keeps a depth-0 origin.`
- CHANGELOG (`### Fixed`): `- **Seating fills the default keyless card.** A keyless canonical-wrapper card minted
  without \`--path\` (its origin elided) now seats its own mk1 cards: each slot declares the canonical origin (coin
  type from \`--network\`), and the composed descriptor and \`--emit md1\` card carry that origin explicitly
  (cc1205 md#3; closes bh1125-fable-m2).`

### 2.4 md#4 (ruling R1): a NOT spend-equal verdict withholds `--out`

- `cmd/descriptor.rs:226`: inside `if args.emit == Some(Emit::Md1)`, before `emit_md1_card`, when the verdict is NO
  (`verify_exit == Some(exit::NO)`) and `--out FILE` is given: FILE is not opened and not created, stderr adds, after
  the verdict line, exactly `md: --out FILE was not written: the composition is NOT spend-equal to --verify-against.`
  (FILE as given, through `Path::display`), and the run exits 1. Nothing else follows on stderr (D4). stdout is
  unchanged in every mode: with `--emit md1` and no `--out` the card still goes to stdout on a NOT verdict, and the
  plain descriptor still goes to stdout (FIX_md_output_sink.md:73-76; `r3_verify_against.rs:254-261`). A
  standard-stream alias as FILE (`--out /dev/stdout`) is treated as any FILE: not written (D5).
- Help text, `crates/md-cli/src/main.rs:576-585` (`--out` of `md descriptor`), old sentence: `OVERWRITES an existing
  file, and tightens its mode.` new: `OVERWRITES an existing file, and tightens its mode; with --verify-against, a NOT
  spend-equal verdict writes nothing to FILE.` (D6.)
- Spec row. `design/FIX_bh1119_md_out_names_input.md:170`, row c5, old: `| c5 | \`c5_verify_against_md1_string_is_not_an_input\` | \`md descriptor M --from-mk1-file K.txt --emit md1 --verify-against M --out M\` (no file named M) | rc 5 (NOT spend-equal), a file named M = the keyed card | same |`
  new: `| c5 | \`c5_verify_against_md1_string_is_not_an_input\` | \`md descriptor M --from-mk1-file K.txt --emit md1 --verify-against M --out M\` (no file named M) | rc 1 (NOT spend-equal), a file named M = the keyed card | rc 1, stderr ends \`md: --out M was not written: the composition is NOT spend-equal to --verify-against.\`, no file named M (FIX_cc1205_md_render_seat R1) |`
  (The old row's "rc 5" was already wrong: the test asserts rc 1, `bh1119_md_out_names_input.rs:774`.)
- CHANGELOG (`### Fixed`): `- **\`md descriptor --emit md1 --out FILE --verify-against X\` no longer writes FILE when
  the verdict is NOT spend-equal.** It prints \`md: --out FILE was not written: the composition is NOT spend-equal to
  --verify-against.\` and exits 1, so a mismatched run cannot overwrite a good backup. stdout is unchanged
  (cc1205 md#4).`

### 2.5 md#5: no `--key` or `--fingerprint` parse error prints the argument

Grep of every value-carrying error in `crates/md-cli/src/parse/keys.rs` (non-test code, `grep -n 'format!\|why:'`)
and of every whole-argument echo in `crates/md-cli/src` (`grep -rn 'got: {\|{arg}'`). Decision per site:

| site | old text | new text | why |
|---|---|---|---|
| `keys.rs:75` | `--key expects @i=XPUB, got: {arg}` | `--key expects @i=XPUB (argument not shown: it may be secret)` | grading text |
| `keys.rs:725-727` | `--key expects @i=XPUB or @i=[fp/path]XPUB, got: {arg}` | `--key expects @i=XPUB or @i=[fp/path]XPUB (argument not shown: it may be secret)` | grading text |
| `keys.rs:746` | `` `[{rest}` is missing its closing `]` `` | `` the `[` origin is missing its closing `]` `` | grading text |
| `keys.rs:193` | `--key index must be 0..255, got: {s}` | `--key index must be 0..255 (argument not shown: it may be secret)` | D7: `{s}` is the text before the first `=`, an unvalidated part of the argument |
| `keys.rs:618` | `--fingerprint expects @i=HEX, got: {arg}` | `--fingerprint expects @i=HEX (argument not shown: it may be secret)` | D7: the whole argument |
| `keys.rs:757` | ``fingerprint must be 8 hex chars, got `{fp_str}` `` | `fingerprint must be 8 hex chars` | D7: unvalidated bracket text |
| `keys.rs:783` | ``path `{path_str}` could not be parsed: {e}`` | `path could not be parsed: {e}` | D7: unvalidated bracket text; `{e}` is bitcoin's `bip32::Error` text, no value (measured: `invalid child number format`) |
| `keys.rs:79` | `base58check decode: {e}` | unchanged | prints one byte (`invalid base58 character`) or the 4-byte checksum, never the key |
| `keys.rs:84,104,163,176` | length, version bytes, depth, point error | unchanged | no part of the key body |
| `keys.rs:624,636,641` | `--fingerprint` length; `invalid hex byte: {s}` | unchanged | a length, or at most two characters of an 8-character value |
| `keys.rs:776,790` | `path is empty after /: [{origin}]`, `` `[{origin}]` has no xpub after it `` | unchanged | `{origin}` there has passed the 8-hex fingerprint check and the path parse, so it is a fingerprint and a path, nothing else |
| `parse/path.rs:139`, `cmd/descriptor.rs:358,363` | `--path ... {arg}`, `--verify-against {arg}: ...` | unchanged | not key-material flags (an origin path; an md1 string or a file path) |

Rendered lines (the `md: ` prefix and, for `BadOrigin`, `--key @{i}: origin notation ` come from `error.rs:150-152`):
`md: --key expects @i=XPUB (argument not shown: it may be secret)`;
`md: --key expects @i=XPUB or @i=[fp/path]XPUB (argument not shown: it may be secret)`;
``md: --key @0: origin notation the `[` origin is missing its closing `]` ``;
`md: --key index must be 0..255 (argument not shown: it may be secret)`;
`md: --fingerprint expects @i=HEX (argument not shown: it may be secret)`;
`md: --key @0: origin notation fingerprint must be 8 hex chars`;
`md: --key @0: origin notation path could not be parsed: invalid child number format`. Exit codes unchanged (2).

Which verbs reach `parse_key` (`md encode` and `md verify` `--key`) and `parse_key_with_origin` (`md descriptor` and
`md address` `--template --key`): per call sites `parse/keys.rs`, `cmd/build.rs`. CHANGELOG (`### Security`): `-
**\`--key\` and \`--fingerprint\` syntax errors no longer print the argument** (a mispasted xprv or seed reached
stderr). Seven messages drop the value; each says \`(argument not shown: it may be secret)\` where the whole argument
was printed (cc1205 md#5).`

## 3. Toolkit CLI manual lockstep (mnemonic-toolkit PR, lands with the md PR; the builder opens it)

File `docs/manual/src/40-cli-reference/42-md.md` at mnemonic-toolkit `origin/master` 36240d65 (last change to the
file 1660416a). Line numbers there. The grading names :130, :232, :261, :381; :43, :173 and :176 are added (D8).

- **T1 `:43`** (`md encode` `--experimental` row), old end: `Prints a warning naming those conditions, or a note when
  the flag relaxed nothing |` new end: `Prints a warning naming those conditions, or a note when the flag relaxed
  nothing; on a card that carries keys the warning replaces the watch-only note |`
- **T2 `:130`**, old last sentence: `On a card that carries public keys, \`md decode --json\` (and \`md bytecode\`)
  print \`note: stdout is watch-only — public keys only, cannot spend\`, except on a card that has a no-key spend path,
  where the warning replaces the note; the text form, which prints only the \`@N\` template, prints \`note: stdout is a
  keyless descriptor template (no keys)\`.` new: `On a card that carries public keys, \`md decode --json\`, \`md
  bytecode\`, \`md inspect\`, \`md repair\`, \`md descriptor\` and \`md address\` print \`note: stdout is
  watch-only — public keys only, cannot spend\`, except on a card that has a no-key spend path, where each of them
  prints this warning instead of the note; the text form of \`md decode\`, which prints only the \`@N\` template,
  prints \`note: stdout is a keyless descriptor template (no keys)\`; \`md descriptor --template\` and \`md address --template\` print \`md encode\`'s wording of the warning.`
- **T3 `:173`** (`md address` `--key` row), old end: `its fingerprint must AGREE with \`--fingerprint\` when both name
  the same slot |` new end: `its fingerprint must AGREE with \`--fingerprint\` when both name the same slot. A key
  whose own depth or child number contradicts its slot's origin is refused (exit 2) with \`md encode\`'s message |`
- **T4 `:176`** (`--from-mk1` row), old end: `then composes the concrete wallet. Mutually exclusive with \`--template\`
  |` new end: `then composes the concrete wallet. A slot whose origin the card elides (the default keyless mint of a
  canonical wrapper) declares the wrapper's canonical origin, with coin type \`0'\` under \`--network mainnet\` and
  \`1'\` otherwise, and the composed wallet carries that origin. Mutually exclusive with \`--template\` |`
- **T5 `:232`** (`--verify-against` row), old end: `Admissible on every input mode that composes a descriptor here (the
  positional card, \`--from-mk1\`/\`--from-mk1-file\` seating, \`--template\`) |` new end: `Admissible on every input
  mode that composes a descriptor here (the positional card, \`--from-mk1\`/\`--from-mk1-file\` seating,
  \`--template\`). With \`--emit md1 --out FILE\`, a NOT spend-equal verdict writes nothing to FILE: stderr ends
  \`md: --out FILE was not written: the composition is NOT spend-equal to --verify-against.\` and the exit is \`1\` |`
  (the grading's sentence, plus the printed line).
- **T6 `:264`** (below the worked example whose `:261` is the watch-only note), old: `(stdout is the descriptor line;
  every \`note:\` line is stderr.)` new: `(stdout is the descriptor line; every \`note:\` line is stderr. On a card
  with a spend path that needs no key, the no-key warning of \`md decode\` replaces the watch-only note.)` The example
  itself is unchanged (measured under the scratch fix: same stdout `wpkh([73c5da0a/84'/0'/0']xpub6BemYiVN...dUC/<0;1>/*)#j8a2anzg`,
  same last stderr line, rc 0; KA-style key `xpub6CatWdiZ...PW6V` is depth 3, child 0', consistent with `84h/0h/0h`).
- **T7 `:381`** (`md bytecode`), old last sentence: `If the card has a spend path that needs no key, \`md bytecode\`
  prints the no-key warning (see \`md decode\`) instead of the note.` new: `If the card has a spend path that needs no
  key, \`md bytecode\` prints the no-key warning (see \`md decode\`) instead of the note, as \`md inspect\`, \`md
  repair\`, \`md descriptor\` and \`md address\` do.`

No manual row quotes any md#5 message (grep of `42-md.md` for `expects @i`, `closing`, `index must be`, `got: `: no
hit). Toolkit gate: the manual job (`docs/manual/tests/lint.sh`, flag coverage included).

## 4. TRACE rows

New file `crates/md-cli/tests/cc1205_md_render_seat.rs`, one `#[test]` per row named exactly as the "test" column,
helpers as in the author's scratch copy `/scratch/cache/cc1205-md/cc1205_md_render_seat.rs` (sha256
`2e8b81c998a46220f44a8c13b6942385480c7a2666c5f90dc8c1f4eb40f5f3d5`, 13 tests; the builder commits it as the RED
commit). `md` = `Command::new(env!("CARGO_BIN_EXE_md"))`. `CARD(t)` = the md1 strings of `md encode t --network
signet --path bip84 --key @0=KA --experimental`. `T3` = the three no-key templates `wsh(or_d(pk(@0/<0;1>/*),after(100)))`,
`wsh(or_d(pk(@0/<0;1>/*),1))`, `wsh(or_d(pk(@0/<0;1>/*),sha256(H)))`, H = `6c60f404f8167a38fc70eaf8aa17ac351023bef86bcb9d1086a19afe95bd5333`.
`WATCH` = `note: stdout is watch-only — public keys only, cannot spend`. `W(t)` = the decode warning of section 2.1.

| row | test | command | 14a8fa40 (RED, measured) | fixed (GREEN, measured with the scratch fix) |
|---|---|---|---|---|
| S1a | `cc1205_md1_keyed_card_with_a_no_key_path_never_says_cannot_spend` | for t in T3: `md V CARD(t)` for V in `descriptor`, `descriptor --json`, `address --network signet`, `address --network signet --json`, `inspect`, `inspect --json`, `repair` | rc 0; stderr carries `WATCH`; fails at `:132` (first: after(100), `descriptor`) | rc 0; no `cannot spend` on stderr; stderr carries `warning: this card can be spent with NO key` (= `W(t)`) |
| S1b | `cc1205_md1_encode_keyed_card_with_a_no_key_path_never_says_cannot_spend` | for t in T3, with and without `--json`: `md encode t --network signet --path bip84 --key @0=KA --experimental` | rc 0; stderr ends with `WATCH`; fails at `:162` | rc 0; stderr carries `warning: --experimental relaxed the signature rule. This descriptor can be spent with NO key`, no `cannot spend` |
| S1c | `cc1205_md1_seated_card_with_a_no_key_path_never_says_cannot_spend` | `md V md1yqfdsssj5qqcyc9xcqqqqxgyhndtgjr7635d --from-mk1 <NOKEY_MK1 x2>` for V in `descriptor`, `descriptor --json`, `address`, `descriptor --emit md1` | rc 0; `WATCH` on stderr; fails at `:188` | rc 0; no `cannot spend`; stderr carries `warning: this card can be spent with NO key when: after(100).` |
| S1d | `cc1205_md1_control_signature_required_card_still_says_watch_only` | `CARD(wsh(pk(@0/<0;1>/*)))` through `descriptor`, `descriptor --json`, `address --network signet`, `inspect`, `repair`; and the encode itself | PASS (guard) | PASS: a stderr line equals `WATCH`; no `can be spent with NO key` |
| S1e | `cc1205_md1_template_render_with_a_no_key_path_says_experimental_not_minted` | for V in `descriptor`, `descriptor --json`, `address`, `address --json`: `md V --template 'wsh(or_d(pk(@0/<0;1>/*),after(100)))' --network signet --key "@0=[aabbccdd/84'/1'/0']KA" --experimental` | Run: on 14a8fa40 the row fails (stderr has `cannot spend`, no warning); under the author's scratch fix it still fails (stderr has `It was minted with --experimental`); run as printed in all four modes on both binaries (base: `cannot spend` x4; scratch fix: `It was minted` x4) | rc 0, stderr carries `warning: --experimental relaxed the signature rule. This descriptor can be spent with NO key when: after(100).`, no `cannot spend`, no `It was minted` |
| S2a | `cc1205_md2_template_render_refuses_an_origin_the_xpub_header_contradicts` | for V in `descriptor`, `address`: `md V --template 'wpkh(@0/<0;1>/*)' --network signet --key "@0=[aabbccdd/84'/1'/5']KA"` and `md V --template "wpkh(@0/84'/1'/5'/<0;1>/*)" --network signet --key @0=KA` | rc 0, stdout `wpkh([aabbccdd/84'/1'/5']tpubDC2Q4xK4XH72VGttp6K9...)#aqxzcp6f`; fails at `:242` | rc 2, stdout empty, stderr exactly the section 2.2 line plus newline |
| S2b | `cc1205_md2_control_consistent_origin_still_renders` | `--key "@0=[aabbccdd/84'/1'/0']KA"` through `descriptor` and `address` | PASS (guard) | PASS: stdout `wpkh([aabbccdd/84'/1'/0']tpubDC2Q4xK4XH72GXm29HWiRTpMjjpyjDXCHaCMPbJWDKBVTDfHEkbHNrLJYEZdmth48FDXeX3jwWQ5WTMh5sXUA8bWDn3xEj1GdqjLyBpXGSA/<0;1>/*)#cs0k7czd`; `tb1q6rz28mcfaxtmd6v789l9rrlrusdprr9pqcpvkl` |
| S3a | `cc1205_md3_default_keyless_card_seats_its_mainnet_mk1_cards` | `md descriptor md1yppqqxppcg2zwgjsnaf20fmv --network mainnet --from-mk1 <the 4 mk1 of fixtures/seating/v-ap-row1-e2e.txt>`; then `--emit md1`; then `md descriptor --network mainnet <minted>` | rc 2, `2 slot(s) unfilled, 2 card(s) left over`, `@0 [] (no fingerprint declared)`; fails at `:277` | rc 0; stdout `wsh(sortedmulti(2,[73c5da0a/48'/0'/0'/2']xpub6DXuQW1Q2JpZxsEnFKrPvDuiRMmQgU4fzHU1wsvM5EqgGAWRJ3cmwbtS8u1HQjrEHg3YFb7XGnFovPydJ8qpaGNNd2hSEPoheWd27EABdGH/<0;1>/*,[b8688df1/48'/0'/0'/2']xpub6DXuQW1Q2JpZxfSWqC4Mt3brVA7zgxBsuuhnyTb5pQkAfr7DEMQLDryFy63hhhHCHT7CikTkHkphPTtav74CnBcqYNASXSj3Tbt4P5ect9r/<0;1>/*))#3e539h4h`; no `is NOT on this card`; `--emit md1` rc 0; the minted card re-renders byte-identical |
| S3b | `cc1205_md3_default_keyless_card_seats_its_testnet_mk1_cards` | as S3a with `--network testnet` and the 4 testnet mk1 of section 4.3 | rc 2, same refusal; fails at `:277` | rc 0; stdout `wsh(sortedmulti(2,[b8688df1/48'/1'/0'/2']tpubDDuXvjq5jan2ETxCozkpMQJ356YTAWA9cwom3XpZ5eNYhPbTUCiDjVTbpPZSKkoHXVy8jSDKHQhbcpg9fKo3sq62vNxYheTNr99mh3rfrjH/<0;1>/*,[73c5da0a/48'/1'/0'/2']tpubDDuXvjq5jan2D61HJDa31HeizPJdArvkNnax3csWXAmrggizBTFT5opWe81xufQv33vJUbzYaCEtPA3qJQY9hvQrMFckTU7zKvB3wHAnLHe/<0;1>/*))#l4v923gg`; `--emit md1` rc 0; re-renders byte-identical |
| S3c | `cc1205_md3_unfilled_slot_names_its_canonical_origin` | `md descriptor md1yppqqxppcg2zwgjsnaf20fmv --network mainnet --from-mk1 <the mk1 of fixtures/seating/v-b1-wallet.txt>` (cards at 48'/0'/0'/2' and 48'/0'/1'/2') | rc 2, `2 slot(s) unfilled, 2 card(s) left over`; fails at `:306` | rc 2, stdout empty, stderr exactly the five lines below |
| S4a | `cc1205_md4_not_spend_equal_verdict_leaves_an_existing_out_untouched` | FILE holds `PRIOR-GOOD-BACKUP\n`; `md descriptor <v-b1-wallet md1> --from-mk1 <its mk1> --emit md1 --out FILE --verify-against VA` (VA = keys 1,3 card) | rc 1, FILE overwritten with four md1 lines; fails at `:351` | rc 1, stdout empty, stderr carries `NOT spend-equal` and ends `md: --out FILE was not written: the composition is NOT spend-equal to --verify-against.\n`, FILE byte-identical |
| S4b | `cc1205_md4_not_spend_equal_verdict_creates_no_out_file` | as S4a, FILE absent | rc 1, FILE created; fails at `:363` | rc 1, stdout empty, same last stderr line, FILE does not exist |
| S4c | `cc1205_md4_control_spend_equal_verdict_still_writes_out` | as S4a with VA = keys 1,2 card | PASS (guard) | PASS: rc 0, `SPEND-EQUAL`, no `was not written`, FILE starts `md1` |
| S5 | `cc1205_md5_key_syntax_errors_never_echo_the_argument` | the 9 invocations of section 4.2 | `md: --key expects @i=XPUB, got: SENTINELxprvNOTAREALKEY123`; fails at `:427` | each rc != 0, no `SENTINEL` on stdout or stderr, stderr exactly the listed line |

S3c GREEN stderr, exactly:

```
md: seating refused: this card set does not seat. Completeness is total: every slot must be filled and every supplied card must be seated. 1 slot(s) unfilled, 1 card(s) left over (2 slots, 2 cards supplied).
Unfilled slots — no supplied card satisfies the declared origin:
  @1 [48'/0'/0'/2'] (no fingerprint declared)
Cards left over — which wallet do these belong to? Each is named by its full chunk-set id and the policy-id stub it was minted against:
  8392c (stub 6a801edb) declaring origin [73c5da0a/48'/0'/1'/2']
```

(@0 takes the 48'/0'/0'/2' card; the 48'/0'/1'/2' card fits no slot. RED prints both slots as `[]` and both cards left over.)

Floor: the grading's tests are "the triage's f1-f5 file" (grading line 67). Each triage test is carried here under
the md# id the grading gives it (D12): f1 `f1_descriptor_and_address_never_say_cannot_spend_for_a_signature_free_branch`
-> S1a (widened to inspect, repair and all three templates), f1 control -> S1d, f2 -> S2a, f3 -> S3a, f4 -> S4a, f5 ->
S5 (exact texts instead of the triage's no-echo check). S1b, S1c, S2b, S3b (the grading's testnet row), S3c, S4b, S4c
are new.

### 4.1 Fixtures in the test file (no new fixture file)

- `NOKEY_POLICY` = `md1yqfdsssj5qqcyc9xcqqqqxgyhndtgjr7635d` = `md encode 'wsh(or_d(pk(@0/<0;1>/*),after(100)))' --path "m/48'/0'/0'/2'" --experimental`;
  `NOKEY_MK1` = `mk encode --xpub <KEY 1 of keys.txt> --origin-fingerprint 73c5da0a --origin-path "m/48'/0'/0'/2'" --from-md1 md1yqfdsssj5qqcyc9xcqqqqxgyhndtgjr7635d` (mk 0.19.0):
  `mk1qp8qgtpqqsqjcn8kk4eutks2q5zg3vs7rnefw94m5rru59s2su80aw2q4wgdpapgfl4pkhsdyytkwl5z8lphut2hvvpp5wsk9qly5wgum9ej`,
  `mk1qp8qgtpp806lhaeh6reknylagmwyjycf8044xtt9flsdlkvt6f6cthyl9yuppvzpqql89faljqvrz`.

### 4.2 S5 invocations and expected stderr (T = `wpkh(@0/<0;1>/*)`, S = the sentinel)

1. `md encode T --key S` -> `md: --key expects @i=XPUB (argument not shown: it may be secret)`
2. `md descriptor --template T --key S` -> `md: --key expects @i=XPUB or @i=[fp/path]XPUB (argument not shown: it may be secret)`
3. `md address --template T --key S` -> same as 2
4. `md descriptor --template T --key "@0=[aabbccdd/84'/0'/0'S"` -> ``md: --key @0: origin notation the `[` origin is missing its closing `]` ``
5. `md encode T --key "S=x"` -> `md: --key index must be 0..255 (argument not shown: it may be secret)`
6. `md encode T --fingerprint S` -> `md: --fingerprint expects @i=HEX (argument not shown: it may be secret)`
7. `md descriptor --template T --key "@0=[S]KA"` -> `md: --key @0: origin notation fingerprint must be 8 hex chars`
8. `md descriptor --template T --key "@0=[aabbccdd/S]KA"` -> `md: --key @0: origin notation path could not be parsed: invalid child number format`
9. `md descriptor --template T --key "@0=[aabbccdd/S/]KA"` -> same as 8

Each line ends in one newline and is the whole of stderr. (`md verify --key S` reaches `parse_key` too; the triage's
`verify` case failed on the md1 operand first, so it is not a row.)

### 4.3 Testnet key cards (S3b)

Generated 2026-12-05: `echo '<phrase>' | mnemonic convert --from phrase=- --to xpub,fingerprint --path "m/48'/1'/0'/2'"
--network testnet` (mnemonic 0.110.0) gives `tpubDFH9dgzveyD8zTbPUFuLrGmCydNvxehyNdUXKJAQN8x4aZ4j6UZqGfnqFrD4NqyaTVGKbvEW54tsvPTK2UoSbCC1PJY8iCNiwTL3RWZEheQ`
(fp 73c5da0a, `abandon x11 about`) and `tpubDEfobrrtptRTbKf4gysDhoabneABDTAcdj3Vbn4XwPsLE2pmqpizSPRG6zHsbAMuiSgWmWPsYCLHTKTPpyrGJ5rAoTpKoQNZcxodiPf2tSJ`
(fp b8688df1, `legal winner ... yellow`); then `mk encode --xpub <tpub> --origin-fingerprint <fp> --origin-path
"m/48'/1'/0'/2'" --from-md1 md1yppqqxppcg2zwgjsnaf20fmv` (mk 0.19.0):
`mk1qptcxppqqsq6458qupeutks2z5zrtp70htq5swgaf7ltmkt8uxhhznqfjlfclnm8pdwwn5cpcpzqh0xrk63qadmjrsp4vmvencp5u6f5e9cf`,
`mk1qptcxppp36slxcz3j9hdrd5scw0p9288qcpm9q9axr8972ql9yv225mr4f0qcxsg06dqnjwarus9h`,
`mk1qpp28xpqqsq6458quzux3r03z5zrtp70vlv9wmd8c2p992n7dlgre6mmlfx5awrafpg6f75ftm44a84khu7xnjjsj5pezxja6q4uhwydymhw`,
`mk1qpp28xppdnlz3ernec66754la7d7dd8sg9jyglu2mx3hg2yruvktrj0d6s9gueqw74vflw02a7486`. Public test phrases only.

### 4.4 Runs (author, 2026-12-05; commands and results)

Environment: `. /scratch/cache/cc1205-md/env.sh` (PATH, the three `CARGO_*` of the standard, `TMPDIR`, jobserver),
every cargo call through `build-at-const-path`.

- RED: test file only, on clean 14a8fa40. `cargo nextest run --locked --build-jobs 6 -j 6 -p md-cli --test
  cc1205_md_render_seat --no-fail-fast` -> `13 tests run: 3 passed, 10 failed` (passed: S1d, S2b, S4c, the guards).
  Each failure at the line and for the reason in the RED column (log `/scratch/cache/cc1205-md/logs/red-final2.log`).
- Scratch GREEN: the scratch fix `/scratch/cache/cc1205-md/scratch-fix.diff` (sha256
  `d2a4e4caf6c3659f4024960d5eb53e2489bbaf3d85a055d8ffa0ed64e3de7e6b`) plus the section 5 test edits
  (`scratch-tests-change.diff`, sha256 `05f0ae5d941039fb9d9747680b00f836eaf50d6e9e0691342c1c78c71051c872`) plus the
  test file. `cargo nextest run --locked --build-jobs 6 -j 6 --workspace --no-fail-fast` -> `1970 tests run: 1970
  passed, 6 skipped` (log `green-final.log`). Without the section 5 edits the same run gave `1969 tests run: 1964
  passed, 5 failed` (`green-full.log`: c5 and the four fixture tests). Scratch removed afterwards; the worktree is clean.
- The section 5 test edits alone on 14a8fa40: c5 FAILS (`bh1119_md_out_names_input.rs:775`, M was written), the other
  four PASS (`tests-change-base.log`): their new fixtures are valid before and after the fix.
- The scratch diff is a sketch, not the build: `cargo clippy --workspace --all-targets --all-features -- -D warnings`
  on it fails once (`needless_borrow`: `&descriptor` where `descriptor` is already a reference, `emit_md1_card`) and
  `cargo fmt --all --check` reports 28 hunks.

## 5. Tests that change

- New: `crates/md-cli/tests/cc1205_md_render_seat.rs` (S1a-S5, 13 tests).
- `crates/md-cli/tests/bh1119_md_out_names_input.rs:754-776` `c5_verify_against_md1_string_is_not_an_input`: keep the
  command and `rc == 1`; replace `assert_eq!(w.get(&m), w.get("V.txt"))` (`:775`) with: stderr ends `md: --out {m} was
  not written: the composition is NOT spend-equal to --verify-against.\n`, and `!w.exists(&m)` (R1). Spec row c5
  changes with it (section 2.4).
- `crates/md-cli/tests/cmd_descriptor.rs:271-276` `a_descriptor_without_key_origins_says_it_cannot_be_signed`: its
  three xpubs (`xpub6EddmgK6...`, `xpub6EPimu5z...`, `xpub6EVA2mZi...`) contradict the template's origins (depth 4,
  child 1' against `.../2'`), so md#2 refuses them. Replace with KEY 1, 2, 3 of `fixtures/pathological/keys.txt`
  (records at `48'/0'/0'/2'`, `48'/0'/1'/2'`, `48'/0'/2'/2'`). Assertions unchanged.
- `crates/md-cli/tests/cmd_decode.rs:203` `decodes_note_names_a_flag_that_actually_derives`: `xpub6EddmgK6...` (depth
  4) against `--path m/84'/0'/0'` is refused by md#2. Replace with the depth-3 BIP-84 account xpub of the public
  `abandon x11 about` phrase, `xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V`
  (`mnemonic convert --to xpub --path "m/84'/0'/0'"`). Assertions unchanged.
- `crates/md-cli/tests/keyless_hashlock_reaches_a_descriptor.rs:25-26` `K0`, `K1`: `xpub6BosfCni...` and
  `xpub6CUGRUon...` (depth 3) under `[73c5da0a/48'/0'/0'/2']` / `[.../48'/0'/1'/2']` are refused by md#2; replace the
  xpubs with KEY 1 and KEY 2 of `keys.txt` (same origins). Tests
  `a_keyless_hashlock_reaches_a_descriptor_and_an_address_at_every_kind` and
  `the_keyless_signature_rule_is_what_decompose_keys_on` change through the constants; assertions unchanged.
- Unit tests that call `slot_declarations(&policy)` gain the network argument `bitcoin::Network::Bitcoin` (signature
  change, R2): `seat/complete.rs` 2 calls, `seat/compose.rs` 3, `seat/directive.rs` 3, `seat/disposition.rs` 1,
  `seat/matching.rs` 4, `seat/satisfy.rs` 7 (20; counted by script). Assertions unchanged.
- Unchanged and passing under the scratch fix: `parse/keys.rs` unit tests at `:887-935` (they assert `origin
  notation`, `closing`, `empty`, none of the dropped values), `r3_verify_against.rs` (stdout kept),
  `bh1119_md_output_advisories.rs` (R17 `m5_r4_keyed_keyless_card_never_says_cannot_spend` covers decode/bytecode).

## 6. Build order

1. RED commit: the new test file. S1a-S1c, S2a, S3a-S3c, S4a, S4b, S5 fail as in section 4; S1d, S2b, S4c pass.
2. GREEN commit: 2.1-2.5 production changes, the main.rs help sentence, the spec text (2.1, 2.3) and spec row c5
   (2.4), the CHANGELOG entries, and the section 5 test edits. Every row passes.
3. No FOLLOWUPS edit in the PR. The builder's report lists these two
   lines verbatim, with `<GREEN sha>` filled in; after the PR merges the coordinator appends them with `coordinator/scripts/direct-push.sh`
   (the format is append-only: the open lines stay as history):
   - [md-encode-keyed-nokey-says-cannot-spend] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-11-24 src=coordinator/agent-reports/whole-diff-md70.md#m-a repo=md :: <text of :3599, verbatim> (2026-12-NN: fixed by FIX_cc1205_md_render_seat.)
   - [bh1125-fable-m2-seating-ignores-elided-keyless-origin] status=closed@<GREEN sha> grade=M kind=ux owner=none filed=2026-11-26 src=design/agent-reports/bughunt-2026-11-25-descriptor-mnemonic-review-fable.md#m-2 repo=descriptor-mnemonic :: <text of :3661, verbatim> (2026-12-NN: fixed by FIX_cc1205_md_render_seat.)
4. Gate (section 7), then the toolkit PR (section 3) opened beside the md PR.

## 7. Gate

Full md CI on the builder's head: `coordinator/scripts/build-gate.sh <worktree> origin/main` (its `[descriptor-mnemonic]` section runs every Linux job of ci.yml with CI's `RUSTFLAGS='-D warnings'`); it must exit 0. The scratch diff (4.4) fails `cargo clippy ... -D warnings` (needless_borrow, `emit_md1_card`) and `cargo fmt --all --check`; the GREEN commit is formatted with `cargo fmt --all` and passes both, and the gate's clippy and fmt lines are quoted in the GREEN commit message. Run once to a file, grep it. Toolkit PR:
the manual job (`docs/manual/tests/lint.sh`).

## 8. Review class, release, FOLLOWUPS

- **Review class B** (the grading's floor: seating and a spend-safety notice). `review-class.sh <wt> origin/main` on
  a throwaway commit of the scratch change (never pushed, reset after) prints `C other production (15 files)` and
  `D tests/docs/evidence (5 files)`: the script reads mnemonic-refugium paths only. Raised to B by judgement, never
  lowered: md#1 is the printed spend-safety claim, md#3 changes which keys a wallet composes (seating), md#4 guards the
  durable backup. Holder-facing text changes too (A), below B.
- **Release.** The grading names no md release. This FIX publishes nothing; CHANGELOG entries go under
  `## md-cli [Unreleased]`, and the version is fixed at release time (Brian's alone). The toolkit manual PR (section 3)
  describes md behaviour and lands with the md PR.
- **FOLLOWUPS.** No new line. The two KNOWN lines close after merge (section 6 step 3). The grading's own lines are being
  direct-pushed by the coordinator and are not repeated; the triage's md lines are superseded by this FIX (grading
  line 121).

## 9. DECIDED (choices beyond the rulings)

- D1: md#1 also changes `md inspect` (text and `--json`) and `md repair`. Reason: measured, they print the same
  "cannot spend" for the same card; R3's rule ("the warning INSTEAD of the watch-only note") applied to five sites
  would leave the I-grade claim on two verbs.
- D2: the encode half prints no class note on a keyed no-key card (it does not call `emit_card_advisories`, which
  would print a second, decode-worded warning after encode's own). R3 says the encode half is fixed "the same way";
  this FIX reads that as the same rule (no "cannot spend" on such a card), not the same call. Reason: R3 also says
  "no new text", encode's warning (`cmd/encode.rs:141-147`) is already printed, and a second warning is noise. A
  reviewer who reads R3 as the literal call changes only the helper (one extra warning line on S1b; the row's
  assertions hold either way).
- D3: the shared canonical-origin helper and the override test live in `cmd/encode.rs` beside
  `fill_canonical_origins` (scratch names `canonical_origin_for_network`, `has_origin_override`; the builder may
  rename them). Reason: seating already calls `cmd::encode` (`fill_canonical_origins`), and one definition serves both.
- D4: on a withheld `--out`, the not-written line is the last stderr line; the chunk-set id, seating notes and card
  advisories (which `emit_md1_card` prints) are not printed. Reason: R1 says stderr "adds exactly" that line; those
  lines describe a card md did not write.
- D5: `--out /dev/stdout` (or any standard-stream alias) is withheld the same way. Reason: R1's rule is about `--out`,
  not about the file kind; one rule.
- D6: the `md descriptor --out` help sentence (section 2.4). Reason: the help says "OVERWRITES an existing file"; it
  must not promise a write R1 now withholds.
- D7: four more `--key`/`--fingerprint` messages drop the value (`keys.rs:193,618,757,783`); the rest keep theirs
  (table in 2.5). Reason: the grading's "grep every value-carrying parse error"; a message keeps a value only where
  the value is validated, a length, or at most two characters. Whole-argument messages say `(argument not shown: it
  may be secret)` like the grading's; in-bracket messages follow the grading's bracket text, with no suffix.
- D8: manual rows T1, T3, T4 beyond the grading's four lines. Reason: each states a behaviour this FIX changes in the
  section that documents it (encode's note, the `--key` refusal, seating).
- D9 (REPLACED by review r1 I-3): no FOLLOWUPS edit in the PR. The two KNOWN lines are closed by appended
  `closed@<GREEN sha>` lines that the builder lists in its report and the coordinator direct-pushes after the PR merges
  (section 6 step 3). Reason: `design/FOLLOWUPS.md` is append-only and a PR adds no FOLLOWUPS lines (RULES.md).
- D10: S3b's testnet cards are minted from public BIP-39 test phrases, embedded as constants, generation commands in
  the file. Reason: no testnet mk1 fixture existed at the right path (the `seat_network.rs` cards are at
  `48'/1'/0'/3'`); constants keep the test hermetic.
- D12: test names `cc1205_md<N>_...` instead of the triage's `f<N>_...`. Reason: the grading routes by md#N; the
  triage's f-numbers are the same items, mapped in section 4.
- D11: the spec text for md#1 goes to `SPEC_v0_15_1_address_and_network.md` (the only design spec that prints the
  watch-only note); for md#3 to `SPEC_wallet_form_converter.md` A2. Wording as in 2.1 and 2.3.

## 10. Proposed design/WORDING_REVIEW.md rows (listed, not committed)

descriptor-mnemonic has no `design/WORDING_REVIEW.md`; these rows are for the coordinator's list.

- cc1205-md-W1. `md: --key index must be 0..255 (argument not shown: it may be secret)` (D7). Source: this author.
- cc1205-md-W2. `md: --fingerprint expects @i=HEX (argument not shown: it may be secret)` (D7). Source: this author.
- cc1205-md-W3. `md: --key @<i>: origin notation fingerprint must be 8 hex chars` (D7). Source: this author.
- cc1205-md-W4. `md: --key @<i>: origin notation path could not be parsed: <bip32 error>` (D7). Source: this author.
- cc1205-md-W5. `md descriptor --out` help: `OVERWRITES an existing file, and tightens its mode; with --verify-against, a NOT spend-equal verdict writes nothing to FILE.` (D6). Source: this author.
- cc1205-md-W6. Manual T1, T2, T3, T4, T6, T7 sentences (section 3; D8). T5's first sentence is the grading's. Source: this author.
- cc1205-md-W7. Spec sentences of 2.1 (SPEC_v0_15_1) and 2.3 (SPEC_wallet_form_converter A2) and the four CHANGELOG entries (D11). Source: this author.

The grading's own texts (`--key expects ... (argument not shown: it may be secret)`, the bracket text, and the
not-written line) are the grading's and are not listed.
