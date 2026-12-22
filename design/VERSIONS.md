## 1. The rule in short

- **R1** The first 5-bit character after `mk1`, `md1`, `mt1` and `mr1` is the version number, and nothing else is in it.
- **R2** In `ms1` the version is the top 5 bits of the first content byte, because BIP-93 owns the characters before it.
- **R3** A reader refuses a version it does not read, older or newer, and names it: T1. There is no list of old versions, no help line, no release name, no odd/even rule.
- **R4** A reader refuses a field, kind, type or non-zero reserved bit it does not know (section 5).
- **R5** `md1` and `mr1` start at version 1 and count up; 0 is unassigned and is the last number to be given out, and until then a reader refuses it as any unknown version.
- **R6** `mk1`, `ms1` and the word card stay at version 0, `mt1` stays at version 1, and each counts up from there.

| format | version now | bits | numbers after this one |
|---|---|---|---|
| `md1` | 1 | 5 | 2 to 31, then 0 |
| `mr1` | 1 | 5 | 2 to 31, then 0 |
| `mk1` | 0 | 5 | 1 to 31 |
| `ms1` | 0 | 5 | 1 to 31 |
| `mt1` | 1 | 5 | 2 to 31 (0 was never given out; it is free) |
| word card | 0 | 4 | 1 to 15 |

There are no users and no compatibility is owed. Strings of `md1` and `mr1` made before this change are refused; they are not converted.

## 2. Layouts

Most significant bit first. `V` version, `c` chunk flag. Bits drawn as `0` are written 0 and a reader refuses anything else.

```
md1 single    | V:5 | c=0 | paths:1 | payload ...                                    header 7 bits  (was 5)
md1 chunk     | V:5 | c=1 | set id:20 | count-1:6 | index:6 | piece of the content   header 38 bits (was 37)
md1 content   = the bytes of the md1 single form (its own V, c=0, paths, payload), cut into pieces

mr1 single    | V:5 | c=0 | flags and fields as today ...                            (3 bits more than today)
mr1 chunk     | V:5 | c=1 | set id:20 | count-1:6 | index:6 | slice of the content   header 38 bits (was 37)
mr1 content   = the bytes of the mr1 single form, cut into slices of at most 45 bytes

mk1 single    | V:5 | type=0:5 | content ...                                         as today
mk1 chunk     | V:5 | type=1:5 | set id:20 | count-1:5 | index:5 | piece ...         as today
mk1 content   | V:5 | fingerprint:1 | 0 | 0 | fields as today ...                    first byte (was V:4, 0, fp, 0, 0)

mt1           | V:5 | set id:20 | count-1:15 | index:15 | piece of a raw transaction as today, always a set
ms1 content   | V:5 | kind:3 | fields of the kind ...                                first byte, today's bytes unchanged
word card H0  | V:4 | source kind:2 | raid:1 | 0 0 0 0 |                             as today, 11 bits
```

- **R7** `md1` and `mr1` chunk headers have the same 38 bits, and the chunk flag is the first bit after the version in both forms.
- **R8** `md1` has one version: after `is_nums = 1` the kind bit is always written and always read (0 = NUMS point, 1 = Liana's unspendable key). `is_nums = 0` has no kind bit, as today.
- **R9** The template id and the policy id still hash the tree bits, not the version. They change for a `tr()` with an unspendable internal key (10 of the 68 vectors) and for nothing else. A later version must not give the same tree bits another meaning.
- **R10** An `md1` piece is at most 40 bytes (38 + 320 = 358 bits); an `mr1` slice is at most 45 bytes (38 + 360 = 398 of 400 bits). The chunk counts (`md1` 1 to 64, `mr1` 2 to 64), the set id formulas and the canonical division are as today.
- **R11** An `mr1` card carries its `md1` payload with that payload's own 7-bit header. `mr` reads the `md1` versions its `md-codec` reads and refuses others with T1 for `md1`. The rule "a new `md1` payload version needs a new `mr` version" (`SPEC_refugium_mr1.md:11938-11939`) is deleted.
- **R12** Every `mk1`, `mt1` and `ms1` string and every word card written today is still written byte for byte the same.
- **R13** `ms1` kinds of version 0: 0 entropy, 2 phrase with language, 3 preimage. Kinds 1, 4, 5, 6 and 7 are free.

Measured on the prototypes: 68 `md1` vectors go from 29163 to 29269 characters, 2 of them need one more string, the longest string is 96 characters. 33 `mr1` cards go from 4269 to 4303, none needs one more string, the longest is 93. Every `mr1` card digest and set id changes.

First characters: 0 to 31 are `qpzry9x8gf2tvdw0s3jn54khce6mua7l`. Every new `md1` begins `md1p` and every new `mr1` begins `mr1p`, single or chunk.

- **R14** The first character no longer tells a chunk from a single card. No text, manual page or code may say or test `mr1l`. The prefix that names an `mr1` set is `mr1p` plus the next five characters (25 bits: `1`, the set id, the top 4 bits of count-1).
- **R15** Code that needs the chunk flag reads it from the codec, or as bit 4 of the second character. The old test "bit 0 of the first character" (`mnemonic-toolkit/src/repair.rs:958-971`, `me-cli/src/bundle.rs:236-268`, `md/chunk.go`, `md/md.go:1447`) is removed; so is the same test in `md-cli/src/cmd/repair.rs:261-270`, `md-codec/src/decode.rs:191` and `md-codec/src/chunk.rs:717`.

## 3. The order of the checks

A reader stops at the first failure, in this order:

1. Alphabet, length, checksum (with correction only where the command corrects today).
2. **R16** The version of every string, in the order given; the first one that is not read is refused with T1. This is before the chunk flag and before any field.
3. The chunk flag and the header length. A string too short for its header is refused with today's "truncated" text.
4. The set: one version, one set id, one count, every index once. Today's texts.
5. **R17** The version of the joined content must be the version on the strings; otherwise T2. This holds for `md1`, `mr1` and `mk1`, and is checked before the set id is recomputed.
6. **R18** The fields. Unknown field T3, unknown kind or type T4, non-zero reserved bit T5.
7. The rules on the content, as today.

- **R19** A word card's version (T1), then source kind (T4), then reserved bits (T5, the 4 bits of H0 and the 8 of GEOM-C) are checked after the header CRC holds, before anything is printed. Then the payload's own version is checked.
- **R20** An `ms1` K-of-N share shows no version. Its version is checked when the shares are combined, before any secret is printed. Splitting refuses a content whose version is not read.
- **R21** `mk1` bytecode read without its strings (from a word card) has only the content version; T2 does not apply and T1 does.
- **R69** For `ms1`, check 1 is: alphabet, a length that BIP-93 allows, checksum. For a string with threshold 0 the next check is the id. An id that is not `entr` or `hash` is not ours and is refused by the id check, before the content is read. With id `entr` or `hash`: at least one content byte (else today's length text), then the version (T1), then the kind (T4), then the length for that kind and the match of id and kind (today's texts), and only then the fields of the kind. Every later version of `ms1` keeps the ids `entr` and `hash`. A string whose checksum cannot be made to hold keeps today's texts.

## 4. The refusal texts

`<format>` is `ms1`, `mk1`, `md1`, `mt1`, `mr1` or `word card`. `<N>` is decimal. `<list>` is the numbers the reader reads, ascending, joined by `, `.

| id | when | text |
|---|---|---|
| T1 | version not read | `<format> version <N> is not one this release reads (it reads <list>)` |
| T2 | strings and content differ | `<format>: the strings say version <A> and their content says version <B>` |
| T3 | unknown `md1` field | `md1 field 0x<hh> is not one this release reads` |
| T4 | unknown kind or type | `ms1 kind <K> is not one this release reads (it reads 0, 2, 3)`; `mk1 type <K> is not one this release reads (it reads 0, 1)`; `word card source kind <K> is not one this release reads (it reads 0, 1)` |
| T5 | reserved bit not 0 | `mk1: reserved bits are not 0`; `word card: reserved bits are not 0` |
| T6 | after a repair | `corrected, but <T1, T2, T3, T4 or T5>` |

- **R22** Each text is the codec error's own `Display` text (Rust) or `Error()` text (Go), with nothing between its words. Each program puts its own usual beginning before it (`md: codec error: `, `error: `, `mr: string 0: `, `Record 3 of this payload: `) and nothing after it. `<hh>` is two lower-case hex digits.
- **R23** The exit code is 2, the code all of them give today for a wrong card. Nothing of the card is printed on stdout, except as section 5 says for the showing commands.
- **R24** The device shows the same sentence. `This firmware cannot read md1 version %d.` (`gui/md1_version.go`) is replaced. The sentence names no cause (a wrong correction can give any number).
- **R25** `--json` errors carry the same sentence in their message member; error kind names stay as they are, except the new kinds of section 6.

Texts that go away: `wire-format version mismatch: got N; accepted versions: 4, 8`; `md_codec reserved-not-emitted: unsupported version N; deferred to v0.2+` (also `mk_codec`); `unsupported version: N`; `reserved bits set in bytecode header`; `reserved-prefix byte was 0xNN, expected 0x00`; `unknown wire version N; this build understands M`; `unknown mr version N: this release reads version 0 (format v1) only`; `chunk format version N is not one this release reads (it reads version 15)`; `card version 7 is reserved and never written ...`; `begins <p>, which no mr1 card or chunk begins with.`; Go `mk: unsupported version`, `mk: unsupported bytecode version`, `mt: unsupported version`.

### 4.1 Repair

- **R26** `mnemonic repair` (`--ms1`, `--mk1`, `--md1`, `--mt1`) and the per-format `repair` commands, when they corrected a string and the corrected string is refused by T1 to T5: print the report and the corrected string as today, and on stderr one line `repair: ` + T6 (with the program's name before it where the program prints it today, as `md: repair: `). Exit 22, as `md1` does today.
- **R27** That line replaces: both lines of `unreadable_version_advisory` and `unsupported_version_notes` (the second line, with its odd/even rule, has no successor); for `mk1` the lines `correction UNVERIFIED ...` and `chunk 0 is not an mk1 chunk ...`; for `mr1` the `warning: the corrected string passes the checksum but is not a card (...)` line, only when its reason is T1 to T5. For `ms1` it replaces, in `ms repair` and `mnemonic repair`, the line `correction UNVERIFIED ...` and the line `the corrected string is NOT an ms1 card this version decodes: ...` or `the corrected string passed its checksum but is not an ms1 card this build decodes: ...`, only when the reason is T1 or T4. With `--out`, the line `--out <file> was not written: the corrected string is not a card` becomes `--out <file> was not written: this release does not read the corrected card`, stays as a second line after T6, and no file is written.
- **R28** A string that needed no correction and is not read: the plain refusal, exit 2, nothing on stdout.
- **R29** In a set, each string is corrected by its own checksum and printed, as a single string is; this needs no chunk header, and the header of a string of an unread version is not read and the set is not put together. One line T6 is printed for the first string refused. This holds for a set wholly of an unread version too (today `md repair` prints nothing there and exits 2). A string that its checksum cannot correct is refused as today. When one string of a set is refused, the others of that set are not verified either: exit 22. A complete group of read strings in the same batch is still put together, and refused as today, with nothing printed, when it does not fit. A program whose report is built from chunk headers (`mt repair`) names each corrected string by its place in the input instead: `  String <n> of the input was corrected (<k> symbols).` (`symbol` when k is 1). A set whose strings are all read is repaired as today.
- **R30** For an `ms1` string the corrected string is printed on stdout under the same guards as any repaired `ms1`. For a K-of-N share there is no version line.
- **R31** `mt` and `mnemonic repair --mt1` say T1 for a string whose checksum holds. `string N could not be read: more than 4 characters differ from what was engraved` stays for a string whose checksum cannot be made to hold.

