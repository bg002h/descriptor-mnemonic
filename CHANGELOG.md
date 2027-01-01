# Changelog

All notable changes to `md-codec` and `md-cli` are documented in this file. Each release entry is prefixed with the crate name (`## md-codec [0.16.0]`, `## md-cli [0.1.0]`). Pre-split releases (md-codec ≤ 0.15.2) lack the prefix.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows [SemVer](https://semver.org/spec/v2.0.0.html) with the pre-1.0 convention that the second component (`0.X`) is the breaking-change axis.

## md-codec [Unreleased]

## md-codec [0.56.1] — UNRELEASED

- The Liana compatibility report names the wrappers it requires (`wsh` or `tr`).
  The relative-lock diagnostic uses the singular when the enforced delay is one block.
  Encoding and decoding are unchanged.

## md-codec [0.56.0] — 2026-12-31

### Added

- `AccountKey`: one key of a card, its parent fingerprint and its 65 bytes of chain code and public key.
- `authoring::AuthoringError::RepeatedBranch(u32)`: a new card is refused when one `<...>` of it holds a number twice, which BIP 389 forbids. Existing cards are still read.
- `same_key`: the one rule on whether two keys of a wallet give one public key at the same chain and address index, at any steps and across depths. `KeyAtSteps::same_key_as` takes the keys of a descriptor too, `same_key_slots` a card. Test data judged by Bitcoin Core 31.1: `tests/fixtures/same_key/same_key_core.tsv`, the file of the SeedHammer fork.

### Changed

- **A card with keys holds the parent fingerprint of each key**, so it gives back the signer's own xpub text (field `0x06`, 69 bytes a key; field `0x02` with 65 bytes is retired). A card made by an earlier release from keys does not read any more, and an earlier release refuses the new one and names the field. `00000000` says that the parent fingerprint was not known. The wallet tie, the template id, the `WalletPolicyId`, the coordinator verdicts and the addresses do not change. The API changes are in `MIGRATION.md`. A card may have at most 64 strings, so some wallets of about 29 keys or more, which fitted before, are refused.
- `descriptor_route` compares every xpub whole, its parent fingerprint included.
- **The encoder refuses a card when two of its keys give one public key at the same address**, whatever their steps (`Error::DuplicateKeySlots`, with a new text). Before, it compared only equal keys with equal steps, so `X/<0;5>/*` beside the key of `X/5` at `/*` passed. Different keys of one person pass, as before: accounts of one seed, and one key at `<0;1>` and at `<2;3>`. Existing cards are read.
- 17 test vectors with keys (`keyed_wpkh`, `keyed_tr_keyonly`, 13 `keyed_compose_*` and the two `keyed_tr_liana_*` with recoveries) hold the account keys that stand at their paths, so that `md encode` makes every keyed vector. `keyed_wpkh` and `keyed_tr_keyonly` are now the wallets of BIP 84 and BIP 86, with their paths. A program that vendors these files takes them anew.
- The format text says that a card does not name its network.
- The refusal of an `older()` above 65535 says what `after()` takes.
- `policy_shape` no longer gives a summary (`complete` is false) when a path needs a `0` inside a wrapper, such as `and_v(v:0,pk(@1))` or `and_v(v:pk(@1),l:0)`: nobody can use that path. A bare `0` was refused already.

## md-codec [0.55.0] — 2026-12-26

### Changed

- The encoder refuses a policy card that holds keys and has a hardened step after a key, by the wildcard (`/*h`) or by a multipath alternative (`Error::HardenedPublicDerivation`): its addresses cannot be derived from public keys. A template without keys may still have one.

### Fixed

- A bit count larger than the bytes given is an error (`BitStreamTruncated`), before anything is read.
- An `and` with a bare `0` as a direct child is no longer shown as a way to spend.

## md-codec [0.54.0] — 2026-12-24

### Added

- `compute_wallet_tie(&Descriptor) -> Result<[u8; 4], Error>` (feature `derive`): the four bytes by which a key card names its wallet. One wallet has one tie however it is written; fingerprints, written key paths and the network do not enter. Nothing uses it yet. Test data: `tests/vectors/tie-vectors-mk1-v0_4.tsv`, made without md-codec.
- Two `Error` variants, `WalletTieKeysMissing { idx }` and `WalletTieNoAddress`. A caller that matches `Error` without a wildcard must add them (md-cli does: both exit 2).

### Changed

- Nesting `sortedmulti_a` inside a miniscript fragment is still refused; the message now says that it is supported only at a tap-leaf root.

### Fixed

- `sh(sortedmulti)` of 16 to 20 keys, which only a `Descriptor` built in memory can hold, is now an error: `derive_address` panicked on it, and `to_miniscript_descriptor` returns the error too.
- Documentation: the `policy_type_checks`, `KeyPathKind::Nums` and `SkeletonError::NotMiniscript` comments, and the README dependency pin check.

## md-cli [Unreleased]

## md-cli [0.30.0] — UNRELEASED

This minor release changes the input limit for `decompose` and the contents of
`filled_origins` in descriptor JSON. Check both if a script calls `md`.

- On Windows, `--out` warns that owner-only permissions cannot be enforced.

- Describe Liana’s wrapper requirement directly.
- Keep unreadable cards and avoid classifying unknown fields as keyless.
- Name zero delays and missing fingerprints, distinguish unknown parents and explain path errors without assuming a master key.
- Limit each decompose input to 65536 bytes before parsing, quote the export hint, and count digit-pair suffixes conservatively.
- Explain multiline input files and use singular units for a one-block wait.
- Show template slots in nested type errors, suggest apostrophes for hardened origins and omit out-of-range child values from key errors.
- Remove a repeated period from the decompose compatibility note.
- Choose the retry advice for manual seating by the number of possible assignments without the directives, even with seven or more cards.
- When a Taproot spend path needs no signature, experimental encoding warns that `mnemonic restore` refuses the policy.
- After a tie mismatch with seven or more cards, the `--seat` advice accounts for the 720-order limit.
- `md descriptor --template --json` names implicit standard paths in `filled_origins` for keys with fingerprints, matching the warning.
- A refusal for a path without a key explains which checks still apply with `--experimental`, including timelock mixing.

## md-cli [0.29.0] — 2026-12-31

- **`md encode` with keys, and `md descriptor --emit md1`, put the parent fingerprint of each key on the card.** `md descriptor` then prints the xpubs of the signers character for character. **`md1` cards with keys made by md-cli 0.28.0 or earlier are not read any more.** `md address`, `md descriptor`, `md decode` and `md inspect` stop with exit 2 and `md: codec error: md1 field 0x02 is not one this release reads` (`decode` and `inspect` first print what they could read, a template without keys: it is not the card's content). Make the cards with keys again from the xpubs or the descriptor. Earlier programs do not read the new cards: they say the same of field `0x06`. Cards without keys do not change.
- A new card with keys that states no master fingerprint for a key gets a warning: a signing device finds its own key by it. On a card with keys the warning about fingerprints says to keep them.
- A new card without keys that states no master fingerprints gets a note and no warning: that is right for a template that is used for many wallets.
- `md decode --json` and `md inspect --json`: `tlv.parent_fingerprints`. `tlv.pubkeys` holds the same 65 bytes as before.

### Security

- A private key (`xprv` and its kin, or wallet import format) given to any verb is named as one, is not repeated, and gets the warning about the shell's history with the steps to purge it. Before, it was refused as a fault of format.
- **A key given under a path it cannot stand at is refused by every verb** (exit 2, nothing on stdout). In an md template the whole path before `/*` or `<...>` says where the key comes from; md derives nothing along it. `wpkh(@0/84'/1'/0'/0/*)` with the account key gave the addresses of the account key itself, with a note from `md encode` only (F-411). `address`, `descriptor`, `encode` and `verify` now refuse it, also when the path stands in `--path` or in the bracket of `--key`, and name both ways out. `--path m` with an account key is refused too.
- `md encode` and `md verify` with `--path` refuse a template with a step after the key that is no part of its path (`wpkh(@0/0/*)` with an account key). `--path` dropped the step: the card was of another wallet, and `md verify` said `OK`.
- **Two keys that give one public key at the same address are refused by every verb that makes a wallet** (exit 2, nothing on stdout): `encode`, `address`, `descriptor` and `decompose`, from a template, a card or key cards. One of the two was made from the other (`X/<0;5>/*` beside the key of `X/5` at `/*`), or one key stands at steps that share a number (`<0;1>` and `<0;2>`). Whoever holds that key holds two of the seats. `md address` and `md descriptor` also refuse a card with one key twice at the same steps, which another program may have made. `md decode`, `md inspect`, `md bytecode` and `md verify` still read such cards, and warn. Accounts of one seed are different keys: a wallet in which one person holds several of them is made as before, without a word.
- **A card that nobody can ever spend gets no address.** Every path of it needs a wait in blocks and one in time, or a `0`; `md encode` refuses such a policy, another program may not. `md address` and `md descriptor` refuse it (exit 8, nothing on stdout; `--allow-invalid-miniscript` renders it all the same), and `md decode`, `md inspect` and `md bytecode` say `NOBODY can ever spend from this card`. A path that nobody can use is left out of the warning about spending with no key.
- `md address`, `md descriptor`, `md decode`, `md inspect` and `md bytecode` warn about a card with keys whose path ends in a step without a hardening mark: an earlier md could make one that is not the wallet its template described.
- The refusal of a wrong descriptor or template checksum no longer prints the checksum that would make the changed text pass.

- An argument that holds an `ms1` string or a BIP-39 phrase is warned about on stderr, with the history purge block, on every verb. An `ms1` string with up to four wrong characters is warned about too. `md` takes neither; exit codes and stdout are unchanged. The warning says that every user of the machine can read a running command's arguments. An earlier entry here said that `PR_SET_DUMPABLE` kept other users from reading `/proc/$PID/cmdline`: that was wrong.

### Added

- `md` reads key cards (`mk1`) whose path is in the short form. Earlier releases refuse such a card.
- `md` says what each `after(n)` of a wallet means: a block height with the month it is due, or a Unix time with its date. It warns when a new wallet's lock is already past, and when a lock is more than 30 years away.
- `md` says that a hash path opens only with a secret of exactly 32 bytes.
- One argument can hold a whole card (`md address "$(cat card.txt)"`): each word that begins with `md1` begins a string.
- `md encode` notes a path without a key that ends in a step without a hardening mark (`wpkh(@0/84'/1'/0'/0/*)`): the key to give later is the one at the end of the path. `md decompose --emit commands` notes that its `mk encode` line needs mk 0.24.0.
- `md shape-key -` reads the strings from standard input.
- White space beside the punctuation of a template is taken out; inside a word it is refused by its place.
- A card with some of its keys gets a warning that names the slots without one.
- `md compose` warns about the example hash of the SeedHammer's hashlock template (every byte `a8`): nobody has its preimage. It says which of its paths BIP 48 does not name.
- `md decode`, `md inspect` and `md bytecode` warn about a card whose policy is not valid miniscript, where they said nothing. The exit code is unchanged.
- `md verify` warns, after `OK`, about a path whose coin type disagrees with its key.
- `md verify` warns, beside its `OK`, when the card can be spent with no key, or by nobody, as `md decode` does. The help of its `--experimental` says that only `tr` templates need the flag.
- When md refuses a card by its version and md-cli 0.5.0 to 0.24.0 can have made it, the refusal names the release that reads such a card.
- Notes: `md encode` when the card numbers the keys otherwise than the template, `--group-size` with `--json` and `--chain` with `--emit md1`, which change nothing, and the place where `md vectors` writes.
- `docs/json-schema-v1.md` holds every member of the JSON outputs, and a test compares the two.
- 1500 random wallets are compared with the addresses of Bitcoin Core 31.1 (`crates/md-cli/tests/core_addresses.rs`, `scripts/core-addresses.py`).

### Changed

- Refused now: an `mk1` card with a path of the 14 standard ones written out, a number written in more bytes than it needs, a string without content, or a key that breaks a BIP 32 rule. `mk` and `mnemonic` never made one of version 1.
- The position of a wrong character in an `mk1` string is counted from 1.
- **The names of `--path` follow the script.** `bip48` is `m/48'/c'/0'/1'` for `sh(wsh(...))` (BIP 48; it was `2'`) and `2'` for `wsh(...)`. A name whose BIP does not cover the script is refused, with the standard path of the script. Names are read in any case. `md verify` names the path that an earlier md wrote.
- `<0;0>`, one number twice in a `<...>`, is refused where a card is made (exit 2). Existing cards are read.
- The slot number of `--key` and `--fingerprint` is digits alone (`@0`, not `@+0` or `@00`), and so is a hex `--path`.
- `--wrapper` and `--context` are read in any case.
- `md descriptor` gives no coordinator verdict, and `md shape-key` no shape key, for a policy with a spend path that needs a `0` inside a wrapper. Both name this cause.
- `--path` (encode, verify): a path with no hardening mark on one of its first steps is refused under the purposes 352 (four steps) and 270028 (three steps, and all four of a four-step path, the form of `ms derive --origin-path bg002h-tr` and `bg002h-wsh`) too.

### Fixed

- The text about a secret in the shell history no longer runs a script that rewrites the history, and no longer promises that the secret is gone. It says that the shell may have kept the command and the secret; that for a secret that guards real money the safe way is a new one, since copies can stay behind that nobody finds; one line for bash and zsh and two for fish, to take the command out (in fish the answer is the number of every line that shows the command, each typed twice with two dots, as in `1..1` or `1..1 2..2`); on macOS, to take it out of the main history file (`~/.zsh_history` or `~/.bash_history`) too and to delete the copies that Terminal keeps for each window; and that your editor, your shell or a backup can hold a copy.
- `md decompose` reads md's own default taproot wallet: the unspendable internal key gets no slot.
- `md decompose --emit commands` adds `--path-exact` to its `mk encode` line when a path of the descriptor has a step without its hardening mark where `mk` asks for one. Without it `mk` refused the printed line.
- `md compose` says which listed path each slot belongs to when the script puts them in another order.
- A wrong checksum is answered with the advice to compare the text with its source, not to leave the checksum out; a wallet that uses one key at two places is no longer sent to a command that refuses it.
- `--out /dev/stdout` with standard output closed exits 32 and says so. The card was lost with exit 0.
- Refusals that name the cause: which string of a card is missing or there twice; a file name given as an md1 string; the bracket form of `--key` on `encode` and `verify`; steps behind a key; a key written out in a template; an address index above 2147483647; `--unspendable liana` with sorted keys; key cards with a policy card that states no path, with the command that goes on.
- `md verify` says which of keys, fingerprints and paths the card holds and the command does not give.
- The seating refusal says that the holder must know which key belongs in which slot before the policy card is made again.
- README: a Liana wallet with one signer in both paths is not covered.
- The warning about spending with no key: what cannot be checked is now said as "md could not check whether this card can be spent with NO key". The warning no longer says that the card was made with `--experimental`: another program can have made it. A lock with bits that BIP 68 does not count is given its real wait, and the bits are named: `older(65537) is 1 blocks after each coin confirms. It has bits that BIP 68 does not count: 0x00010000.` A lock with bit 31, which the chain skips (BIP 112), is said not to wait at all.

## md-cli [0.28.0] — 2026-12-26

### Added

- `md address` and `md descriptor` compare the wallet that the key cards make together with the wallet the cards name (the wallet tie of mk1 version 1). A note says how many cards name it; a card that names other wallets only, or none, is listed. When a card names others, addresses 0 and 1 are shown to compare.
- `--accept-tie-mismatch` on both: go on when cards name a wallet and none names the one the keys make. A warning comes with addresses 0 and 1 to compare.
- More than one order of the keys fits the policy card: the wallet that a key card names is used, so fewer sets need `--seat`.
- `md inspect` prints `wallet-tie:` for a card that holds every key, and `wallet-tie: needs every key` for one that does not. `--json` has `wallet_tie`, a string or null.

### Changed

- **Key cards are read as mk1 version 1.** Cards of version 0 (mk-cli 0.23.0 and earlier) are refused.
- Cards that name a wallet, none of them the one the keys make, are refused (exit 2, nothing on stdout). Before, a warning was printed.
- Cards that name no wallet: a warning, with addresses 0 and 1 to compare.
- More key cards than places: the refusal sorts the cards by the wallet they name. Two cards that declare one origin with two keys, and two cards of one group with one key, are still refused first, by name.
- A place without a card: a note says when two of the cards given name different wallets.
- In messages a card stands as `75d4f (names 7cb27ebf)` or `75d4f (names no wallet)`; its first four bytes stood there as `stub`.
- `md decompose --emit commands`: the `mk encode` line of route 2 has `--tie <tie>` in place of `--from-md1-set policy.md1`, which mk refuses for a policy card without keys.
- `md descriptor --template` with a fingerprint and no path writes the standard path of the script, as `md encode` does, and says so. A key that the path contradicts, or a script with no standard path, is refused.
- `--path` (encode, verify): a path with no hardening mark on a step that has one in the BIP of its purpose (purposes 44, 45, 48, 49, 84, 86, 87) is refused. A path that is meant so goes in the template, after each placeholder.
- `md decompose --emit commands` writes `keys.txt` with `printf` in place of a here-document, so that the printed commands run in fish too.
- `md compile` refuses `older(n)` that waits for no blocks, with the texts of `md encode`, and warns when the wait differs from the number.
- `md compile` takes only `@N` placeholders as keys, and as hashes only hex of the right length. A malformed one, such as `@0abc`, is refused (exit 2, `invalid key placeholder`); no template comes out with a piece of it left over.

### Removed

- The rule that took a chunk-set id for one made by `mnemonic bundle` when it lay within 32 of the card's first tie; such a card now gets the warning of every other card with a chosen id.

### Fixed

- A card that fits no place, among 13 or more cards for places at one path without fingerprints, kept `md address` and `md descriptor` busy for minutes to hours. It is refused at once.
- **The "spend with NO key" warning was missing on cards that `md encode` refuses for another reason**, for example height and time locks in one path of another branch. Such cards can come from another program. Every verb that prints the warning now looks at each branch and each taproot leaf by itself. What cannot be checked is said: "md could not check whether every way to spend needs a signature"; a card with keys then gets no `watch-only` note.
- That warning gave `older(n)` as n blocks. It now gives the wait that the chain enforces (BIP 68: the low 16 bits, bit 22 for units of 512 seconds): `older(65680)` is 144 blocks, and `older(65536)` is no wait at all.
- **`md compile` printed a private key or seed words given as a policy key, or as a hash, on stdout and called the output keyless.** It is refused, and the message does not repeat it.
- `md descriptor --template` with a fingerprint and no path printed an account key as `[fingerprint]xpub`, which names it as the master key; no signer finds such a key.
- A card with a fingerprint and no path had the same fault in `md descriptor`, `md decode` and `md inspect`. A bare `[fingerprint]` is now printed only when it is the key's own; otherwise the origin is left out and a warning names the slot and the fingerprint. Addresses are unchanged. In `--json` of a card with keys, a path the card does not carry is `null`, not `"m"`.
- The advice for a key without an origin could not be run on a card. It now prints a whole command, and names each key that has no fingerprint; before, one fingerprint silenced it.
- `md decode`, `md inspect`, `md address` and `md descriptor` name the real wait of an `older(n)` whose number is not the wait.
- Commands that md prints run in a shell as printed: the `md address` line of `md decode` (its path lost its marks), and the lines of `md bytecode`, `md repair`, `md encode` for a concrete descriptor and `md descriptor --emit md1`.

## md-cli [0.27.0] — 2026-12-24

### Added

- `md address -` and `md descriptor -` read the md1 strings from stdin, one per line.
- `md bytecode` prints the notes `md decode` prints about a key without a recorded path and about fingerprints. They go to stderr; stdout and `--json` do not change.
- A card of a wire version this release does not read: the refusal adds `Keep the card. Use a version of md that reads it.`
- `md compile` says on stderr when md1 cannot carry the template it printed, and names what to write instead for a new wallet.

### Changed

- `md encode --context` without `--from-policy` is a usage error (exit 64). It was ignored before.
- `--json` in a build without the `json` feature is refused.
- `md encode --in -` with a template on more than one line says that one line is expected.
- `--from-mk1-file` accepts key cards written in capitals.
- `-` for the md1 strings of `md address` or `md descriptor`, together with another input that reads stdin, is a usage error (exit 64).
- `md encode`: the refusal of a `c:` wrap that md1 cannot carry names what to write instead for a new wallet, for any such policy.
- `md encode --experimental` no longer prints its warning ahead of the refusal of an invalid relative timelock.
- A card whose paths are partly mainnet and partly test-network, refused for its coin type: the message no longer names a `--network` to rerun with; it says to check each path, or to pass `--accept-coin-type-mismatch`.
- A `--key` for the other network: the refusal also says to export the key again from the signer with the wallet's network chosen.
- A template key without `/*`: the refusal no longer speaks of a card that would be minted from it.
- `md address --template`: the network note no longer mentions an md1 card.
- The refusal of more nested `or`s than md compiles adds that the device shows no summary when an alternative of `thresh(1,...)` is compound.
- Help text of `--allow-invalid-miniscript`, `--emit all` and the md1 arguments of `md address` and `md descriptor`.
- `md-cli` README and `MIGRATION.md` corrections: coin-type mismatch, `md repair` exits, closed stdout, 0.22.0 warnings.

### Fixed

- `md decompose --emit commands`: no doubled full stop when neither route can be produced.

## md-cli [0.26.1] — 2026-12-24

### Changed

- A card without keys that states no key path: `md encode` says so and names the standard path of the script type, and `md inspect` and `md decode` print that instead of `m`. `--json` carries it as `unstated_origins`. The card does not change.

### Security

- **Every derivation path that `md` fills in is named.** `md encode` and `md verify` warn on stderr when a key was given without a path and md wrote, or compared against, the standard one for the script type; `md compose` warns that the paths in its template are not read from any key; seating a key card names a path the policy card did not state. `--json` carries the same as `filled_origins`. md cannot tell a purpose or a script type from a key, so check the named path.
- `md verify` refuses (exit 2) a path it would fill in itself that the key's header contradicts.
- **`--path` names every stated path it replaces.** `md encode` and `md verify` print a warning with the old and the new path for each key whose path in the template `--path` changes. No advice on making a card names `--path`: it puts one path on every key, and following it made a wrong card.
- A card that nobody can spend because of a multisig with too many keys (over 20, over 15 under a bare `sh`) is not read: every verb that reads a card refuses it, naming the count and the limit.

## md-cli [0.26.0] — 2026-12-24

### Added

- `--accept-coin-type-mismatch` on `md address`, `md descriptor`, `md decompose` and `md encode`.

### Changed

- **The refusal of a policy that fails the miniscript type check names the reason**: `the policy fails the miniscript type check: <reason>`.
- **`md bytecode` applies no rule for new cards to the card it reads.** A card that today's rules would not write, for example one that gives two different keys the same origin, now prints instead of being refused.
- Network rule, coin type: a written origin path whose coin type (`0h` or `1h`) disagrees with its key, or for a keyed `md1` card with the run's network, is refused (exit 8, nothing written) by `md address`, `md descriptor`, `md decompose` and `md encode --key`, `--from-mk1` cards included. With `--accept-coin-type-mismatch` the run goes on and warns each time.
- A template ending in `#checksum` is checked against the BIP-380 checksum of the text as typed. The correct one is accepted; any other is refused.

### Security

- `mnemonic-io-lib` 0.1.3 to 0.1.7: `--out` onto a FIFO or character device that other users could have opened is refused.

## md-cli [0.25.0] — 2026-12-23

### Changed

- **BREAKING: `md1` cards made by earlier releases are not read any more (md-cli 0.25.0).** `md` now writes and reads `md1` version 1 only: every `md1` string it writes is new and begins `md1p`, and no earlier card does. An older card is refused, exit 2, for example `md: codec error: md1 version 4 is not one this release reads (it reads 1)`. The number is what this release reads from the start of the card, so it need not be a number an earlier release used. There is no converter, and do not throw the old card away: make the new one with this release from the wallet's template **with its key origins** and, for a card that carries keys, the same keys and fingerprints (`--key @i=<xpub>`, `--fingerprint @i=<hex>`; a template alone gives a card without them). If the old card is your only copy of any of these, md-cli 0.24.0 (tag `descriptor-mnemonic-md-cli-v0.24.0`) still reads it: `md inspect <strings>` prints the template, the key origins and any fingerprints, and `md descriptor <strings>` prints the keys of a card that carries them. For a test wallet add `--network testnet`, `signet` or `regtest`, to `md descriptor` and to `md encode` alike. `mk1` cards made by earlier releases are still read, and `ms1` and `mt1` strings are not changed. Word cards made from `mk1` cards are still read. **A word card made from an `md1` card holds the old card's bytes and is not read either: make it again from the new `md1` card** (the release of `mnemonic` that made it still reads it).
- **BREAKING: a version that `md` does not read, older or newer, is named and refused.** This holds for `md1` and for an `mk1` card given to `--from-mk1` (`md: seating refused: --from-mk1 string 1: mk1 version 1 is not one this release reads (it reads 0)`). A chunk set whose content has another version than its strings is refused with `md1: the strings say version <A> and their content says version <B>`.
- **BREAKING: a card with a field this release does not know is refused** (exit 2, `md1 field 0x04 is not one this release reads`). `md decode` and `md inspect` first print the part they know and a line such as `unknown field 0x04: 16 bits, 4299`, then refuse; they print no id and no command to run. `md inspect --json` keeps the field in its `unknown` list and leaves the id members out. Earlier releases passed over such a field.
- **BREAKING: some ids change.** The `md1` encoding id changes for every card. The wallet descriptor template id and the wallet policy id change for a `tr()` whose internal key is the NUMS point (`50929b74...`); they do not change for other cards, `tr(UNSPENDABLE(liana),...)` included. For a NUMS wallet, an id you wrote down no longer matches, and its `mk1` cards carry the old id: make them again. Until then they are still read, and md seats them with a warning that the stub matches neither id.
- **Strings are a few bits longer**, so a few policies need one more string than before.
- **`md repair` prints what it corrected even when this release cannot read the result.** The corrected string, or every string of a corrected set, is printed with the report, then one line such as `md: repair: corrected, but md1 version 2 is not one this release reads (it reads 1)`, exit 22. A set of this kind used to print nothing. A card that this release cannot read and that needed no correction is refused, exit 2.

### Fixed

- **A card with a taproot script-tree branch outside a `tr()` is refused** (exit 2, `operator TapTree not allowed in context Fragment`). Such a card is no descriptor.
- **The invalid-policy refusal of `md address` and `md descriptor` advises `--allow-invalid-miniscript` only where the flag works.** Where `md` cannot build a descriptor from the script it says `No flag renders it: md cannot build a descriptor from this script.` The help of the flag says the same.

## md-cli [0.24.0] — 2026-12-14

### Changed

- **Named `--path` forms follow the network (MD-07; md-cli 0.24.0).** `--path bip44|48|49|84|86` on `encode`, `verify` and `address` records coin type `1'` on testnet, signet and regtest (BIP-44, BIP-48 and the md BIP's canonical origin), as the default without `--path` already did. Mainnet output is unchanged. `md verify` of an older off-mainnet card made with a named `--path` now ends its MISMATCH message with a note naming the coin-0 path to pass instead. Help text and README say so.
- **New backups are checked before they are written (MD-01, MD-02, MD-08).** The codec now checks policy types at mint time. The 0.23.0 CLI parser already refused untyped templates with exit 2. `md encode` and `md descriptor --emit md1` refuse a policy that fails the miniscript type check, a keyed card with a key whose origin is missing, and a relative lock whose low 16 bits are 0 (it waits no time; exit 8, `md: older(<v>) is not what consensus enforces ...`). `md decode` and `md inspect` of an existing card with such a lock print a zero-delay warning.
- **The fingerprint privacy note prints before the card is written and before the watch-only note (MD-10).**
- **`md verify` explains itself (MD-04, MD-06).** The comparison form no longer depends on the mint policy, and two stderr notes (an implied trailing `/*`, a keyed card that records no origin) say what a match does and does not prove. Exit status is unchanged.
- **Seating and display (MD-05, MD-11).** Seating strips display separators (whitespace, hyphens, commas) before it deduplicates card strings, so two spellings of one card count once; a shell word that holds a control, direction mark or line separator character is hidden from the printed line.
- **`--out` refuses a destination that is the same file as a stream or input file on macOS too (MD-12).** `--in /dev/stdin`, `--from-mk1-file /dev/fd/N` and `--json --out /dev/stdout >f` compare the open descriptors. md keeps its own copy of this check until `io-lib-stdio-alias-identity` lands.
- README claims about chunking and repair corrected (MD-14).
- **`md descriptor`, `md compose` and `md shape-key` give no coordinator verdict or shape key for a policy with a spend path that has no key, lock or hashlock (MD-09).** A `0` or `1` alternative such as `wsh(or_d(pk(@0/<0;1>/*),0))` now makes the shape incomplete, so these commands print `no verdict` (or refuse, for `shape-key`) as for any incomplete shape. The refusal text names the new cause: `... it has a threshold or an or that md does not summarise, a fragment md does not know, or a spend path with no key, lock or hashlock (a `0` or `1` alternative); ...`.

### Fixed

- **stdin and `--out` follow the constellation script contract** (§6j J2, J3, J4, J6, J8). Two `-` in one command (`md decode - -`, `md decompose - -`, `md descriptor --from-mk1-file - --verify-against -`) are refused, exit 64, where stdin was read once or the run failed at 2. A read from stdin at a terminal first prints one line naming what it reads, for example `md: reading the md1 strings, one per line, from stdin — end with Ctrl-D. (Or give it with --in FILE.)`; what is typed stays visible. One leading UTF-8 byte-order mark is removed from a file or stdin (it failed at 2). `--out -` is stdout on `md encode` and `md descriptor --emit md1` (it wrote a file named `-`), and `md encode --json --out -` is refused, exit 64. Replacing an existing `--out` file prints `md: replaced <FILE>` on stderr. `md encode --in - --out F < F` now replaces F (it was refused, exit 8): stdin is never the same file as an `--out` path.
- **`-` reads stdin on every input-file flag** (§6j J1): `--in -` on decode, verify, inspect, bytecode, repair, encode and decompose, `--from-mk1-file -` on descriptor and address, and `md descriptor --verify-against -`. They used to open a file named `-` (exit 32), or read `-` as a literal md1 string. A file named `-` is `./-`.
- **A keyed card with a spend path that needs no key is no longer called watch-only.** `md descriptor` (text, `--json`, `--emit md1`), `md address` (text, `--json`), `md inspect` (text, `--json`) and `md repair` printed `note: stdout is watch-only — public keys only, cannot spend` for a card that anyone can spend; they now print `md decode`'s no-key warning instead, and `md encode --experimental` no longer prints the note after its own warning on such a card (cc1205 md#1).
- **`md descriptor --template` and `md address --template` refuse a key whose own depth or child number contradicts its slot's origin** (exit 2, `md encode`'s message), instead of printing the xpub re-headered under that origin (cc1205 md#2).
- **Seating fills the default keyless card.** A keyless canonical-wrapper card minted without `--path` (its origin elided) now seats its own mk1 cards: each slot declares the canonical origin (coin type from `--network`), and the composed descriptor and `--emit md1` card carry that origin explicitly (cc1205 md#3; closes bh1125-fable-m2).
- **`md descriptor --emit md1 --out FILE --verify-against X` no longer writes FILE when the verdict is NOT spend-equal.** It prints `md: the --out file was not written: the composition is NOT spend-equal to --verify-against.` and exits 1, so a mismatched run cannot overwrite a good backup. stdout is unchanged (cc1205 md#4).

### Security

- **md no longer prints the text of an argument, or of a file or standard input it read, in an error** (a recovery phrase, passphrase or seed fragment put in the wrong place reached stderr). A clap error says `at position <i> (not echoed)` instead of quoting the value; a file is named by its flag (`the --in file`, `the --out file`, `the --from-mk1-file file`, `the --verify-against file`), never by its path; the `--separator` reasons and the `--from-mk1-file` bad-line refusal no longer quote what was typed or read; any other text an error shares with an argument or with a line md read becomes `(not echoed)`. Exit codes, standard output and a written `--out` file do not change (MDE-W1..W5, md-file-content-echo; design/SPEC_v0_15_cli.md R1-R5).
- **`--key` and `--fingerprint` syntax errors no longer print the argument** (a mispasted xprv or seed reached stderr). Seven messages drop the value; each says `(argument not shown: it may be secret)` where the whole argument was printed (cc1205 md#5).

## md-cli [0.23.0] — 2026-12-01

### Changed

- **`md repair` is hidden and deprecated** in favour of `mnemonic repair`
  (mnemonic-toolkit `design/SPEC_repair_move.md` §6.1). It still runs with
  the same flags, stdout and exit status. It no longer appears in `md --help`,
  `gen-man` or `gui-schema` (which now skips every hidden verb);
  `md repair --help` leads with `Deprecated: use \`mnemonic repair\` (it takes
  the same md1 strings).`; and every run that parses prints one line, last on
  stderr: `note: \`md repair\` is deprecated and will be removed in a later
  release; use \`mnemonic repair\`, which takes the same md1 strings and exits
  the same way.` A usage error prints clap's error alone. Do not merge before
  a toolkit release carries `mnemonic repair`'s T1 (§6.2).
- **`md compose --path` is now `--spend-path` (naming ruling md-8, 2026-12-01).** The flag takes one spend path,
  while `--path` on `encode`, `verify`, `descriptor` and `address` is an origin path. The grammar, values, order,
  output and exit codes are unchanged, and `--path` is still accepted as a hidden alias (absent from `--help`), so
  existing scripts keep working. Everything compose prints that names the flag now says `--spend-path` (the help,
  the usage line, clap's `--spend-path`/`--scheme` conflict, and `... is --spend-path's `u` ... spelling ... -- use
  --spend-path with ...`); `md gui-schema` names it `--spend-path`. Flag change: the toolkit manual and the
  mnemonic-gui md schema mirror follow.
- **`cargo install md-cli` installs only `md`.** The `gen_ap2_grind` maintainer tool was auto-discovered as a second installed binary; it is now an example (`cargo run -p md-cli --example gen_ap2_grind --release`). The unused `anyhow` dependency is removed. No flag, output or exit code changes.
- **`md encode --force-long-code` is hidden.** The flag has only refused since v0.12.0 (md1 is regular-code-only);
  it no longer appears in `md encode --help`, `gen-man` or `gui-schema`. A script that still passes it gets the
  same refusal and exit 64 as before. Flag change: the toolkit manual and the mnemonic-gui md schema mirror follow.

## md-codec [Unreleased]

## md-codec [0.53.0] — 2026-12-24

### Security

- **BREAKING: a multisig that nobody can spend is not read.** `decode_payload`, `decode_md1_string`, `reassemble` and their `_with_opts` forms refuse a `multi` or `sortedmulti` of more than 20 keys, or more than 15 under a bare `sh`, nested or not, when no spend can avoid it, with the new `Error::MultisigKeyCount { keys, max }`. `multi_a` is not limited by it. The writers of new cards, which already refused these, now return the same error instead of `Error::NotMiniscript`. An exhaustive match on `Error` needs a new arm.

## md-codec [0.52.0] — 2026-12-24

### Changed

- **BREAKING: every writer of a new card refuses a tree that is not valid miniscript.** `encode_payload`, `encode_md1_string`, `split` and `Descriptor::canonical_payload_bytes` now run `policy_type_checks`, the check that decides whether a card can be turned back into a descriptor, and return the new `Error::NotMiniscript { reason }`. Before, a hand-built tree such as `and_v` over two `pk` was written, decoded cleanly and could not be restored. The check runs after the older ones, which keep their errors, and the bytes of an accepted card do not change. It also refuses `sortedmulti` anywhere but directly under `wsh` or `sh`, a multisig of more than 20 keys in `wsh` or `sh`, and a script over a script limit.
- **BREAKING: names and errors.** `Error::NotMiniscript` is new, so an exhaustive match on `Error` needs a new arm. `AuthoringError::NotMiniscript` now carries the same `reason`, and its text ends with it.
- **BREAKING: without the `derive` feature no new card is written.** The check needs miniscript, so in that build the four writers above always return `Error::NotMiniscript`.
- Reading, the ids and the `*_unadmitted` writers do not run the check: a card that already exists still decodes and prints. Code that prints such a card again must use `encode_payload_unadmitted` or `split_unadmitted`.
- Planned release: 0.52.0.

## md-codec [0.51.0] — 2026-12-23

### Changed

- **BREAKING: the wire format is `md1` version 1, and cards of 0.50.0 and earlier are refused.** The version is now 5 bits and stands first, the chunk flag is the bit after it, the single-card header is 7 bits and the chunk header 38, and a `tr()` without a key of its own always carries the bit that tells the NUMS point from Liana's key. `Md1EncodingId` changes for every card. The wallet descriptor template id and the wallet policy id change for a `tr()` with the NUMS point and for no other card. Payload bytes that 0.50.0 and earlier returned from canonical_payload_bytes (a word card made from an md1 card holds them) are refused the same way.
- **BREAKING: an unknown TLV field is refused** (`Error::UnknownTlv { tag }`), by the strict and the partial decoder alike; a field of 0 bits included. A program that only shows a card may set the new `DecodeOpts::allow_unknown_fields`. The encoders refuse to write a descriptor that holds an unknown field.
- **BREAKING: names and errors.** `Error::WireVersionMismatch` keeps its name with a new text; `Error::VersionDisagrees { outer, inner }` and `Error::UnknownTlv { tag }` are new; `ContextKind::Fragment` is new, so an exhaustive match on `Error` or `ContextKind` needs new arms. `Error::NonMinimalWireVersion` and `validate::validate_minimal_wire_version` are removed. `Header::VERSION` replaces `Header::WF_REDESIGN_VERSION` and `Header::WF_UNSPENDABLE_VERSION`. `tree::write_node` and `tree::read_node` no longer take a wire version. `Descriptor::wire_version` always returns 1. `validate::validate_tap_tree_placement` is new. The text of `Error::ChunkHeaderChunkedFlagMissing` changed.
- Planned release: 0.51.0.

### Fixed

- **A `TapTree` branch outside the script tree of a `tr()` is refused** by the decoder and the encoder (`Error::OperatorContextViolation`).

## md-codec [0.50.0] — 2026-12-14

### Added

- **`md_codec::authoring`** (derive feature): checked writers for new backups (`validate`, `encode_payload`, `encode_md1_string`, `split`, `pack_account_key`) and `AuthoringError`. They refuse a policy that fails the miniscript type check, a keyed card with a missing origin, and a zero-delay relative lock, which the ordinary writers still accept for re-emitting existing cards (MD-01, MD-02, MD-08). Writers of new cards should adopt `authoring::split`.
- **`validate::recorded_origin`** and **`validate::zero_delay_warning`** (MD-02, MD-08).
- Planned release: 0.50.0 (MD-09 changes `policy_shape`; see Changed).

### Changed

- **`policy_shape` sets `complete = false` for a branch with no key, lock or hashlock (MD-09).** `wsh(or_d(pk(@0/<0;1>/*),0))` used to show the `0` arm as a normal spending path; the summary is now incomplete, as for an untyped tree, and `cases.json` carries rows for it (a port compares against them). Behaviour change on the 0.X axis: the planned release becomes 0.50.0.

## md-codec [0.49.1] — 2026-12-01

### Deprecated

- **`encode::render_codex32_grouped`** is deprecated. It renders hyphen grouping, and display grouping is
  whitespace-only across the constellation, so no tool prints that form. Use `render_grouped(s, group_size, ' ')`.
  Behaviour is unchanged; callers get a `deprecated` warning.

## md-cli [0.22.1] — 2026-11-30

### Fixed

- **macOS: `--out /dev/stdout` onto one of md's inputs is refused, as on Linux.** On macOS `md encode --in F --out /dev/stdout >>F` (and `/dev/fd/1`, `/dev/stderr`, any `/dev/fd/N` open on F, or a symlink to one of them; the same for `md descriptor --out` onto `--from-mk1-file` or `--verify-against`) appended the card to F at exit 0, because the path does not lead to the redirected file there. md now checks the open descriptor and refuses with the same message and exit 8 as on Linux, before reading or writing anything ([md-n9-macos-dev-stdout]).

- **Release workflow: the smoke test pins the current `--from-policy` output.** The pinned string in `release.yml`'s smoke step had drifted, so the 0.22.0 tag workflow failed the smoke test on every native target and published no archives. 0.22.1 supersedes 0.22.0, whose release workflow built no archives; the smoke test and the macOS refusal above are the only behavior changes from 0.22.0.

- **Windows build: `STDOUT_WAS_CLOSED` is gated on `cfg(unix)`.** The flag is read only by the Unix code path, so the Windows target failed the release workflow's build on a `dead_code` error. The gate matches its users; no behavior changes on any platform.

## md-cli [0.22.0] — 2026-11-30

Pins md-codec `=0.49.0`. Tagged `descriptor-mnemonic-md-cli-v0.22.0`. The workflow published no archives (see 0.22.1).
A decaying-multisig shape refusal now begins
with `scheme:` instead of `preset:` (see md-codec 0.49.0).

### Changed

- **`md compose --preset` is now `--scheme` (cross-repo naming decision, 2026-11-26).** The flag picks a named
  wallet scheme (`kofn-recovery,2of3,older=26280` and the other five); "template" stays reserved for BIP 388
  wallet descriptor template text. The parameter grammar, values, output and exit codes are unchanged, and
  `--preset` is still accepted as a hidden alias (absent from `--help`), so existing scripts keep working.
  Everything compose prints that names the flag now says `--scheme` (`--scheme frobnicate: expected one of ...`,
  clap's `--path`/`--scheme` conflict), and its parameter refusals start `scheme <name>` where they started
  `preset <name>` (`scheme kofn-recovery needs older=<n>`, `... which schemes cannot express -- use --path ...`).
  The `--json` key `preset` keeps its name. Flag change: the toolkit manual and the mnemonic-gui md schema mirror
  follow.
- **`md compile` and `md encode --from-policy` write BIP 388's canonical tail on a bare placeholder (Fable review
  I-1).** `pk(@0)` compiles to `tr(@0/<0;1>/*)`, so the printed template mints; before, the bare-`@N` mint refusal
  refused the compiler's own output. A placeholder that already has a tail keeps it, and a hand-typed bare `@N`
  given to `md encode` is still refused.
- **`md address` and `md descriptor` refuse a card whose policy is not valid miniscript, and the new
  `--allow-invalid-miniscript` flag renders it anyway (Brian's decision, 2026-11-26).** Such a card (an untyped
  tree, a tap leaf whose root is not B, a tap leaf that can never be satisfied, a broken timelock or script limit;
  md-codec `policy_type_checks`) may be unspendable, or spendable without a signature, and md shows no summary for
  it. Both verbs now exit 8 (refused; an override flag clears it) with nothing on stdout: "md: unsupported: this card's policy is not valid miniscript
  (...), so md address will not render it: funds sent to it may be unspendable, or spendable without a
  signature. ... pass --allow-invalid-miniscript." With the flag they render it and print "WARNING:
  --allow-invalid-miniscript: this policy is NOT valid miniscript. Funds sent to this wallet may be UNSPENDABLE,
  or spendable WITHOUT A SIGNATURE by anyone. ..." on stderr. A valid policy, and `md decode`, `inspect`,
  `bytecode` and `verify`, are unaffected. New flag: the toolkit manual and the mnemonic-gui md schema mirror
  follow.
- **`md encode` refuses a taproot leaf that can never be satisfied (md reviews r4 I-1, r5).** For example
  `tr(NUMS,and_v(v:pk(@0/<0;1>/*),0))`, which it minted as a wallet no one can spend, `tr(@0/<0;1>/*,0)`, and a
  dead leaf beside good ones: "a taproot leaf can never be satisfied (leaf 1 of 1): it is not a spend path, and md
  refuses a taproot wallet with any such leaf; remove it". rust-miniscript's sanity rules refuse the same shape in
  `wsh`/`sh` but miss it in `tr`. Minting verbs only: `encode`, `compose`, and the `--template` forms of
  `address`/`descriptor`, which share the minting parse. An existing card decodes as before, and `md decode`,
  `decode --json` and `bytecode` still print the "spend with NO key" warning for a card that has both a dead leaf
  and a no-key leaf: the probe behind that warning asks only about the signature rule and skips this one (r5 I-1;
  a first cut silenced it, and called such a wallet card watch-only). `md decompose` now also notes that `md
  encode` may not accept such a template, which is true. `md address`/`md descriptor` on an existing such card
  now refuse it unless `--allow-invalid-miniscript` is given (above).
- **A policy that is not valid miniscript gets no verdict and no shape key (md reviews r2 I-1, r3).** `md compose` and
  `md descriptor` print `note: coordinators: no verdict (this policy is not valid miniscript (it fails a miniscript
  type, timelock or script-limit rule), so md shows no spend-path summary for it; no key can be computed from it)`, and `md shape-key`
  refuses with that sentence. `md decode`, `inspect`, `bytecode` and the ids are unchanged for such a card.
- **The coordinator note follows md-codec 0.49.0's `thresh` summary (md thresh / seedhammer I-1).** `md compose`
  and `md descriptor` print `note: coordinators: no verdict (md cannot break this policy into spend paths: it has a
  threshold or an or that md does not summarise, or a fragment md does not know; no key can be computed from a
  partial decomposition)` for a policy md-codec no longer summarises, and `md shape-key` refuses it with the same
  sentence. For BIP-388's decaying multisig the Liana line reads "unproven" instead of the false "refuses (no
  unlocked path)". Exit status is unchanged.

- **BREAKING: exit codes follow the constellation exit-code spec**
  (mnemonic-engrave `design/SPEC_constellation_exit_codes.md`, revision 5, all
  eleven decisions as recommended). 0 is success; 64 a bad command line (nothing
  ran); 101 an internal error; otherwise the status is a SUM of 1 (a check said
  no), 2 (an input is invalid), 4 (verify before trusting), 8 (refused), 16 (a
  correction was applied) and 32 (a file or stdout failed). `md --help` ends with
  the legend. What moved:
  - every clap error (no verb, an unknown flag, a bad setting value, a
    conflict, non-UTF-8 argv) and md's own command-line refusals (`encode` with
    no TEMPLATE, `--force-long-code`, `--from-policy` without `--context`,
    `--from-mk1` with no policy card): 2 -> **64**. They are checked before any
    input file is read, so a missing file does not turn them into 32;
  - `descriptor --verify-against` NOT spend-equal: 5 -> **1** (`verify`
    MISMATCH stays 1);
  - an input that is wrong: 1 -> **2**. That covers a card or template that
    does not decode, a bad key, fingerprint or path, a chain index the card does
    not have (checked before any `--verify-against` verdict), `compile` with too
    many nested `or`s, compose values, seating and decompose refusals, an xprv
    given as a key, and a second `--key` or `--fingerprint` for one slot (whose
    text no longer starts `MISMATCH:`). Empty input, and input that is not UTF-8
    on stdin or in a file, are 2;
  - refusals a flag or a fix of the setup can lift: **8**. A key or mk1 card of
    the other network (1 -> 8); a template refused only for having a path with no
    signature, and compose shapes that need `--experimental` (1 -> 8); compose
    without `--md-only` (1 -> 8); an output that is one of the inputs (2 -> 8);
  - an input file that cannot be read (2, or 1 for `--from-mk1-file`), a failed
    `--out` write (1), `gen-man` and `vectors` output errors (2), and a feature
    this build lacks (2): -> **32**. A stdout that cannot take the output ADDS 32
    to the verb's code (it used to turn 0, 4 or 5 into 1);
  - states only an md bug reaches: **101**;
  - `repair` (decisions 6 and 7):
    - a chunk set that reassembles: 5 -> **16**;
    - a correction to a single (not chunked) string: 5 -> **20** (16 + 4), with
      an UNVERIFIED note, since nothing checks it a second time;
    - a corrected single string that still does not decode (for example a wire
      version this build cannot read): printed at **22** (16 + 4 + 2);
    - an incomplete set, or a lone chunk of a larger set: 2 with nothing printed
      -> printed, **16** if corrected, **0** if clean. A set with a repeated,
      stray or extra chunk stays 2 with nothing printed;
    - uncorrectable input, a clean string that does not decode and a complete
      set that does not reassemble stay 2, nothing printed.
- **`md repair --json` says what its exit code says.** Two additive fields, after
  `kind` and absent unless they apply: `"not_a_card": {"kind", "message"}` at exit
  22 (the name and shape ms uses) and `"incomplete": true` for an incomplete set or
  a lone chunk. A complete card's envelope is unchanged.

### Fixed

- **A closed stdout is an error.** `md … >&-` lost its output and exited 0,
  because the Rust runtime puts `/dev/null` on a closed fd 1 before `main`. md
  now detects the closed stream at load time and exits 32 with the EBADF line (a
  verb that prints nothing keeps its code). This works on Linux, Android, macOS,
  iOS and the BSDs. On Windows and other platforms a closed stdout is still not
  seen: the output is lost and the verb's own code is returned.

- **`md decode --json` and `md bytecode` call a keyed card watch-only.** On a card that carries public keys they
  printed them (the JSON `tlv.pubkeys` entries; the payload hex) under `note: stdout is a keyless descriptor
  template (no keys)`. They now print `note: stdout is watch-only — public keys only, cannot spend`, as `md inspect`
  and `md repair` already did, except on a card that has a no-key spend path, where the warning replaces the note. A keyless card, and `md decode` text output (the `@N` template only), keep the
  template note (bh-md-M5).
- **The `--experimental` no-key warning names what opens the path.** `md encode --experimental` and `md decode`
  said whoever learns "its preimage" can spend, even on a path opened by a timelock alone, such as
  `wsh(or_i(pk(@0/**),after(100)))`, which has no preimage and which anyone with the policy and its public keys can
  spend once the lock is met. The warning now prints the no-key condition (`after(100)`), says when a path needs no
  secret, and keeps `THE PLATE IS BEARER ACCESS` only when a preimage is named. `md decode --json`, which printed no
  warning, now prints it on stderr, and `md encode --help` says the same. The hint a minting verb prints when it refuses such a path no longer says 'whoever holds the preimage' (bh-md-I8).
- **The `md encode`, `md decompose`, `md descriptor`, `md address` and `md repair` help examples run as printed.** Two had unquoted templates (a shell syntax error) and three used elided `md1qq...` cards; they are now quoted and use real cards (bh-md-I10, bh-md-F1).
- **A failed `--out` write no longer destroys the existing file.** `md encode --out` and `md descriptor --emit md1 --out` now write a temporary file beside FILE and rename it over FILE (mnemonic-io-lib 0.1.3), so a full disk or quota leaves the old file byte-identical. FILE's directory must now be writable (bh-md-C4).
- **`md encode --json --out FILE` writes FILE.** The md1 string(s) go to FILE and the JSON to stdout; before, FILE was silently not written at exit 0 (bh-md-I1).
- **A failing `md encode` writes nothing.** `--policy-id-fingerprint` on a template with no origin path used to write the card to `--out` (or stdout) and then fail; the policy id is now computed first. A `--out` write error now prints `md: cannot write the output: <FILE>: <error>` and says whether FILE is unchanged and exits 32 (was `md: --out FILE: <error>`, exit 2) (bh-md-I7).
- **`md repair` keeps an uppercase card uppercase.** When a letter on an all-uppercase md1 card (the QR form) was
  misread as a digit, the corrected card was printed with that one letter in lowercase (for example
  `MD1yQPQQXQQ8XTWHW4XWN4QH`), a mixed-case string `md decode` refuses. Each corrected card is now printed in the
  case of the string it corrects (`MD1YQPQQXQQ8XTWHW4XWN4QH`), in text and `--json` output and for chunked sets
  (bh-md-I3).
- **An output that is one of md's inputs is refused.** `md encode --in F --out F` replaced the template with the card, `md descriptor --from-mk1-file K --emit md1 --out K` replaced the mk1 key cards, and `md decode --in F >>F` (and every reading verb) appended to its input, all at exit 0. md now refuses these before reading anything, names both, and exits 8; so does `md encode --json --out F` with stdout redirected to F ([md-out-names-input]).
- **A keyed card always carries each key's origin (Brian's ruling of 2026-11-25).** `md encode` with keys and no
  origin on a canonical wrapper (`wpkh`, `pkh`, `sh(wpkh)`, key-path `tr`, `wsh(multi/sortedmulti)`,
  `sh(wsh(multi/sortedmulti))`) used to elide the origin, and `md descriptor`, `md inspect` and `md decode` then read
  it as the master node (`[fp]xpub661...`, `[fp/m]`, `--path m`). It now writes the shape's canonical origin on the
  card (coin type `1'` off mainnet), the same card `--path bip84` (etc.) mints, and refuses with a request for
  `--path` when the key's header contradicts that origin. A keyed card with no origin (`--path m`, or a
  non-canonical wrapper with none) is refused. `md verify` expands the template the same way, so a new card verifies
  against the template and keys it was minted from. Reading a keyed card that has no origin, md no longer shows `m`,
  never advises `--path m`, and warns that the path is not on the card. Keyless templates still elide. The
  wallet-policy id is unchanged on mainnet; off mainnet a keyed card minted with no origin now records coin `1'`,
  so its wallet-policy id changes (testnet: `52bcbf43…` becomes `8ff60878…`) (bug hunt 2026-11-25 md#1, r1 m3).
- **`md encode` refuses a key whose header contradicts its declared origin.** A depth-4 key under a 3-level
  origin, a key whose child number is not the origin's step at the key's depth, or a 4-level origin with a
  hardened step past a depth-3 key minted at exit 0; a restore rebuilt the xpub header from the origin and printed
  a different xpub under an origin the key was not derived at. These now exit 1 (`md: --key @N: the extended key
  states depth ...`). An origin longer than the key whose extra steps are all unhardened keeps its F-411 note
  (bug hunt 2026-11-25 md#2).
- **A placeholder with a multipath and no wildcard is refused at mint.** `md encode "wpkh(@0/<0;1>)"` minted the
  ranged `@0/<0;1>/*`; minting verbs (`encode`, `descriptor`, `address`, `compose`) now refuse it at exit 1.
  A placeholder with neither (`@0`, `@0/84'/0'/0'`) is now refused the same way, asking for `/<0;1>/*` (or `/*`):
  it named one fixed key but minted the ranged `@0/*`, a different wallet. Cards already minted that way still
  decode and re-emit unchanged (md#3; owner ruling 2026-11-25, bug hunt r1 A2).
- **`md encode` refuses a `c:` over anything but a single key.** `wsh(c:or_i(pk_k(@0/..),pk_k(@1/..)))` and
  similar minted a card that `md address` and `md descriptor` could never render. Existing cards still decode
  (md#4).
- **A keyed card with a hardened wildcard (`/*h`) is refused at mint.** It could never derive an address from its
  own xpubs. Keyless templates with `/*h` still mint (md#5).
- **A key with an all-zero chain code is refused at mint.** That is how a WIF slot is written as an xpub; its
  children are keys no wallet watches (X4).
- **Fingerprints are flagged as privacy-sensitive.** `md encode` and `md descriptor --emit md1` warn on stderr when
  the card will carry fingerprints, and `md decode` and `md inspect` note that the fingerprints they show are
  privacy-sensitive, as the BIP requires (md#6).
- **`md encode`, `verify`, `descriptor` and `address` refuse a second `--key`, or a second `--fingerprint`, for one `@i`.** Two different values exit 1 (2 since the Unreleased exit-code change, without the `MISMATCH:` prefix) (`descriptor` and `address` used to compose the first key or the last fingerprint; `encode` and `verify` failed with an ordering error, exit 1). The same value given twice exits 2 (`descriptor` and `address` used to accept it; `encode` and `verify` failed with the ordering error, exit 1) (bh-md-C3).
- **`md descriptor --change` refuses a wallet with no change branch.** On a wallet where no key has a multipath
  (for example `wpkh(@0/*)`), `--change` and `--chain N` (N > 0) printed the receive descriptor at exit 0. They now
  print `md: codec error: chain index 1 out of range; use-site multipath alt-count is 1` (with N and the widest
  alt-count) and exit 1, as `md address` already did. A wallet where at least one key has the branch still renders.
- **`md descriptor` no longer gives a wallet without a change branch the multipath verdict.** For a wallet where no
  key has two or more branches (for example `wpkh(@0/*)`), the coordinator note named the "multipath form" and said
  Bitcoin Core 24.2-28.4 refuses "the <0;1> multipath spelling (use --chain 0 and --chain 1)", although the printed
  descriptor has no `<0;1>` and `--chain 1` is refused there. The note now names no form, as it does for a
  template, and Core reads `unproven`; `--chain 0` prints the same note, since it prints the same descriptor.
- _Moved here from the 0.21.1 entry (bug hunt 2026-11-25 X2): the three bullets above (bh-md-C3, `--change`, the verdict form) landed after the 0.21.1
  release commit `e11b4ce` and are not in the released 0.21.1._

## md-cli [0.21.1] — 2026-11-22

### Fixed

- **`md encode` refuses a template it cannot decode back.** A tree nested deeper than the decoder's limit, such
  as `wsh(` followed by 127 `n` wrappers and `:pk(@0/<0;1>/*))`, minted three chunks at exit 0 that `md decode`
  refused; it now prints `md: codec error: decode recursion depth 128 exceeded maximum 128` and exits 1 with
  nothing on stdout. 126 wrappers still mint and decode.

## md-cli [0.21.0] — 2026-11-22

### Changed
- **Each md1 string is printed once.** `md encode` and `md descriptor --emit md1` no longer repeat their
  strings on stderr as a grouped engraving card, and the `group size:` / `separator:` lines are gone (Brian
  2026-11-22, reversing D4 of the constellation uniformity spec). `--group-size N` now groups stdout, on
  request; its default is `0`, so a plain `md encode` prints on stdout exactly what it printed before. `--out
  FILE` receives the same bytes stdout would have carried. `chunk-set-id:` stays on stderr. `--json` is
  unchanged.

### Fixed
- **`md descriptor --verify-against` compares slot numberings in canonical order.** A template that numbers its slots out of first-occurrence order no longer reports its own fresh card as "NOT spend-equal — the VALUES half differs".
- **`md decompose --emit commands` prints a mint route only after proving it.** md now mints each route's card in memory and compares the wallet it describes with the input descriptor. A route that would mint a different wallet (a use-site md1 cannot hold, such as `/0/*` or none) or that `md encode`/`mk encode` would refuse (such as a depth-0 key) is withheld with one line; when no route reproduces the descriptor the command refuses (exit 1). `--emit template` and `--emit all` (and `--emit commands`) now refuse a descriptor whose key use-site md1 cannot hold (a fixed step such as `/0/*`, or none), since the template they printed minted a different wallet.
- **`md encode`, given a concrete descriptor with a key that has no origin path, no longer prints the `--emit commands` line that refuses.** A key with a fingerprint-only origin (such as a master key, `[fingerprint]xpub...`) now gets the `--emit template` line alone, like a key with no origin. In that case the explanation reads: `Its mint commands (--emit commands) also need each key at account level with its origin, [fingerprint/path] before the key; this descriptor has a key without one.` It replaces the sentence ending "the wallet that produced it knows the path." More generally, `md encode` now runs that decomposition itself and prints a `md decompose` line only when it runs: when `md decompose` refuses the descriptor, or prints no template for it (a fixed use-site such as `/0/*`), no line is printed and the referral quotes decompose's refusal; when only `--emit commands` refuses, the template line is printed with decompose's reason.

## md-codec [0.49.0] — 2026-11-30

Minor bump: `Branch` gains a public field and is now `#[non_exhaustive]`, `SkeletonError` gains the variant
`NotMiniscript`, and `policy_shape` returns `complete == false` for some shapes it summarised before. Tagged
`md-codec-v0.49.0`.

### Changed
- `ComposeError::PresetShape` now displays `scheme: <why>` instead of `preset: <why>`, matching `md compose --scheme`
  (the variant name is unchanged).

- **Without the `derive` feature, nothing gets a summary or a key (Fable review I-2).** The type rule needs
  `miniscript`, which only `derive` brings, so in a `default-features = false` build `policy_type_checks` returns
  `false`, `policy_shape` is never `complete` and `skeleton` never returns a key: `KeysDoNotExpand` for a card whose
  keys do not expand (checked first), otherwise `NotMiniscript` with a sentence that names the missing feature. The API is the same in both builds. A first cut of this release did not compile without
  `derive`; CI now checks that build.

- **`policy_shape` summarises `thresh` honestly (md thresh / seedhammer I-1).** It walked every `thresh` as a
  conjunction: a `thresh(2,…)` over three keys read as "3 keys", and BIP-388's decaying multisig
  `wsh(thresh(3,pk,s:pk,s:pk,sln:older(12960)))` as needing all three keys and the lock. Now a `thresh` with
  `1 <= k < n` at a spend-path root (or `a:thresh` as `or_b`'s second child) whose every child is on a fixed list of
  key and timelock spellings is ONE entry with `Branch::any_of = Some(AnyOf { k, n })`: any `k` of its `n`
  conditions satisfy it, and `Branch::any_of_min_keys()` gives the fewest keys that can spend. The list (`pk`,
  `pkh`, under at most one `c:`; `ln:`/`un:`/`nl:`/`nu:` over `after`/`older` with `1 <= v < 2^31`; later children
  as `s:pk`, `a:pk`, `a:pkh`, `s:`/`a:` over a lock) is the spellings BIP-379's type rules make leave exactly 0 or 1
  on the stack, so the count is exact. A `thresh` with `k == n` is still a conjunction, but only when every child is
  on the same list: `thresh(3,pk,s:pk,av:pk)` was summarised as three required keys while the holder of the third
  spends alone.
- **No card, id, address or SkeletonKey text changes** for any policy that keeps a key: the 20 minted vectors keep
  the exact key `md shape-key` printed before, and two policies' bytes, ids and first address are pinned.
- **These policies lose their SkeletonKey and their on-device summary** (`complete == false`; `skeleton()` returns
  `IncompleteShape`):
  - a `thresh` with `k < n` under `and_v`/`and_b`, or as `X`/`Y` of `andor`, such as the policy compiler's
    `and(pk,thresh(…))` output `and_v(v:pk,thresh(…))`. Only the key is a real loss: the summary it had was false,
    a conjunction shown for a threshold;
  - a `thresh` inside another `thresh`;
  - a `thresh` (any `k`) with a `multi`/`sortedmulti`/`multi_a` child, a compound child (`and_*`, `or_*`,
    `andor`), or a hashlock child, including the compiler's `sjtv:sha256(H)`;
  - a `thresh` (any `k`) with a key or timelock child in a spelling outside the list (`sn:pk`, `sndv:older`, …);
  - a `thresh` with two key children on one placeholder;
  - a `thresh(1,…)` written to follow `md compile`'s own printed remedy ("Write the alternatives as one
    thresh(1,...)") when the compiled `thresh` has a compound alternative, such as `and(pk,older(n))`.
  No vendored evidence row or verdict-table cell holds a `thresh`, so no measured verdict moves; `cargo xtask
  verdicts` regenerates the table unchanged. This closes the defect for `thresh` only, not for other shapes.
- **A policy that is not valid miniscript has no summary and no SkeletonKey (md reviews r2 I-1, r3).** The shape
  walk checked each fragment, never its context, so a hand-built card such as
  `wsh(or_b(pk(@0),thresh(2,pk(@1),s:pk(@2),s:pk(@3))))` (and plain `wsh(or_b(pk(@0),pk(@1)))`) was summarised
  as "1 key / any 2 of 3" and keyed, although it spends with no signature: `or_b` needs a W second child, the bare
  `thresh` is B, and its first `CHECKSIG` consumes the 0 `pk(@0)` left. Likewise a tap leaf whose root is not B,
  such as `tr(NUMS,v:pk(@0))` or one leaf of `tr(NUMS,{pk(@0),v:pk(@1)})`, was keyed although that leaf can never
  be spent. New `policy_shape::policy_type_checks` runs the `to_miniscript` conversion over synthetic keys and
  adds a B check on every script root (each tap leaf included) and rust-miniscript's satisfaction limits (at most
  201 executed ops in `wsh`/`sh`, counted over the worst satisfaction), and requires every tap leaf to have some
  satisfaction (`tr(NUMS,and_v(v:pk(@0),0))`, which `md encode` minted, was keyed: md review r4 I-1). Its doc lists every rule it applies: types, B roots, timelock ranges, fragment
  placement, script-size and satisfaction limits. `policy_shape` now returns `complete = walk && typed`, every
  other field as the walk leaves it, and `skeleton()` refuses such a tree with the new
  `SkeletonError::NotMiniscript`: "this policy is not valid miniscript (it fails a miniscript type, timelock or
  script-limit rule), so md shows no spend-path summary for it; no key can be computed from it". Display and
  identity only: these cards still decode, re-encode to the same bytes and keep their ids and addresses. No minted
  vector, evidence row or verdict-table cell changes (`cargo xtask verdicts` regenerates the table unchanged). The
  rule is normative for ports.
- **`SkeletonError::IncompleteShape` names every cause:** "md cannot break this policy into spend paths: it has a
  threshold or an or that md does not summarise, or a fragment md does not know; no key can be computed from a
  partial decomposition" (was "the policy walk met a node it does not understand; …").
- **Coordinator rules read an any-of entry.** Liana's "no unlocked path" no longer fires on an any-of entry with
  enough keys to spend without its lock (it printed a false refusal for BIP-388's decaying multisig; that line is
  now "unproven"). "A path with no key" (Liana, Nunchuk, Core) fires when an any-of entry's timelocks alone reach
  `k`. Liana's "one signer twice in a path", "two paths with one lock" and "a second unlocked k-of-n path" skip an
  any-of entry that has a timelock, and the as-built reading takes an all-keys any-of as its own k-of-n.
- **New shape-vector file** `tests/fixtures/policy_shape/cases.json` (106 cases, generated and freshness-tested),
  for the seedhammer Go port to vendor and compare against. Each case records `typed` (whether the tree is valid
  miniscript in its context). The `untyped_*` cases need that check to get right: the r2 review's two cards and the r3 review's `tr(NUMS,v:pk(@0))` card; one
  untyped tree per combinator (`or_b`, `or_c`, `or_d`, `or_i`, `and_v`, `and_b`, `andor`, `thresh`, `multi`, the
  `v:`/`a:`/`s:`/`j:` wrappers), all in `wsh` but one `or_b` in a tap leaf; seven taproot trees with a non-B leaf
  root (NUMS, slot and Liana internal keys, one- and two-leaf); and one per non-type rule (timelock range,
  placement, nested `Tag::Pkh`, script size, more than 201 ops, more than 100 witness items, a never-satisfiable
  tap leaf; `typed_witness_items_84` is the accepted side of the witness-item limit). `shape` is Rust's
  own output, so the file is a parity file. One case changed its `typed` value after the file was first shared:
  `thresh_neg_ori_two_zero` is `typed: false` (was `true`; `complete` was and is `false`), because the rule now
  includes rust-miniscript's satisfaction analysis, whose `thresh` rule needs `min(k+1, n)` satisfiable children
  (an upstream off-by-one; `thresh_neg_ori_two_zero_2of4` and `_3of4` pin both sides).

### Fixed

- **The README examples compile and run.** The quickstart used an API md-codec no longer has and pinned 0.32;
  it now decodes a card and re-encodes it with the current API and pins 0.48. The error-correction example uses a
  real damaged card instead of placeholders, and the stale "chunked-form only" note is gone. Both README blocks now
  run as doctests, and a test keeps the version pin in step with the crate (bh-md-I11).
- **`to_miniscript_descriptor` / `to_miniscript_descriptor_with_network` refuse a chain no key has.** They now return
  `Error::ChainIndexOutOfRange` when `chain` is at or beyond the widest use-site multipath alt-count across all keys
  (the check `Descriptor::derive_address` already made, now shared); before, a key with no multipath ignored `chain`
  and every chain returned the chain-0 descriptor.
- _Moved here from the 0.48.7 entry (bug hunt 2026-11-25 X2): this fix landed in `4b763d7`, after the 0.48.7
  release commit `e11b4ce` (tag `md-codec-v0.48.7`), so the released 0.48.7 does not have it. It needs a release
  under a new version number._

## md-codec [0.48.7] — 2026-11-22

### Fixed

- **`encode_payload` no longer returns a payload the decoder refuses.** It now decodes every payload it mints
  (the decode `md decode` runs) and returns the decoder's error instead. Before, a descriptor built through
  public fields (a `path_decl.n` that differs from `n`, a non-wrapper root tag, invalid xpub bytes, an empty
  origin override, an `@0` or redundant use-site override) or a `wsh` over 127 nested single-child wrappers
  encoded at `Ok` and the card could not be decoded. Bytes of every accepted payload are unchanged;
  `encode_payload_unadmitted` and hashing do not run the check. Costs one decode per mint.

## md-codec [0.48.6] — 2026-11-22

### Fixed
- **A template that numbers its slots out of first-occurrence order now mints a card that decodes.** `canonicalize_placeholder_indices` recomputes the use-site baseline from the new `@0` and keeps an override only where a later slot differs. Before, a template such as `wsh(multi(2,@1/<2;3>/*,@0/<0;1>/*))` minted a card the decoder refused ("use-site override keyed on baseline @0"); it now mints the same card as its first-occurrence spelling. The template id and encoding id of such a spelling now equal its first-occurrence spelling's; no card that decoded before changes.
- **`canonicalize_placeholder_indices` leaves the descriptor unchanged when it returns an error.** The Divergent path-count check now runs before any index is rewritten.

## md-cli [0.20.8] — 2026-11-20

### Changed
- **`md address` names the network in text mode.** An md1 card does not record its network, so text
  mode prints `note: network <NET> (--network, default mainnet): an md1 card does not record its network` on stderr
  before the addresses; stdout, `--json` and the exit code are unchanged.

## md-cli [0.20.7] — 2026-11-14

### Fixed
- **A card made by `mnemonic bundle` no longer warns about its chunk-set id in `md descriptor --from-mk1` and `md address`.** Its id is the bundle id (the first policy-id stub's leading 20 bits XOR the cosigner slot, 0-31), not one derived from its content. Re-minting such a card is not needed.

## md-cli [0.20.6] — 2026-11-14

### Fixed
- **Printed remedies that failed as printed now work, and `md compile` refuses a
  policy whose `or`s nest too deep to answer.** (1) `md descriptor --emit md1` on a keyless card
  now says the card is keyless and to add its mk1 key cards with `--from-mk1`
  or `--from-mk1-file`, where it said to drop `--emit md1` (the keyed card's
  text is unchanged). (2) `md encode`, given a concrete descriptor, prints `md decompose <DESCRIPTOR> --emit
  commands` and `--emit template` with ` --network <testnet|signet|regtest>`
  when every extended key is a `tpub` (decompose refuses one on its mainnet
  default), and prints no decompose line when a key is in any other spelling
  but `xpub` (SLIP-132 `ypub`/`zpub`/`upub`/`vpub` and their capitals, a
  private key, or a mix): decompose reads none of those, so the message says
  to export the descriptor again with xpub or tpub keys. When a key states no
  `[fingerprint/path]` origin, only the `--emit template` line is printed
  (decompose's `--emit commands` refuses such a key) and the message says so.
  (3) `md compose`'s `--unspendable` refusal under a non-taproot wrapper no
  longer says to use `--wrapper tr` (kind 1 refuses that); it says to omit
  `--unspendable`. (4) The tr() template message names `--key`, not the
  nonexistent `--keys`. (5) The unseatable-template advisory prices its remedy
  with a trial mint: it states the number of md1 strings `md encode` prints
  after one `--fingerprint` per slot (and now), or, when that would pass md1's 64-chunk
  cap, names `--seat '@i=<chunk-set-id>'` instead of the fingerprint remedy.
  (6) New refusal: `md compile` and `md encode --from-policy` refuse a policy
  nesting more than 8 `or`s (for `--context tap`, inside one taproot leaf),
  exit 1 ("the policy nests 9 `or`s; ..."), naming the thresh(1,...) rewrite
  and, when an `and` stands between the nested `or`s, a miniscript template
  given to `md encode` instead. Before, a deeper policy ran for minutes with no
  verdict. Side-by-side `or` chains are not bounded: their times add up, they
  do not double. (7) `cargo build -p md-cli --no-default-features` builds
  again (the README's serde-free install failed on an ungated json helper); CI
  now builds it with `-D warnings`. `tests/printed_remedy_runs.rs`.
- **A stdout that cannot take the output no longer panics or reports success.**
  Every verb wrote with `println!`, which panicked (exit 101, "failed printing
  to stdout") on a full disk or `> /dev/full`, and `--help` and `--version`
  exited 0 with no text. Now any stdout write error other than a closed pipe
  prints `md: cannot write the output: <error>` on stderr and exits 1; a verb
  that was already failing keeps its own code (1, 2). A code that carries a
  result becomes 1 when that result never reached stdout: a partial decode's
  4, `repair`'s 5, and `descriptor --verify-against`'s 5 (its verdict line on
  stderr is still printed). A reader that closes the pipe early (`md address …
  --count 1000 | head -3`) only stops the output, and the exit code is the
  verb's own, where 0.20.5 panicked with exit 101. A stderr that cannot take
  text (`2>/dev/full`, or `2>&1 | head` once the reader exits) no longer panics:
  the text is dropped and the result is unchanged. The maintainer binary
  `gen_ap2_grind` takes the same path. `tests/output_errors.rs`.
- **Seating refuses an mk1 card of the other network.** `md address` and
  `md descriptor` (also `--emit md1`) seated `--from-mk1`/`--from-mk1-file`
  cards without reading their xpubs' network, so testnet cards under the
  default `--network mainnet` printed a `bc1` address and `xpub` keys, and
  mainnet cards under `--network testnet`, `signet` or `regtest` printed a
  `tb1`/`bcrt1` address, at exit 0. A card whose xpub is of the other kind is
  now refused, exit 1, naming the card and the `--network` to re-run with:
  ``md: seating refused: --from-mk1 card <id>: its xpub is a testnet key, but --network says mainnet. Re-run with `--network testnet`, `--network signet` or `--network regtest`.``
  A testnet card set run without `--network` was accepted and is now refused;
  add the `--network` it names. A set holding cards of both kinds is refused
  under every `--network`, naming one card of each kind, since no `--network`
  seats it. `tests/seat_network.rs`.

## md-cli [0.20.5] — 2026-11-04

No functional change since 0.20.4. Only CI workflow files, root `Cargo.toml`
comments, and design/scripts documentation changed.

## md-cli [0.20.4] — 2026-11-02

### Fixed

Patch release for the md bug hunt's CLI fixes (FIX-A). No flag, command or
error variant is added.

- **`md encode --json` checks relative timelocks.** `older(65536)` now
  refuses with the text path's error instead of printing a card that locks for
  0 blocks.
- **`md encode --json` chunks exactly when the text path does.** A card that
  needs several chunks printed a single over-long `phrase`; it now prints
  `chunk_set_id` and `chunks`, byte-identical to the text path's cards.
- **A bare multipath alternative of 2^31 or more is refused as hardened** on
  `encode`, `address` and `descriptor`, with the existing hardened-alternative
  message.
- **`--policy-id-fingerprint` prints on stderr**, so stdout carries only the
  md1 artifact. The `--json` field is unchanged.
- **`md inspect` calls a keyed card watch-only**, not a keyless template.
- **`--fingerprint` accepts only hex digits.** `+f+f+f+f` was read as a
  fingerprint; it now refuses with `invalid hex byte`.
- **`md decode` no longer prints the origins note for a single key at its
  canonical origin**, where the note and its `--path` hint told the reader
  nothing.

## md-codec [0.48.5] — 2026-11-02

### Fixed

Patch release for the md bug hunt's codec fixes (FIX-B).

- **`older(n)` under `thresh` is checked for BIP-68 truncation**, as it
  already was elsewhere. `validate_relative_timelocks` returns
  `RelativeTimelockTruncated`.
- **Every `to_miniscript` entry refuses an origin component or multipath
  alternative above 2^29-1** with `VarintOverflow`.
- **`policy_shape` no longer lists a wrong shape for a disjunction inside a
  branch** (`andor`, `or_b`, `or_c`, `or_d`, `or_i`): the summary is
  `complete == false` with no branches. An `or_i` with a `0` child and an
  `and_n` stay complete.
- **A TLV entry index at or above the placeholder count is refused**
  (`PlaceholderIndexOutOfRange`) instead of panicking in canonicalisation.
- **`TlvSection::write` refuses an unknown TLV tag outside `0x04..=0x1f`**
  with the new `Error::TlvUnknownTagOutOfRange { tag }`, and a repeated
  unknown tag with `TlvOrderingViolation`.
- **A non-ASCII character no longer aliases a codex32 symbol**; it reaches the
  invalid-character refusal like any other non-alphabet character.

## md-codec [0.48.4] — 2026-09-28

### Added

- **`chunk::split_unadmitted`** (re-exported at the crate root). It splits a
  card into md1 chunk strings without applying mint-time admission policy, so
  a card that already exists can be printed again even when `split` would
  refuse to mint it. The motivating case is Refugium SPEC §9 Q17: the md1
  card carried inside an existing `mr1` card must always print. On every
  descriptor `split` accepts, the output is byte-identical to `split`'s,
  which is checked over all 68 vendored vectors. `split` itself is
  unchanged. Structural errors and the 64-chunk cap still surface. A
  descriptor that fails both an admission rule and the cap gets the admission
  error from `split` and the cap error from `split_unadmitted`.

  The doc comments of `split_unadmitted` and `encode_payload_unadmitted` now
  state the rule: re-emitting a card that already exists is not minting, and
  the mint gate is the caller's job. A tool that creates a new card must use
  `split` or `encode_md1_string`. md-cli is not released; only its pin moves.

## md-cli [0.20.3] — 2026-09-24

### Fixed

- **`md shape-key --descriptor` keys a wallet's own export** (F-677). It
  refused every descriptor a wallet exports with `the reconstruction does not
  round-trip chain 0`, and keyed only `md descriptor`'s rendering of the same
  wallet. `md descriptor` writes each xpub's parent fingerprint as `00000000`
  because a card cannot carry it (F-611), and the check demanded the input's
  xpub text byte for byte. Keys that already printed are unchanged. The
  `--descriptor` help now says the parent fingerprint is not compared.
- **Release binaries include `--from-policy`** (F-676). They were built
  without the `cli-compiler` feature, so `md encode --from-policy` refused with
  `requires the cli-compiler feature` on every downloaded binary, although the
  manual documents it. `release.yml` now builds with `--features cli-compiler`
  and its smoke test compiles a policy on every native target.

## md-codec [0.48.3] — 2026-09-24

### Fixed

- **`descriptor_route` no longer compares xpub parent fingerprints** (F-677).
  `descriptor_from_chains` (and so `descriptor_from_text` and
  `skeleton_key_of_text`) zeroes the BIP-32 parent fingerprint of each
  origin-bearing input xpub before its round-trip self-check, recomputing a
  checksum the input already carried and verified. The field is not on the
  wire and takes no part in CKDpub, the script or the `SkeletonKey`. Depth
  and child number are still compared, origin-less xpubs are untouched, and
  unparseable text is compared unchanged. Over 414 corpus descriptors, all
  274 that keyed before give byte-identical keys, and 99 wallet-exported
  texts key where they were refused.

## md-cli [0.20.2] — 2026-09-23

### Fixed

- **The coordinator verdict dates each measurement the day it was taken**
  (F-674 item 3). `md descriptor` printed `Bitcoin Core 29.4: imports the
  multipath form (measured 2026-09-24)` for a run taken on 2026-09-23: the
  date was the UTC date of the commit that recorded the evidence. Liana 8.0
  and Nunchuk results, measured 2026-09-19, likewise said 2026-09-20. Where
  Liana 8.0 and 15.0 agree on a measured outcome, the verdict is now two
  lines, one per measurement date, instead of one `8.0-15.0` line that
  misdated 8.0.
- **Network messages name the network you passed** (F-674 item 4). `md
  decompose --network regtest` (or `signet`) over a mainnet descriptor said
  `--network says testnet`; it now says `regtest`. The same holds for the key
  version error (`expected regtest xpub version 043587CF, …`). A `tpub` under
  mainnet now offers `--network testnet`, `signet` or `regtest`, since the key
  cannot say which one it is for.

## md-codec [0.48.2] — 2026-09-23

### Fixed

- **Coordinator table: every `measured_at` is the local date the measurement
  was taken** (F-674 item 3), as mnemonic-engrave's
  `design/evidence/measured-at.json` states it. Before, it was the UTC date of
  the evidence commit. 54 cells change date: 16 Core e2e cells move from
  2026-09-24 to 09-23, and 38 Liana 8.0 and Nunchuk cells from 2026-09-20 to
  09-19. Nothing else in the table changes. `scripts/vendor-coord-evidence.sh`
  reads the dates from that file and refuses an input it does not date.

## md-cli [0.20.1] — 2026-09-23

### Fixed

- **`md descriptor --network testnet|signet|regtest` renders EVERY key as
  `tpub`** (F-672). Only a Liana internal key followed the flag; every other
  key came out as mainnet `xpub`, so the descriptor mixed networks and Bitcoin
  Core refused it (`Multi: key 'xpub…' is not valid`). Keys, chain codes and
  addresses are unchanged. Mainnet output is byte-identical (a release-build
  diff over the whole vector corpus, 816 outputs).
- **`md decompose --network <test network> --emit commands` prints a runnable
  `md encode` line.** Route 1 carries the keys, so it now carries
  `--network <net>`; without it md refused its own recipe (`expected mainnet
  xpub version 0488B21E, got 043587CF`). Mainnet output is unchanged.
- **The coordinator verdict: Bitcoin Core 29.4 and 31.1 import the
  composer's `tr` wallets** (F-673), measured on release binaries for
  kofn-recovery and tiered-recovery, NUMS and Liana key, with the wallet's
  addresses equal to the SeedHammer II's. `md descriptor` now prints `Bitcoin
  Core 29.4: imports the multipath form` and the same for 31.1; 30.3, not
  measured on these shapes, stays `unproven`. A keyless template (`md
  compose`) still claims no import.
- **`md shape-key --descriptor` accepts an all-`tpub` descriptor**, which
  0.20.0 refused. This came with F-672's route fix; the key is unchanged.

## md-codec [0.48.1] — 2026-09-23

### Fixed

- **`to_miniscript_descriptor_with_network` and
  `to_miniscript_descriptor_multipath_with_network` render every extended key
  under `network`'s version bytes** (F-672), not only a wire-kind-1 internal
  key. The network-less entry points still render mainnet, byte-identical.
- **Coordinator table: 16 Bitcoin Core cells** (F-673), vendored from
  mnemonic-engrave's `coord-compat-e2e` evidence: the multipath form of the
  composer's `tr` kofn-recovery and tiered-recovery shapes imports on Core
  29.4 and 31.1.

## md-cli [0.20.0] — 2026-09-23

### Added

- **`md shape-key`** prints a policy's shape key -- the canonical,
  coordinator-independent summary the coordinator verdict table is keyed by
  (U+001F-separated: template, partitions, key-path kind) -- from an md1 card
  or, with `--descriptor`, from a multipath (`<0;1>`) descriptor. A thin CLI
  over md-codec; a test asserts it agrees with the library on every vendored
  evidence descriptor.
- **Every `md compose` and `md descriptor` prints a coordinator verdict on
  stderr** (Liana, Nunchuk, Bitcoin Core), one line per run of VERIFIED
  versions, e.g. `Bitcoin Core 26.0-31.1: imports the chain0 form (measured
  2026-09-23)`. Refusals come from source-derived rules; a positive is printed
  only where a measurement backs it, and a keyless template never claims one.
  `md descriptor` names the spelling it printed (multipath, chain0, chain1).
  stdout and `--json` are unchanged.
- **`md compose --md-only`.** When every coordinator refuses the policy at
  every verified version, `md compose` now REFUSES (exit 1, nothing on stdout)
  and names this flag; with it, compose proceeds. `md descriptor` never
  refuses on a verdict.

### Changed

- **`--unspendable liana`'s Liana warnings are replaced by the verdict**
  (F-644's md-cli half). The hand-written "Liana is not expected to import
  this wallet" warning covered two shapes; the registry names Liana's refusal
  class for every shape, with or without the flag. SPEC §6's refusal and the
  "has no effect" warning are md's own rules and are unchanged.
- **A keyless path composed with `--experimental` now also needs
  `--md-only`**: no coordinator imports it (Liana, Nunchuk and Core all
  refuse a spend path without a signature).

## md-codec [0.48.0] — 2026-09-23

### Added

- **`coordinator`**: which wallet coordinators import a policy. Four verdict
  kinds (`Refuses`, `ImportsAltered`, `Imports`, `Unproven`), a registry of
  Liana, Nunchuk and Bitcoin Core with their verified versions, source-derived
  refusal rules, and a GENERATED table of measured cells
  (`coordinator/table.rs`, from `tests/fixtures/coordinator/evidence.jsonl`
  by `cargo xtask verdicts`). The build fails on any rule/evidence
  disagreement (D1-D5). The Bitcoin Core boundary is measured on release
  binaries: tapscript miniscript from 26.0, the `<0;1>` spelling after 28.4.
- **`descriptor_route`** (feature `derive`): a public route from multipath
  descriptor TEXT to a decoded `Descriptor` and its `SkeletonKey`. Promoted
  from the conformance test's private walker; every reconstruction is
  self-checked by a byte-identical re-render of both chains.
- **`Skeleton::leaf_keys_ascending`**: whether a `tr` policy's tap-leaf keys
  are in strictly ascending order -- the one fact Nunchuk's handling of
  Liana's unspendable key turns on. Not part of the `SkeletonKey`.

### Fixed

- **`policy_shape`: a duplicate-index `multi` reports no `k`-of-`n`** in its
  bare spelling as it already did behind a wrapper (`wsh(multi(2,@0,@0,@1))`
  was 2-of-3 over two keys).

## md-cli [0.19.0] — 2026-09-23

### Added

- **`md compose --unspendable liana|nums` (F-449 stage 2).** Selects the
  taproot internal key when no spend path supplies a real one: `nums` (the
  BIP-341 H-point) or `liana` (Liana's own key, derived from the composed
  leaf keys — required for Liana to import the wallet). **Omitting the flag
  is byte-identical to md-cli 0.18.0** for every preset x wrapper cell that
  composes (a committed golden generated from 0.18.0 asserts it). Values are
  matched exactly; `Liana`, `lia` and the like are refused.
- **`md compose --json` carries `unspendable_kind`**, compose's half of SPEC
  §4a's third state: `"liana_unspendable"` for Liana's key, ABSENT for NUMS
  and for a real internal key — decode's vocabulary and presence rule, read
  from the composed tree. The schema string stays `md-cli/2`
  (`docs/json-schema-v1.md` says why).

### Changed

- **`--unspendable` is refused under `wsh`, `sh` and `sh-wsh`**, for both
  values: there is no taproot internal key to choose, and a flag that cannot
  affect the output is refused rather than quietly honoured.
- **`--unspendable liana` refuses a shape SPEC §6 refuses** — e.g.
  `plain-multisig`'s `sortedmulti_a` leaf — with §6's own message, through
  the same validator `md encode` runs. The same shape without the flag still
  composes.
- **`--unspendable liana` warns** (stderr, exit 0; `--json` stdout stays
  pure JSON) when Liana is not expected to import the wallet — a hashlock
  leaf, or no path that spends without a timelock, judged on the composed
  shape so `--path` spellings warn too — and when a bare single-key path
  became the real internal key, so the flag has no effect (SPEC §6 row 3).
- **`md repair` keeps a correction on a SINGLE card (one string) whose wire
  version this build does not support** (SPEC §8.9): it prints the
  corrected card, names the version and the accepted set on stderr, and
  exits **5** (REPAIR_APPLIED) instead of discarding the correction at exit
  2. A clean card at such a version still exits 2. **Limitation: a
  multi-string call that fails on the wire version still exits 2 with empty
  stdout, as in 0.18.0**, even for a genuine multi-chunk set: a build cannot
  read the chunk-header layout of a version it does not support, so it
  cannot tell one card's chunks from mixed or unrelated strings (which
  would otherwise be reported as a "version" no card has). **This diverges from `mnemonic repair`**, which
  exits 2 on the same card until the toolkit adopts `md_codec::correct_chunks`;
  the exit-code meanings shared by the four repair CLIs are unchanged.
- **`md verify` no longer applies mint-time admission policy** (F-639). It
  compares a card's serialisation against a template's and mints nothing, so
  a card that decodes but that `md encode` would refuse today (an F-217
  origin/key contradiction, an F-218 duplicate slot, a SPEC §6 kind-1 shape)
  is now CHECKED -- match or mismatch -- instead of refused with a mint error.
  Structural errors still surface.
- **A checksum on a template with `UNSPENDABLE(liana)` is checked over the
  text the operator wrote** (`tr(UNSPENDABLE(liana),pk(@0/<0;1>/*))#vexl6448`
  encodes). 0.18.0 checked it only over the substituted synthetic key's text,
  which no operator writes and no md output ever emitted; that checksum is
  now refused, with the error naming the checksum of the marker text.

- **Three refusals now name the right thing** (F-636, F-638, F-641; each
  refuses exactly what it refused before): `md decompose` says a reused
  Liana internal key sits at a spending leaf that can never be satisfied,
  instead of blaming md's template limit; the non-canonical use-site refusal
  names the `@N` whose override diverged; and a misplaced
  `UNSPENDABLE(liana)` under a nested or look-alike `tr` gets the marker
  refusal instead of an error naming a synthetic key.

### Fixed

- **`md repair` corrects an all-uppercase card in uppercase.** It wrote the
  corrected character in lowercase, producing a mixed-case string md refuses
  to read (BIP-173) -- on the QR alphanumeric form of a card. Pre-existing
  in 0.18.0.

## md-codec [0.47.0] — 2026-09-23

### Added

- **`compose::UnspendableKind { Nums (default), Liana }`**, the request that
  selects the unspendable internal key at the one decision site in `tr`
  lowering. `compose::compose` and `compose::compose_with` take it as a new
  final parameter (**breaking**; pass `UnspendableKind::Nums` for the
  previous behaviour, byte-identical).
- **`Composed::unspendable_request_unmet`**: `true` when `Liana` was
  requested and a real internal key was extracted instead (SPEC §6 row 3).
- **`correct_chunks(&[&str]) -> Result<(Vec<String>, Vec<CorrectionDetail>),
  Error>`**, the BCH-correction half of `decode_with_correction`, which now
  calls it; `decode_with_correction`'s signature, errors and order are
  unchanged. Lets a caller keep a correction on a card whose wire version it
  cannot decode.
- **`encode_payload_unadmitted(&Descriptor)`**: the same bytes as
  `encode_payload`, with no mint-time admission policy applied -- for
  COMPARISON and HASHING of existing cards, never for minting. `md verify`
  uses it (F-639). `encode_payload` and `Error` are unchanged by it.
- **The nested taptree Liana v15.0 accepts** is vectored in
  `tests/fixtures/liana/cases.json` (`nested-2of2-two-recoveries-tr`, F-640).

### Changed

- **`Error::UnspendableUseSiteNotCanonical` gains `idx: Option<u8>`**
  (**breaking** for exhaustive matches): the placeholder whose per-key
  use-site override diverged, `None` when the shared use-site did. The
  refused inputs are unchanged.

## md-cli [0.18.0] — 2026-09-22

### Added

- **The CLI surface for wire version 8's second taproot internal-key kind
  (F-449 stage 1b).** See `md-codec [0.46.0]` below for the wire format and
  the derivation itself; this entry covers only what an operator types and
  sees.

  - `md decompose` **recognises** a real Liana unspendable internal key and
    gives it no placeholder slot, the same treatment NUMS already gets. It
    recognises by RECOMPUTING SPEC §2's recipe over the descriptor's own leaf
    keys and comparing the whole xpub — not by pattern-matching the NUMS
    pubkey — so a valid recipe output computed over a DIFFERENT leaf set
    (another wallet's unspendable key) falls through to an ordinary annotated
    slot instead of being relabelled as this wallet's own.
  - `md encode` accepts `UNSPENDABLE(liana)` in a template's internal-key
    position and derives the key, rather than requiring a literal xpub.
  - `md decode` renders that internal key as the `UNSPENDABLE(liana)` marker
    instead of the raw NUMS hex, and the rendered template re-encodes to a
    byte-identical payload.
  - `md decompose --emit json` reports the kind in its own JSON state,
    distinct from the NUMS state.

### Changed

- **`md decompose` now REFUSES a descriptor that reuses its recognised
  unspendable internal key at a tapleaf.** Previously such a descriptor
  decomposed successfully and handed the operator a mintable placeholder slot
  for a value md had itself just proved unspendable — asking them to engrave a
  card for a key with no private key. Both spellings are refused: the leaf at
  the same use-site as the internal key, and at a disjoint one.

## md-codec [0.46.0] — 2026-09-22

### Added

- **A second taproot internal-key kind, at wire version 8 (F-449 stage 1b).**
  Liana computes its "unspendable" internal key by deriving it from the
  tap-tree's own leaf keys (its own recipe, not the literal BIP-341 NUMS
  H-point), and until now recognising that convention meant re-deriving
  Liana's own function over the whole descriptor — a coordinator
  computation the codec could not see. A single new kind bit, legal only at
  wire version 8 (version 4 payloads are unchanged and still mean "NUMS"
  when the existing `is_nums` bit is set), gives the convention its own
  wire discriminant: `InternalKey::LianaUnspendable`, distinct from
  `InternalKey::NumsPoint`.

  - `md decompose` recognises a real Liana unspendable internal key and
    gives it no placeholder slot — the same treatment NUMS already gets.
  - `md encode` accepts the `UNSPENDABLE(liana)` marker in a template's
    internal-key position and derives the key per SPEC §2, rather than
    taking it as a literal value.
  - Four encode-side refusals stop a kind-1 card being minted in a shape
    Liana itself cannot import, or that the wire cannot express minimally:
    a `sortedmulti_a` tap leaf under a kind-1 key (§2's recipe hashes
    leaves in unsorted wire order, so a `sortedmulti_a` leaf is exactly the
    shape a sorting port error would silently diverge on), a non-canonical
    `<0;1>/*` use-site (Liana pairs multipath alternatives positionally),
    a kind-1 key found on a nested `tr()` rather than the descriptor's own
    root, and a wire version requested higher than the tree actually needs.
  - A kind-0 (NUMS) and a kind-1 (Liana unspendable) policy that are
    otherwise identical now get **different wallet identities**: the kind
    bit is inside what `compute_wallet_descriptor_template_id` hashes, so a
    card minted for one never matches a card minted for the other.

### Changed

- **BREAKING, Rust API only — zero wire bytes changed (F-449 stage 1a).**
  `Body::Tr`'s shape changed ahead of the feature above: the former
  `is_nums: bool` + `key_index: u8` pair — whose invariant ("`is_nums =
  true` implies `key_index = 0`") was enforced only by a `debug_assert` —
  is replaced by a single `internal_key: InternalKey` field, where
  `InternalKey` is a new public enum (`Slot(u8)`, `NumsPoint`, and the
  `LianaUnspendable` this release makes reachable). Every wire-version-4
  payload still encodes to byte-identical bytes; a golden captured from the
  unmodified code proves it. Callers matching `Body::Tr { is_nums,
  key_index, .. }` directly must switch to matching `internal_key` instead.

## md-codec [0.45.1] — 2026-09-20

### Added

- **`policy_shape`** — a structural summary of any decoded policy: the spend
  paths, each with the placeholder slots it references, its threshold, locks
  and hashlocks. Ported from the fork's `md/policy_shape.go`, which had no Rust
  counterpart, with two deliberate extensions over the original: `Branch.slots`
  retains WHICH slots a branch references (the Go builds that map and then
  keeps only its length), and a taproot key path becomes branch 0 when the
  internal key is not NUMS (the Go appends one branch per leaf only). Both are
  needed by the key below; neither changes existing behaviour.

- **`skeleton`** — `Skeleton` and `SkeletonKey`: one canonical string derived
  from a decoded policy, for looking up measurements about which wallet
  coordinators import it. Membership is fixed and exhaustive: wrapper,
  `sh(wsh)` nesting, abstract template, per-path fingerprint partition,
  whole-policy key partition, internal-key kind. The serialization is pinned by
  golden tests and its injectivity was proven over 190,032 enumerated partition
  pairs — a collision would mean evidence measured on one policy claimed for
  another.

  `skeleton()` returns `Err` rather than a key for a descriptor whose keys will
  not expand: a partial decode produces partitions byte-identical to a
  template-only card, so a key built from one would silently equal the other's.

- **`render::descriptor_to_abstract_template`** — the existing template
  renderer with lock values and digests replaced by per-kind equality classes
  (`older(older-blocks#1)`, `sha256(#1)`), so two policies differing only in a
  concrete lock value share a template. Threaded through the existing
  `render_node` as a private mode; the literal renderer is untouched.

### Notes

- Purely additive. No existing public item changed signature or behaviour, and
  every pre-existing test is unmodified.

## md-codec [0.45.0] — 2026-09-19

### Changed

- **A policy now holds AT MOST ONE key-less spend path.** `compose::validate`
  refuses a path list with two or more (`ComposeError::TooManyKeylessPaths`),
  before any lowering. This is a BEHAVIOUR CHANGE: lists that composed at
  0.44.x now fail.

  Nothing is lost. Paths chain right-leaning as `or_i(P, rest)` (`or_d` under a
  bare-multi head), and `or_i(l, r)` is non-malleable only if `l.safe ||
  r.safe` — `safe` meaning every satisfaction needs a signature. A key-less
  path is never safe, so two of them ANYWHERE leave some `or_i` on the spine
  with two unsafe arms, and the result is malleable: `md encode` already
  refused it (*"Miniscript is malleable"*) and Bitcoin Core refuses the import
  (*"not sane: malleable witnesses exist"*) — keyed path included. The lists
  this refuses are exactly the ones nothing downstream would take.

  **A timelock does not help**, and the message says so. `older`/`after` need
  no signature either, so `and_v(v:sha256(H),older(5))` is still unsafe. The
  pre-0.45 hint in `md compose` offered a timelock as a remedy; it never
  worked.

  **Measured** over 859 wsh path lists of 2 to 4 paths built from five keyed
  and four key-less atoms, driven through `md compose --experimental` at md-cli
  0.16.2: all 504 lists with two or more key-less paths were refused after
  lowering, all 355 with at most one were emitted, zero counterexamples. The
  rule is exact.

  **Why it moved into the codec.** Until now the primary reached this verdict
  only by re-parsing its own output in `md compose` (md-cli F-600). A read-back
  is not portable: the SeedHammer II's Go port has no miniscript library, so it
  could not reach the verdict at all — the composer fable review r0 (lens 1,
  C-1) drove two key-less paths through the device's production composer and
  got a consent screen, addresses, and a plate for a wallet no wallet will
  import. The rule belongs where the knowledge is, in the function
  `md/compose.go` ports.

  Conformance vector for the port:
  `crates/md-codec/tests/vectors/compose_refusal_keyless_cap.json` — three
  refused lists (adjacent, timelocked, split by a keyed path) and one ADMITTED
  control, each driven by `tests/compose_keyless_cap.rs`. Precedence is pinned
  too: `KeylessUnderTr` still comes first under `tr`, `NoKeyedPath` still comes
  first when no path has a key.

## md-codec [0.44.2] — 2026-09-19

### Fixed

- **Mint-time refusals no longer make already-written cards unreadable.**
  `validate_origin_key_consistency` and `validate_no_duplicate_key_slots` are
  encode-side on purpose — the first says so itself: *"Enforced on encode rather
  than on decode, deliberately: this stops new impossible cards without making
  already-written ones unreadable, and a card that cannot be read is a backup
  that cannot be restored."*

  The implementation leaked. `chunk::reassemble` — a DECODE path — verifies a
  chunk set by recomputing the md1 encoding id, `compute_md1_encoding_id` called
  `encode_payload`, and `encode_payload` applies admission policy. Every rule
  added to the mint path therefore made older cards of that shape stop decoding,
  retroactively.

  **Measured:** a 2-of-2 emitted by the shipped `mnemonic` toolkit stopped
  reading under 0.43/0.44 — `verify-bundle` reporting `md1_decode: fail
  OriginKeyContradiction` over a backup whose keys were perfectly intact.

  `compute_md1_encoding_id` now serialises through `encode_payload_for_identity`,
  which applies no admission policy. **The bytes are unchanged** — every
  admission check is a pure refusal — so no id, address or wire byte moves;
  only which checks run. Structural errors still surface, since those come from
  the writers rather than the rules.

  Pinned by `tests/mint_policy_does_not_reach_decode.rs` as a CLASS, not an
  instance: minting the shape is still refused (control), and hashing it still
  succeeds. That is the test that would have caught the WIF regression fixed in
  0.44.1, and whichever rule is added next.

## md-cli [0.17.0] — 2026-09-19

### Changed

- **Host seating fills an ABSENT slot fingerprint from the card that seats
  it.** **The completed wallet's id changes from what 0.16.x produced** for any
  partial template — a template minted with an unseated slot (SPEC §8p) and
  completed on the host. Addresses do NOT change (origin metadata is not script
  content); measured across every seating fixture, five change their composed
  wallet id and all five keep byte-identical addresses.

  Before this, `seat::compose` filled only `tlv.pubkeys` and inherited a
  fingerprint-free declaration as *"the policy author's choice not to state
  one"*. That conflated two things. A composer template with an unseated slot
  has no fingerprint there because the key was not known — nobody chose — and
  the host is the moment it becomes known.

  It is not cosmetic. `to_miniscript` drops the WHOLE origin when the
  fingerprint is absent, so a host-completed partial template rendered its
  completed key as a bare xpub with **no `[fp/path]` at all** — a BIP-380 key
  no coordinator and no HWI can attribute to a signer — and the wallet id
  differed from the one the device mints for the same three keys seated
  on-device. Composer fable review r0, lens 3, I-2, case C13. SPEC §5 l.218:
  *"EVERY slot declares an origin (§4f) and, when seated, the master
  fingerprint of the seated key."*

  **Unchanged, and tested:** a fingerprint the policy card DECLARES is never
  overwritten (A2 refuses a disagreeing card before `compose` sees it, and the
  unit test drives the assignment A2 would reject), and a privacy-preserving
  card that states no master leaves its slot fingerprint-free — nothing is
  invented.

  Fixture `tests/fixtures/seating/v-partial-c13.txt`, generated by
  `generate.sh`, reproduces the report's own template stub `b02b4403`.

  **Migration -- what an operator with an already-completed 0.16.x card sees
  (measured, fold-A review I-1):** cards already engraved still decode and
  still report SPEND-EQUAL under `md descriptor --verify-against` (exit 0),
  and the POLICY SHAPE id does not move, so SHAPE-confirmed stubs are
  unaffected. Only mk1 key cards stubbed with the *composed wallet id* of a
  host-completed partial template are affected: seated against the template
  they now print "stub matches neither this policy's shape id nor the
  composed wallet id -- minted under different origin metadata (legitimate),
  or a different wallet; verify address 0 before trust" instead of
  WALLET-CONFIRMED, until they are re-minted at the new id. The direction is
  fail-safe: a good set loses a confirmation, a bad one never gains one.

  One more consequence, at the wire's edge (fold-A review M-3): the fill adds
  a fingerprint entry per slot, so a completed card grows by up to one chunk
  (measured `n=6: 11 -> 12`, `n=9: 17 -> 18`, `n=11: 20 -> 21`; `n=3`
  unchanged). A partial template that sat at 63-64 chunks under 0.16.x can now
  cross the 64-chunk cap and refuse with `TooManyChunks` where it used to
  emit. Fail-safe, and inherent: the bytes are what make the key attributable.

- **`md compose` refuses a second key-less path by NAME, not by read-back.**
  Follows md-codec 0.45.0's `ComposeError::TooManyKeylessPaths`. The shape was
  already refused — `md compose` re-parsed its own output and quoted the
  parser's *"Miniscript is malleable"* (F-600) — so the exit code and the empty
  stdout are unchanged. What changed is the message: it now names the two
  paths, the rule, and a remedy that works.

  The old hint said *"give one of them a key, a timelock, or fold them into one
  path"*. **A timelock does not help** — `older`/`after` need no signature, so
  the path stays unsafe and the `or_i` stays malleable — and the new message
  says that instead of offering it.

  The read-back stays, as defence in depth over every other way `md encode` can
  refuse compose's output (resource limits, repeated keys, timelock mixing),
  but it no longer guesses which rule was broken: it names the parser's reason
  and stops there.

## md-cli [0.16.2] — 2026-09-19

### Changed

- Picks up md-codec 0.44.2 (above). No CLI surface change.

## md-codec [0.44.1] — 2026-09-19

### Fixed

- **An all-zero master fingerprint no longer reads as an identity claim.**
  `validate_origin_key_consistency` refuses two slots that bind one
  `(fingerprint, origin path)` pair to two different xpubs. Its documented scope
  already exempted slots with no fingerprint — "without one, the origin path
  names no master" — but `Some([0u8; 4])` satisfied the `Some(_)` while meaning
  exactly what `None` means: `[0,0,0,0]` is the ABSENT sentinel, the same value
  BIP-32 uses for a depth-0 key's parent fingerprint.

  **Measured consequence, and it was not cosmetic.** `mnemonic bundle` emits
  `[00000000/m]` for a WIF slot (a WIF has no master and no path), so a legal
  2-of-2 of two DISTINCT WIFs was refused. Worse, the refusal reached **decode**:
  `chunk::reassemble` recomputes the encoding id through
  `compute_md1_encoding_id` → `encode_payload` → the validators, so a card of
  that shape **already engraved stopped being readable**. A backup one cannot
  read is a worse outcome than a missing advisory.

  What the exemption gives up is one advisory on a genuine master whose
  fingerprint is literally `00000000` — a 1-in-2^32 accident on a card that
  names its master with the sentinel for "no master". A real shared fingerprint
  still contradicts, pinned by a control test so the exemption cannot quietly
  become "this validator never fires":
  `tests/zero_fingerprint_is_absent.rs`.

## md-cli [0.16.1] — 2026-09-19

### Changed

- Picks up md-codec 0.44.1 (above). No CLI surface change.

## md-codec [0.44.0] — 2026-09-18

### Fixed

- **A rendered key no longer contradicts the origin printed beside it.** Every
  xpub emitted by `to_miniscript` serialised at `depth 0`, `parent_fingerprint
  00000000`, `child_number 0` — so a 2-of-3 rendered as
  `[73c5da0a/48'/0'/0'/2']xpub661MyMwAqRbc…`: a master-looking key claiming to
  sit four levels down.

  `assemble_origin_and_xkey` built the origin from `origin_path` and the header
  from nothing at all, and that independence was the defect. Both now come from
  one `origin_path_to_derivation` call: **depth is the origin's component count
  and child number is its terminal component**, neither of which needed a wire
  change — the card carried them all along.

  **`parent_fingerprint` is still `00000000`, necessarily.** It is
  `hash160(parent_point)[..4]`, the parent point is not on the md1 wire, and no
  origin can recover it. An emitted xpub STRING therefore still will not match a
  signer's own export byte-for-byte; `md descriptor --help` now says exactly
  that instead of the broader depth-0 warning, and
  `md-descriptor-depth0-xpub-ledger-registration` stays OPEN for the
  Ledger `memcmp` half.

  **No address, wallet id or wire byte moved.** Only `chain_code` and
  `public_key` participate in CKDpub, so the addresses were always correct.
  Verified two ways: Bitcoin Core v25 derives the same addresses from both
  spellings (`bitcoind_address_differential`, run against a live node), and the
  44-file conformance corpus regenerated to a diff of 176 `"descriptor"` lines
  and **zero** address or id lines.

  New `rendered_xpub_header.rs` pins the invariant over three accounts chosen to
  span two depths and three terminal components, with a companion test asserting
  that spread so the check cannot decay into a tautology.

## md-cli [0.16.0] — 2026-09-18

### Changed

- **`md descriptor` emits xpubs whose depth and child number match their key
  origin** (md-codec 0.44.0, above). The `--help` warning narrows from "EVERY
  EMITTED XPUB SERIALISES AT DEPTH 0" to "EMITTED XPUBS CARRY A ZERO PARENT
  FINGERPRINT", which is the part that is still true. The committed conformance
  corpus under `crates/md-codec/tests/vectors/` is regenerated accordingly.

## md-cli [0.15.0] — 2026-09-15

### Added

- **`md compose` authors all four miniscript hash kinds** (SPEC_hashlock_kinds
  phase 1). `--path` and `--preset` gain three sibling options beside `sha256=`:
  `hash256=` (64 hex), `ripemd160=` and `hash160=` (40 hex). At most one hash per
  path — two is a refusal, not a precedence rule, because the wrong one composes
  a wallet the operator's plate does not satisfy. Uppercase is rejected, never
  folded, matching `ms hashlock --kind`.

  This closes a gap where `md-codec` could already *decode* and render all four
  — an `md1` carrying a `ripemd160` hashlock read back correctly — while
  `md compose` refused the operand `ms hashlock --kind ripemd160` prints.

### Breaking

- **`--json`: the `hashlock-gated` preset params key `sha256` becomes `kind` +
  `digest`.** The old key was wrong for three of the four kinds, and a consumer
  reading it could not tell which fragment the wallet commits to.
- Refusal text: `preset hashlock-gated needs sha256=<64 hex>` now names all four
  options with their own widths; per-kind width errors read
  `ripemd160 needs 40 hex characters, lowercase`.

### Migration notes

- See MIGRATION.md md-codec v0.42.0 → v0.43.0 + md-cli v0.14.0 → v0.15.0.

### Also in this release (previously unreleased)

### Added

- **Seat auto-partition**: when two or more DIFFERENT mk1 key cards were
  minted sharing one stamped chunk-set id (a mint defect, an attack, or a
  deliberate choice), `md descriptor`/`md address --from-mk1` now attempts
  to untangle them instead of refusing outright — each candidate card's own
  4-byte integrity check must verify it, and the group is auto-separated
  only when that verification cleanly explains every supplied piece as
  exactly the right number of distinct, fully-covering cards (capped at 5
  colliding cards per id, and bounded to a static, pre-computed candidate
  budget so a pathological input refuses rather than hangs). A successful
  separation seats every card and emits one neutral note (asserting none of
  the three possible origins); a genuinely ambiguous separation (more
  verified candidates than cards) hard-refuses rather than guess.
- Collided cards are labelled `<chunk-set-id>#<k>` (1-based, content-ordered)
  everywhere a card is named. `--seat '@i=<chunk-set-id>#<k>'` binds one
  specific collided carrier; the bare `@i=<chunk-set-id>` form now refuses
  by name (listing the labels) when it names more than one collided card.
  See `design/SPEC_seat_auto_partition.md`.
- **`md compose`** (new subcommand, unconditional — not behind `cli-compiler`):
  lowers an ORDERED list of spend paths to a BIP-388 template by FIXED rules
  (`--wrapper tr|wsh|sh-wsh|sh`, repeatable `--path <k>of<n>[,older=N|older=Nu|after=H|after=Tt][,sha256=HEX][,unsorted]`
  or `--path keyless,sha256=HEX[,...]`). The opposite contract to `md compile`:
  no search, no cost model, the same text from every implementation, so the Go
  port can reproduce it byte for byte. Prints the inline-origin template
  `md encode` reads back to the same card; `--json` adds the origin-less
  template, the slot map, the taproot internal-key path and the EXPERIMENTAL
  list. Key-less paths and unsorted-where-sorted-was-legal require
  `--experimental`. See `design/SPEC_wallet_policy_composer.md` §4, §5, §10.
- `md compose --preset`: an unknown `<param>=` token is named before the
  `<k>of<n>` count is checked, so a stray `=x` after a well-formed `2of3` no
  longer reports "got 0"; and `--path`'s `older=<n>u` / `after=<t>t` spellings
  refuse by naming what the suffix means and the `--path` remedy (S0b
  whole-diff review M-2, M-3). `md compose` gains its README row.
- `md compose --preset <name>[,<k>of<n>]*[,<param>=<value>]*` (F-453): the six
  `md_codec::compose::presets` archetypes (`plain-multisig`,
  `simple-timelocked-inheritance`, `kofn-recovery`, `tiered-recovery`,
  `hashlock-gated`, `decaying-multisig`) as one-tap presets, mutually
  exclusive with `--path` (a clap `ArgGroup`; exactly one of the two is
  required). `--json` gains a `preset` field naming the resolved preset and
  its parameters (`null` for a `--path`-built policy). No new lowering
  behaviour: every preset is a thin call into the already-shipped
  constructors. See `design/SPEC_wallet_policy_composer.md` §4d.

### Changed

- **`md encode` now runs miniscript's sanity gate under EVERY wrapper, not only
  `tr`.** A spend path that requires no signature (e.g. a bare `sha256`
  hashlock leg under `wsh`) previously encoded with exit 0 and no warning,
  keyed or unkeyed, while the same shape under `tr` was refused — because
  `Descriptor::from_str` applies that gate for `tr` alone. It is now refused
  for `wsh`, `sh(wsh)` and `sh` too, and `--experimental` relaxes exactly the
  signature rule (malleability, resource limits, repeated keys and timelock
  mixing still apply) with the existing warning. The gate is applied on MINTING
  verbs only, so reading verbs (`md verify`, `md inspect`, `md decode`,
  `md address <chunks>`) keep reading already-engraved plates of newly-refused
  shapes. Closes descriptor-mnemonic follow-up
  `md-encode-keyless-template-sigless-path-not-gated`.
  **Blast radius, stated plainly:** the same gate runs for every verb that
  parses an operator-supplied TEMPLATE under the minting disposition —
  `md descriptor --template`, `md address --template` and `md vectors` — so a
  signature-free template that `md compose --experimental` prints is refused by
  `md descriptor --template`/`md address --template`, which have NO
  `--experimental` opt-out yet (follow-up
  `md-descriptor-address-template-lack-experimental`; the card-input routes
  `md descriptor <chunks>` / `md address <chunks>` are unaffected, so the
  encoded card still derives). And because `wsh`/`sh` never ran the sanity gate
  before, two more classes become refusals at mint for the first time:
  MALLEABLE scripts (e.g. `wsh(or_d(j:pk(@0/<0;1>/*),pk(@1/<0;1>/*)))`; 30 of
  7,980 generated shapes) and MIXED heightlock/timelock (`after(100)` with
  `after(500000000)` in one script). No flag relaxes those two — both describe
  defective wallets, and `tr` has refused them all along. The refusal for a
  signature-free path now names `--experimental` and what it means.

## md-codec [0.43.0] — 2026-09-15

### Added

- **`HashKind`** (`Sha256`, `Hash256`, `Ripemd160`, `Hash160`) with
  `digest_len()`, `tag()` and `token()`. Deliberately **not** the 30-value wire
  `Tag` set — a hashlock field typed as `Tag` can hold `Wpkh`; `tag()` is the
  total function into it. `digest_len()` is **the only place a digest length is
  written**, which is what makes the parser, the validator and the formatter
  agree by construction rather than by review.
- **`HashLock`** — `new(kind, [u8; 32])`, `kind()`, `digest()`. The digest is a
  fixed array for the alloc gate, so a 20-byte kind carries twelve bytes of zero
  padding; `digest()` returns exactly `kind.digest_len()` bytes and is the only
  correct way to read it.
- One `hashlock-gated` vector per kind, with digests of the **same preimage** as
  `ms-codec`'s KAT row, so the two corpora agree across repos.

### Breaking

- **`SpendPath.hash` is `Option<HashLock>`**, was `Option<[u8; 32]>`.
- **`presets::hashlock_gated`'s second parameter is a `HashLock`.**

### What did not change

- **No wire-format change.** Tags `0x1D`–`0x20` were already allocated and
  already decoded; a v0.42-encoded payload decodes byte-identically, and every
  existing `sha256` corpus file is unchanged.

### Migration notes

- See MIGRATION.md md-codec v0.42.0 → v0.43.0 + md-cli v0.14.0 → v0.15.0.

### Also in this release (previously unreleased)

### Added

- **`md_codec::compose`** (new module, unconditional): the normative,
  search-free lowering from an ordered spend-path list to a BIP-388 wallet
  policy — structural refusals (§4e), the BIP-68/65/379 lock bands (§4c), the
  `or_d`/`or_i` wsh chain, the taproot right spine with internal-key extraction
  and NUMS, first-appearance slot numbering (so
  `canonicalize_placeholder_indices` is the identity on its output), the §4f
  default origins `m/48'/0'/account'/T'` with the pairwise-distinguishability
  invariant, and `compose::presets` — plain k-of-n plus the five toolkit
  archetypes as path lists. Errors are a separate `ComposeError`, never
  `md_codec::Error`, which stays a pure wire/decode taxonomy.
- **28 tagged compose vectors** covering the spec's §12 item 1 tag table, 26 of
  them in `test_vectors::MANIFEST` (22 `keyed_compose_*`, which `md vectors`
  exports as `.conformance.json` records for the Go port to check itself
  against; the two key-less-wsh entries stay out of `MANIFEST` because the
  exporter parses under the minting disposition, which now refuses a
  signature-free path). Every family member and every preset also passes the
  §5b cross-check: convert, `sanity_check`, derive an address, and lift to the
  same semantic policy as rust-miniscript's COMPILER over the same conditions.
- Six more compose vectors, `keyed_compose_preset_<name>`, one per archetype
  (F-453) -- the family and the MANIFEST grow to 34 tagged / 32 in MANIFEST,
  all keyed, all within the four journey xpubs, each carrying a new singular
  `preset:<name>` tag.

### Changed

- Dev-dependency on `miniscript`'s `compiler` feature (test-only; the crate is
  already a workspace dependency, so `Cargo.lock` is unchanged).

## md-cli [0.14.0] — 2026-08-31

**SemVer-minor — the wallet-form converter + the post-converter mini-cycle. Consumes md-codec 0.42.0 (unchanged this release; the next md-codec publish is a separately gated decision, F-424).**

A wallet expressed in one form can now be moved to another. The three forms md
already understood — a **concrete descriptor**, a **BIP-388 template plus keys**,
and the **backup cards** (a keyless `md1` policy card with one `mk1` key card per
slot, or a single keyed `md1` card) — were each a dead end: what went in one way
came out the same way. The gaps, and which piece closes each, are the "in \ out"
matrix in [`design/BRAINSTORM_wallet_form_converter.md`](design/BRAINSTORM_wallet_form_converter.md)
and its three siblings; the spec is `design/SPEC_wallet_form_converter.md`.

This release also folds in the post-converter mini-cycle below (the N1
key-reuse/placeholder-repetition admission taxonomy, `--emit md1`,
`--verify-against`, N3/R9, and `decompose`'s BIP-388 `/**`/`-` support), plus
the smaller fixes landed between the two cycles (the `--path`-supersession
origin advisory, `/**` on `encode`, the unseatable-keyless-template advisory,
the consensus-masked `older()` authoring gate, and automatic chunking on
overflow) — all of it shipped together since `md-cli` 0.13.0.

### Added

- **`md descriptor` and `md address` seat mk1 key cards onto a keyless policy
  card** — `--from-mk1 <STRING>` (repeatable), `--from-mk1-file <FILE>`, and
  `--seat '@i=<chunk-set-id>'`.

  ```sh
  md descriptor <keyless md1 phrases…> --from-mk1 <mk1…>   # the concrete descriptor
  md address    <keyless md1 phrases…> --from-mk1 <mk1…>   # its addresses
  ```

  A keyless card names its slots by ORIGIN, not by order, so restoring one means
  deciding which card belongs in which slot — and a wrong seat reconstructs a
  DIFFERENT WALLET rather than failing. The engine therefore refuses wherever it
  cannot decide: it enumerates every perfect matching of cards to slots (bounded
  at 720 total, with early termination), composes each candidate, and seats only
  when every candidate is the same wallet. When two candidates differ it names
  the cards, the slots and both remedies rather than picking one. `--seat` lets
  the operator resolve an ambiguity by hand; it can only choose among seatings
  the engine already permits — it never places a card the engine would not,
  never silences a stub warning and never fills a missing-card gap.

  Completeness is total: a slot with no card, or a card that fits no slot, is a
  refusal naming the slot's declared origin or the card's chunk-set id. Stub
  bindings are reported at three tiers (wallet-confirmed, shape-confirmed,
  unconfirmed-with-warning) on stderr; stdout stays the machine contract.

- **`md decompose <DESCRIPTOR>` — a concrete descriptor becomes an entrance.**

  ```sh
  md decompose "wsh(sortedmulti(2,[73c5da0a/48'/0'/0'/2']xpub…/<0;1>/*,…))" --emit commands
  ```

  `--emit` selects `template`, `keys`, `fingerprints`, `descriptor`, `commands`
  or `all` (default); `--in FILE` reads the descriptor from a file. The key lines
  are BIP-380 origin-notated records `mk encode --keys` accepts, emitted **as
  parsed** — true depth, child number and origin, never a re-serialised depth-0
  form, which mk's depth-consistency check refuses. `--emit commands` prints both
  mint routes (keyed card; keyless policy card + mk1 cards) as runnable command
  lines.

- **`--key` accepts the origin-notated BIP-380 form on `descriptor` and
  `address`**: `--key "@0=[73c5da0a/48'/0'/0'/2']xpub…"`, alongside the bare
  `--key '@0=xpub…'`.

  Precedence is **per datum**, never whole-record. A path comes from the slot's
  inline template origin if it has one, else the shared `--path`; a fingerprint
  comes from `--fingerprint` or from an origin-notated `--key`.

  Where two sources state the same datum for the same slot they must AGREE or the
  command refuses. A disagreeing fingerprint is never silently overridden, and
  neither is a `--key` bracket path: the bracket is checked against whichever
  source WINS for that slot — the inline template origin, else the shared
  `--path` — and a bracket path for a slot where NEITHER speaks refuses too,
  rather than composing an origin md knows is incomplete. The one pair that is a
  declared PRECEDENCE rather than an agreement is `--path` against an inline
  template origin: the inline origin wins, per slot, and `--path` fills only the
  slots that declared none.

  An inline `48h/…` origin whose spelling md cannot take now points at the `'`
  requirement instead of the old misdirecting message.

- **The template-row flags refuse rather than being ignored.** `--key`,
  `--fingerprint` and `--path` belong to `--template`, and supplying them
  alongside md1 phrases, `--from-mk1`, `--from-mk1-file` or `--seat` now names the
  conflict. They were previously accepted and silently discarded on a successful
  composition, on both `md descriptor` and `md address`.

- **`md encode` sends a concrete descriptor to `md decompose`.** Handed a real
  descriptor, `md encode` still refuses — it takes a template — but the refusal
  now names this binary's own converter instead of `me sysw pack` in a sibling
  repo, which was the right answer only until `md decompose` shipped. A
  BlueWallet `Key: value` export still goes to `me`: `decompose` takes a
  descriptor, not an export file.

### Refused, deliberately — BIP-388 key reuse

BIP 388 requires that "the public keys obtained by deserializing elements of the
key information vector must be pairwise distinct", and that two key expressions
on one placeholder have disjoint multipath sets.

**One extended key filling two DISTINCT slots at the same use-site** — the
reachable case — is refused in both converter directions, at four points:

- a policy using the same placeholder at more than one position, before any card
  is read;
- two fingerprint-BEARING slots declaring the IDENTICAL origin — one master at
  one path yields exactly one key, so the only possible fill binds that one xpub
  to both slots — refused at the door;
- the same extended key offered for two slots, or found at two positions of a
  descriptor being decomposed;
- the same extended key given to two slots of a `--template`, on both
  `md descriptor` and `md address`. That entrance was the one this cycle left
  open and closed on review: `sortedmulti(2,X,X,Y)` composed at exit 0 with no
  warning — a 2-of-3 that X alone can spend — and `md decompose` refused the
  exact string `md descriptor` had just printed.

One key at two DISJOINT use-sites (`<0;1>` beside `<2;3>`) is **not** reuse of
the WALLET: it derives a different child at every index, and BIP 388 permits it
— on a SINGLE placeholder. **Corrected by the post-converter mini-cycle
below:** the two-placeholder SPELLING of that same wallet neither composes nor
encodes as of that cycle, because writing the key at two placeholders repeats
it in BIP 388's key information vector — which the pairwise-distinctness rule
forbids — and md1 cannot write the one-placeholder spelling BIP 388 permits
either (F-417: one path per key slot).

The **other** shape — one PLACEHOLDER at two positions — was, before that same
mini-cycle, where md's template surface inverted BIP 388: `md descriptor`
refused the BIP-LEGAL disjoint form (`@0/<0;1>/*` beside `@0/<2;3>/*`) while
composing the BIP-FORBIDDEN same-path form (`@0/<0;1>/*` beside
`@0/<0;1>/*`). The mini-cycle's N1 admission taxonomy (below) closes both
directions at once and closes `design/FOLLOWUPS.md`'s
`md-repeated-placeholder-inverts-bip388`.

The refusals say **"forbidden by BIP 388"** and **"UNSUPPORTED"**, never
"invalid": the script would be well-formed, and it is the POLICY this tool
declines to reconstruct. Fingerprint-FREE declarations sharing one path are a
DIFFERENT case and seat normally — that is the privacy-preserving
different-masters family, and it is pinned by rows on both sides of the boundary.

### origin advisory names a `--path` supersession

### Changed

- **The origin-misreading note appends one trailing line when `--path` is present** (F-412 ruling): the note's predicate still reads the template's own text — `--path` neither suppresses a note the spelling earns nor triggers one the template did not write — but a fired note now ends by stating that the minted card carries the override, not the cited spelling. stderr only; stdout, exit codes and both tier predicates are unchanged.

### BIP-388 `/**` accepted on encode

### Added

- **`md encode` accepts `@i/**` as BIP-388 sugar for `@i/<0;1>/*`** — byte-identical to the desugared spelling, where it previously exited non-zero — while `md decode` renders the canonical `<0;1>/*`, so the round trip is not spelling-preserving.

### advisory for an unseatable keyless template

### Added

- **`md encode` warns when a keyless template's slots cannot be told apart.**

  A keyless template names its slots by origin, and restoring it means seating
  one mk1 key card per slot. SeedHammer II matches a card to a slot on the
  slot's declared **origin**, plus its **fingerprint only when the template
  declares one** (`gui/key_card_seating.go`), refusing every state it cannot
  decide. So two slots sharing a declaration make the template unseatable: a
  card matches both, the device refuses, and the operator finds out on
  attempting a restore — after the plate is cut.

  Not exotic. `48'/0'/0'/2'` is *the* standard multisig account path, so
  cosigners collide by default:

  | template | slots | distinct origins | fingerprints |
  | --- | --- | --- | --- |
  | hashlock vault | 6 | 1 | 0 |
  | pathological (tr and wsh) | 11 | 4 | 0 |

  The advisory names the colliding slots, their path, and the remedy:

  ```
  warning: this keyless template's slots cannot be told apart — @0, @4, @8 all
  declare m/48'/0'/0'/2'; @1, @5, @9 all declare m/48'/0'/1'/2'; … Pass one
  --fingerprint @N=HEX per slot to make them distinguishable; it costs about
  one extra md1 chunk and changes no path, no key and no policy.
  ```

  **Ambiguity is not equality of declarations.** Slots collide iff one card can
  match both — same path, and *not* both declaring a distinct fingerprint. A
  slot with no declared fingerprint is therefore ambiguous with every slot at
  its path whatever they declare, so declaring fingerprints on only *some* of a
  colliding group does not help. Grouping by `(fingerprint, path)` gets this
  wrong and reports nothing; there is a test for exactly that case.

  Warn-only: a bare template is legal and an operator may record slot order out
  of band. stderr, exit stays 0, card still emitted — matching the pathless and
  legacy-P2SH advisories, and firing on the `--json` branch too.

  Keyed cards are exempt: they carry their own keys, so nothing is seated onto
  them.

### authoring gate for consensus-masked `older()`

### Fixed

- **`md encode` refuses an `older()` value BIP-68 will not enforce.**

  BIP-68 reads bit 31 (disable), bit 22 (units) and bits **0-15** of a relative
  locktime and discards everything else. So a descriptor can say one thing and
  the chain enforce another, with nothing in the pipeline objecting:

  | written | enforced |
  | --- | --- |
  | `older(65535)` | 65535 blocks |
  | `older(65536)` | **0 — no lock at all** |
  | `older(210000)` | 13392 blocks |
  | `older(420000)` | 26784 blocks |

  Found while designing a wallet whose tiers were specified as 210,000 and
  420,000 blocks. Written as relative locks they would have been enforced at
  13,392 and 26,784 — roughly three and six months instead of four and eight
  years — on plates asserting otherwise. A relative lock cannot express those
  delays at all (65535 blocks, or 65535 x 512s ~ 388 days), so the fix is
  always an absolute `after(height)`.

### Unchanged, deliberately

- **md-codec stays lenient.** rust-miniscript 13.0.0 accepts these values and
  `proptest_to_miniscript::self_test_older_0x10000_miniscript_leniency` pins
  that on purpose: a codec must round-trip whatever the descriptor layer
  accepts, and refusing in `encode_payload` breaks the round-trip property
  rather than protecting anyone. The first attempt at this fix DID gate the
  codec and turned 10 proptests red, which is exactly the signal those tests
  exist to give.

  The gate belongs on the AUTHORING surface, and that split is not new here —
  `mnemonic-toolkit` specified it in `SPEC_older_timelock_mask_gate.md` (a
  blocking gate when authoring) and `SPEC_older_timelock_advisory.md` (a
  non-blocking advisory on intake, scoped "toolkit-only, no md-codec changes").
  This is the same gate on md's authoring surface.

- **The Go port needs no equivalent.** `md/encode_singlesig.go` and
  `md/encode_multisig.go` build single-sig and sortedmulti policies and emit no
  timelock at all, so the fork has no authoring surface that can produce a
  masked `older()`. Its decoder handles `tagOlder` and stays lenient, matching
  Rust.

- `md_codec::validate::validate_relative_timelocks` is public and called by
  `md encode` only — an opt-in helper, not codec behaviour.

### Changed — `md encode` chunks automatically on overflow (F-136)

A payload over the codex32 regular code's 80-data-symbol cap used to be a HARD
ERROR directing the operator to retry with `--force-chunked`:

```
md: codec error: payload is 246 data symbols; the codex32 regular code caps
    single strings at 80 (use chunked encoding / --force-chunked)
```

Every keyed wallet policy is over that cap — a 2-of-2 measures 246 data
symbols — so the first encounter with a real multisig read as "this policy is
unsupported", and every operator journey in the constellation carried the flag
as a workaround.

**Two places already documented the behaviour as automatic**, and both are now
true rather than aspirational: `--force-chunked`'s own help ("Force chunked
encoding even for SHORT policies", which implies long ones need no flag) and
`--force-long-code`'s ("md1 is regular-code-only (payloads over 400 bits are
chunked)"). The documentation was right about the intent; the encoder was what
disagreed.

- **No wire change.** Auto-chunked output is byte-identical to what
  `--force-chunked` produced for the same input — pinned by a test. What
  changed is which inputs are ACCEPTED, never which bytes come out.
- **`--force-chunked` keeps its documented meaning**: chunk even when a single
  string would fit. Short policies still emit one string by default.
- **The fallback matches ONLY `Error::PayloadTooLongForSingleString`.** Any
  other encode failure still propagates — silently chunking around an unrelated
  fault would turn a diagnosable error into a surprising output shape.
- **The codec's fail-closed guarantee is untouched.** `wrap_payload` still
  refuses to emit an over-length single string; md-codec's 464 tests are
  unaffected. Only the CLI's response to that refusal changed.

The pre-existing `md_encode_default_rejects_oversize` test pinned the ERROR,
which was the mechanism rather than the guarantee. Restated as
`md_encode_never_emits_an_oversize_single_string`: an over-cap policy emits a
chunk SET, every chunk fits the regular-code envelope, and the set decodes back.
That holds across this change and still catches a regression that emitted one
long string — which is what cycle-4 H6 was actually protecting.

Noted for the record: the Go port (`seedhammer` `md/encode_singlesig.go`,
`encode_multisig.go`) has always routed through `split` unconditionally and
never had a single-string-or-error mode, so it never carried this defect. That
is the second time in one cycle the strictly-downstream port was already right
where the primary was not.

### the post-converter mini-cycle: N1 admission, `--emit md1`, `--verify-against`, N3/R9, decompose BIP-388 `/**`/`-`

Follow-on to the wallet-form converter above (`design/SPEC_mdcli_mini.md`,
`design/IMPLEMENTATION_PLAN_mdcli_mini.md`), closing several FOLLOWUPS the
converter cycle filed against itself.

### Added — the N1 key-reuse/placeholder-repetition admission taxonomy

- **`md encode`, `md descriptor --template`, `md address --template` and both
  card-input entrances now refuse every BIP-388-relevant shape a template or
  card can carry** — not just the one shape the converter cycle closed on
  review (see above). One classifier (`crate::parse::reuse`), invoked
  identically from the template path and the card path, so one wallet draws
  one message however it arrived:

  - **R-N1a** — one placeholder repeated at IDENTICAL use sites (BIP 388's own
    invalid example, `sh(multi(1,@0/**,@0/**))` — "Repeated keys with the
    same path expression").
  - **R-N1b** — one placeholder at use sites whose multipath sets OVERLAP.
  - **R-N1c** — one placeholder at use sites with DISJOINT multipath sets. The
    one refusal in the taxonomy that is not about a defect: BIP 388 permits
    this wallet outright, and md1 cannot express it (F-417, one path per key
    slot) — the message says so and hands a runnable escape, `me sysw pack
    --as descriptor --in <your export file>`.
  - Two md-only axes that cite no BIP rule at all: a placeholder repeated with
    a different inline ORIGIN, or a different wildcard HARDENING — both are
    md1's own representability limits, not BIP violations.
  - **R-N1d** — one key at two DIFFERENT placeholders whose use sites differ.
    The SAME-use-site case (one key filling two cosigner slots identically)
    keeps its own pre-existing wording and position; this is the disjoint
    delta only.

  Every message in the taxonomy obeys one rule: **never call the operator's
  wallet "invalid."** A repeated-key descriptor is legal script; what md
  declines to do is mint or compose that SHAPE, and the messages say
  "forbidden by BIP 388" / "UNSUPPORTED" instead.

### Added — the read side keeps reading (Acceptance 5)

- **`md decode`, `md inspect`, `md bytecode` and `md verify` still complete at
  exit 0** on a card carrying a shape this cycle newly refuses at mint time,
  with the SAME diagnostic on stderr as a WARNING instead of a refusal — so a
  plate engraved before this cycle stays inspectable and verifiable. The N1
  classifier is never added to `encode_payload`'s validator set for exactly
  this reason: that entry point is shared with the reading verbs.

### Added — `md descriptor --emit md1`: a keyed card from a seating result

  ```sh
  md descriptor <keyless md1 policy…> --from-mk1 <mk1 key cards…> --emit md1
  ```

  Mints the SEATED wallet as a keyed md1 card, byte-identical to what `md
  encode` would mint from the same template, keys and per-slot
  origins/fingerprints — closing the S → keyed-card matrix cell the converter
  cycle left blocked (`md encode --key`'s depth-3/4 admission rule cannot take
  the depth-0 keys a seating result carries; this route does not use that
  bridge). Admissible only with `--from-mk1`/`--from-mk1-file`; a `--template`
  or an already-keyed card on the positional refuses naming the right command.

  **`--out`, `--group-size` and `--separator` now give this the SAME
  transcribe-ready output contract as `md encode`**
  (`emit-md1-has-no-transcribe-ready-form`, filed from
  REVIEW-mdcli-mini-whole-diff-r1 M2). Previously `--emit md1` printed only the
  bare unbroken card(s) on stdout, with no `--out`, no `--group-size`, no
  `--separator`, and NO engraving card on stderr at all — the one form `md
  encode` cannot mint had no way to get the grouped form a human actually
  transcribes onto a plate. All three flags now mirror `md encode`'s byte for
  byte, single-sourced through the SAME `mint_md1_cards`/`emit_engraving_card`
  functions (no second renderer): `--out FILE` writes the artifact there
  instead of stdout (created 0600, F-244); `--group-size`/`--separator`
  control the grouped card, `group size:` and `separator:` lines `md encode`
  already writes to stderr. All three are `requires = "emit"` — refused,
  never silently discarded, without `--emit md1` (the I4 defect class this
  cycle keeps naming on this verb).

### Added — `md descriptor --verify-against <md1|FILE>`

  Cross-form comparison the converter cycle's own two-command substitute got
  wrong (an md1 string, or a FILE holding one or more, checked against the
  composed descriptor for SPEND-EQUALITY, origin metadata excluded).
  Admissible on every composing input mode — the keyed-card positional and
  `--from-mk1` seating alike.

  - exit **0** — spend-equal.
  - exit **5** — NOT spend-equal (`md repair`'s reserved-5 precedent for a
    non-error, non-default answer), naming which half differs: the KEY
    VALUES, the USE-SITE PATHS, or the tree STRUCTURE.
  - exit **1**/**2** — a decode/argument error, never a verdict, so a
    mistyped `--verify-against` argument can never read as "not equal."

### Added — the `--key` bracket path as a last-resort PATH SOURCE (N3)

- **A slot with NO inline template origin and NO `--path` now takes its
  origin from an origin-notated `--key '@i=[fp/path]xpub'` bracket**, where
  before it refused. Precedence is unchanged and now three-deep: inline
  template origin, then the shared `--path`, then the bracket — each source
  is consulted only where the ones ahead of it are silent for that slot, so a
  bracket disagreeing with a WINNING `--path` still refuses rather than
  silently overriding it.

### Added — `--from-mk1` arity guards, on both `descriptor` and `address`

- **`--from-mk1` takes `num_args = 1..`**, so a natural multi-card paste no
  longer has to repeat the flag per card. Widening it opened two gaps this
  cycle closes with named refusals, checked before either verb decides what
  to build: an mk1-prefixed string that spilled onto the md1 positional (the
  greedy flag swallowed a trailing policy string meant for it), and an md1
  string that spilled INTO `--from-mk1`'s own values; plus `--from-mk1` with
  values but no policy card and no `--template` at all — the group-relaxation's
  own gap, which used to fall through to a bare "chunk set is empty" error
  naming neither the flag nor the missing card.

### Added — `md decompose` reads BIP-388 `/**` and stdin `-`

- **`md decompose` accepts a concrete descriptor spelled with the `/**`
  double-wildcard shorthand**, desugaring only the two BIP-388 forms
  (`.../**` and `.../0/**`) to their explicit `/<0;1>/*` equivalents before
  parsing; every other `/**`-adjacent spelling reaches rust-miniscript
  unchanged. `/**` and `/<0;1>/*` decompose to the identical template.
- **`md decompose -` reads its descriptor from stdin**, matching every other
  reading verb (`decode`, `inspect`, `bytecode`, `verify`), which already
  took `-`; `decompose` had not.

### Fixed

- **`md descriptor`/`md address` refuse one key filling two slots** built
  from a `--template`, closing the gap `REVIEW-converter-whole-diff-r1` C1
  found: `sortedmulti(2,X,X,Y)` composed at exit 0 with no warning through
  this route, though `md encode` had refused the same wallet since F-218.

## md-codec [0.42.0] — 2026-07-11

**SemVer-minor — pathless/dead-card partial-decode. Additive API; no wire-format change; every prior card decodes byte-identically.**

- New partial-allowing decode: `DecodeOpts { allow_unresolved_origin }` (`#[non_exhaustive]`, `Default` = strict, `DecodeOpts::partial()`) threaded through `decode_payload_with_opts`, `decode_md1_string_with_opts`, `reassemble_with_opts`. With `allow_unresolved_origin: true`, a `canonical_origin == None` shape with an empty origin decodes (returns the `Descriptor`) instead of rejecting `MissingExplicitOrigin` — relaxing ONLY that gate; per-chunk BCH, chunk-header consistency, index-gap, and the cross-chunk content-id (`ChunkSetIdMismatch`) check all stay enforced. The existing strict entry points (`decode_payload` / `decode_md1_string` / `reassemble`) are unchanged (default strict).
- `Descriptor::unresolved_origin_indices() -> Vec<u8>` — the `@N` indices with an empty, non-canonical origin (built on `validate_explicit_origin_required` semantics).
- New `Error::EmptyOriginOverride { idx }` — a present-but-empty `OriginPathOverrides[idx]` entry is now rejected consistently by both the decode gate (unconditionally, incl. under partial mode) and `expand_per_at_n` (closes a latent decode/expand divergence where an empty override silently resolved to no origin).
- New public `validate_no_empty_origin_overrides` (symmetric with `validate_explicit_origin_required`).

## md-cli [0.13.0] — 2026-07-11

**SemVer-minor — pathless/dead-card partial-decode surface. Consumes md-codec 0.42.0.**

- `md decode` / `md inspect` PARTIAL-DECODE a `canonical_origin == None` dead card (empty origin): render the template + `origin: «unspecified — supply on restore»` (text) / an additive `partial: { reason, unresolved_indices }` (`--json`), exit **4** (VERIFY-ME). `md inspect` omits the origin-derived outputs (`wallet-policy-id`, `wallet-policy-id-fingerprint`, `wallet_policy_id`) on partial. Successful (canonical) decodes are byte-identical, exit 0.
- `md encode` prints a loud stderr advisory when the encoded descriptor is not fully origin-resolvable (`!unresolved_origin_indices().is_empty()` on the final `--path`-applied descriptor), nudging an explicit origin for a fully-decodable backup. Card bytes unchanged, exit 0.
- Origin-resolving operations stay fail-closed: `md verify`, `md address`, `md bytecode`, `md repair` (and `inspect`'s policy-id) reject/refuse an unresolved origin as before.
- md1 BIP: the "pathless/non-canonical backup handling is under separate design" placeholder replaced with the partial-decode contract (render + VERIFY-ME exit 4; origin-resolving ops fail-closed / must not report a verified result).

## md-codec [0.41.0] — 2026-07-10

**SemVer-minor — BIP-alignment cycle: decode-behavior changes + new error variant. No wire-format change.**

- `sh(wpkh(@N))` now resolves to the canonical BIP49 origin `m/49'/0'/0'`, so an elided-origin `sh(wpkh)` card round-trips (previously `md encode` minted a card `md decode` rejected).
- Non-zero trailing payload padding is now rejected with the new `Error::MalformedPayloadPadding` variant (appended at the end of the insertion-ordered enum).
- `decode_md1_string` auto-dispatches a chunked single string (was `WireVersionMismatch { got: 9 }`).
- Comment/message corrections: `bch.rs` POLYMOD_INIT narrative (`0x23181b3` IS BIP-93's `ms32_polymod` init); `TooManyErrors` states the `t=4` correction capacity.
- md1 BIP (`bip/bip-mnemonic-descriptor.mediawiki`) aligned to the shipped byte-aligned chunking + elided-origin + scope + downgrades; 5 new corpus vectors (`sh_wpkh`, `tr_with_leaf`, `nums_taproot`, `wsh_sortedmulti_2chunk`, `single_string_boundary`) via a new `Vector.path` field. Existing vectors byte-identical.

## md-cli [0.12.0] — 2026-07-10

**SemVer-minor — BIP-alignment cycle CLI surface. Consumes md-codec 0.41.0.**

- `--force-long-code` is now a hard error (exit 2) instead of a silent no-op — the long BCH code was removed in v0.12.0.
- New warn-only stderr advisory for legacy P2SH multisig (`sh(multi)` / `sh(sortedmulti)`); stdout unchanged.

## md-cli [0.11.3] — 2026-06-28

**SemVer-PATCH — internal refactor, output byte-identical to 0.11.2.** `md-cli` no
longer owns the descriptor→`@N`-template renderer: `format::text::descriptor_to_template`
is now a thin delegate to `md_codec::descriptor_to_template` (the renderer was lifted
into md-codec 0.40.0 as the single source of truth), and the ~250-line local
`render_node` cluster was deleted. `md decode` / `md inspect` / `gui-schema` output is
**byte-identical** to 0.11.2 (proven by the unchanged round-trip goldens). Bumps the
md-codec dep to `=0.40.0`.

### Changed

- `format::text::descriptor_to_template` delegates to `md_codec::descriptor_to_template`;
  the ten local render fns removed. New `CliError::Render(md_codec::RenderError)` variant
  maps the codec render error. No CLI flag / subcommand / `--json` / output change.

## md-codec [0.40.0] — 2026-06-28

**SemVer-MINOR — purely additive public API.** Adds the canonical descriptor→template
renderer so downstream consumers (the `mnemonic` toolkit's `inspect` command, and `md-cli`)
share one source of truth instead of each carrying a copy. Wire format, corpus, and all
existing APIs are byte-identical to 0.39.1.

### Added

- `pub fn descriptor_to_template(&Descriptor) -> Result<String, RenderError>` (new
  `md_codec::render` module) — renders a decoded `Descriptor` to its keyless BIP-388
  `@N`-placeholder wallet-policy template (the same text `md decode` emits). Pure AST
  string-walking, no miniscript/`derive` dependency — available with or without the
  `derive` feature (the shared NUMS H-point const moved to a new internal `nums` module).
- `pub enum RenderError` — a dedicated render-error type, kept separate from the
  wire/decode `md_codec::Error` taxonomy. New `tests/render_template_snapshot.rs` freezes
  the output byte-identical to md-cli 0.11.2 across a 14-card corpus.

## md-codec [0.39.1] — 2026-06-26

**SemVer-PATCH — purely additive.** Adds two `pub fn`s on `Descriptor` for downstream
consumers (the `mnemonic-toolkit` Word-Card BIP-39-word re-encoding): wire format and all
existing APIs are byte-identical to 0.39.0.

### Added

- `Descriptor::canonical_payload_bytes(&self) -> Result<(Vec<u8>, usize), Error>` — the
  deterministic packed payload, returning the exact `total_bits` (the payload is
  bit-aligned; the decoder absorbs ≤7 trailing zero pad-bits, so the bit count is
  load-bearing for a faithful round-trip), and the inverse
  `Descriptor::from_canonical_payload_bytes(&[u8], usize) -> Result<Descriptor, Error>`.
  Thin facades over the existing `encode_payload` / `decode_payload`; no visibility
  widening, no behavior change. New KATs in `tests/canonical_payload.rs`.

## md-cli [0.11.2] — 2026-06-23

**SemVer-PATCH — musl static-binary release asset + musl build/test CI leg. Ships the first fully-static, dependency-free `md` Linux binaries (`x86_64-unknown-linux-musl` + `aarch64-unknown-linux-musl`) as GitHub-release tarballs on the `descriptor-mnemonic-md-cli-v*` tag, each with a per-arch `SHA256SUMS.<arch>` for offline / air-gapped verification. Also adds a musl compile/test CI leg to `ci.yml` (a separate `musl-check` job, scoped `-p md-cli` so it is fork-free — it does NOT need the patched-miniscript fork the `--workspace` test job clones). `md-codec` UNTOUCHED. No crate source / API / `--json` / CLI-flag / subcommand change. NOT published to crates.io (binary-asset-only PATCH; the tag ships the binary). The shipped guarantee is *static + checksummed*, not bit-for-bit reproducible.**

### Added

- **musl static-binary release-asset job** (`.github/workflows/man-pages.yml`, new `musl-binaries` job). On each `descriptor-mnemonic-md-cli-v*` tag it builds `md` for `x86_64-unknown-linux-musl` (natively with `musl-tools` + `CC_x86_64_unknown_linux_musl=musl-gcc`) and `aarch64-unknown-linux-musl` (via `cross`), tarballs each as `md-<version>-<arch>-linux-musl.tar.gz`, emits a per-arch `SHA256SUMS.<arch>`, and attaches them to the same release via `gh release upload --clobber` (alongside `md-man.tar.gz`). Scoped `-p md-cli --bin md` (fork-free, the same scope `man-pages.yml` already builds). `crt-static` left at its musl default (ON); `-Ctarget-feature=-crt-static` never set (per `rust#135244`). Toolchain pinned `@1.85.0`. The only C dep is the vendored libsecp256k1 in `secp256k1-sys`.
- **musl compile/test CI leg** (`.github/workflows/ci.yml`, new `musl-check` job). Scoped `cargo test -p md-cli --target x86_64-unknown-linux-musl` (native, `musl-tools` + `CC_*=musl-gcc`) + `cross build` for aarch64-musl (build-only). `-p md-cli`-scoped so it is fork-free — it does NOT clone the `md-codec-local-stack` miniscript fork the `--workspace` test job needs. Pinned `@1.85.0`.

## md-cli [0.11.1] — 2026-06-23

**SemVer-PATCH — BSD secret-hygiene parity + FreeBSD compile-gate. `set_non_dumpable()` (in `crates/md-cli/src/process_hardening.rs`) was fenced `#[cfg(target_os = "linux")]` and a silent no-op on the BSDs, so a `md` process on FreeBSD/OpenBSD/NetBSD could be ptrace/ktrace-introspected and could drop a core file a secret (passed inline on argv/heap) spills into. A second cfg arm restores parity. No new CLI flag / subcommand / output-shape → no manual-mirror change. Linux behavior unchanged (the new arm is cfg-gated off everywhere but the BSDs). `md-codec` UNTOUCHED. Shipped in lockstep with `mnemonic-toolkit` 0.73.1 / `ms-cli` 0.13.1 / `mk-cli` 0.11.1 (byte-identical executable arm in all four CLI crates).**

### Changed

- **`set_non_dumpable()` gains a BSD parity arm** (`crates/md-cli/src/process_hardening.rs`). Keeps the Linux `prctl(PR_SET_DUMPABLE, 0)` arm; adds a `#[cfg(any(target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]` arm that does (i) on FreeBSD only, `procctl(P_PID, 0, PROC_TRACE_CTL, PROC_TRACE_CTL_DISABLE)` (disables ptrace/ktrace introspection AND core dumping) and (ii) on all three BSDs, `setrlimit(RLIMIT_CORE, {0, 0})` (hard-zeros the core-dump size). Best-effort (return values ignored). macOS/Windows remain a documented no-op. No `libc` version bump (all symbols present in the locked libc). Compile-gated BSD unit tests added (compile-checked but never executed by the chosen CI).
- **FreeBSD compile-gate added to CI** (`.github/workflows/ci.yml`, new `freebsd-compile-gate` job). Runs a WHOLE-CRATE `cargo check --target x86_64-unknown-freebsd -p md-cli` (NOT `--lib` — md-cli is bin-only and its `process_hardening` lives in the bin target; a `--lib` check would be silent false-green). Compile-covers the BSD hardening arm. Tier 2 with Host Tools; bare `rustup target add`, validated locally.

## md-cli [0.11.0] — 2026-06-23

**SemVer-MINOR — new `md gen-man --out <DIR>` subcommand: self-emit roff man pages for the whole `md` CLI tree. Constellation man-pages cycle (SPEC `SPEC_constellation_man_pages`). `md-codec` UNTOUCHED.**

### Added

- `md gen-man --out <DIR>` — writes one `<name>.1` roff man page per (sub)command into `<DIR>` (created if absent) via `clap_mangen::generate_to`, rendered directly from the compiled clap `Command` tree. The pages are **binary-faithful by construction** — clap_mangen reads the same `clap::Command` the binary parses, so a page cannot drift from the actual flag surface (no content-fidelity gate needed). `scripts/install.sh` (in the toolkit repo) invokes `md gen-man` post-install to drop pages into the user manpath (no sudo, no system files). The call is the bare naive form (`generate_to(Cli::command(), …)` with NO pre-`.build()`); a pre-build would poison the output with `*-help*.1` shadow pages, so a negative-canary test (and the release-workflow guard) assert ZERO `*-help*.1` pages are produced.
- New dependency `clap_mangen = "0.3"` (requires clap `^4.0`; md-cli is clap 4.6.1 — no clap bump).
- New `.github/workflows/man-pages.yml`: on each `descriptor-mnemonic-md-cli-v*` tag, builds `md`, runs `md gen-man`, and attaches a `md-man.tar.gz` bundle to the GitHub release (modeled on the toolkit `manual.yml` release-asset step).

### Notes

- `gen-man` is a **visible** subcommand (a public CLI-surface addition → MINOR). The sibling `gui-schema` test (`cmd_gui_schema.rs::gui_schema_lists_all_documented_subcommands`) uses a `names.contains` SUBSET check, so it tolerates the new `gen-man` page with no test edit. The `--out` flag is a plain `PathBuf` (no `ValueEnum`/dropdown), so the GUI schema-mirror entry is trivially minimal.

## md-cli [0.10.0] — 2026-06-23

**SemVer-MINOR — `walk_miniscript_node` gains the final missing `Terminal::RawPkH` arm; widens the accepted input set (a previously-erroring valid descriptor now encodes). `md-codec` UNTOUCHED (wire `Tag::RawPkH`/`Body::Hash160Body` + decode already existed; the render half already shipped in v0.4.3).**

### Added

- `parse::template::walk_miniscript_node` now translates `Terminal::RawPkH(h)` → `Node { tag: Tag::RawPkH, body: Body::Hash160Body(h.to_byte_array()) }`, completing the encode half of the `expr_raw_pkh` round-trip. `wsh(c:expr_raw_pkh(<20-byte-hash>))` (the only parseable shape — bare `expr_raw_pkh(...)` is a non-T and rejected by miniscript) now walks to `Wsh → Check → RawPkH` and `descriptor_to_template` renders it back to the string `wsh(c:expr_raw_pkh(<hex>))`. RawPkH was the LAST missing `Terminal` arm in md-cli's walker (27 already present, now 28 — full encode-side parity). Since this was the final uncovered variant, the walker's `_ =>` catch-all is now unreachable; it is retained behind `#[allow(unreachable_patterns)]` so a future miniscript variant still hits a graceful `TemplateParse` error. No new flag/option/subcommand/output-shape → no manual-mirror, no toolkit cross-tool-differential cascade (pinned at frozen tag v0.7.1). `md-codec` stays `=0.39.0`.

### Scope note

- This closes the **descriptor → walk → Node → render-string** loop (`descriptor_to_template` → `wsh(c:expr_raw_pkh(<hex>))`). It does **NOT** make a full `descriptor → md1 → descriptor` codec round-trip work: md-codec's md1→miniscript DECODE path (`to_miniscript.rs:614`) STILL intentionally refuses `Tag::RawPkH` ("not constructible through miniscript's public API"). A full codec round-trip is out of scope and not claimed. Closes md FOLLOWUP `terminal-rawpkh-walker-arm-missing` and toolkit FOLLOWUP `walker-backport-to-md-cli`.

## md-cli [0.9.2] — 2026-06-21

**SemVer-PATCH — defensive transient-scrub of the synthetic-xpub placeholder scalar (hardening; no behavior change). Constellation secret-keymat sweep FOLLOWUP `md-cli-synthetic-xpub-secretkey-not-zeroized`.**

### Internal

- `parse::template::synthetic_xpub_for` now scrubs its transient secret-scalar bytes after deriving the public key: the `secp256k1::SecretKey` is wiped in place via `non_secure_erase()` and the 32-byte source hash array is zeroed (`fill(0)`). This is a **defensive-uniformity** wrap of a value that is NOT secret material — the scalar is a fully deterministic, domain-separated **PUBLIC placeholder** (no entropy, no user seed), reproducible from source, used only to satisfy miniscript's curve-membership parser. The wrap holds a consistent "no bare `SecretKey` left un-zeroized on the stack" line so any future copy of this pattern into a real-key path is caught. The emitted xpub is byte-identical (golden `synthetic_xpub_goldens_are_stable` pins all three pre/post values). No flag/option/subcommand/output-shape change → no manual-mirror, no `schema_mirror`. `md-codec` UNTOUCHED.

## md-cli [0.9.1] — 2026-06-21

**SemVer-PATCH — re-release pinning `md-codec =0.39.0` (constellation bug-hunt cycle-10 library cluster); no `md-cli` code change.**

### Notes

- Pin bump only: `md-codec = "=0.38.0" → "=0.39.0"`. No `md-cli` source change, no flag/option/subcommand/output-shape change → no manual-mirror.
- `inspect` / `encode` id display reflects the cycle-10 `md-codec` L14/L15 id-VALUE changes (display-only): an elided-origin card's `wallet_policy_id` now equals its explicit-origin form; a non-canonical-placeholder-ordering input's `wallet_descriptor_template_id` now equals its canonical form. These are in-memory id comparisons only and are NOT embedded in the `md1` wire payload. Companion: `md-codec [0.39.0]`.

## md-codec [0.39.0] — 2026-06-21

**SemVer-MINOR — library cluster: funds-availability chain-gate widening + identity-stability canonicalization + a typed panic guard. Constellation bug-hunt cycle-10 (M3 / L14 / L15 / L17 / L6).**

> **RELEASE NOTE — id-VALUE change (in-memory ONLY, NOT on the wire).** L15 (and L14 for elided-origin inputs) change the *value* returned by `compute_wallet_descriptor_template_id` / `compute_wallet_policy_id` for NON-canonical-placeholder-ordering / elided-origin inputs. These 128-bit identifiers are **in-memory comparison/bind/search keys only** — `encode_md1_string` emits NO id, so **no engraved/persisted `md1` card changes**. Canonical-ordering, explicit-origin inputs (what the toolkit always builds) are byte-identical pre/post.

### Fixed

- **M3 (funds-availability):** `Descriptor::derive_address`'s chain-range pre-flight bounded `chain` solely by the baseline `use_site_path.multipath`, rejecting every non-zero `chain` for a legal `None`-baseline + per-`@N` `<0;1>`-override wallet (`ChainIndexOutOfRange { alt_count: 0 }`) — even though the overridden key's change (chain-1) address is real and fundable. The gate now bounds `chain` by the MAX alt-count across the baseline AND every per-`@N` use-site override (`None` → alt-count 1). The per-key authority (`use_site_to_derivation_path`) still fail-closes per key, so the widening can only let a valid request derive correctly or still reject — never a wrong subtree.
- **L14 (identity-stability):** `compute_wallet_policy_id` hashed an elided (empty) resolved origin verbatim, so an elided `wpkh(@0)` card hashed DIFFERENTLY from the explicit `m/84'/0'/0'` form despite the documented "stable across origin-elision" invariant. An empty resolved origin is now canonical-filled from the wrapper (`canonical_origin(&d.tree)`) before hashing.
- **L15 (identity-stability):** `compute_wallet_descriptor_template_id` hashed raw placeholder indices without canonicalization (asymmetric vs the policy-id), so `wsh(multi(2,@1,@0))` and `wsh(multi(2,@0,@1))` — the same template — produced different WDT-ids. It now canonicalizes a clone first (mirroring the policy-id), invariant to placeholder permutation; the identity fast-path leaves canonical inputs byte-identical.
- **L6 (panic guard, library boundary):** `canonicalize_placeholder_indices` panicked with an out-of-bounds index on a hand-built `Descriptor` carrying a short `Divergent` path vector (`len < n`) under a non-identity permutation. It now returns a typed `DivergentPathCountMismatch`, mirroring the guard `expand_per_at_n` already has. Not wire-reachable (`PathDecl::read` always reads exactly `n`).

### Internal

- **L17:** de-vacuified `walletpolicyid_stable_across_origin_elision` — the test now constructs a genuinely elided empty `path_decl` and asserts it hashes identically to the explicit form (the RED→GREEN gate for L14); the prior test compared two byte-identical explicit operands and never exercised elision.

### Notes

No CLI-surface change in any of the four constellation CLIs → no `schema_mirror`, no manual-mirror, no sibling-codec FOLLOWUP companion for the in-scope items.

## md-cli [0.9.0] — 2026-06-21

**SemVer-MINOR — lexer/parser robustness + template-classification fixes (constellation bug-hunt cycle-9).**

### Fixed

- **M5 (funds):** a non-final `<a;b>` BIP-389 multipath in a template (e.g. `wpkh(@0/<2;3>/0'/*)`) is now REJECTED. The lexer and the substitution regexes previously disagreed — the descriptor carried a multipath over a single-path tree → a WRONG address. This is an md1/use-site representability limit (BIP-389 permits the form; md1 cannot represent it), so a typed reject is the only safe outcome.
- **M10:** a bare BIP-86 single-key `tr(@0)` template is now accepted (was misclassified as multisig → depth-gate false-reject). Script-path `tr(...,{...})` / `multi_a` forms stay classified as multisig.
- **M2:** a placeholder index `@255` no longer panics (`(N+1) as u8` overflow) — `@N` for `N > 254` is now a typed reject.
- **M11:** an off-curve xpub is rejected at parse (secp256k1 point check) rather than deferred to derive.
- **L4 / L19:** watch-only / keyed `md1` output is no longer mislabeled as a "keyless template".
- **L7:** the stale `md repair` help-epilog claim that non-chunked `md1` is "rejected" is removed (non-chunked has been supported since `md-codec` v0.35.0).

### Notes

No `md-codec` change this cycle. All fixes are confined to the `md-cli` lexer / parser / template-classifier and help text.

## md-cli [0.8.1] — 2026-06-21

**SemVer-PATCH — dependency bump to `md-codec =0.38.0`; inherits the funds-safety domain caps (H6 encode 80-data-symbol cap, M4 correcting-decode + I1 non-correcting-decode `>93` codeword caps). Constellation bug-hunt cycle-4, md-cli leg.**

### Fixed

- An over-domain `md1` (an over-length single string, or a `>93`-symbol chunk fed to `md decode` / `md repair` / restore / inspect / bundle) is now REJECTED rather than encoded un-decodably or mis-corrected at an aliased BCH root. The new `md-codec` rejects surface through the opaque `CliError::Codec` wrapper at exit 1; no new CLI flag or output-shape change. Companion: `md-codec [0.38.0]`.

## md-codec [0.38.0] — 2026-06-21

**SemVer-MINOR — FUNDS-SAFETY: domain caps on the codex32 regular code BCH(93, 80, 8), fail-closed on out-of-domain `md1` at both encode and decode. Constellation bug-hunt cycle-4 (H6 / M4 / I1).**

### Added

- Three additive `Error` variants — `PayloadTooLongForSingleString { data_symbols, max }`, `ChunkSymbolCountOutOfRange { chunk_index, symbols, max }`, `StringSymbolCountOutOfRange { symbols, max }` — for the new domain rejects (additive → MINOR).

### Fixed

- **H6 (encode side):** `wrap_payload` now caps at `REGULAR_DATA_SYMBOLS_MAX = 80` data symbols (`80 + 13` checksum `== 93`, the single-string codeword length). The default (non-chunked) encode path could previously emit an over-length, un-decodable / aliasing-prone single string; it now fails closed at the lowest shared chokepoint, directing callers to chunked encoding. `encode_md1_string` inherits the guard.
- **M4 (correcting-decode side):** the codex32 regular code generator `β` has order 93, so polynomial degrees `d` and `d+93` alias in `chien_search`. A `>93`-symbol chunk fed to the repair path could mis-correct at an aliased root. A typed reject (`ChunkSymbolCountOutOfRange`) now fires at the `decode_with_correction` boundary BEFORE any residue/correction logic, backed by internal `None`-floors in `decode_regular_errors` / `chien_search` (defense-in-depth). New `REGULAR_CODE_SYMBOLS_MAX == 93` constant.
- **I1 (non-correcting-decode side):** `unwrap_string` (the read-only `md decode` / restore / inspect / bundle primitive) BCH-verifies via the length-agnostic `bch_verify_regular` and previously had only a too-SHORT floor — a CLEAN (residue `== 0`) over-93-symbol `md1` was accepted and decoded out-of-domain. It now caps at `REGULAR_CODE_SYMBOLS_MAX` → `StringSymbolCountOutOfRange`, governing BOTH decode entry points consistently with the regular-code 93-symbol domain.

### Notes

Existing single-string round-trip tests for oversize wallet-policy descriptors (populated 65-byte xpub TLVs) are re-routed to the chunked path (the contractual remedy). All in-domain corpus cards round-trip unchanged. Companion: `md-cli [0.8.1]` (inherits via the exact-pin bump).

## md-cli [0.8.0] — 2026-06-20

**SemVer-MINOR — FUNDS-SAFETY: reject hardened multipath in descriptor templates (constellation bug hunt H13, md-cli leg; lockstep with `mnemonic-toolkit 0.61.0`).**

### Fixed

- **Hardened multipath alternatives (`<0';1'>` / `<0h;1h>`) in a `--template` are now REJECTED with a typed `CliError::TemplateParse`, not silently collapsed to a bare single-path key.** The lexer previously dropped the hardened marker and encoded a different, derivable wallet (a silent policy-collapse → wrong addresses). Hardened derivation is cryptographically impossible from a watch-only xpub (BIP-32 / BIP-389), so error is the only safe outcome. Malformed double-marker bodies (`<0'';1>`) are also rejected. Companion: `mnemonic-toolkit` FOLLOWUP `h13-hardened-multipath-reject`.

## md-codec [0.37.0] — 2026-06-19

**SemVer-MINOR — faithful per-cosigner use-site override reconstruction + a shared hardened-anywhere derivation guard. FUNDS-SAFETY: closes a silent-wrong-address class where a wallet card carrying divergent per-cosigner use-site derivation suffixes was reconstructed/derived against ONE shared baseline suffix, yielding wrong addresses for the diverging cosigners.**

### Added

- **`pub fn has_hardened_use_site(d: &Descriptor) -> bool`** — scans the baseline `use_site_path` AND every `use_site_path_overrides` entry for a hardened wildcard (`/*h`) or any hardened alternative. Wired into `derive_address` as the single hardened-derivation guard (replaces the prior baseline-only checks), so an override-carried hardened path now yields a clean `HardenedPublicDerivation` error instead of a generic failure. Exported for downstream (toolkit) reuse so the guard and any consumer advisory key off ONE predicate.
- **`pub fn to_miniscript_descriptor_multipath(d: &Descriptor) -> Result<Descriptor<DescriptorPublicKey>, Error>`** — builds the descriptor STRING with each `@N` key carrying its OWN resolved per-cosigner multipath suffix (`MultiXPub` per `@N`, or single-path `XPub` for a `None`-multipath key), where `@N` == `expand_per_at_n` position. Faithful for divergent-suffix and `Some`/`None`-mix cards.

### Fixed

- **`to_miniscript_descriptor` / `derive_address` now use each key's resolved per-`@N` `use_site_path`** (not the shared baseline) and honor its own `wildcard_hardened`. Previously a card like `wsh(multi(2,@0/<0;1>/*,@1/<2;3>/*))` derived `@1` against the baseline `<0;1>` → wrong address (silent). Now `@1` derives at `<2;3>` faithfully. Verified by independent-golden address-equivalence (offline rust-bitcoin BIP-32 derivation) across `wsh(multi)`, `wsh(sortedmulti)`, and the `Some`/`None` mix.

### Added (decode hardening)

- Decode now rejects two malformed `use_site_path_overrides` shapes: an `idx == 0` baseline-as-override → `Error::BaselineUseSiteOverride { idx }`; an override equal to the resolved baseline → `Error::RedundantUseSiteOverride { idx }`. Canonical encoders never emit either; all existing corpus cards round-trip unchanged.

### Notes

The single-path `to_miniscript_descriptor(d, chain)` (the address-derivation entry) is retained with its per-`@N` VALUE fix; the new `*_multipath` builder is the descriptor-STRING entry. The hardened-alt reject in `use_site_to_derivation_path` is unchanged (hardened cards route to a loud refusal via `has_hardened_use_site` before any render). Companion toolkit work (`restore`/advisory) pins this `0.37.0`; the taproot use-site override leg is tracked separately (FOLLOWUP `restore-md1-taproot-use-site-override-arm`).

## md-cli [0.7.1] — 2026-06-19

**SemVer-PATCH — dependency bump to `md-codec =0.37.0`; inherits the faithful per-cosigner use-site reconstruction + the clean hardened refusal. FUNDS-SAFETY: `md address` on a divergent-suffix wallet card now derives the CORRECT per-cosigner addresses (previously silently wrong against the shared baseline).**

### Fixed

- `md address` on a card carrying per-cosigner use-site overrides now yields the correct per-`@N` addresses (inherited from `md-codec` `to_miniscript_descriptor`). A `/*h` or override-hardened card exits cleanly with a hardened-public-key-derivation error rather than a generic failure. Regression tests added.

## md-cli [0.7.0] — 2026-06-15

**SemVer-MINOR — `md encode` gains standardized mstring display-grouping flags; default text output is now space/5 print-once (was unbroken). Part of the cross-constellation `display-grouping-render-strip-v1` cycle (P1).**

### Added

- **`md encode --group-size <u16>`** (default `5`, `0` = unbroken) + **`--separator <space|hyphen|comma>`** (keyword or literal `" "|-|,`, default `space`) — insert a separator every N characters in the emitted md1 text. SPEC §3/§5 (`../../mnemonic-toolkit/design/SPEC_mstring_display_grouping.md`). The default `md encode` text output is now **space/5, single line, print-once** (previously unbroken) — a default-output change, hence MINOR. `--json` ALWAYS carries the canonical **unbroken** string; `md repair` output is ALWAYS unbroken (and takes no grouping flags).
- **Separator-stripping intake on all six md1-intake surfaces** (`decode`, `bytecode`, `verify`, `inspect`, `address`, `repair`) via the shared `cmd::strip_md1_inputs` (and `repair`'s `read_md1_strings` on both the positional and `-`→stdin paths): a grouped or unbroken card both re-ingest. Strips ALL whitespace + `-` + `,` (SPEC §3.2). md-codec's codex32 layer already tolerated whitespace/hyphen (D11); the net-new coverage is comma + the `repair` decode path.
- Conformance vectors `design/display-grouping-vectors.tsv` (byte-identical copy of the toolkit canonical) + `.sha256`, CI-pinned (`sha256sum -c` in the fmt job) + a driver test (`crates/md-codec/tests/display_grouping_conformance.rs`) over every row.

### Notes

stdout text was never a declared-stable interface and `--json` is unaffected (precedent: prior MINOR default-output changes). The `md-codec` exact-pin bumps `=0.35.3` → `=0.36.0`. Cross-repo lockstep (toolkit `format.rs` collapse + golden regen + both manuals; `mnemonic-gui` `schema_mirror` flags + separator keyword dropdown) lands in later phases; FOLLOWUP `display-grouping-render-strip-v1`.

## md-codec [0.36.0] — 2026-06-15

**SemVer-MINOR — adds `render_grouped` + `strip_display_separators` (standardized mstring display-grouping primitives). Part of the `display-grouping-render-strip-v1` cycle (P1).**

### Added

- **`encode::render_grouped(s, group_size, separator)`** — insert `separator` (a `char`) every `group_size` characters (`0` = unbroken). SPEC §3.1. **`encode::strip_display_separators(s)`** — strip every display separator (ALL Unicode whitespace + `-` + `,`; SPEC §3.2), idempotent, strips ONLY separators (a malformed card is never silently "cleaned" into validity). **`encode::is_display_separator(c)`** — the predicate. None of `{whitespace, -, ,}` appears in the codex32 alphabet / HRP / `1` separator, so stripping is unambiguous.
- The pure fns live in `md-codec` (the lib) so the cross-repo conformance test can `use` them (md-cli is bin-only).

### Changed

- **`encode::render_codex32_grouped(s, group_size)`** is now a thin back-compat wrapper over `render_grouped(s, group_size, '-')` — unchanged behavior (hyphen grouping), retained public API (documented in the technical manual). Additive — no breaking change; MINOR for the new public surface.

## md-codec [0.35.3] — 2026-06-12

**SemVer-PATCH — decode rejects MIXED-case md1 per BIP-173 (md-codec was the one constellation codec accepting it; aligns with mk-codec + ms-codec).**

### Fixed

- **`md-codec-accepts-mixed-case-bip173-leniency`.** md-codec's md1 decode lowercased per-char with NO case-uniformity check, so a mixed-case string (`Md1…`, or any string with both upper and lower letters) decoded happily — violating BIP-173, which requires bech32/codex32 strings to be ALL-lower or ALL-upper. Now rejected with `Error::Codex32DecodeError("…mixes upper and lower case (BIP-173 forbids mixed case)")` at BOTH decode boundaries: `codex32::unwrap_string` (covers `decode_md1_string` + `chunk::reassemble`) and `chunk::parse_chunk_symbols` (the `decode_with_correction` correction path — a wholesale mixed-case string is a malformed encoding, not noise to correct, mirroring mk-codec's correcting decode). **All-UPPER (the QR form) and all-lower are unaffected** (round-trip preserved); a multi-chunk md1 with one wholly-upper chunk among lowercase siblings stays valid (BIP-173 is per-string → per-chunk). **Wire-compat: PATCH** — no valid card changes; only rejects malformed mixed-case input. The downstream `mnemonic`/`md inspect` md1 decode + `mnemonic repair --md1` inherit the reject (a mixed-case md1 now errors cleanly instead of silently lower-casing).
- Tests (`tests/mixed_case_reject.rs`, 8 cells): mixed data-char + mixed-HRP reject; all-upper round-trip; per-chunk cross-chunk heterogeneity accept; internally-mixed-chunk reject (reassemble + correction); the correction-branch reject (mixed + a correctable symbol error — pins the second injection site) + the all-upper correction pass-through.

## md-codec [0.35.2] — 2026-06-12

**SemVer-PATCH — encoder rejects `k > n` threshold/multi bodies (closes an engrave-but-can't-restore gap; symmetric with the existing decode-side reject).**

### Fixed

- **`encode-accepts-k-greater-than-n`.** `write_node` (`src/tree.rs`) gated only the `1..=32` ranges of k and n in its `Body::Variable` (thresh) and `Body::MultiKeys` (multi-family) arms, never `k ≤ n` — so a k-of-n body with `k > n` (e.g. `wsh(multi(3,@0,@1))`) ENCODED to a valid-looking md1 card that **no decoder will ever read back** (`decode` rejects `k > n` with `KGreaterThanN` at the same two tags). That is an engrave-but-can't-restore trap (same family as the Cycle-A `bundle-accepts-sortedmulti-in-combinator-restore-cannot`). Both encode arms now reject `k > n` with the existing `Error::KGreaterThanN { k, n }`, the exact mirror of the decode-side rejects. One gate covers all three encode doors (`encode_payload`, `encode_md1_string`, `chunk::split`). **Wire-compat: PATCH** — the gate only narrows the encode domain to inputs that were already undecodable; no valid card changes its bytes, and no decodable card is affected.
- **md-cli inherits the refusal.** `md-cli` lexes `multi(k,@…)`/`thresh(k,…)` templates itself (not via rust-miniscript), so a `k > n` template input now errors cleanly with `KGreaterThanN` instead of emitting an unrestorable card. No `md-cli` flag/help change (no manual/schema mirror impact).
- Tests (`tests/proptest_to_miniscript.rs`): the pre-wired characterization cell `p8_encode_accepts_k_greater_than_n_decode_rejects` is inverted to `p8_encode_rejects_k_greater_than_n` (MultiKeys arm) + a new `p8_encode_rejects_k_greater_than_n_thresh` (Variable arm), both RED-proven; `p8_encode_accepts_k_equal_n_boundary` pins that k=n still encodes (gate is `>`, not `>=`); and `p8_decode_still_rejects_k_greater_than_n` preserves decode-side `KGreaterThanN` coverage via a frozen pre-gate wire payload (the reject is no longer reachable through encode-then-decode).

## md-codec [0.35.1] — 2026-06-11

**SemVer-PATCH — `to_miniscript` accepts the `Tag::Check(Tag::PkK/PkH)` wire shape (renderer-tolerance; unblocks faithful restore of key-check policies).**

### Fixed

- **`to-miniscript-check-pkh-double-wrap`.** `node_to_miniscript` (`src/to_miniscript.rs`) rendered a key-check node twice: the `Tag::PkK`/`PkH` arms re-apply `Check` to the bare key (correct: `Check(PkK)` = `pk()`, type B), but the `Tag::Check` arm then wrapped a SECOND `Check` → `Check(Check(PkH))` = `c:` over type-B → "fragment «c:pkh(…)» cannot wrap a fragment of type B". A wire `Tag::Check(Tag::PkK/PkH)` — emitted by the `mnemonic-toolkit` walker in non-tap context and by pre-v0.30 md-cli cards (both already engraved on steel) — therefore failed to render. The `Tag::Check` arm now collapses idempotently: a `Check` over a BARE key tag returns the child's render directly (the PkK/PkH arms already apply `Check`). Strictly error→success — no currently-rendering input changes output; a `Check` over a non-bare-key child (`Check(Check(..))`, shape C `Check(or_i(pk_k,pk_k))`) still correctly errors (never a wrong descriptor). Multi-keyed policies were never affected (`multi()` keys bypass the key-check arms).
- Unblocks `mnemonic-toolkit`'s v0.54.0 `restore --md1` faithful reconstruction for `pk(@N)`/`pkh(@N)`-keyed wallet policies (the toolkit surfaced a clear refusal citing this slug; after a `cargo update -p md-codec` they reconstruct through the existing general arm with no toolkit code change).
- Tests (`tests/address_derivation.rs`): `wsh_check_pkh_renders_same_as_bare_pkh` + `wsh_check_pk_k_explicit_node_renders_same_as_bare` (RED-proven) assert the `Check(PkH)`/`Check(PkK)` wire renders identically to the bare md-cli-canonical form; `wsh_check_or_i_shape_c_still_errors` pins the deferred shape-C boundary (still errors, never mis-renders).

### Notes

No wire-format / encode / public-API change → renderer-tolerance PATCH. md-cli's `md-codec` exact-pin bumps `=0.35.0` → `=0.35.1` (md-cli unchanged; zero `to_miniscript` usage). SPEC + R0 GREEN: `design/SPEC_to_miniscript_check_pkh_double_wrap.md`, `design/agent-reports/to-miniscript-check-pkh-double-wrap-r0-round1-review.md`. Deferred A2 (type-directed `want_k` rendering, closes shape C) tracked as a follow-up. Companion: `mnemonic-toolkit` FOLLOWUP `to-miniscript-check-pkh-double-wrap` (PART 2 of the restore C1 fix).

## md-cli [0.6.2] — 2026-06-01

**SemVer-PATCH — output-class stderr advisory (constellation cycle B, Phase 2).** `md decode`, `md encode`, `md inspect`, `md bytecode`, `md repair` (successful correction), and `md compile` now emit `note: stdout is a keyless descriptor template (no keys)` on stderr. `md address` (key-bound output) emits `note: stdout is watch-only — public keys only, cannot spend`. Inert subcommands (`verify`, `vectors`, `gui-schema`) emit no advisory. Adds `src/output_advisory.rs` with emit helpers; wires them across 7 handlers. stderr-only — no stdout change, no flag additions. Part of the m-format constellation output-class advisory rollout (mnemonic-toolkit v0.38.2 + ms-cli v0.5.1).

- **Tests:** adds `cli_output_class.rs` integration suite covering text + `--json` advisory presence for each emitting handler, inert-subcommand negative cells (verify/vectors/gui-schema), and a `md repair` error-path cell asserting exit 2 + no advisory when input is irrecoverably corrupt.

## md-cli [0.6.1] — 2026-05-23

**SemVer-PATCH — process argv-hardening (`PR_SET_DUMPABLE`).** `md` now calls `prctl(PR_SET_DUMPABLE, 0)` at the top of `main()` (Linux; no-op elsewhere), making `/proc/$PID/` unreadable to OTHER non-root UIDs and disabling core dumps — so a secret passed inline on argv can no longer be harvested by another user via `/proc/$PID/cmdline` or a core file. Residual same-UID window documented + accepted. New `process_hardening` module + `libc` dep. Part of the m-format constellation argv-hardening rollout (mnemonic-toolkit v0.34.7 + ms-cli v0.4.1 + mk-cli v0.4.2). Tracked via the toolkit's `argv-overwrite-after-parse` FOLLOWUP closure.

## md-codec [0.35.0] — 2026-05-17

Closes `md-codec-decode-with-correction-supports-non-chunked-md1`
(filed at v0.22.x follow-ups cycle Phase B.8). Lockstep with
`mnemonic-toolkit-v0.24.0` Tranche D.

### Added

- `decode_with_correction` non-chunked-form detection (`crates/md-codec/src/chunk.rs`).
  Pre-pass routes `strings.len() == 1` inputs whose first-symbol bit-0 is
  `0` (non-chunked header sentinel) directly into `decode_payload`,
  bypassing the chunk-reassembly path. Falls through to the existing
  `reassemble` for `len > 1` OR `len == 1 && bit-0 == 1` (preserves
  v0.34.0 count-1-chunked-of-1 semantics; multi-strings-supplied-as-one
  still surfaces `Error::ChunkSetIncomplete`).
- 5 new unit cells in `crates/md-codec/tests/bch_decode.rs` covering the
  non-chunked-form detection branch.

### Fixed

- `mnemonic repair --md1` / `md repair` invocations against non-chunked
  single-string md1 (the form emitted by plain `md encode` for small
  payloads) previously surfaced as wire-format-mismatch errors. They now
  decode through the BCH correction pipeline like any other md1 input.

### Notes

- Wire-format change is purely additive: non-chunked md1 was previously
  rejected by `decode_with_correction`; now decodable. No corpus refresh
  required; no downstream-codec migration burden.

### Resolved (FOLLOWUPS)

- `md-codec-decode-with-correction-supports-non-chunked-md1` (cross-repo
  primary). GUI + toolkit + ms-codec mirrors transition `open` →
  `RESOLVED in md-codec-v0.35.0` lockstep.

## md-codec [0.33.1] — 2026-05-15

Patch: add `///` doc-comments to the 5 `pub` fields of
`md_codec::test_vectors::Vector` (`name`, `template`, `keys`,
`fingerprints`, `force_chunked`). The fields were exposed in v0.33.0
(commit `8a52bed`, the test_vectors public-API promotion) but lacked
doc-comments, which the workspace `-D warnings` clippy gate upgrades
to errors via the `missing_docs` lint. Result: workspace CI red on
`main` since 2026-05-14 23:15 UTC. Doc-comment-only patch; no API
contract change.

## md-cli [0.5.2] — 2026-05-15

Patch: add `--help` descriptions to `md decode --json` and `md inspect
--json`. These were the only two flags in the md-cli surface with
empty `#[arg(long)]` doc-comments. Companion to
`mnemonic-toolkit@mnemonic-toolkit-v0.13.1`, which closed the same
class of gap (enumerating accepted values in `--help`) across five
toolkit subcommands. Doc-comment-only — no flag behavior change, no
manual updates required.

(Note: md-cli `0.5.1` was a silent intra-cycle version bump in commit
`8a52bed` carrying the `md-codec` test_vectors refactor; no
behavior-affecting changes shipped between `0.5.0` and `0.5.2` other
than the test_vectors module move.)

## md-cli [0.5.0] — 2026-05-12

Companion to `mnemonic-gui` v0.2 Phase C.2. Adds `md gui-schema`
subcommand emitting SPEC §7 JSON for consumption by the GUI overlay's
schema-mirror invariant.

### Added

- `md gui-schema` — zero-argument subcommand that prints a JSON
  description (`version: 1`, `cli: "md"`, subcommand + flag + positional
  metadata) of the live clap-derive flag surface. Implemented via clap
  reflection (`CommandFactory::command()` walk). Kind classifier maps
  SetTrue/SetFalse → `"boolean"`, restricted `value_parser` →
  `"dropdown"` with `choices`, ValueHint::FilePath/AnyPath → `"path"`,
  else `"text"`.

**Companion:** `bg002h/mnemonic-gui` v0.2 Phase C.2, FOLLOWUPS.md entry
`mnemonic-gui-schema-mirror`.

## md-codec [0.32.1] — 2026-05-13

v0.8.0 cross-repo BIP-vector adoption cycle, Phase 1. Cycle SPEC at
`mnemonic-toolkit/design/SPEC_test_vector_audit_v0_8_0.md`; per-phase
review at `design/agent-reports/v0_8_0-phase-1-bip341-wallet-r1.md`.

### Added (tests-only; no library API change)

- `tests/bip341_wallet_vectors.rs` — pin BIP-341 wallet-test-vectors.json
  `scriptPubKey` corpus (7 entries: key-spend-only, two single-leaf,
  three balanced two-leaf, one asymmetric `[leaf, [leaf, leaf]]`).
  Plus 2 invariant cells (fixture SHA + array length).
- `tests/vectors/bip341-wallet-test-vectors.json` — fixture pinned at
  sha256 `403e19fb81dd1f31e745699216308f61fb403774b2aafa87b631b8f7c042d37f`.
- `Cargo.toml` `[dev-dependencies]`: `serde_json = "1"` and `hex = "0.4"`.
- `design/agent-reports/v0_8_0-bip-test-vector-audit-matrix.md` — v0.8.0
  successor to the v0.7.1 matrix. Cross-cites the toolkit hub matrix +
  sibling-repo matrices.
- `design/FOLLOWUPS.md` — `bip-vector-adoption-v0_8` (cycle companion)
  and `bip341-keypath-signing-vector-coverage` (OOS-PER-LAYER: BIP-341
  `keyPathSpending` array deferred until a Schnorr signing surface lands
  in the constellation).

### What this validates

md-codec's `tr(K, {…})` descriptor pipeline compiles via
`miniscript::Descriptor::new_tr`, which delegates taproot tree assembly
and output-key tweaking to `bitcoin v0.32`'s `TaprootBuilder` +
`TaprootSpendInfo` APIs. v0.7.1's only taproot pin (BIP-86 key-spend)
left script-tree assembly unverified against an upstream-authoritative
source. v0.32.1 closes that gap. A future `bitcoin` bump that drifts
taproot semantics (leaf-version handling, merkle-root construction
order) now fails these cells before it can silently change md-codec
output.

### What didn't change

- Public API surface unchanged.
- md1 wire format unchanged.
- All pre-existing md-codec tests still pass; +9 cells from this
  cycle → 271 md-codec total at v0.32.1.

## md-codec [0.32.0] — 2026-05-11

Replaces the v0.14-era hand-rolled 5-shape allow-list for address
derivation with a generic AST → `miniscript::Descriptor` converter, so
every BIP-388-parseable shape derives via rust-miniscript.

### Changed (breaking)

- `Descriptor::derive_address` now covers every BIP-388-parseable shape
  via rust-miniscript. The 5-shape allow-list (Pkh, Wpkh, TrKeyPathOnly,
  WshMulti, ShWshMulti) is replaced by a generic AST → `miniscript::Descriptor`
  converter (`crate::to_miniscript`); the API now handles multi-leaf
  tap-trees, `tr(NUMS, ...)`, `sh(multi)` / `sh(sortedmulti)`, arbitrary
  `wsh(<miniscript>)`, and any tap-leaf miniscript fragment.
- **Removed `Error::UnsupportedDerivationShape`** — structurally unreachable
  post-rewrite. Downstream code matching on this variant must update;
  canonical replacement is `Error::AddressDerivationFailed { detail }`
  for any residual derivation failure (e.g., miniscript type-check errors).

### Added

- `crates/md-codec/src/to_miniscript.rs` — public `to_miniscript_descriptor`
  function converts a v0.30 wire AST to a
  `miniscript::Descriptor<DescriptorPublicKey>`. Feature-gated behind
  `derive` (default-on). Substitutes the chain alt into each
  `DescriptorXKey.derivation_path` at build time; the trailing `/*`
  wildcard is handled by `miniscript::Descriptor::at_derivation_index`.
- `Error::AddressDerivationFailed { detail: String }` — wraps
  miniscript-layer derivation errors that don't map to a specific
  md-codec variant.
- 9 new shape-coverage tests in `tests/address_derivation.rs` (Tiers
  1, 2, 3 from the v0.32 design analysis). Each test cross-validates
  against an independent
  `miniscript::Descriptor::<DescriptorPublicKey>::from_str(...)`
  derivation path — any future md-codec divergence from upstream
  miniscript surfaces immediately.

### Workspace

- `[features]` section added to `crates/md-codec/Cargo.toml`:
  `default = ["derive"]`; `derive = ["dep:miniscript"]`.
  `miniscript = { workspace = true, optional = true }` added to
  `[dependencies]`. Pure-codec consumers can opt out via
  `default-features = false` (and lose `derive_address`).
- `md-cli` md-codec dep specifier bumped to `0.32.0`.

## md-cli [0.4.3] — 2026-05-10

Bug-fix release (parallel to v0.4.2). Wire format unchanged.

### Bug fix

- **Decoder rendered `Tag::RawPkH` as `pk_h(<hex>)`.** The bare arm at `crates/md-cli/src/format/text.rs:193` emitted `pk_h(<hex>)`, which is neither the canonical Display for `Terminal::RawPkH` nor a parser-accepted form. miniscript-rs's parser only accepts `expr_raw_pkh(<hex>)` (the checked form, no underscore between `pk` and `h`); the bare-K Display form is `expr_raw_pk_h(<hex>)` (with underscore) and is an internal artifact, not a spec-level string. The fix renders `expr_raw_pkh(<hex>)` — the parser-accepted checked form — matching the v0.4.2 PkH pattern (bare wire tag → spec-level type-B sugar, not internal-K Display). Real-world impact today is zero: the md-cli walker has no `Terminal::RawPkH` arm so the encoder never produces `Tag::RawPkH` from BIP 388 input; the renderer arm is decode-fidelity-only for hypothetical wire payloads from non-md-cli producers.

### Test

- New unit test `format::text::tests::render_bare_rawpkh_emits_expr_raw_pkh`. Constructs a `Tag::RawPkH` Node directly (bypassing the walker, which doesn't emit it) and calls private `render_node` to pin the rendering invariant. Asserts output `expr_raw_pkh(<40 hex zeros>)` for a `[0u8; 20]` hash payload.

### Closes followup

- `rawpkh-renderer-pk_h-incorrect` (filed during v0.4.2 architect review).

### Files new followup

- `terminal-rawpkh-walker-arm-missing` — separate encode-side gap: `walk_miniscript_node` has no `Terminal::RawPkH` arm. Blocked on a BIP 388 admit-set decision (`expr_raw_pkh()` not currently admitted as a wallet-policy template form). Severity: Low; no real-world impact today.

## md-cli [0.4.2] — 2026-05-10

Bug-fix release. Wire format unchanged; encoded phrases produced by v0.4.0/v0.4.1 are byte-identical under v0.4.2.

### Bug fix

- **Decoder rendered miniscript hash fragments as `pk_h(K)` instead of `pkh(K)`.** Two sites in `crates/md-cli/src/format/text.rs`: bare `Tag::PkH` (line ~62) and the `Check(PkH)` shorthand-collapse path (line ~346). The bare `pk_h(K)` form is type K in miniscript (BIP-379) and is only valid as a `c:` child; the canonical form for `Terminal::PkH(K)` (which is what Tag::PkH represents on the wire) is `pkh(K)` (= `c:pk_h(K)` desugared, type B). Decoded text containing `pk_h(K)` in B-position was type-invalid and would not re-parse through miniscript, even though the wire payload was correct (encoded phrases recover the right policy; address derivation was unaffected). The fix matches the BIP-379 sugar form for both rendering sites.

### Bug-class probe

- Added `reencode_round_trip_curated_shapes` and `reencode_round_trip_each_manifest_entry` integration tests in `crates/md-cli/tests/template_roundtrip.rs`. The curated test pins four shapes that exercise `pkh()` in B-position (the user's inheritance template `wsh(andor(pkh,after,or_i(and_v(v:pkh,older),and_v(v:pkh,older))))`, plus `wsh(and_v(v:pkh,older))`, `wsh(or_i(pkh,pkh))`, and the tap-leaf companion). Both tests assert `encode(decode(encode(t))) == encode(t)` — strictly stronger than the existing `decode(encode(t)) == t` equality round-trip because it catches renderer outputs that fail to re-parse OR re-parse to a different AST. Future renderer asymmetries surface here even when the decoded text differs from the input by valid canonical-form drift.

## md-codec [0.31.0] — 2026-05-10

### Added
- Decoder-side TopLevel rejection: `Error::OperatorContextViolation { tag, context: ContextKind::TopLevel }` now fires when a decoded descriptor's root tag is outside the BIP-388 allow-list `{Sh, Wsh, Wpkh, Pkh, Tr}`. Defense-in-depth check; previously the decoder silently accepted any root tag. Resolves FOLLOWUP `v0.30-phase-g-operator-context-violation-unwired`.

### Changed
- `md-cli` JSON output: tag-name strings now go through a `JsonTag` serde mirror with explicit `#[serde(rename_all = "PascalCase")]` (was `format!("{:?}", tag)`). Output is byte-identical to v0.30.0; the change establishes a stability contract for the `tag` field in JSON output. Resolves FOLLOWUP `cli-json-debug-formatted-enum-strings`.

### Removed
- Stale `//! #file location ...` and `//! file location ...` docstring artifacts at `crates/md-codec/src/derive.rs:1` and `crates/md-codec/tests/address_derivation.rs:1`. Pre-existing tooling injection; no behavior impact. Resolves FOLLOWUP `repo-hygiene-stale-file-location-doc-artifacts`.

### Workspace
- `md-cli` md-codec dep specifier bumped to `0.31.0`. md-cli's own version stays at `0.4.3`.

## md-codec [0.30.0] — 2026-05-10

### Changed (breaking)
- Wire-format redesign: incompatible with v0.x payloads. Decoders raise `WireVersionMismatch` for v0.x inputs. See `design/SPEC_v0_30_wire_format.md` for the normative spec.
- Tag space: 6-bit primary + 4-bit extension (was 5-bit primary + 5-bit extension). 5 operators promoted to primary (Hash256, Ripemd160, RawPkH, False, True). [Phase A: 0e93040]
- Header: 4-bit version (was 3-bit); reserved bit reclaimed; in-band chunked-flag at first 5-bit symbol's bit 0. [Phase B: 7944f00]
- Multi child packing: `Body::MultiKeys { k, indices }` variant carries raw kiw-width indices for Multi/SortedMulti/MultiA/SortedMultiA (Thresh keeps Body::Variable). [Phase C: 67c2b30]
- Walker normalization: bare `Tag::PkK`/`Tag::PkH` at c:-positions; Check wraps only non-key children. [Phase E: 2e6918b]
- NUMS sentinel removal: `Body::Tr.is_nums: bool` replaces the `key_index = n` sentinel. `key_index_width = ⌈log₂(n)⌉` (was ⌈log₂(n+1)⌉). [Phase F: 377745c]
- Error taxonomy: new `WireVersionMismatch`, `MalformedHeader`, `TagOutOfRange`, `NUMSSentinelConflict`, `OperatorContextViolation` + `ContextKind`. v0.11-branded prose purged. [Phase G: 45d4702]
- Test corpus regenerated; 6 previously-ignored tree.rs tests lifted (12/12 done). [Phase H: e86fb78]

### Removed
- `Tag::TrUnspendable` (replaced by `is_nums` flag on `Body::Tr`).
- Error variants `ReservedHeaderBitSet`, `UnsupportedVersion`, `UnknownPrimaryTag`, `UnknownExtensionTag` (replaced by v0.30 taxonomy).

### Documentation
- BIP draft (`bip/bip-mnemonic-descriptor.mediawiki`) rewritten to reflect v0.30 wire format: tag table, header, multi-child packing, NUMS flag, error taxonomy, 6 bit-layout examples regenerated against Phase H corpus. [Phase I: d04ec30]

### Migration
v0.30 is a clean break from v0.x. There is no migration path; existing v0.x payloads cannot be decoded by v0.30, and v0.30 payloads cannot be decoded by v0.x. Tag the format version explicitly when persisting payloads cross-version.

## md-codec [0.19.0] — 2026-05-09

Decode-side hardening. Real-world inputs are unaffected; only adversarial deeply-nested wire payloads change behavior (typed error instead of stack-overflow panic).

### What's new

- **Decode-side recursion depth cap.** `tree.rs::read_node` is now capped at `MAX_DECODE_DEPTH = 128`. A new internal `read_node_with_depth` helper threads the counter; the public `read_node(r, key_index_width)` API is unchanged for callers (it starts the recursion at depth 0). The cap is shared across all six recursion sites (single-child wrappers, two-child binary ops, three-child `AndOr`, `TapTree`, variable-arity `Multi`/`Thresh`, and `Tr`'s optional tree); 128 happens to coincide with BIP-341 `TAPROOT_CONTROL_MAX_NODE_COUNT` but the role here is generic anti-DOS hardening, not a taproot-specific cap.
- **New `Error::DecodeRecursionDepthExceeded { depth, max }` variant.** Cross-implementations MUST surface a semantically equivalent rejection.

### Threat model

- **Decode-side:** hostile wire bytes nesting recursive tags arbitrarily deep would previously blow the Rust stack. v0.19 rejects with the typed error at depth ≥ 128.
- **Encode-side (`write_node`) is intentionally not capped.** Bounded by API contract: callers construct `Node` via the walker (capped by miniscript's 128-node tap-tree limit) or supply a `Node` directly via internal API. Hostile encode-side input would only arise from a programmatic adversarial `Node` constructor; threat model here is decode-hostile-wire-input only.

### Test coverage

- TapTree at depth 128 fires the cap with `DecodeRecursionDepthExceeded { depth: 128, max: 128 }`.
- AndV chain at depth 128 fires the cap (confirms tag-agnostic).
- TapTree at depth 127 round-trips successfully.

Closes followup `tap-tree-depth-cap-hardening`.

## md-cli [0.4.1] — 2026-05-09

Polish release. Three small post-v0.18/v0.19 cleanups; no flag changes, no wire-format effect, no manual-mirror impact. Bumps md-codec dep to `0.19.0`.

### What's new

- **`build_multi_node` k-bounds parity.** The walker's `multi`/`sortedmulti`/`multi_a` builder now bounds-checks `k ∈ 1..=32` at function entry, mirroring the v0.18 Phase 4a Thresh walker arm. Out-of-range `k` produces a clean `CliError::TemplateParse` instead of silent `u8` truncation. md-codec's `tree.rs::write_node` already returned `ThresholdOutOfRange` for the same range; this is UX polish.
- **Non-cfg-gated `--path` test.** Added `encode_with_explicit_path_raw_template_differs_from_baseline` in `tests/cmd_encode.rs` to provide unconditional CI coverage of `--path` against raw-template input. The three Phase 1 `--path` tests are all `#[cfg(feature = "cli-compiler")]` and exercise `--from-policy` only.
- **`render_wrapper_chain` caller contract documented.** Doc-comment on `crates/md-cli/src/format/text.rs::render_wrapper_chain` now explicitly enumerates the single dispatch site and permitted-tag set; the existing `debug_assert!` is the contract enforcer. No live bug; defensibility hardening only. Structural restructure declined per YAGNI.

### Closes followups

- `v0.18-phase-4a-build-multi-node-k-bounds-parity`
- `v0.18-phase-1-low-2-cli-path-non-from-policy-test-gate`
- `v0.18-render-wrapper-chain-empty-prefix-defensibility`

## md-cli [0.4.0] — 2026-05-09

Strictly additive feature release. Inputs that v0.3.0 accepted continue to encode bit-identically; only the previously-rejected multi-branch shapes now succeed.

### What's new

- **Multi-branch tap trees now accepted.** `walk_tap_tree` previously rejected any miniscript `TapTree` with more than one leaf (`"multi-branch tap trees are not yet supported (got n leaves; single-leaf only)"`). v0.4.0 replaces the leaf-count gate with a stack-based depth-marked-preorder reconstruction that produces a binary tree of `Tag::TapTree` internal nodes (each carrying `Body::Children([left, right])`). Hand-written templates like `tr(@0, {pk(@1), pk(@2)})` and `tr(@0, {{pk(@1),pk(@2)},{pk(@3),pk(@4)}})` now encode and round-trip end-to-end.
- **Wire format unchanged.** `Tag::TapTree` (primary code 0x05) has been in md-codec since v0.11; the encoder now reaches it from real input. Single-leaf inputs (`tr(@0, pk(@1))`) continue to encode without a Tag::TapTree wrap, preserving v0.3.0 wire-format compatibility.
- **`--path` required for multi-branch.** As with v0.3.0 single-leaf, `tr(@N, TapTree)` is non-canonical and the canonicity gate requires explicit origin info on encode. Use `--path "48'/0'/0'/2'"` (or per-`@N` `--key <xpub>` bindings) to satisfy the gate.

### Test coverage

- 7 new walker unit tests in `parse::template::tr_tests` covering 2-leaf balanced, 4-leaf balanced, 3-leaf left-unbalanced, 3-leaf right-unbalanced, complex-leaf, NUMS sentinel + 2-leaf, NUMS sentinel + 3-leaf.
- 3 new round-trip integration tests in `tests/template_roundtrip.rs` exercising the full encode → decode pipeline with explicit `--path`.
- 3 new codec wire-format unit tests in `crates/md-codec/src/tree.rs::tests` (closes a v0.18 audit gap: `Tag::TapTree` branching had no dedicated round-trip pinning at the codec layer).

### Known limitations / followups

- Decode-side recursion has no explicit depth cap. miniscript construction-side caps at 128, so encode-side cannot produce deeply-nested input, but adversarial decode-side bytes could nest `Tag::TapTree` arbitrarily. Pre-existing v0.11+ concern (not v0.4.0-introduced); filed as `tap-tree-depth-cap-hardening` followup pending a fuzz-harness pass over `read_node`.

## md-codec [0.18.0] — 2026-05-09 [BREAKING]

**Wire-format break.** v0.17-encoded payloads MUST NOT be decoded under v0.18; a v0.18 decoder rejects v0.17 phrases with `Error::UnknownExtensionTag(0x05)`. v0.17 shipped on the same day with no engraved phrases in the wild, so this break has no migration cost.

### What's new

- **NUMS sentinel rule on `Body::Tr`.** When `key_index == n` (one past the highest placeholder index), the implicit internal key is the BIP-341 NUMS H-point. Encoders MUST emit `key_index = n` iff the descriptor's `tr()` internal key is exactly the NUMS H-point. Saves 3-4 bits per usage vs the v0.17 dedicated tag.
- **`key_index_width` formula updated** from `⌈log₂(n)⌉` (with special-case 0 at n=1) to `⌈log₂(n+1)⌉` uniformly. Both `encode.rs` and `decode.rs` computations updated in lockstep.
- **`Tag::TrUnspendable` and `Body::TrUnspendable` removed.** Extension sub-code `0x05` freed.
- **Validate + canonicalize bounds loosened** from `>= n` to `> n` on `Body::Tr` (validate.rs::walk_for_placeholders + canonicalize.rs::check_placeholder_bounds).
- **`canonicalize.rs::remap_indices`** guards against out-of-bounds panic on the sentinel value.
- **4 sentinel boundary round-trip tests** at n=1, 2, 3, 4.

### What didn't change

- All other Tag variants and their wire layouts.
- BCH plumbing, codex32 framing, identity computations.
- Header layout, path-decl encoding, use-site-path encoding.

## md-cli [0.3.0] — 2026-05-09 [BREAKING]

Companion bump for md-codec 0.18.0's wire-format break, plus four net-new feature surfaces.

### What's new

- **`--path <PATH>` flag now works on `md encode`** (Item J). Pre-v0.18 the value was destructured as `path: _` at main.rs:218 and silently dropped. Required for the canonicity gate to accept non-canonical wrappers.
- **`--unspendable-key` xpub-form rejection** (Item G). v0.18 narrows accepted forms to NUMS-hex-or-omitted via uniform CLI dispatch guard. xpub form rejects with a clear pointer to v0.19+.
- **Full miniscript walker coverage** (Item A). 17 new `walk_miniscript_node` arms (AndB, AndOr, OrB, OrC, OrD, OrI, Thresh, After, Sha256, Hash256, Ripemd160, Hash160, Swap, Alt, DupIf, NonZero, ZeroNotEqual) plus 2 boolean-literal arms (True, False — reachable via miniscript's `t:` sugar = `and_v(X, 1)`). 13+ new render arms with wrapper-chain canonicalization (`Swap(NonZero(DupIf(X)))` renders as `snj:X`, not `s:n:j:X`); Tag::Check shorthand collapse to `pk(K)` / `pk_h(K)`.
- **NUMS sentinel emission in `walk_tr`** (Item B). Emits `Tag::Tr { key_index: n }` (sentinel) instead of the now-removed `Tag::TrUnspendable`.
- **`render_node` signature change** — added `n: u8` parameter (cascades to `render_wrapper`, `render_tap_node`). Sentinel detected via structural `key_index == n`, not string comparison.
- **Round-trip integration tests** in cmd_encode.rs for 2-of-3 multisig and inheritance pattern.

### What's gone

- **`JsonBody::TrUnspendable` variant** removed (md-codec break propagated).
- **v0.17 `--help` example phrases** updated. v0.17 phrase `md1qqpqqxqxkceprx7rap4t` for `wpkh(@0/<0;1>/*)` no longer round-trips; v0.18 phrase is `md1qqpqqxqq0zkd22pw8dmd3`.

### Migration

A v0.18 CLI cannot decode v0.17 phrases. Re-encode any v0.17 phrases under v0.18 before consuming them with a v0.18+ tool. v0.18 vector corpus regenerated at `crates/md-codec/tests/vectors/`.

## md-codec [0.17.0] — 2026-05-09

Wire-format additive release. **No breaking change to existing v0.11
encoded payloads** — v0.16-encoded policies decode unchanged under
v0.17. New `Tag::TrUnspendable` is in extension space and cannot
appear in pre-v0.17 payloads.

### What's new

- New `Tag::TrUnspendable` (extension prefix `0x1F`, sub-code `0x05`)
  for the `tr(NUMS, ...)` shape with implicit BIP-341 NUMS H-point
  internal key. Distinct from `Tag::Tr` because the internal key is
  not encoded on the wire — every conforming decoder substitutes the
  canonical x-only hex
  `50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0`.
- New `Body::TrUnspendable { tree: Option<Box<Node>> }` variant —
  same optional-tree shape as `Body::Tr` minus the `key_index` field.
  Wire layout: `[ext-prefix][sub-code 0x05][1-bit has_tree][optional tree]`.
- `validate.rs::is_forbidden_leaf_tag` rejects pathological
  `tr(@0, tr_unspendable(...))` nesting in lockstep with `Tag::Tr`.
- `canonicalize.rs` walkers skip the implicit NUMS slot and recurse
  only into the optional tree (no key_index permutation needed).
- 6 net-new tests in `tag.rs` + `tree.rs` + `validate.rs` pinning the
  new variant's encode/decode round-trip and the forbidden-leaf
  rejection.

### What didn't change

- v0.11 wire format for any pre-existing `Tag::*`. Existing encoded
  payloads decode byte-identically under v0.17.
- BCH plumbing, codex32 framing, identity computations.
- Public library API beyond the additive `Tag::TrUnspendable` and
  `Body::TrUnspendable` enum variants.

### Canonicalization invariant

Encoders MUST emit `Tag::TrUnspendable` iff the descriptor's `tr()`
internal key is exactly the BIP-341 NUMS H-point. Encoders MUST emit
`Tag::Tr` (primary code `0x01`) for any `@N` placeholder internal
key. The invariant is enforced at the consumer (md-cli walker) layer;
md-codec is structurally agnostic. Decoders MAY accept `Tag::Tr` with
a `key_index` resolving to NUMS as a non-canonical encoding without
rejection, but MUST treat `Tag::TrUnspendable` as the canonical form.

## md-cli [0.2.0] — 2026-05-09

User-facing feature release: `md compile` and `md encode --from-policy`
now handle any miniscript-compileable Taproot policy, not just bare
`pk(...)` single-key cases. The pre-existing v0.15-era bare-pk gate
(removed) only accepted `pk(@N)` policies for `--context tap`; v0.17
accepts the full miniscript fragment space supported by md1's wire
format including threshold multisig, inheritance/timelock, and any
policy where miniscript's compile_tr can extract or fall back to NUMS.

### What's new

- **Headline use case:** `md compile 'thresh(2,pk(@0),pk(@1),pk(@2))'
  --context tap` now produces
  `tr(<NUMS-hex>, multi_a(2,@0,@1,@2))` — the canonical 2-of-3
  hardware-wallet multisig pattern via auto-NUMS internal key.
- **Inheritance pattern:** `md compile 'or(pk(@0),and(pk(@1),older(N)))'
  --context tap` produces `tr(@0, and_v(v:pk(@1), older(N)))` —
  miniscript extracts `@0` as the internal key; the timelocked branch
  becomes the script-path leaf.
- **New flag:** `--unspendable-key <KEY>` on `md compile` and
  `md encode --from-policy`. Tap-context-only fallback hint passed
  to miniscript's `compile_tr`. Defaults to BIP-341 NUMS H-point when
  omitted (auto-NUMS). Rejected for `--context segwitv0` with a
  clear error message; rejected when empty or used without
  `--from-policy` on the encode subcommand.
- **md-cli walker extension:** `walk_miniscript_node` now handles
  `Terminal::AndV`, `Terminal::Older`, `Terminal::Verify`. md-codec
  already encoded the corresponding tags; md-cli is now wired to
  produce them from miniscript's policy-compiler output.
- **NUMS recognition:** `walk_tr` detects the BIP-341 NUMS H-point in
  the internal-key position and emits `Tag::TrUnspendable` per the
  canonicalization invariant. Other literal x-only hex internal keys
  are rejected with a clear error pointing the user to either an
  `@N` placeholder or the BIP-341 NUMS H-point.
- **Decode-side render:** `format/text.rs::render_node` now handles
  the new tags (`Tag::TrUnspendable`, `Tag::AndV`, `Tag::Verify`,
  `Tag::Older`) so descriptors reassembled from md1 phrases render
  back to BIP-388 template strings.

### What's removed

- The `"v0.15 cli-compiler only supports single-key tap policies..."`
  error path in `compile.rs`. Multi-key tap policies are now first-
  class.
- The `walk_tap_tree_v0_15` function name (renamed to `walk_tap_tree`;
  multi-branch `{a,b}` support remains a v0.18+ followup).

### What didn't change

- Existing single-key tap behavior (`pk(@N)` → `tr(@N)` extract-first).
- Existing segwitv0 behavior.
- Wire-format compatibility for any `Tag::Tr` payloads.

### Out of scope (deferred to v0.17.1+)

- End-to-end round-trip integration test for `encode --from-policy`
  via `decode`; blocked on md-cli's pre-existing canonicity gate.
  Filed as `v0.17.1-from-policy-round-trip-integration` in
  `design/FOLLOWUPS.md`.
- Multi-branch `{a,b}` brace syntax in `tr()` script trees. miniscript's
  policy compiler does not emit this shape from any known policy;
  hand-written templates with `{a,b}` are rejected with an actionable
  v0.18+ followup error message.
- Other miniscript terminals (AndB, AndOr, OrB, OrC, OrD, OrI, After,
  hashes). md-codec already encodes them all; md-cli's walker bridges
  three (AndV, Older, Verify) in v0.17 — sufficient for the inheritance
  / timelock pattern. Adding the rest is a v0.18+ incremental walker
  expansion.

## md-codec [0.16.2] — 2026-05-07

Audit-cycle close-out release. **No library API or wire-format change.**
Closes the v0.7.1 (toolkit-wide) audit-cycle for md-codec; pinned the
single net-new BIP test vector identified by the Phase 0 audit matrix
and reclassified the remainder.

### What's new

- `crates/md-codec/tests/wallet_policy.rs::bip388_388_2_sh_wpkh_bip49_template_shape_round_trip`:
  one new test, citing [BIP-388 §Test Vectors][bip388-tv] policy 388.2
  (`sh(wpkh(@0/<0;1>/*))`, BIP-49 nested-segwit single-sig). Pins the
  template-shape encode→decode round-trip with a populated
  `m/49'/0'/0'` `path_decl`. The spec's exact xpub byte-pin
  (`[6738736c/49'/0'/1']xpub6Bex1...`) is OUT-OF-SCOPE-PER-SPEC at this
  layer because BIP-388 ships no underlying seed.
- `design/agent-reports/v0_7_1-bip-test-vector-audit-matrix.md`
  Discoveries section updated: Discovery #4 records that corpus drift
  discipline is GREEN (asserted via `diff -r` byte-identity in
  `md-cli/tests/vector_corpus.rs`, functionally equivalent to and
  stronger than SHA-256 pinning), resolving the Phase 0 AMBIGUOUS flag
  on `tests/vectors/manifest.rs` SHA-pin posture without escalation.
- BIP-380 §Test Vectors row 380.1 reclassified
  OUT-OF-SCOPE-PER-LAYER for md-codec: the library has no
  descriptor-string emit surface (descriptor-string emission lives in
  md-cli, rust-miniscript-backed). Transitive coverage chain
  documented in the matrix.

### What didn't change

- Library public API. v0.11 wire format. BCH primitives.
- All format identity computations (PolicyId, EncodingId,
  TemplateId, ChunkSetId).
- The 9-fixture `tests/vectors/` corpus tree.

### Audit-cycle byproduct (md-cli)

- `md_cli::error::CliError::Compile` gains `#[allow(dead_code)]` with
  a doc-comment explaining it's a feature-gated reserved variant
  (constructed only under `cli-compiler`). Closes a latent
  `-D dead-code` clippy regression that surfaced when clippy was run
  with `-D warnings` on default features.

### BIP conformance posture

md1's BCH plumbing is BIP-93-derived but **not** BIP-93-bit-identical
(distinct NUMS target residue + HRP-mixing per `crates/md-codec/src/bch.rs`).
BIP-93 vectors MUST NOT be pinned as conformance vectors; this is
spec-level by design and documented in the audit matrix
(`design/agent-reports/v0_7_1-bip-test-vector-audit-matrix.md` §BIP-93).

[bip388-tv]: https://github.com/bitcoin/bips/blob/master/bip-0388.mediawiki#test-vectors

## md-cli [0.1.1] — 2026-05-03

Pure cleanup release. **No CLI behavior change.** Closes 11 v0.16.x-tier
FOLLOWUPS opened by the md-cli extraction PR review cycle: 10 resolved
with code/doc fixes, 1 closed as `wont-fix` (process-audit record only).

### What's new

- `md vectors` default `--out` directory is now CWD-independent. It
  resolves from `concat!(env!("CARGO_MANIFEST_DIR"), "/../md-codec/tests/vectors")`
  instead of the literal `"crates/md-codec/tests/vectors"`, so the
  command works from any CWD, not just the workspace root.
- `crates/md-cli/Cargo.toml` now declares `readme = "README.md"`,
  `homepage`, and `documentation` publish-cycle fields.
- `md-codec` path dep gains `version = "0.16.1"` so `cargo publish` will
  accept the manifest (path-only deps are rejected at publish time).
- Workspace deps `bitcoin` and `bip39` (the actually-shared deps between
  md-codec and md-cli) are lifted to `[workspace.dependencies]`. Both
  crates inherit via `workspace = true`. Eliminates version-drift risk.
- New `crates/md-cli/README.md` with install instructions, subcommand
  reference, network selection notes, and feature flags.

### What didn't change

- Library API (md-codec). Wire format. CLI behavior, exit codes, output
  format. Test count. The `[[bin]] name = "md"` target.

## md-codec [0.16.1] — 2026-05-03

Pure cleanup release. **No library API or wire-format change.** Pairs
with md-cli 0.1.1 above; closes the same FOLLOWUPS batch.

### What's new

- `description` no longer claims "with `md` CLI" — md-codec is
  library-only as of 0.16.0; the trailing clause was misleading.
- `categories` drops `"command-line-utilities"` for the same reason.
- `bitcoin` and `bip39` direct deps now inherit from the workspace via
  `workspace = true` (workspace `[workspace.dependencies]` block lifted
  the version pins).

### What didn't change

- Library public API (`pub use`s and `pub mod`s in `lib.rs`).
- v0.11 wire format and BCH primitives.
- All format identity computations (PolicyId, EncodingId, TemplateId).

## md-cli [0.1.0] — 2026-05-03

Initial release. The `md` binary and its source tree (`cmd/`, `format/`,
`parse/`, `compile.rs`, `error.rs`, `main.rs`) were extracted from
`md-codec` 0.15.2; see md-codec [0.16.0] entry below for the breaking
change on the producing side. The `json` and `cli-compiler` feature flags
carry over from md-codec verbatim:

- `default = ["json"]` — `--json` output paths and JSON vector emission
  build by default.
- `cli-compiler` (opt-in) — gates the `compile` subcommand and
  `encode --from-policy` via `miniscript/compiler`.

No CLI behavior change vs. md-codec 0.15.2. The binary still identifies as
`md` (clap is configured with `#[command(name = "md")]` in `main.rs`); the
`--version` output drops from `md 0.15.2` to `md 0.1.0` because clap derives
the version number from the producing crate's `CARGO_PKG_VERSION`, which
is now md-cli's `0.1.0`.

## md-codec [0.16.0] — 2026-05-03

Library-only release. The `md` binary and the `cli`, `cli-compiler`, and
`json` features have been extracted to a new `md-cli` crate (see md-cli
[0.1.0] entry above). No wire-format change; no library API removal.

### Breaking changes

- `cargo install md-codec` no longer ships an `md` binary. Install
  `md-cli` instead: `cargo install md-cli`.
- The `cli`, `cli-compiler`, and `json` Cargo features are gone from
  md-codec; downstream consumers using `default-features = false,
  features = ["cli", ...]` must migrate to depending on `md-cli`.
- Optional dependencies `clap`, `anyhow`, `miniscript`, `regex`, `serde`,
  `serde_json` are no longer in md-codec's dependency graph.

### Unchanged

- Library public API (`pub use`s and `pub mod`s in `lib.rs`).
- v0.11 wire format and BCH primitives.
- All format identity computations (PolicyId, EncodingId, TemplateId).

## [0.15.2] — 2026-05-03

Pure cleanup release. No behavior changes; library API and wire format unchanged.

### Fixed (deferred-LOW close-out from v0.15.1 reviews)

- `parse_key`'s `bitcoin::Network` match is now exhaustive, including
  `Testnet4` (added in bitcoin 0.32.x). Future bitcoin crate variants
  become a compile error rather than silently routing to the testnet
  xpub-version path. (`v0.15.1-phase-2-low-2`)
- `cmd::address::build_descriptor` adds a defense-in-depth zero-arg
  guard that returns `CliError::BadArg` (exit 2) if clap's
  `ArgGroup::required(true)` ever fails to block invocation without
  positional phrases or `--template`. (`v0.15.1-phase-3-low-1`)
- `tests/cmd_address.rs` adds an `account_xpub_testnet(path)` wrapper
  matching the v0.15.1 SPEC text. (`v0.15.1-phase-4-low-1`)
- `cmd::address::run` adds a `let _ = args.network_str;` suppressor
  alongside the existing `args.json` suppressor for the no-`json`-feature
  build path. (`v0.15.1-phase-5-low-1`)

### Closed as wont-fix

- `--force-long-code` remains a documented no-op; long-code mode was
  dropped in v0.12.0 and the flag is forward-compat scaffold. Intent
  now annotated inline at the call site. (`v0.15.1-phase-2-low-1`)
- `#[allow(dead_code)]` on `ABANDON_TPUB_DEPTH4_BIP48` is required in
  test builds; the v0.15.1 review claim that the `#[cfg(test)]`
  enclosure made it redundant was a false positive (verified by
  removing the allow and observing the lint fire under
  `cargo clippy --all-targets -D warnings`). Intent annotated inline.
  (`v0.15.1-phase-1-low-1`)
- The v0.15.1 `--json` arg row in the address arg-semantics SPEC table
  was already present; the v0.15.1 spec-l2 finding was a false positive.
  No code change. (`v0.15.1-spec-l2-address-json-arg-row`)

### Unchanged

- Library API. Wire format. Public `md_codec::*` exports. CLI behavior.
- Test count (365 with-`cli-compiler`; 357 without).

## [0.15.1] — 2026-05-03

### Added

- `md address` subcommand: derive bitcoin addresses from a
  wallet-policy-mode descriptor. Accepts either md1 phrases or a
  template + `--key @i=XPUB` (same shape as `md encode`). Args:
  `--chain N` / `--change`, `--index N`, `--count K` (clap-clamped to
  `1..=1000`), `--network mainnet|testnet|signet|regtest`, `--json`.
- `--network` flag on `md encode` and `md verify` accepting
  `mainnet|testnet|signet|regtest` (default `mainnet`). Routes
  xpub-version validation in `parse_key` between the BIP 32 mainnet
  (`0488B21E`) and testnet (`043587CF`) version bytes; the testnet
  bytes also cover signet and regtest per BIP 32.
- `encode --json` always emits a top-level `network` field carrying
  the CLI vocabulary string (`"mainnet"` / `"testnet"` / `"signet"` /
  `"regtest"`). Lets a script piping `encode --json` into `address --json`
  preserve the user's chosen network without a separate flag.
- Insta snapshots for `address --json` mainnet receive 0..=2, mainnet
  change/0, and testnet receive 0.

### Unchanged

- Library API. Wire format. Public `md_codec::*` exports.

## [0.15.0] — 2026-05-03

### Added

- `md` CLI binary with seven subcommands: `encode`, `decode`, `verify`,
  `inspect`, `bytecode`, `vectors`, `compile`.
- `--json` output on `encode`, `decode`, `inspect`, `bytecode`, and `compile`
  (schema `md-cli/1`). `verify` reports via exit code (0/1) instead.
- Help-text drift harness (`tests/help_examples.rs`) — every subcommand's
  worked example is asserted byte-equal against actual stdout in CI.
- Vectors corpus generator — `md vectors` regenerates 10 deterministic
  test fixtures; CI fails on drift.
- New Cargo features: `cli` (default), `json` (default), `cli-compiler`
  (opt-in).
- New deps: `clap`, `anyhow`, `regex`, `miniscript = "13.0.0"` (gated on
  `cli`); `serde`, `serde_json` (gated on `json`).

### Unchanged

- Wire format. Library `Error` enum. Public `md_codec::*` exports.

## [0.10.1] — 2026-04-29

Closes the v0.10.0 Tier 2 KIV walk stub
([`v010-p3-tier-2-kiv-walk-deferred`](design/FOLLOWUPS.md)). The 4-tier
per-`@N`-path precedence chain in
`WalletPolicy::placeholder_paths_in_index_order` now wires up Tier 2 to
walk `inner.template().iter_pk()` and `inner.key_info()` in lockstep,
extracting per-`@N` origin paths in placeholder-index order from the
underlying descriptor.

### Required

This release depends on the fork accessors
`WalletPolicy::template()` and `WalletPolicy::key_info()`, landed
upstream as [apoelstra/rust-miniscript#2](https://github.com/apoelstra/rust-miniscript/pull/2)
and consumed via the workspace `[patch]` block.

### Behavior change

Concrete-key descriptors with divergent per-`@N` origin paths now
correctly emit `Tag::OriginPaths` (header bit 3 = 1, byte[1] = 0x36).
v0.10.0 silently flattened these to `Tag::SharedPath` via the Tier 3
fallback — a known v0.10.0 limitation that Tier 2 stubbing left intact.
The flagship Tier 2 case is `wsh(sortedmulti(2,
[fp1/m/48'/0'/0'/2']xpub_A/**, [fp2/m/48'/0'/0'/100']xpub_B/**))`-style
inputs: parsing as a `WalletPolicy` and re-encoding now preserves the
divergent origin paths instead of collapsing to a shared path.

### Wire-format compatibility

- v0.10.0 decoders can decode v0.10.1 encodings — the wire format does
  not change; v0.10.1 only widens the set of inputs that flow through
  the existing `Tag::OriginPaths` path.
- v0.10.0 encodings remain byte-identical when their input policies
  happen to fit Tier 0/1/3 (i.e., everything except the freshly-parsed
  concrete-key divergent-path case the stub silently flattened).
- Multipath-shared `@N` (same placeholder appearing at multiple AST
  positions, e.g. via `<2;3>` ranges): subsequent AST positions for the
  same placeholder MUST agree on origin path (BIP 388 invariant). If
  they disagree or have missing origin info, Tier 2 falls through to
  Tier 3.

### Internal — Tier 2 dummy-key safety

`from_bytecode` materializes its result with dummy keys whose own origin
paths would otherwise leak into a re-encoding via the new Tier 2 walk.
The chain skips Tier 2 when `decoded_shared_path` is `Some` (the marker
that `key_info` is dummy-populated rather than holding real keys), which
preserves the v0.10.0 round-trip behavior for SharedPath-decoded policies
exactly. (`decoded_origin_paths == Some` short-circuits at Tier 1 above
the Tier 2 check; both decode paths are therefore covered.)

### FOLLOWUPS

- `v010-p3-tier-2-kiv-walk-deferred` — closed.

## [0.10.0] — 2026-04-29

Closes the headline mk1-surfaced FOLLOWUPS item
[`md-per-at-N-path-tag-allocation`](design/FOLLOWUPS.md). v0.10 admits
**per-`@N` divergent origin paths** in BIP 388 wallet policies via a new
`Tag::OriginPaths = 0x36` block, gated by header bit 3 (reclaimed from
the v0.x ≤ 0.9 reserved range). v0.x ≤ 0.9 SharedPath-only encodings
remain byte-identical; new OriginPaths-using encodings need v0.10+
decoders. Test-vector corpora regenerate under family token
`"md-codec 0.10"`.

### Why a wire-format break?

v0.x ≤ 0.9 silently flattened policies with divergent per-`@N` origin
paths to a single shared path, losing information. The result was that
`decode(encode(p))` could differ from `p` for any policy where cosigners
derived xpubs from different paths — a real-world case for any multisig
with cosigners using distinct BIP 48 accounts. v0.10 fixes this with a
new `Tag::OriginPaths` block. Existing shared-path encodings remain
byte-identical (header `0x00` and `0x04` valid; bit 3 stays `0` for the
shared-path case); divergent-path policies now round-trip correctly and
produce correct (different) `PolicyId`s. The cost of the break is
bounded — header bit 3 reclaim narrows the reserved-bits mask from
`0x0B` to `0x03`, and the only API surfaces that change are
`BytecodeHeader::new_v0(bool)` → `new_v0(bool, bool)` and `encode_path`
gaining a `Result` return — and the value is high (correct encoding of
divergent-path policies, closing a silent path-divergence drop).

### Added

- `Tag::OriginPaths = 0x36` block for per-`@N` divergent path
  declarations. Dense encoding (count-prefixed; one path-decl per `@N`
  in placeholder-index order; no deduplication). See BIP draft
  §"Per-`@N` path declaration".
- Header bit 3 (`0x08`) reclaimed as the OriginPaths flag (parallel to
  bit 2 = Fingerprints). `RESERVED_MASK` narrows from `0x0B` to `0x03`.
- `MAX_PATH_COMPONENTS = 10` cap enforced uniformly on `Tag::SharedPath`
  and `Tag::OriginPaths` explicit-form path declarations. Defense-in-
  depth; aligns with mk1 SPEC §3.5; no real-world BIP path family
  exceeds 6 components.
- `WalletPolicy::decoded_origin_paths: Option<Vec<DerivationPath>>`
  field for round-trip stability when `from_bytecode` decoded a
  `Tag::OriginPaths` block.
- `EncodeOptions::origin_paths: Option<Vec<DerivationPath>>` Tier 0
  override for deterministic test-vector generation.
- `EncodeOptions::with_origin_paths(...)` builder method.
- `PolicyId::fingerprint() -> [u8; 4]` short-identifier API. Top 32
  bits as a 4-byte array, parallel to BIP 32 master-key fingerprints.
  Renders as 8 lowercase hex characters; offered as a minimal-cost
  display alternative to the 12-word PolicyId phrase.
- `md encode --policy-id-fingerprint` CLI flag. Additive: prints the
  freshly-computed PolicyId in its 4-byte / 8-hex-char short form
  (`0x{:08x}`, via `PolicyId::fingerprint()`) on a second line after
  the existing 12-word phrase. Use cases: CLI scripts, log lines, and
  minimal-cost engraving anchors for users who don't want the full
  phrase.
- BIP draft §"Per-`@N` path declaration", §"PolicyId types"
  (Type 0/Type 1 typology), §"Authority precedence with MK"
  (cross-reference to mk1 BIP).
- BIP draft path-component-cap statement under §"Explicit path
  encoding".
- BIP draft §"Policy identifier (Tier 3)" engraving language softened
  from "optionally engraved" to MAY-engrave with explicit fingerprint
  alternative.

### Changed

- `BytecodeHeader::new_v0(bool)` → `new_v0(bool, bool)` — gains
  `origin_paths: bool` argument. **Public-API break.** See
  `MIGRATION.md` for sed snippet.
- `encode_path(&DerivationPath) -> Vec<u8>` →
  `encode_path(&DerivationPath) -> Result<Vec<u8>, Error>` — surfaces
  `Error::PathComponentCountExceeded` when the path exceeds
  `MAX_PATH_COMPONENTS = 10`. **Public-API break.** Symmetric change
  on `encode_declaration`.
- `md encode --fingerprint <@INDEX=HEX>` →
  `md encode --master-key-fingerprint <@INDEX=HEX>`. **CLI break.**
  The renamed flag still embeds BIP 32 master-key fingerprints into
  the bytecode's fingerprints block; the more explicit name
  disambiguates from the new `--policy-id-fingerprint` output flag.
  No deprecation alias — pre-v1.0 break freedom.
- BIP draft tag table: `0x36` no longer in the reserved range; reserved
  range narrows to `0x37`–`0xFF`.
- BIP draft bytecode header table: bit 3 documented as the
  v0.10+ OriginPaths flag.

### New error variants

- `BytecodeErrorKind::OriginPathsCountTooLarge { count, max: 32 }` —
  bytecode-layer structural error: count byte is zero or exceeds the
  BIP 388 placeholder cap of 32.
- `Error::OriginPathsCountMismatch { expected, got }` — policy-layer
  semantic error: bytecode count doesn't match the tree's actual
  placeholder count after parse.
- `Error::PathComponentCountExceeded { got, max: 10 }` — applies to
  both `Tag::SharedPath` and `Tag::OriginPaths` when an explicit-form
  path-decl declares more than 10 components.

(`Error` is `#[non_exhaustive]`; adding variants is API-additive, not
breaking.)

### Wire format

- v0.10+ valid header bytes: `0x00`, `0x04`, `0x08`, `0x0C`. (v0.x ≤
  0.9 was `0x00`, `0x04`.)
- v0.x ≤ 0.9 SharedPath-only encodings remain byte-identical (header
  bit 3 stays `0`; family token roll alone doesn't churn the bytes for
  these vectors).
- v0.10 OriginPaths-using encodings are NEW; v0.x ≤ 0.9 decoders
  reject them via `Error::ReservedBitsSet` (intended forward-compat).
- Encoder rule: emit `Tag::SharedPath` if all `@N` paths agree, emit
  `Tag::OriginPaths` otherwise. Pure function of policy state;
  round-trip stable.
- Test-vector corpora (`v0.1.json` + `v0.2.json`) regenerated;
  family-token rolls `"md-codec 0.9"` → `"md-codec 0.10"`. New positive
  vector `o1_sortedmulti_2of3_divergent_paths` (and optional `o2`/`o3`)
  exercising `Tag::OriginPaths`. New negative vectors covering each
  new error variant.

### FOLLOWUPS closed

- `md-per-at-N-path-tag-allocation` — the headline mk1-surfaced item;
  closed by allocating `Tag::OriginPaths = 0x36` and the per-`@N`
  encoder/decoder pipeline.
- `cli-policy-id-fingerprint-flag` — closed in-cycle by adding the
  `md encode --policy-id-fingerprint` flag and renaming the existing
  `md encode --fingerprint` to `--master-key-fingerprint` (the naming
  conflict the deferral cited).
- `bip-byte-layout-examples-stale-v0_6-renumber` — closed in-cycle by
  sweeping stale `Tag::Placeholder = 0x32` and `Tag::SharedPath = 0x33`
  references in the BIP byte-layout examples (correct values for v0.6+:
  `0x33` and `0x34`); also fixed a stale `Tag::Multi = 0x19` reference
  (correct: `0x08`) in the same example.

### FOLLOWUPS deferred

- `v010-p3-tier-2-kiv-walk-deferred` — the Tier 2 KIV walk in the
  encoder per-`@N`-path precedence chain is currently stubbed; the
  Tier 0 (`opts.origin_paths` override) and Tier 1
  (`decoded_origin_paths` round-trip) cover all current use cases. v0.11
  follow-up.

### MSRV

Unchanged: 1.85.

## [0.9.1] — 2026-04-29

Patch-level housekeeping. Three small pre-existing items closed; no
functional change, no public-API change, no wire-format change. Test-
vector corpus byte-identical to v0.9.0 (validates the `MAJOR.MINOR`-only
family-generator design — patch bumps don't churn vector SHAs).

### Added

- `rust-toolchain.toml` pinning the compiler to `1.85.0` (matches CI's
  `dtolnay/rust-toolchain@1.85.0` action), with `rustfmt`/`clippy`/`rust-docs`
  components and `minimal` profile.
- `.cargo/config.toml` setting `[profile.release]` `codegen-units = 1` and
  `strip = "symbols"` for deterministic release-binary output. No effect
  on dev builds.

These together close phase 1 of the `reproducible-builds` FOLLOWUPS entry
("cheap pins"). Phase 2 (hermetic Nix/Docker build environment + repro-CI)
remains a v1.0 milestone.

### Fixed

- Pre-existing rustdoc references in `crates/md-codec/src/bytecode/path.rs`
  said `Tag::SharedPath` was `0x33`; actual byte value (per
  `bytecode/tag.rs:122`) is `0x34`. The v0.5→v0.6 renumber moved
  `Placeholder → 0x33` and `SharedPath → 0x33 → 0x34` but missed the
  rustdoc sweep. 8 sites updated. No functional change — encoders and
  decoders use `Tag::SharedPath.as_byte()`, which has always been correct.
- Pre-existing rustdoc broken intra-doc-link warning on
  `crates/md-codec/src/policy_compiler.rs:19`
  (`[\`Concrete::compile_tr(unspendable_key)\`]` — the `(unspendable_key)`
  parameter notation isn't valid intra-doc syntax). Dropped the bracket
  link form; kept the code-formatting backticks.

`cargo doc --workspace --all-features --no-deps` now emits zero warnings.

### FOLLOWUPS closed

- `reproducible-builds` (phase 1 only; phase 2 stays open as v1.0 milestone)
- `tag-sharedpath-rustdoc-stale-0x33`
- `policy-compiler-rustdoc-broken-link`

## [0.9.0] — 2026-04-29

Closes three mk1-surfaced FOLLOWUPS items:
[`chunk-set-id-rename`](design/FOLLOWUPS.md),
[`md-path-dictionary-0x16-gap`](design/FOLLOWUPS.md), and
[`path-dictionary-mirror-stewardship`](design/FOLLOWUPS.md). Wire format
unchanged for the rename portion; wire-additive (`0x16`) for the new
testnet BIP 48 P2SH-P2WSH path indicator. Test-vector corpora regenerate
because `GENERATOR_FAMILY` rolls `"md-codec 0.8"` → `"md-codec 0.9"` and
because `expected_error_variant` strings rename in lockstep with code.

### Why a rename, *again*?

v0.8.0 (2026-04-28) renamed `WalletId → PolicyId` to align with BIP 388's
policy-template framing (Tier-3 = "the policy"). That rename mechanically
renamed the chunk-header 20-bit field `ChunkWalletId → ChunkPolicyId` and
two error variants (`WalletIdMismatch → PolicyIdMismatch`,
`ReservedWalletIdBitsSet → ReservedPolicyIdBitsSet`) along with it. On
review for the sibling Mnemonic Key (mk1) BIP submission, this turned out
to be miscategorized: those names belong to the chunk-header sub-domain
and identify a *chunk-set assembly* — not a Policy ID, not a Wallet
Instance ID. v0.9.0 corrects the chunk-header sub-domain to
`ChunkSetId`/`ChunkSetIdMismatch`/`ReservedChunkSetIdBitsSet`. v0.8's
`PolicyId` and `WalletInstanceId` are stable and unchanged. We expect
this to be the last identifier rename in this family.

### Changed (chunk-header field renames)

- `ChunkPolicyId` → `ChunkSetId`
- `PolicyIdSeed` → `ChunkSetIdSeed`
- `EncodeOptions::policy_id_seed` → `EncodeOptions::chunk_set_id_seed`
- `EncodeOptions::with_policy_id_seed(seed)` →
  `EncodeOptions::with_chunk_set_id_seed(seed)` (if/when the builder is
  used; check call sites)
- `Error::PolicyIdMismatch { expected, got }` →
  `Error::ChunkSetIdMismatch { expected, got }`
- `Error::ReservedPolicyIdBitsSet` → `Error::ReservedChunkSetIdBitsSet`
- `ChunkHeader::Chunked.policy_id` field → `chunk_set_id`
- `Chunk.policy_id` field → `chunk_set_id`
- `Verifications.policy_id_consistent` field → `chunk_set_id_consistent`
- BIP §"Wallet identifier" → §"Chunk-set identifier" with a v0.8→v0.9
  naming-note explaining the correction
- Test helpers: `test_wallet_id`, `expected_wallet_id`,
  `chunked_round_trip_max_wallet_id`, `wid_a`/`wid_b` →
  `test_chunk_set_id`, `expected_chunk_set_id`,
  `chunked_round_trip_max_chunk_set_id`, `csid_a`/`csid_b`

`PolicyId`, `PolicyIdWords`, `WalletInstanceId`,
`compute_policy_id_for_policy`, `compute_wallet_instance_id`,
`MdBackup::policy_id()` are intentionally unchanged.

### Added

- Path-dictionary indicator `0x16 = m/48'/1'/0'/1'` (BIP 48 testnet
  P2SH-P2WSH; mirror of mainnet `0x06`). Wire-additive — existing
  decoders rejected `0x16` as an unknown indicator.
- Corpus vector `t1_sh_wsh_testnet_0x16` exercising the new dictionary
  entry via `EncodeOptions::with_shared_path("m/48'/1'/0'/1'")`.
- `design/RELEASE_PROCESS.md` documenting the md1↔mk1 path-dictionary
  lockstep release invariant and standard 16-step release checklist.
- BIP §"Path dictionary" trailing "Cross-format inheritance" paragraph.

### Wire format

- Unchanged for the rename portion (chunk-set identifier is the same
  20-bit field, just spelled differently in code, prose, and JSON).
- Additive for `0x16` (forward-only — old encodings remain valid;
  encodings that select the testnet `m/48'/1'/0'/1'` path now serialize
  as a single `0x16` byte rather than the explicit-path fallback).
- Test-vector corpus JSON files (`v0.1.json` and `v0.2.json`)
  regenerated to absorb the renamed `expected_error_variant` strings,
  the family-token roll to `"md-codec 0.9"`, and (for v0.2) the new T1
  vector. Both SHA pins update.

### FOLLOWUPS closed

- `chunk-set-id-rename` (mk1-surfaced — hard precondition for mk1's BIP
  submission)
- `md-path-dictionary-0x16-gap` (mk1-surfaced)
- `path-dictionary-mirror-stewardship` (mk1-surfaced)

`md-per-at-N-path-tag-allocation` (the fourth mk1-surfaced item) remains
open and is deferred to v1+ pending per-cosigner-path scheduling.

## [0.8.0] — 2026-04-29

Closes [`wallet-id-is-really-template-id`](design/FOLLOWUPS.md). Renames
the 16-byte template-only hash from `WalletId` to `PolicyId` (and all
related identifiers) to reflect what the value actually identifies, and
introduces a new derived `WalletInstanceId` for per-wallet
disambiguation in tools that need it. Wire format byte-identical to
v0.7.x; vector files regenerate because `GENERATOR_FAMILY` rolls
`"md-codec 0.7"` → `"md-codec 0.8"` and JSON schema field names change
in lockstep with the code rename.

### Changed (renames)

The 16-byte hash `SHA-256(canonical_bytecode)[0..16]` covers the BIP
388 wallet-policy ''template'' only — no concrete cosigner xpubs — so
two distinct wallets that share an identical policy template (same
multisig shape and shared path, different cosigner sets) collide on
this value. The "wallet ID" name treated a one-to-many relationship as
one-to-one. Renamed to "Policy ID" to make the template-level scope
explicit.

Identifier renames:

- `WalletId` → `PolicyId`
- `WalletIdSeed` → `PolicyIdSeed`
- `WalletIdWords` → `PolicyIdWords`
- `ChunkWalletId` → `ChunkPolicyId`
- `compute_wallet_id` → `compute_policy_id`
- `compute_wallet_id_for_policy` → `compute_policy_id_for_policy`
- Module `wallet_id` → module `policy_id`
- `Error::WalletIdMismatch` → `Error::PolicyIdMismatch`
- `Error::ReservedWalletIdBitsSet` → `Error::ReservedPolicyIdBitsSet`
- All `wallet_id*` field names → `policy_id*` (e.g.,
  `Verifications::wallet_id_consistent` → `policy_id_consistent`,
  `EncodeOptions::wallet_id_seed` → `policy_id_seed`)
- All "Wallet ID" / "wallet ID" prose strings (CLI output, error
  messages, rustdoc) → "Policy ID" / "policy ID"
- BIP draft section `===Wallet identifier (Tier 3)===` → `===Policy identifier (Tier 3)===`

### Added

- `WalletInstanceId` — new 16-byte derived identifier defined as
  `SHA-256(canonical_bytecode || canonical_xpub_serialization)[0..16]`,
  where `canonical_xpub_serialization` is the concatenation of each
  `@N`-resolved xpub's full 78-byte BIP 32 serialization in
  placeholder-index order. Distinguishes wallets that share a policy
  template but differ in cosigner xpub sets.
- `pub fn compute_wallet_instance_id(canonical_bytecode: &[u8], xpubs: &[Xpub]) -> WalletInstanceId`
  helper. Recovery tools, descriptor-backup verification flows, and
  cross-implementation consistency checks all hash through this
  function.
- BIP draft `===Wallet Instance ID===` section defining the
  computation. Wallet Instance IDs are not carried by any physical card
  — they are recovery-time derivations.
- Three unit tests on `compute_wallet_instance_id`: differs-when-xpubs-
  differ, xpub-order-sensitive, deterministic.

### Notes

- Wire format byte-identical to v0.7.x. Existing MD chunks decode
  unchanged.
- `GENERATOR_FAMILY` rolls `"md-codec 0.7"` → `"md-codec 0.8"`.
- `tests/vectors/v0.1.json` and `tests/vectors/v0.2.json` regenerate;
  v0.2.json `V0_2_SHA256` pin updates:
  - 0.7.3: `4f8afba0cb379e58b9b03cb9397c37a11b4a038a96698664798ab84985dbb8b9`
  - 0.8.0: `b3f4138937a8f129d218c45d8732776c5d9942be72861a8f8a3eed1ddafcae7d`
- `md-signer-compat` not bumped (no API surface changes; it didn't
  reference any of the renamed types).
- MSRV unchanged: 1.85.

### Closes FOLLOWUPS

- `wallet-id-is-really-template-id`

## [0.7.3] — 2026-04-29

Patch release. Three v0.7.x cleanup items closed in one pass.
Wire format byte-identical to v0.7.x; the v0.2.json SHA pin churns
because one negative-vector description string changed from
"(0x08)" → "(0x07)" — the byte itself was already correct since v0.6.

### Changed (visibility tightenings — pre-1.0 zero-users window)

- `bytecode::encode::HISTORICAL_COLDCARD_TAP_OPERATORS`: `pub const`
  → `pub(crate) const`. The only consumer is the same-module
  `validate_tap_leaf_subset` back-compat shim. md-signer-compat
  defines its own `COLDCARD_TAP.allowed_operators` (the canonical
  "current" Coldcard subset); no cross-crate consumer references the
  historical constant. Closes
  `v07-historical-coldcard-const-visibility`.

- `bytecode::decode::decode_tap_miniscript`: `pub(crate)` → `pub(super)`.
- `bytecode::decode::decode_tap_terminal`: `pub(crate)` → `pub(super)`.

  Both functions are exposed solely for the sibling
  `bytecode::hand_ast_coverage` test sub-module. `pub(super)`
  constrains visibility to the `bytecode::` parent (which is
  sufficient) instead of the whole crate. Closes
  `v07-phase2-decode-helpers-pub-super-tightening`.

### Changed (vector description)

- `n_taptree_at_top_level` description string: "Tag::TapTree (0x08)"
  → "Tag::TapTree (0x07)". The byte itself was correct in code (v0.6
  already shifted TapTree to 0x07); only the description and an
  inline comment lagged the byte-shift rework. Vector files
  regenerated; v0.2.json SHA pin updated:

  - 0.7.2: `014006eaf870d4a853e49850f483fe7f884450033fddb443ef5be88aebf99628`
  - 0.7.3: `4f8afba0cb379e58b9b03cb9397c37a11b4a038a96698664798ab84985dbb8b9`

  Closes `v07-n_taptree_at_top_level-description-stale-v05-byte`.

### Notes

- `GENERATOR_FAMILY` stays `"md-codec 0.7"` (token tracks MAJOR.MINOR
  only; patch bumps don't roll it).
- `md-signer-compat` unchanged at `0.1.1`.
- Library API is technically narrower (`pub` → `pub(crate)` is a
  contraction). Pre-1.0 zero-users window makes this safe; the
  reasonable strict-SemVer reading would push to v0.8, but the
  contraction is cosmetic in practice (no consumers reference the
  affected items via the public path).

## [0.7.2] — 2026-04-29

Patch release. Renames the Tap-context fallback parameter on
`policy_to_bytecode` and the corresponding CLI flag on `md from-policy`
to mirror the upstream `Concrete::compile_tr` naming. Surfaced by v0.7.1
real-world smoke testing — the prior `internal_key` name implied
"force this internal key" but the parameter is actually a fallback
hint that upstream uses only when no key can be extracted from the
policy itself.

### Changed (CLI-flag rename)

- `md from-policy --internal-key <KEY>` → `md from-policy --unspendable-key <KEY>`.
  The `cli-compiler` feature shipped 1 day ago in v0.7.0; impact is
  expected to be zero in practice.

### Changed (library — non-ABI-breaking in Rust; doc-only at the call site)

- `policy_compiler::policy_to_bytecode` parameter `internal_key:
  Option<DescriptorPublicKey>` renamed to `unspendable_key:
  Option<DescriptorPublicKey>`. Rust positional arguments don't carry
  the parameter name through the call site, so existing callers compile
  unchanged. Rustdoc rewritten to explicitly describe the precedence
  rule: `compile_tr` first calls `extract_key(unspendable_key)`, which
  prefers a key extracted from the policy; the fallback parameter is
  used only when no extraction is possible.

### Changed (rustdoc)

- `policy_compiler` module-level docs gain a "Tap-context internal key
  — `unspendable_key` semantics" section explaining the upstream
  precedence rule and noting the v0.7.2 rename rationale.
- `Error::PolicyScopeViolation` rustdoc unchanged from v0.7.1; same
  variant is re-used by `policy_to_bytecode` for compiler-output shapes
  MD does not encode.

### Notes

- Wire format byte-identical to v0.7.x. Vector files unchanged.
- `md-signer-compat` not bumped (no changes).
- Closes `v07-from-policy-internal-key-semantic-clarification`.

## [0.7.1] — 2026-04-29

Patch release. 12 housekeeping items closing v0.7.x defensive-cleanup
FOLLOWUPS plus the deferred signer-validate CLI. Wire format and
public library API unchanged from v0.7.0.

### Added

- **NEW binary `md-signer-compat`** in the `md-signer-compat` crate
  (gated behind that crate's default-on `cli` feature). Subcommands:
  - `validate --signer <coldcard|ledger> --bytecode-hex <HEX>`
  - `validate --signer <coldcard|ledger> --string <md1...>...`
  - `list-signers`

  Closes `v07-cli-validate-signer-subset`. The CLI ships in
  md-signer-compat rather than as a `md validate --signer` subcommand
  on the main `md` binary because md-signer-compat already depends on
  md-codec; adding the reverse dep would cycle.
- **NEW pub fn `bytecode::cursor::Cursor::remaining()`** (test-only,
  `#[cfg(test)]`) — slice of unconsumed input. Used by the
  decoder-arm tests' trailing-sentinel pattern.
- **NEW `test-helpers` cargo feature** on md-codec (default-off):
  exposes `pub mod test_helpers` with `dummy_key_a/b/c()` for
  downstream crates' integration tests.
- **NEW unit test `walker_reports_deepest_violation_first`** —
  regression-pin for the v0.7.0 depth-first leaf-first walker
  semantic refinement (`thresh(1, sha256(H))` with empty allowlist
  rejects with `operator == "sha256"`, not `"thresh"`).

### Changed

- All six `decoder_arm_*` tests in `hand_ast_coverage.rs` now
  assert exact byte consumption via a trailing `0xFF` sentinel
  pattern instead of `cur.is_empty()` — catches under-consumption
  bugs the prior pattern could not.
- `Error::PolicyScopeViolation` rustdoc updated: removes the v0.1-only
  framing, mentions the v0.7+ `policy_to_bytecode` use site.
- `Error::PolicyScopeViolation` Display message: `"policy violates
  v0.1 scope"` → `"policy violates MD encoding scope"`.
- `decode_descriptor` `Tag::TapTree` arm diagnostic now formats the
  byte at runtime (`Tag::TapTree.as_byte()`) so future Tag-byte rolls
  don't desync the diagnostic from the enum.
- `decode_rejects_sh_bare` test renamed to
  `decode_rejects_sh_with_disallowed_inner_tag` and updated to
  exercise `Tag::TapTree` (the v0.6 occupant of byte 0x07) — the
  prior test name and inline byte comment dated to v0.5's `Tag::Bare`.
- `LEDGER_TAP` rustdoc relabelled the variant list as
  "representative subset" and notes the operator union remains
  complete (the cited 7 variants are no longer the full 16, but the
  operator set covers all admitted shapes).
- `validate_tap_tree` rustdoc fixed: `TapTree::leaves()` yields a
  `TapTreeIterItem` struct, not the previously-claimed
  `(depth, leaf_ms)` tuple.
- `or_c_unwrapped_tap_leaf_byte_form` docstring tightened to
  "encoder wire-byte pin only" — the prior text promised a
  decoder-rejection assertion the test body did not perform.
- `md from-policy --context` error message now enumerates all four
  accepted forms (`segwitv0`, `wsh`, `tap`, `tr`).
- Sweep of stale `// 0x32` / `// 0x19` / etc. byte-value comments in
  `tests/{conformance,fingerprints}.rs` (the symbolic refs were
  correct; only the trailing comments dated to v0.5 byte values).
- md-codec internal: `dummy_key_a/b` fixtures consolidated into
  `test_helpers` (one source-of-truth across `hand_ast_coverage` and
  the new shared module).

### Spec

- `design/SPEC_v0_6_strip_layer_3.md` §2.2.1 — new alphabetical
  `Tag → byte` audit-convenience index. Authoritative grouping
  remains §2.2.

### Closes FOLLOWUPS (12)

- `v07-cli-validate-signer-subset`
- `v06-spec-tag-byte-display-table`
- `v07-decode-rejects-sh-bare-rename`
- `v07-stale-byte-annotation-comments`
- `v07-phase2-or-c-unwrapped-test-docstring-drift`
- `v07-ledger-rustdoc-variant-enumeration-incomplete`
- `v07-phase5-policyscopeviolation-rustdoc`
- `v07-phase5-cli-context-error-msg`
- `v07-walker-deepest-violation-pin-test`
- `v07-phase2-decoder-arm-cursor-sentinel-pattern`
- `v07-md-signer-compat-shared-test-key-helpers`
- `v07-taptree-diagnostic-runtime-byte`

### Notes

- Wire format byte-identical to v0.6.x and v0.7.0. Vector files
  unchanged (`GENERATOR_FAMILY` stays `"md-codec 0.7"` since it
  embeds only MAJOR.MINOR).
- `md-signer-compat` crate also bumps from `0.1.0` → `0.1.1`
  (independent versioning).

## [0.7.0] — 2026-04-29

First post-strip-Layer-3 release. Bundles four tracks: test rebaseline,
defensive corpus growth, `md-signer-compat` workspace crate, and policy
compiler wrapper. **Wire format byte-identical to v0.6.x.** Purely additive
public API changes — no breaking changes since v0.6.0.

### Added

- **NEW workspace crate `md-signer-compat`** providing opt-in
  caller-driven validation of MD-encoded BIP 388 wallet policies
  against named hardware-signer subsets:
  - `pub const COLDCARD_TAP: SignerSubset` — Coldcard `firmware/edge`
    `docs/taproot.md` allowed-descriptors set, verified 2026-04-28.
  - `pub const LEDGER_TAP: SignerSubset` — LedgerHQ/vanadium
    `apps/bitcoin/common/src/bip388/cleartext.rs`, verified 2026-04-28.
  - `pub fn validate(subset, ms, leaf_index)` — single-leaf delegation
    to md-codec's `validate_tap_leaf_subset_with_allowlist`.
  - `pub fn validate_tap_tree(subset, tap_tree)` — multi-leaf walker
    threading enumerated DFS-pre-order `leaf_index` through each call.
- **NEW pub function `bytecode::encode::validate_tap_leaf_subset_with_allowlist`**
  (in md-codec) — caller-supplied operator allowlist; the existing
  `validate_tap_leaf_subset` becomes a back-compat shim around the
  new function with `HISTORICAL_COLDCARD_TAP_OPERATORS`.
- **NEW cargo feature `compiler` (default-off)** on md-codec: pulls in
  rust-miniscript's `compiler`. Exposes:
  - `pub enum ScriptContext { Segwitv0, Tap }`.
  - `pub fn policy_to_bytecode(policy, options, script_context, internal_key)`
    — wraps `Concrete::compile`/`compile_tr`, projects to BIP 388 wallet
    policy, and emits MD bytecode. Tap-context internal key is
    caller-supplied (`Option<DescriptorPublicKey>`); `None` defers to
    rust-miniscript's NUMS-unspendable internal-key default.
- **NEW cargo feature `cli-compiler`** (= `cli` + `compiler`): adds
  `md from-policy <expr> --context <tap|segwitv0> [--internal-key <KEY>]`
  CLI subcommand.
- **12 hand-AST defensive tests** in
  `crates/md-codec/src/bytecode/hand_ast_coverage.rs` (`#[cfg(test)]`):
  - `or_c`, `d:`, `j:`, `n:` typing-awkward operators (encoder wire
    bytes pinned + `t:or_c` round-trip).
  - Hash byte-order pin (encode + decode round-trip with asymmetric
    inputs `[0x00..0x1F]` / `[0x80..0x93]`).
  - 6 per-arm decoder tests (multi_a, andor, thresh, after,
    sortedmulti_a, hash256).

### Changed

- **Test rebaseline.** All ~38 tests that pinned v0.5 byte literals
  rebaselined to v0.6 codes using symbolic `Tag::Foo.as_byte()` refs
  where helpful (closes `v06-test-byte-literal-rebaseline`).
- **`validate_tap_leaf_subset` walk order** is now depth-first
  leaf-first: the walker recurses into every Terminal variant's
  children before checking the parent, so the deepest violation is
  reported (more actionable diagnostic). Behaviour-preserving for the
  back-compat shim's allowlist (no test outcome changes).
- **CHANGELOG / MIGRATION discipline:** `[Unreleased]` entries
  consolidated at release time per Plan §9 Q6.

### Notes

- Wire format byte-identical to v0.6.x. Existing chunks decode
  unchanged.
- `GENERATOR_FAMILY` rolls `"md-codec 0.6"` → `"md-codec 0.7"`.
- `tests/vectors/v0.1.json` and `tests/vectors/v0.2.json` regenerate
  with the new family token; `V0_2_SHA256` pin updates once.
- MSRV unchanged: 1.85.

### Closes FOLLOWUPS

- `v06-test-byte-literal-rebaseline`
- `v06-corpus-or-c-coverage`
- `v06-corpus-d-wrapper-coverage`
- `v06-corpus-j-n-wrapper-coverage`
- `v06-corpus-byte-order-defensive-test`
- `v06-plan-targeted-decoder-arm-tests`
- `md-signer-compat-checker-separate-library`
- `md-policy-compiler-feature`
- `v07-tap-leaf-iterator-with-index-coverage`
- `v07-phase2-asymmetric-byte-order-test-inputs`
- `v07-coldcard-multi-a-citation-gap`
- `v07-tap-tree-leaves-docstring-iterator-shape`

### Deferred to v0.7.x

- `v07-cli-validate-signer-subset` — `md validate --signer <name> <bytecode>` CLI track (Plan §9 Q5).
- `v07-decode-rejects-sh-bare-rename`
- `v07-stale-byte-annotation-comments`
- `v07-taptree-diagnostic-runtime-byte`
- `v07-n_taptree_at_top_level-description-stale-v05-byte`
- `v07-historical-coldcard-const-visibility`
- `v07-walker-deepest-violation-pin-test`
- `v07-phase2-decoder-arm-cursor-sentinel-pattern`
- `v07-phase2-or-c-unwrapped-test-docstring-drift`
- `v07-phase2-decode-helpers-pub-super-tightening`
- `v07-ledger-rustdoc-variant-enumeration-incomplete`
- `v07-md-signer-compat-shared-test-key-helpers`

## [0.6.0] — 2026-04-28

The v0.6 release strips MD's signer-compatibility curation layer. MD's scope
is now encoding-only: it serializes any BIP 388 wallet policy losslessly,
without enforcing a hardware-signer-specific operator subset. Whether a given
policy is signable on a given signer becomes a layered concern handled by
tools above MD (wallet software) and below MD (signer firmware).

See [`design/MD_SCOPE_DECISION_2026-04-28.md`](./design/MD_SCOPE_DECISION_2026-04-28.md)
for the full rationale, and [`MIGRATION.md`](./MIGRATION.md#v05x--v060) for
upgrade steps. The BIP draft §"Taproot tree" subset clause is rewritten from
MUST to MAY-informational; a new §"Signer compatibility (informational)"
section frames the responsibility chain.

### Changed (breaking)

- **Tag enum reorganized** (wire-format-breaking): every tap-leaf-bearing
  bytecode regenerates. `Tag::TapTree` 0x08 → 0x07 (adjacent to `Tr=0x06`);
  multisig family contiguous at 0x08-0x0B (Multi 0x08, SortedMulti 0x09,
  MultiA 0x0A, NEW SortedMultiA 0x0B); wrappers and logical operators shift
  by 2 positions; `Placeholder` 0x32 → 0x33 (byte 0x32 left intentionally
  unallocated to surface v0.5→v0.6 transcoder mistakes); `SharedPath`
  0x33 → 0x34. Constants (False/True), top-level descriptors (Pkh/Sh/Wpkh/
  Wsh/Tr), keys (PkK/PkH/RawPkH), timelocks (After/Older), hashes
  (Sha256/Hash256/Ripemd160/Hash160), and `Fingerprints` byte-identical
  from v0.5.

- **`Tag::Bare` variant DROPPED**: the v0.5 byte 0x07 is reused for
  `TapTree`. `Descriptor::Bare` continues to be rejected by the encoder
  via `PolicyScopeViolation` (unchanged behaviour); only the unused Tag
  variant is gone.

- **`Reserved*` variant range DROPPED** (14 variants at 0x24-0x31):
  descriptor-codec inline-key vendoring is incompatible with MD's BIP-388
  wallet-policy scope. `Tag::from_byte` returns `None` for these bytes in
  v0.6.

- **`Error::TapLeafSubsetViolation` renamed to `Error::SubsetViolation`**:
  variant name presumed Tap-context, but the explicit-call validator
  infrastructure could plausibly extend to Segwitv0 subsets. Field shape
  unchanged (`{ operator: String, leaf_index: Option<usize> }`).

- **Encoder/decoder default validator stripped**: `validate_tap_leaf_subset`
  no longer called by default. Callers depending on this rejection for
  safety must invoke `validate_tap_leaf_subset` explicitly. The function
  is retained as `pub fn` in `bytecode::encode` for opt-in use.

- **`DecodedString.data` field removed** (already shipped in `d79125d`):
  replaced by `pub fn data(&self) -> &[u8]` accessor backed by the
  existing `data_with_checksum: Vec<u8>` field. Migration: `decoded.data`
  → `decoded.data()`.

### Added

- **`Tag::SortedMultiA` (0x0B)** for taproot sorted-multisig. Coldcard's
  `firmware/edge` `docs/taproot.md` and Ledger's `vanadium`
  `apps/bitcoin/common/src/bip388/cleartext.rs` both document this shape;
  rust-miniscript's `VALID_TEMPLATES` test corpus uses it.

- **`BytecodeErrorKind::TagInvalidContext { tag, context }`** structural
  diagnostic used by the decoder catch-all when a Tag is valid in some
  context but not in the expected position (e.g., a top-level descriptor
  tag appearing where a tap-leaf inner is expected). Replaces the v0.5
  default-path `TapLeafSubsetViolation` rejection.

- **17 new positive corpus fixtures** for newly-admitted shapes:
  `sortedmulti_a`, `thresh`, `or_b`, `or_i`, `andor`, all four hash
  terminals, `after`, `a:` and `d:` wrappers, plus Coldcard- and
  Ledger-documented compound shapes (timelocked multisig, recovery
  paths). See `design/SPEC_v0_6_strip_layer_3.md` §6.1 for the full
  list.

### Removed

- 14 `Reserved*` Tag variants (descriptor-codec inline-key forms).
- `Tag::Bare` variant.
- 2 negative corpus vectors (`n_top_bare`, `n_sh_bare`) made redundant
  by the Tag::Bare drop (their semantic intent is covered by
  `n_taptree_at_top_level` and `n_sh_inner_script`).
- 1 negative corpus vector (`n_tap_leaf_subset`) made obsolete by the
  default-validator strip; the round-trip is now covered by the new
  positive vector `tr_sha256_htlc_md_v0_6`.

### Wire format

- v0.5.x-encoded MD strings are NOT decodable under v0.6 (different Tag
  bytes for almost every tap-leaf operator). v0.6 is a clean break;
  pre-1.0 + no users yet means no deprecation cycle.
- Family-stable SHA reset at v0.5.x → v0.6.0 boundary.
  `GENERATOR_FAMILY` rolls `"md-codec 0.5"` → `"md-codec 0.6"`.

### Notes

- MSRV: 1.85 (unchanged)
- Workspace `[patch]` block unchanged (apoelstra/rust-miniscript#1 still open)

### Closes FOLLOWUPS

- `md-scope-strip-layer-3-signer-curation` (master)
- `md-strip-validator-default-and-corpus`
- `md-strip-spec-and-docs`
- `md-tag-space-rework`
- `decoded-string-data-memory-microopt` (already closed in d79125d)
- `v0-6-release-prep-revised` (this release)

### NEW FOLLOWUPS (v0.6+ defensive testing)

- `md-signer-compat-checker-separate-library` (aspirational v0.6+)
- `md-policy-compiler-feature` (future v0.7+)
- `v06-corpus-or-c-coverage` (V-typing constraint workaround needed)
- `v06-corpus-j-n-wrapper-coverage` (typing-awkward wrapper fixtures)
- `v06-corpus-byte-order-defensive-test` (hand-pinned hash byte-order test)

---

## [Unreleased]

(empty — v0.6.0 just shipped; new entries go here)

## [0.5.0] — 2026-04-28

The v0.5 release admits multi-leaf `tr(KEY, TREE)` descriptors per BIP 388
§"Taproot tree". `Tag::TapTree (0x08)` transitions from reserved/rejected to
fully active. Wire format is additive: v0.4.x-shaped inputs (`tr(KEY)` and
single-leaf `tr(KEY, leaf)`) decode byte-identical under v0.5.

See [`MIGRATION.md`](./MIGRATION.md#v04x--v050) for upgrade steps.

### Added
- `tr(KEY, TREE)` multi-leaf TapTree admittance per BIP 388 §"Taproot tree"
- `Tag::TapTree (0x08)` now active (was reserved/rejected since v0.2 Phase D)
- BIP 341 control-block depth-128 enforcement during decode (peek-before-recurse)
- `DecodeReport.tap_leaves: Vec<TapLeafReport>` field (NEW field on existing struct — non-breaking via `#[non_exhaustive]`)
- `TapLeafReport` public struct (`leaf_index`, `miniscript`, `depth`)

### Changed
- `Error::TapLeafSubsetViolation` extended with `leaf_index: Option<usize>` field; variant now `#[non_exhaustive]` so destructure patterns must use `..` (additive — non-breaking for wildcard `match` arms; breaking for field-exhaustive destructures, but no known external consumers)
- `validate_tap_leaf_subset(ms)` → `validate_tap_leaf_subset(ms, leaf_index: Option<usize>)` — public API additive but technically breaking (no known external callers)
- Top-level dispatcher message for `0x08`-at-top-level updated to "TapTree (0x08) is not a valid top-level descriptor; it appears only inside `tr(KEY, TREE)`..."
- `v0.1.json` SHA `6d5dd831d05ab0f02707af117cdd2df5f41cf08457c354c871eba8af719030aa` (was `bb2bcc78835d519c7f7595994c6113ef62c379cee99e4d62288772834d4f1c26` at v0.4.1; only the family generator string changed from `"md-codec 0.4"` → `"md-codec 0.5"` — vector content is byte-identical aside from that one field)
- `v0.2.json` SHA `4206cce1f1977347e795d4cc4033dca7780dbb39f5654560af60fbae2ea9c230` (was `caddad36ecc3893e3aae87a6bb57ff1928ed9d8b8710d05a78a6501dbd1e5770` at v0.4.1; Phase 6 added multi-leaf fixtures and Phase 11 rolled the family generator token from `"md-codec 0.4"` → `"md-codec 0.5"`)
- Family-stable promise resets at v0.5.0: `"md-codec 0.5"` is the new family token. v0.5.x patches will produce byte-identical SHAs.

### Removed
- v0.4 single-leaf-with-non-zero-depth `PolicyScopeViolation` rejection (subsumed by multi-leaf path; theoretical-only, no producer emits this shape)

### Wire format
- v0.4.x-shaped inputs (KeyOnly `tr(KEY)` and single-leaf `tr(KEY, leaf)`) byte-identical
- New: multi-leaf trees emit `[Tr=0x06][Placeholder][key_index][TapTree=0x08][LEFT][RIGHT]` recursive framing

### Notes
- MSRV: 1.85 (unchanged)
- Test count: 634 passing + 0 ignored (was 609 at v0.4.1; +25 net)
- Workspace `[patch]` block unchanged (apoelstra/rust-miniscript#1 still open)

### Closes FOLLOWUPS
- `v0-5-multi-leaf-taptree` — this release.

### Files NEW FOLLOWUPS
- `v0-5-t7-chunking-boundary-misnomer` (v0.5-nice-to-have: rename or tune T7 fixture)
- `v0-5-multi_a-curly-parser-quirk` (deferred: `multi_a` in curly-brace contexts)

---

## [0.4.1] — 2026-04-27

Patch release. Three FOLLOWUPS items closed.

### Spec
- BIP §"Status" line aligned with ref-impl-aware string ("Pre-Draft, AI + reference implementation, awaiting human review"). Closes `p10-bip-header-status-string`.
- BIP §"Why a new HRP?" disclaimer reconciled with collision-vet claim (HRP "subject to formal SLIP-0173 registration" rather than the prior ambiguous "subject to change"). Closes `bip-preliminary-hrp-disclaimer-tension`.

### Test code
- `bch_known_vector_regular` and `bch_known_vector_long` in `crates/md-codec/src/encoding.rs` repinned with hardcoded expected-checksum byte arrays computed via independent Python BIP 93 `ms32_polymod` reference (per `/tmp/compute_bch_md_pins.py` script). Round-trip assertions preserved as defense in depth. Closes `bch-known-vector-repin-with-md-hrp` (v0.3-nice-to-have, deferred from v0.3.0 release).

### Notes
- MSRV: 1.85 (unchanged)
- Test count: 609 passing + 0 ignored (unchanged from v0.4.0; no new tests, just stronger assertions in 2 existing tests)
- Wire format unchanged from v0.4.0; v0.4.x backups round-trip across patches
- v0.2.json SHA `caddad36ecc3893e3aae87a6bb57ff1928ed9d8b8710d05a78a6501dbd1e5770` UNCHANGED — first v0.4.x patch; family-stable promise validated
- v0.1.json SHA `bb2bcc78835d519c7f7595994c6113ef62c379cee99e4d62288772834d4f1c26` UNCHANGED
- Workspace `[patch]` block unchanged (apoelstra/rust-miniscript#1 still open)

### Closes FOLLOWUPS
- `p10-bip-header-status-string`
- `bip-preliminary-hrp-disclaimer-tension`
- `bch-known-vector-repin-with-md-hrp`

## [0.4.0] — 2026-04-27

The v0.4 release adds the three remaining post-segwit BIP 388 surface
descriptor types (`wpkh`, `sh(wpkh)`, `sh(wsh(...))`) per design at
`design/SPEC_v0_4_bip388_modern_segwit_surface.md`. MD remains narrower
than BIP 388 by design — see BIP §FAQ "Why is MD narrower than BIP 388?"
for the rejected-by-design types.

### Added — top-level descriptor types
- `wpkh(@0/**)` — BIP 84 native-segwit single-sig
- `sh(wpkh(@0/**))` — BIP 49 nested-segwit single-sig
- `sh(wsh(SCRIPT))` — BIP 48/1' nested-segwit multisig

### Wire format
- ADDITIVE expansion. v0.3.x-produced strings continue to validate identically.
- v0.4.0-produced strings using new types are rejected by v0.3.x decoders
  with `PolicyScopeViolation`.
- Restriction matrix on `sh(...)` admits only `sh(wpkh)` and `sh(wsh)`;
  legacy `sh(multi/sortedmulti)` permanently EXCLUDED (see BIP §FAQ).
- HRP `md`, header bits, tag space ALL unchanged from v0.3.

### Test vectors
- `crates/md-codec/tests/vectors/v0.1.json` regenerated; new SHA-256: `bb2bcc78835d519c7f7595994c6113ef62c379cee99e4d62288772834d4f1c26`
  (changed only because family token bumps; no fixture content changes)
- `crates/md-codec/tests/vectors/v0.2.json` regenerated with v0.4 fixtures + new family token; new SHA-256: `caddad36ecc3893e3aae87a6bb57ff1928ed9d8b8710d05a78a6501dbd1e5770`
- Family-stable promise resets at v0.4.0: `"md-codec 0.4"` is the new family token. v0.4.x patches will produce byte-identical SHAs.

### CLI
- `md encode <policy>` now accepts `wpkh`, `sh(wpkh)`, `sh(wsh)` policies.
- `--path bip48-nested` (NEW) maps to indicator `0x06`.

### Notes
- MSRV: 1.85 (unchanged)
- Test count: 609 passing + 0 ignored (was 565 at v0.3.0 baseline)
- Repository URL: unchanged
- Workspace `[patch]` block: unchanged (still waiting on apoelstra/rust-miniscript#1)

### Closes FOLLOWUPS
- `v0-4-bip-388-surface-completion` — this release.

### Files NEW FOLLOWUPS
- `v0-5-multi-leaf-taptree` (deferred BIP 388 surface item)
- `legacy-pkh-permanent-exclusion` (wont-fix)
- `legacy-sh-multi-permanent-exclusion` (wont-fix)
- `legacy-sh-sortedmulti-permanent-exclusion` (wont-fix)

## [0.3.0] — 2026-04-27

The v0.3 release renames the project from "Wallet Descriptor Mnemonic" (WDM) to "Mnemonic Descriptor" (MD). The shorter name better matches Bitcoin spec naming conventions (compare BIP 93's `ms` HRP for codex32). This is a wire-format-breaking change because the HRP enters the polymod via HRP-expansion.

See [`MIGRATION.md`](./MIGRATION.md#v02x--v030) for upgrade steps.

### Breaking — wire format

- **HRP**: `wdm` → `md`. Strings starting with `wdm1...` are no longer valid v0.3.0 inputs. HRP-expansion bytes change from `[3, 3, 3, 0, 23, 4, 13]` (length 7) to `[3, 3, 0, 13, 4]` (length 5).
- **Test vectors regenerated**:
  - `crates/md-codec/tests/vectors/v0.1.json` — new SHA-256: `aac3677fd84f06915c7bb5148a25ed80c399daa4f9bf56c8052ed84f83c9b71b`
  - `crates/md-codec/tests/vectors/v0.2.json` — new SHA-256: `18804929d54f94fe4b83a135f3e53d3a26b6ae3565729970ce02ef38f74e9909`
  - Family-stable promise resets at v0.3.0: `"md-codec 0.3"` is the new family token. Future v0.3.x patches will produce byte-identical SHAs (per the design from v0.2.1).

### Breaking — crate identifiers

- **Crate package**: `wdm-codec` → `md-codec`. Update `Cargo.toml` dependency.
- **Library**: `wdm_codec` → `md_codec`. Update `use` statements.
- **CLI binary**: `wdm` → `md`. Update CLI invocations.
- **Format name**: "Wallet Descriptor Mnemonic" (WDM) → "Mnemonic Descriptor" (MD).
- **Type renames**: `WdmBackup` → `MdBackup`; `WdmKey` → `MdKey`.
- **Constant renames**: `WDM_REGULAR_CONST` → `MD_REGULAR_CONST`; `WDM_LONG_CONST` → `MD_LONG_CONST`.

### BIP rename

- BIP filename: `bip/bip-wallet-descriptor-mnemonic.mediawiki` → `bip/bip-mnemonic-descriptor.mediawiki`.
- BIP title: "Wallet Descriptor Mnemonic" → "Mnemonic Descriptor".
- §"Payload" gains an explicit normative MUST clause for malformed-payload-padding rejection (carried from v0.2.3).
- §"Checksum" HRP-expansion bytes recomputed for HRP `md`.

### Notes

- **MSRV: 1.85** (unchanged)
- **Test count**: 565 passing (unchanged from v0.2.3 baseline; identifier renames preserved test count)
- **Repository URL**: unchanged at `https://github.com/bg002h/descriptor-mnemonic`
- **Past releases** `wdm-codec-v0.2.0` through `v0.2.3` remain published with deprecation banners on their GitHub Release notes (see Phase 10 of the rename); tags untouched

### HRP collision vet

Pre-flight vet against SLIP-0173 + Lightning + Liquid + codex32 + Nostr + Cosmos + general web search confirmed `md` is unregistered and unused as a bech32 HRP. Defensive SLIP-0173 PR planned post-release (`slip-0173-register-md-hrp` follow-up).

### Workspace `[patch]` block

Still ships unchanged (waiting on `apoelstra/rust-miniscript#1`); same downstream UX as v0.2.x.

## [0.2.3] — 2026-04-27

Audit-of-audit closure. Patches the two findings caught during the v0.2.2 retrospective on whether the v0.2.1 audit itself generated items that should have been filed in `design/FOLLOWUPS.md`. Wire format unchanged from v0.2.0/v0.2.1/v0.2.2; v0.2.x backups round-trip across all four patch releases. **No `MIGRATION.md` changes required.**

### Spec

- **BIP §"Payload" gains an explicit normative MUST clause** for the malformed-payload-padding rejection. v0.2.2 fixed the decoder panic and pinned the structured-error path in `tests/conformance.rs`, but the BIP only said "padding enabled on the encode side; reversed on decode" — a phrasing that admitted the v0.2.1 panic interpretation. The new paragraph names the rejection (`Error::InvalidBytecode { offset: 0, kind: BytecodeErrorKind::MalformedPayloadPadding }` in the reference impl) and requires cross-implementations to surface a semantically equivalent rejection that is distinguishable from generic checksum failure and from generic bytecode-parse failure. This is what a second-implementer needs to find by skim-reading the spec rather than by reading the reference impl's source.

### Changed

- **4 panic-style test sites in `crates/wdm-codec/src/bytecode/decode.rs` brought into style-consistency** with the rest of the file's `assert!(matches!(...))` pattern. The previous `match { Ok => round_trip; Err(SpecificKind) => {} Err(other) => panic!(...) }` shape collapsed each Err arm pair into a single `Err(e) => assert!(matches!(e, ...))`, preserving the inline rationale comments. Test behavior unchanged. Sites: `decode.rs:992/1186/1202/1234` (now consolidated).

### Notes

- **MSRV: 1.85** (unchanged)
- **`v0.2.json` SHA `b403073b…` UNCHANGED** — second consecutive v0.2.x patch with no SHA migration. The family-stable generator design from v0.2.1 continues to deliver byte-identical regen across patches.
- **Test count**: 565 passing (unchanged from v0.2.2; the 4 decode.rs sweeps preserved test semantics)
- **Workspace `[patch]` block** still ships unchanged (waiting on `apoelstra/rust-miniscript#1`)

### Audit-of-audit closure

After v0.2.2 shipped, the user asked whether the v0.2.1 full code audit had itself generated items that should have been added to FOLLOWUPS but were silently acknowledged. Two slipped items were caught:
- `bip-payload-padding-must-clause` (v0.2-nice-to-have): BIP needed an explicit MUST clause to match the structured rejection added in v0.2.2 — closed by the §"Payload" paragraph above.
- `audit-decode-rs-panic-style-consistency` (v0.3-nit, pulled forward): 4 verbose panic-match sites in `decode.rs` tests — closed by the `assert!(matches!(...))` consolidation above.

The audit-of-audit pattern (residual-nits sweep after audit closure) has now caught two real cases where audits generated dropped items, validating it as part of the post-audit workflow.

## [0.2.2] — 2026-04-28

Security + audit-followup patch. Closes the one BLOCKER from the v0.2.1 full code audit (`design/agent-reports/v0-2-1-full-code-audit.md`) plus the audit's IMPORTANT and NIT findings. Wire format unchanged from v0.2.0/v0.2.1; v0.2.x backups remain valid v0.2.2 inputs and vice versa. **No `MIGRATION.md` changes required.**

### Security

- **Decoder no longer panics on hostile input.** A crafted Long-code WDM string (93 5-bit symbols ending with a non-zero low bit + a legitimate Long-code BCH checksum) passed Stage 2 of decode and panicked at Stage 3 via `expect()` in `decode.rs:135-136`. The `expect`'s justification ("structurally impossible") only held for encoder-produced strings; the decoder accepts any 5-bit sequence that satisfies the BCH polymod, including non-byte-aligned hostile inputs. v0.2.2 returns a structured `Error::InvalidBytecode { kind: BytecodeErrorKind::MalformedPayloadPadding }` instead. Affected entry points: `wdm_codec::decode()`, `wdm decode`, `wdm verify`. Reproducer + structured-error path are pinned by `tests/conformance.rs::rejects_malformed_payload_padding`.
- The corresponding 4 `expect("five-bit decode")` sites in `crates/wdm-codec/src/encode.rs` (lines 266/340/375/464) are inside `#[cfg(test)]` and consume only encoder-produced strings, so they were never user-reachable. Their messages are updated to clarify the encoder-produced-input invariant for future readers.

### Added

- **`BytecodeErrorKind::MalformedPayloadPadding`** variant. Additive on `#[non_exhaustive]`; surfaces from the decoder as `Error::InvalidBytecode { offset: 0, kind: BytecodeErrorKind::MalformedPayloadPadding }`. Display: `"malformed payload padding: 5-bit data does not byte-align"`.

### Changed

- `chunk_code_to_bch_code` private helper at `encode.rs:17-22` removed; call site uses the existing `From<ChunkCode> for BchCode` impl directly. Pure cleanup; no behavioral change. (NIT from audit.)

### Notes

- **MSRV: 1.85** (unchanged)
- **`v0.2.json` SHA `b403073b…` UNCHANGED** — the family-stable generator field shipped in v0.2.1 means the regen at v0.2.2 produces the byte-identical v0.2.json file. **First v0.2.x patch with no SHA migration**, validating the v0.2.1 design fix.
- **Test count**: 565 passing (was 564 at v0.2.1; +1 `rejects_malformed_payload_padding` conformance test)
- **Workspace `[patch]` block** still ships unchanged (waiting on `apoelstra/rust-miniscript#1`); same downstream UX as v0.2.x predecessors

### Audit closure

The v0.2.1 full code audit (commit `3ac3bf6`, agent report at `design/agent-reports/v0-2-1-full-code-audit.md`) found 1 BLOCKER + 1 IMPORTANT + 2 NITs + a substantial POSITIVE. v0.2.2 closes all 4 findings:
- BLOCKER (decode.rs:135 panic): fixed via new `MalformedPayloadPadding` variant + structured `?` propagation
- IMPORTANT (4 false-invariant sites in encode.rs tests): comments updated to clarify encoder-produced-input invariant
- NIT (vestigial `chunk_code_to_bch_code` helper): removed
- NIT (pre-`expect` block-comment): updated to acknowledge the malicious-input case + reference the structured error

Audit's verdict was `READY-WITH-CAVEATS`; with v0.2.2 the codebase is `READY-FOR-V0.3-AND-SHELL-IMPL`.

## [0.2.1] — 2026-04-28

Patch release. Two post-release ergonomics items from `design/FOLLOWUPS.md`. Wire format identical to v0.2.0; `MIGRATION.md` from v0.2.0 still applies for v0.1.x → v0.2.x upgrades.

### Added

- **`EncodeOptions::with_chunking_mode(ChunkingMode)`** builder method. Closes `p4-with-chunking-mode-builder`. The existing `with_force_chunking(bool)` shim is preserved; new code should prefer the typed enum form, which becomes the only way to select a future 3rd `ChunkingMode` variant (e.g., a `MaxChunkBytes(u8)` variant per BIP §"Chunking" line 438) without ambiguity.
- **`wdm encode --fingerprint @INDEX=HEX`** CLI flag (repeatable). Closes `phase-e-cli-fingerprint-flag`. Library API for fingerprints (Phase E in v0.2.0) is now exposed at the CLI. The flag accepts `@0=deadbeef` (canonical) or `0=deadbeef` (no `@`) or `@1=0xcafebabe` (with `0x` prefix). All `@i` indices must cover `0..N-1` with no gaps; the encoder validates `N == placeholder_count(policy)` per BIP §"Fingerprints block" MUST clause.
- **CLI privacy warning** when `--fingerprint` is used: stderr message reminds the user that fingerprints leak which seeds match which `@i` placeholders. Per BIP §"Fingerprints block" Privacy paragraph (recovery tools MUST warn before encoding).
- **3 new CLI integration tests** covering `--fingerprint` happy path, index-gap rejection, and short-hex rejection.

### Changed

- **`v0.2.json` regenerated** with a family-stable `generator` field (`"wdm-codec 0.2"`, was `"wdm-codec 0.2.0"` at v0.2.0). New SHA: `b403073b8a925bdda37adb92daa8521d527476aa7937450bd27fcbe0efdfd072` (was `3c208300…` at v0.2.0). **The new SHA is stable across the entire v0.2.x patch line** — future v0.2.2 / v0.2.3 etc. will produce the same SHA on regen. Patch-version traceability is preserved in `gen_vectors --output`'s stderr log. Wire format unchanged. The v0.2.0 SHA `3c208300…` remains correct for the v0.2.0 tag; if your conformance suite pins it, expect a one-time SHA migration at v0.2.1 then no churn afterward. Closes the design defect filed during v0.2.1 prep as `vectors-generator-string-patch-version-churn`.

- **`gen_vectors --output`** now logs the full crate version to stderr (`family generator = "wdm-codec 0.2"; full crate version = "0.2.1"`) so contributors can identify which exact build produced a regen without touching the on-disk SHA.

### Notes

- **MSRV: 1.85** (unchanged from v0.1.x)
- **Wire format unchanged** from v0.2.0; v0.2.0 backups remain valid v0.2.1 inputs and vice versa
- **Workspace `[patch]` block** still ships unchanged (waiting on `apoelstra/rust-miniscript#1`); same downstream UX as v0.2.0
- **Test count**: 564 passing on main (was 561 at v0.2.0; +3 new CLI tests)

## [0.2.0] — 2026-04-28

The v0.2 release expands the WDM codec from v0.1's BIP 388 wsh-only baseline to ship taproot single-leaf, the BIP 93 BCH 4-error correction promise, and the BIP §"Fingerprints block" privacy-controlled feature. Test vectors are bumped to schema 2 with byte-for-byte exact negative fixtures generated programmatically.

See [`MIGRATION.md`](./MIGRATION.md) for v0.1.x → v0.2.0 migration steps.

### Breaking

- **`WalletPolicy::to_bytecode` signature change** (Phase B): `to_bytecode(&self)` → `to_bytecode(&self, opts: &EncodeOptions)`. Migration: callers needing no override pass `&EncodeOptions::default()`. See `MIGRATION.md` §1.
- **`EncodeOptions` lost `Copy`** (Phase B side-effect): `DerivationPath` (the new `shared_path` field's type) is not `Copy`, so `EncodeOptions` lost its derived `Copy` impl. Still derives `Clone + Default + PartialEq + Eq`. Callers assuming `Copy` need explicit `.clone()`. See `MIGRATION.md` §1.
- **`WalletPolicy` `PartialEq` semantics** (Phase A): `WalletPolicy` gained a `decoded_shared_path: Option<DerivationPath>` field, so two logically-equivalent policies — one from `parse()` (`None`) and one from `from_bytecode()` (`Some(...)`) — now compare unequal. Recommended: compare via `.to_canonical_string()` for construction-path-agnostic equality. See `MIGRATION.md` §2.
- **Header bit 2 `PolicyScopeViolation` removed** (Phase E): v0.1 rejected bytecode with header bit 2 = 1 with `Error::PolicyScopeViolation("v0.1 does not support the fingerprints block")`. v0.2 implements the fingerprints block; the rejection no longer fires. Callers that intercepted that error to "detect fingerprints support" should instead inspect `WdmBackup.fingerprints` / `DecodeResult.fingerprints` directly. See `MIGRATION.md` §3.
- **`force_chunking: bool` → `chunking_mode: ChunkingMode`** (Phase A): `pub fn chunking_decision(usize, bool)` is now `(usize, ChunkingMode)`; `EncodeOptions.force_chunking: bool` field renamed to `chunking_mode: ChunkingMode`. The `with_force_chunking(self, force: bool)` builder method is preserved as a `bool → enum` shim for source compatibility with v0.1.1 callers.
- **Test vector schema bumped 1 → 2** (Phase F): `v0.1.json` is locked at SHA `1957b542ed0388b51f01a7b467c8e802942dc6d6507abffaefaf777c90f3cd2c` (the v0.1.0 contract); v0.2.0 ships an additional `v0.2.json` at SHA `3c208300f57f1d42447f052499bab4bdce726081ecee139e8689f6dedb5f81cb`. Schema 2 is additive over schema 1; readers MAY ignore unknown fields.

### Added

- **Taproot Tr single-leaf support** (Phase D): `tr(K)` and `tr(K, leaf_ms)` now encode and decode end-to-end. Per-leaf miniscript subset enforced at both encode AND decode time per BIP §"Taproot tree" MUST clause. Allowed leaf operators: `pk`, `pk_h`, `multi_a`, `or_d`, `and_v`, `older`. Wrapper terminals `c:` and `v:` allowed (BIP 388 emits them implicitly). Multi-leaf `Tag::TapTree` (`0x08`) reserved for v1+ and rejected with `PolicyScopeViolation("multi-leaf TapTree reserved for v1+")`.
- **Fingerprints block** (Phase E): `EncodeOptions::fingerprints: Option<Vec<bitcoin::bip32::Fingerprint>>` (additive on `#[non_exhaustive]`) + `with_fingerprints()` builder. `DecodeResult.fingerprints: Option<Vec<Fingerprint>>` exposes the parsed block. Encoder default `None` → header byte `0x00` (preserves v0.1 wire output for callers who don't opt in). New `Tag::Fingerprints = 0x35` enum variant.
- **BCH 4-error correction** (Phase C): replaces v0.1's brute-force 1-error baseline with proper Berlekamp-Massey + Forney syndrome-based decoding over `GF(1024) = GF(32)[ζ]/(ζ²-ζ-1)` per BIP 93. Reaches the BCH code's full 4-error capacity. Public `bch_correct_regular`/`bch_correct_long` signatures unchanged; only behavioral difference is that 2/3/4-error inputs that previously returned `Err(BchUncorrectable)` now succeed.
- **`EncodeOptions::shared_path: Option<DerivationPath>`** (Phase B): top-tier override for the bytecode shared-path declaration. Wired to the CLI `--path` flag (which v0.1.1 parsed but did not apply). 4-tier precedence: `EncodeOptions::shared_path > WalletPolicy.decoded_shared_path > WalletPolicy.shared_path() > BIP 84 mainnet fallback`.
- **`WalletPolicy.decoded_shared_path: Option<DerivationPath>`** (Phase A, internal field): populated by `from_bytecode` so first-pass `encode → decode → encode` is byte-stable for template-only policies.
- **`Correction.corrected` is the real character even for checksum-region positions** (Phase B): replaces the v0.1 `'q'` placeholder. New `DecodedString::corrected_char_at(usize) -> char` accessor backed by a new `data_with_checksum: Vec<u8>` field.
- **`EncodeOptions::with_shared_path()`, `with_fingerprints()`, `with_force_chunking(bool)` builder methods** (Phase A/B/E): fluent builders for the three opt-in `EncodeOptions` knobs.
- **`From<&BchCode> for BchCodeJson` + 6 other JSON wrapper types** (Phase B Bucket C): the CLI's `--json` output is now backed by `#[derive(Serialize)]` wrappers (`bin/wdm/json.rs`) instead of hand-built `serde_json::json!{}` literals. JSON output is byte-identical to v0.1.1.
- **`pub fn decode_declaration_from_bytes(&[u8]) -> Result<(DerivationPath, usize), Error>`** (post-v0.1.1 followup batch): slice-consuming alt to the cursor-based internal decoder.
- **`Cursor::is_empty()` + `peek_byte()` helpers** (Phase D): for the optional-leaf delimiter detection in the Tr decoder.
- **`Error::TapLeafSubsetViolation { operator: String }`** (Phase D): new variant for tap-leaf-subset violations.
- **`Error::FingerprintsCountMismatch { expected, got }`** (Phase E): new variant for fingerprints-block count validation failures.
- **12 CLI integration tests via `assert_cmd`** (post-v0.1.1 followup batch): `crates/wdm-codec/tests/cli.rs` covers `encode`, `decode`, `verify`, `inspect`, `bytecode` happy and error paths.
- **Taproot test corpus** (Phase F): `tr_keypath`, `tr_pk`, `tr_multia_2of3` positive vectors + `n_tap_leaf_subset`, `n_taptree_multi_leaf` negative vectors in v0.2.json.
- **Fingerprints test corpus** (Phase F): `multi_2of2_with_fingerprints` positive vector + `n_fingerprints_count_mismatch`, `n_fingerprints_missing_tag` negative vectors in v0.2.json.

### Changed

- **`gen_vectors` CLI gains `--schema <1|2>`** (Phase F): defaults to 2 for `--output`; `--verify` infers schema from the file's `schema_version` field.
- **`Tr` rejection removed from encode/decode pipelines** (Phase D): v0.1's `Descriptor::Tr(_) => Err(PolicyScopeViolation(...))` arms in `bytecode/{encode,decode}.rs` are gone.
- **`BytecodeErrorKind::MissingChildren { expected, got }`** is now actually emitted (post-v0.1.1 followup batch): the variant existed since Phase 0.5 scaffolding but no code path produced it. v0.2 adds an explicit arity check at variable-arity decoder branches.
- **Schema-2 `Vector` gains `expected_fingerprints_hex` and `encode_options_fingerprints` optional fields** (Phase F): for the fingerprints positive vector. Both use `serde(default, skip_serializing_if = "Option::is_none")` so schema-1 readers parse v0.2.json cleanly.
- **Schema-2 `NegativeVector` gains `provenance` optional field** (Phase F): one-sentence note on how each negative fixture was generated.

### Fixed

- **Cross-platform CI green on Linux + Windows + macOS** (post-v0.1.1 followup): cleaned 4 latent bugs that emerged once CI ran past the workspace clone step (workflow branch-clone fix, 3-OS test matrix, clippy 1.85.0 `precedence` lint in `polymod_step`, clippy 1.85.0 `format_collect` lint in `vectors.rs` and `bin/wdm.rs`). Recurring `format_collect` was also caught in Phase E (`tests/fingerprints.rs`).
- **Cross-platform SHA stability for committed test vectors** (Phase F): `.gitattributes` rule forces LF line endings on `crates/wdm-codec/tests/vectors/*.json` so SHA-256 lock tests pass on Windows.
- **First-pass `encode → decode → encode` byte stability** (Phase A): `WalletPolicy.decoded_shared_path` field eliminates the v0.1 dummy-key-origin-path drift.

### Notes

- **MSRV: 1.85** (unchanged from v0.1.x). Phase C's BCH BM/Forney decoder is pure arithmetic; no toolchain bump required.
- **Wire format unchanged for the v0.1 corpus**: `gen_vectors --verify v0.1.json` produces byte-identical output. v0.1.0 backups remain valid v0.2.0 inputs.
- **Workspace `[patch]` block**: v0.2.0 ships with the workspace `[patch."https://github.com/apoelstra/rust-miniscript"]` block redirecting to `../rust-miniscript-fork`. Same approach as v0.1.0 + v0.1.1. The fork carries the hash-terminal translator patch (PR submitted upstream as `apoelstra/rust-miniscript#1`). Downstream consumers of `wdm-codec` need to either use a git-dep with the same `[patch]` redirect OR wait for upstream merge. Tracked as `external-pr-1-hash-terminals` in `design/FOLLOWUPS.md`. When upstream merges, `wdm-codec-v0.2.1` will drop the `[patch]` block and bump the `rev =` pin.
- **BIP draft updated**: §"Taproot tree" no longer "forward-defined" (Phase D); §"Error-correction guarantees" gained a SHOULD-clause naming Berlekamp-Massey + Forney as the canonical BCH decoder algorithm (Phase C); §"Fingerprints block" gained a normative Privacy paragraph + concrete byte-layout example (Phase E); §"Test Vectors" restructured for dual-file documentation (Phase F).
- **Test count**: 561 passing on main (was 445 at v0.1.0; +116 across v0.1.1 + v0.2 work).
- **Coverage**: not re-measured for v0.2.0; v0.1.0 baseline was 95% library line. Re-measurement deferred; track via post-release task if relevant.
- **FOLLOWUPS state at tag time**: see `design/FOLLOWUPS.md`. v0.2.0 closes 9 substantive v0.2 items + 4 polish items.

## [0.1.1] — 2026-04-27

Patch release. 17 tests + bug fixes + cross-platform CI work after v0.1.0. See git history `wdm-codec-v0.1.0..wdm-codec-v0.1.1`.

## [0.1.0] — 2026-04-27

Initial release. BIP 388 wsh-only wallet-policy backup format reference implementation. 445 tests, 95% library line coverage, 10 positive + 30 negative test vectors locked in `v0.1.json`. See `design/IMPLEMENTATION_PLAN_v0.1.md` and `design/agent-reports/phase-10-task-controller-closure.md` for the v0.1.0 phase-by-phase summary.

[0.5.0]: https://github.com/bg002h/descriptor-mnemonic/releases/tag/md-codec-v0.5.0
[0.4.1]: https://github.com/bg002h/descriptor-mnemonic/releases/tag/md-codec-v0.4.1
[0.4.0]: https://github.com/bg002h/descriptor-mnemonic/releases/tag/md-codec-v0.4.0
[0.3.0]: https://github.com/bg002h/descriptor-mnemonic/releases/tag/md-codec-v0.3.0
[0.2.3]: https://github.com/bg002h/descriptor-mnemonic/releases/tag/wdm-codec-v0.2.3
[0.2.2]: https://github.com/bg002h/descriptor-mnemonic/releases/tag/wdm-codec-v0.2.2
[0.2.1]: https://github.com/bg002h/descriptor-mnemonic/releases/tag/wdm-codec-v0.2.1
[0.2.0]: https://github.com/bg002h/descriptor-mnemonic/releases/tag/wdm-codec-v0.2.0
[0.1.1]: https://github.com/bg002h/descriptor-mnemonic/releases/tag/wdm-codec-v0.1.1
[0.1.0]: https://github.com/bg002h/descriptor-mnemonic/releases/tag/wdm-codec-v0.1.0
