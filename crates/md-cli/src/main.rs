#![allow(missing_docs)]
// The serde-free build (no `json`) leaves the JSON-only fields and helpers
// unread; CI builds it with -D warnings.
#![cfg_attr(not(feature = "json"), allow(dead_code, unused_variables))]

// First, so its print macros shadow std's in every module below.
#[macro_use]
mod out;

mod argv_warn;
mod bip388;
mod clap_text;
mod cmd;
mod coin_type;
#[cfg(feature = "cli-compiler")]
mod compile;
mod decompose;
mod error;
mod exit;
mod format;
mod keyless_advisory;
mod no_echo;
mod origin_notes;
mod output_advisory;
mod parse;
mod process_hardening;
mod seat;
mod wallet_notes;

use clap::{CommandFactory, Parser, Subcommand};
use std::io::Write;
use std::process::ExitCode;

use error::CliError;

/// Help of `--accept-coin-type-mismatch`, the toolkit's words.
const COIN_TYPE_HELP: &str = "Go on when an origin path's coin type (0h or 1h) disagrees with its \
     key or the network; the output is for the run's network, every path is kept as written, and a \
     warning is printed each time";

/// Help of `--accept-tie-mismatch` (SPEC_mk1_optional_wallet_tie v0.4, V6).
const TIE_HELP: &str = "Go on, with a warning, when key cards name a wallet and none of them \
     names the one that these keys make. For a wallet made after its key cards were cut; compare \
     the first two addresses before you trust it";

/// CLI-facing network selector. Maps to `bitcoin::Network`.
#[derive(Copy, Clone, Debug, clap::ValueEnum)]
enum CliNetwork {
    Mainnet,
    Testnet,
    Signet,
    Regtest,
}

impl From<CliNetwork> for bitcoin::Network {
    fn from(n: CliNetwork) -> Self {
        match n {
            CliNetwork::Mainnet => bitcoin::Network::Bitcoin,
            CliNetwork::Testnet => bitcoin::Network::Testnet,
            CliNetwork::Signet => bitcoin::Network::Signet,
            CliNetwork::Regtest => bitcoin::Network::Regtest,
        }
    }
}

impl CliNetwork {
    /// Stable kebab-cased name for JSON output. Matches the clap
    /// `value_enum` rendering, NOT `bitcoin::Network::Display` (which
    /// emits "bitcoin" for mainnet — confusing for JSON consumers).
    fn as_str(self) -> &'static str {
        match self {
            CliNetwork::Mainnet => "mainnet",
            CliNetwork::Testnet => "testnet",
            CliNetwork::Signet => "signet",
            CliNetwork::Regtest => "regtest",
        }
    }
}

/// Parse `--separator`: WHITESPACE ONLY — the keyword `space` or the literal
/// `" "`. Returns the separator char. SPEC §6c. Rejection is a clap parse error
/// (exit 64: a setting), before command dispatch.
///
/// `hyphen` and `comma` were accepted before P3 and are now refused. The
/// reason is cross-tool rather than local: `md`'s own decoder strips display
/// separators of every kind, so a hyphen-grouped card round-trips here — but
/// `mt`'s decoder strips WHITESPACE and nothing else, so the same habit applied
/// to an `mt1` string produces a card `mt` refuses, after the plates are cut.
/// A rule that is safe per-tool and unsafe across tools is exactly the one an
/// operator carries between tools, so the constellation narrows to the
/// intersection. The cost is two cosmetic options; the cost of getting it wrong
/// is a plate.
///
/// The refusal names BOTH remedies (§6h — remedy text must be executable):
/// `--group-size 5 --separator space` for a grouped card (`--separator space`
/// alone no longer groups: the default group size is 0), dropping
/// `--separator` for an unbroken one. Someone reaching for `hyphen` wanted one
/// or the other.
fn parse_separator(s: &str) -> Result<char, clap_text::Reason> {
    match s {
        "space" | " " => Ok(' '),
        "hyphen" | "-" | "comma" | "," => Err(clap_text::Reason(
            "hyphen and comma separators are no longer accepted: --separator is whitespace-only across the \
             constellation (SPEC §6c), because `mt` strips whitespace and nothing else on decode, \
             so a hyphen- or comma-grouped card is one `mt` refuses AFTER the plates are cut. \
             Use `--group-size 5 --separator space` (or the literal \" \") for a grouped card, or \
             drop `--separator` for an unbroken one (the default)."
                .to_string(),
        )),
        // Anything else is not echoed (MDE-W3).
        _ => Err(clap_text::Reason(
            "invalid separator; --separator is whitespace-only: expected `space` (or \
             the literal \" \"). Drop `--separator` for an unbroken card (the default), or use \
             `--group-size 5 --separator space` for a grouped one."
                .to_string(),
        )),
    }
}

#[derive(Debug, Parser)]
#[command(name = "md", version, about = "Mnemonic Descriptor (MD) — engravable BIP 388 wallet policy backups", long_about = None, after_help = exit::LEGEND)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Encode a wallet policy into MD backup string(s).
    #[command(
        after_long_help = "EXAMPLES:\n  $ md encode 'wpkh(@0/<0;1>/*)' --group-size 0\n  md1pqqgqpsqw3qj3kpgceney"
    )]
    Encode {
        /// BIP 388 template, e.g. `wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*))`.
        #[arg(conflicts_with = "in_file")]
        template: Option<String>,
        /// Read the BIP 388 template from FILE instead of argv (SPEC §6b).
        /// The file holds one template; surrounding whitespace is trimmed. `-` reads stdin; a file named `-` is `./-`.
        #[arg(long = "in", value_name = "FILE")]
        in_file: Option<std::path::PathBuf>,
        /// Write the md1 artifact to FILE instead of stdout, CREATED 0600
        /// (SPEC §6b, F-244) — which a shell redirect cannot do. OVERWRITES an
        /// existing file, and tightens its mode; a failed write leaves the
        /// existing file unchanged. The file holds exactly what stdout would
        /// have without `--json` (grouped only under `--group-size`); with
        /// `--json` the JSON still goes to stdout. The chunk-set-id and the
        /// advisories still go to stderr. Refused (exit 8) when FILE is the
        /// --in file, or, with --json, when stdout is FILE; stdin read through `--in -` counts
        /// only when FILE names stdin's own stream (`/dev/stdin`, `/dev/fd/0`). Replacing an
        /// existing file prints `md: replaced FILE` on stderr. `--out -` is stdout (with --json
        /// it is refused, exit 64); a file named `-` is `./-`.
        #[arg(long = "out", value_name = "FILE")]
        out_file: Option<std::path::PathBuf>,
        /// Compile a sub-Miniscript-Policy expression into a template (cli-compiler).
        #[arg(
            long = "from-policy",
            value_name = "EXPR",
            conflicts_with = "template",
            // P3 §6b: --in supplies a TEMPLATE, so it is the same channel the
            // positional occupies and the same one --from-policy replaces.
            // Without this, `--from-policy X --in f` would silently ignore the
            // file -- a precedence rule nobody wrote down.
            conflicts_with = "in_file"
        )]
        from_policy: Option<String>,
        /// Script context for `--from-policy`.
        #[arg(long, requires = "from_policy", conflicts_with_all = ["template","in_file"], value_name = "CTX", ignore_case = true, value_parser = ["tap", "segwitv0"])]
        context: Option<String>,
        /// Tap-context only: fallback unspendable internal key passed to
        /// miniscript's `compile_tr`. Defaults to BIP-341 NUMS H-point when
        /// omitted (auto-NUMS); supplying a value is rare and used to force
        /// a specific NUMS-equivalent key. Rejected when --context segwitv0.
        #[arg(long, value_name = "KEY")]
        unspendable_key: Option<String>,
        /// Override the inferred origin path with a single shared path
        /// (flattens Divergent mode to Shared). Accepts named (bip44|48|49|84|86),
        /// hex (0xNN), or literal (m/...) forms. Named forms use coin type 0' on
        /// mainnet and 1' on testnet, signet and regtest.
        /// A name fits one script and is refused on another: bip44 pkh, bip49
        /// sh(wpkh), bip84 wpkh, bip86 tr with one key, bip48 wsh (2') and
        /// sh(wsh) (1').
        #[arg(long, value_name = "PATH")]
        path: Option<String>,
        /// Concrete xpub for placeholder `@i`. Repeatable.
        #[arg(long = "key", value_name = "@i=XPUB")]
        keys: Vec<String>,
        /// Master-key fingerprint for placeholder `@i`. Repeatable.
        #[arg(long = "fingerprint", value_name = "@i=HEX")]
        fingerprints: Vec<String>,
        /// Network for xpub validation (and JSON output labeling).
        #[arg(long, value_enum, default_value_t = CliNetwork::Mainnet)]
        network: CliNetwork,
        /// Force chunked encoding even for short policies.
        #[arg(long)]
        force_chunked: bool,
        /// Group each md1 string on stdout every N characters, for hand
        /// engraving (0 = unbroken, the default). `--out` receives the same
        /// bytes; `--json` stays unbroken.
        #[arg(long, default_value_t = 0)]
        group_size: u16,
        /// Separator to use with `--group-size`: `space` (keyword) or the
        /// literal " ". Whitespace only — `hyphen` and `comma` are no longer
        /// accepted.
        #[arg(long, default_value = "space", value_parser = parse_separator)]
        separator: char,
        /// Removed in v0.12.0; now a hard error. md1 is regular-code-only
        /// (payloads over 400 bits are chunked).
        #[arg(long, hide = true)]
        force_long_code: bool,
        /// Print the freshly-computed PolicyId fingerprint after the phrase.
        #[arg(long)]
        policy_id_fingerprint: bool,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
        /// Admit a spend path that requires NO signature (e.g. a hashlock +
        /// timelock recovery tier).
        ///
        /// rust-miniscript refuses these by default with "All spend paths must
        /// require a signature" — a safety policy, not a language rule; the
        /// script is well-formed and valid. This relaxes ONLY that rule:
        /// malleability, resource limits, repeated keys and timelock mixing are
        /// still enforced. A keyless path opens on what it names instead of a
        /// key: a preimage (whoever learns it can spend that path, so an
        /// engraved preimage makes the plate bearer access) or a timelock alone
        /// (once it is met, anyone who has the policy and its public keys can
        /// spend that path). Prints a warning naming those conditions, or a note
        /// when the flag relaxed nothing.
        #[arg(long)]
        experimental: bool,
        #[arg(long = "accept-coin-type-mismatch", help = COIN_TYPE_HELP)]
        accept_coin_type_mismatch: bool,
    },
    /// Decode one or more MD backup strings into a wallet policy template.
    #[command(
        after_long_help = "EXAMPLES:\n  $ md decode md1pqqgqpsqw3qj3kpgceney\n  wpkh(@0/<0;1>/*)"
    )]
    #[command(group = clap::ArgGroup::new("decode_source").required(true).args(["strings", "in_file"]))]
    Decode {
        #[arg(num_args = 1..)]
        strings: Vec<String>,
        /// Read md1 strings from FILE, one per line (SPEC §6b). Display
        /// separators are stripped per line, so a card copied in grouped form
        /// re-ingests. `-` reads stdin; a file named `-` is `./-`.
        #[arg(long = "in", value_name = "FILE")]
        in_file: Option<std::path::PathBuf>,
        /// Emit a structured JSON object on stdout instead of the
        /// plain BIP-388 wallet-policy template string.
        #[arg(long)]
        json: bool,
    },
    /// Verify backup strings re-encode to a given template.
    #[command(group = clap::ArgGroup::new("verify_source").required(true).args(["strings", "in_file"]))]
    Verify {
        #[arg(num_args = 1..)]
        strings: Vec<String>,
        /// Read md1 strings from FILE, one per line (SPEC §6b). `-` reads stdin; a file named `-` is `./-`.
        #[arg(long = "in", value_name = "FILE")]
        in_file: Option<std::path::PathBuf>,
        #[arg(long, required = true)]
        template: String,
        #[arg(long = "key", value_name = "@i=XPUB")]
        keys: Vec<String>,
        #[arg(long = "fingerprint", value_name = "@i=HEX")]
        fingerprints: Vec<String>,
        /// Override the inferred origin path with a single shared path
        /// (flattens Divergent mode to Shared). Accepts named (bip44|48|49|84|86),
        /// hex (0xNN), or literal (m/...) forms. Named forms use coin type 0' on
        /// mainnet and 1' on testnet, signet and regtest.
        /// A name fits one script and is refused on another: bip44 pkh, bip49
        /// sh(wpkh), bip84 wpkh, bip86 tr with one key, bip48 wsh (2') and
        /// sh(wsh) (1').
        ///
        /// Mirrors `md encode --path`. Without it the non-canonical wrappers this
        /// flag exists for are unreachable here: they refuse with "non-canonical
        /// wrapper requires explicit origin for @N", and there was no way to
        /// supply one.
        #[arg(long, value_name = "PATH")]
        path: Option<String>,
        /// Network for xpub validation.
        #[arg(long, value_enum, default_value_t = CliNetwork::Mainnet)]
        network: CliNetwork,
        /// Accept a `tr` template with a spend path that requires no
        /// signature, mirroring `md encode --experimental`.
        ///
        /// Without this, such a `tr` template is refused, and a card made
        /// from it cannot be checked. A template in `wsh`, `sh(wsh)` or `sh`
        /// needs no flag here. When the card matches, `md verify` warns if it
        /// can be spent with no key.
        #[arg(long)]
        experimental: bool,
    },
    /// Decode + pretty-print everything the codec sees.
    #[command(group = clap::ArgGroup::new("inspect_source").required(true).args(["strings", "in_file"]))]
    Inspect {
        #[arg(num_args = 1..)]
        strings: Vec<String>,
        /// Read md1 strings from FILE, one per line (SPEC §6b). `-` reads stdin; a file named `-` is `./-`.
        #[arg(long = "in", value_name = "FILE")]
        in_file: Option<std::path::PathBuf>,
        /// Emit a structured JSON object on stdout instead of the
        /// pretty-printed multi-line text form.
        #[arg(long)]
        json: bool,
    },
    /// Dump the raw payload bits in an annotated layout.
    #[command(group = clap::ArgGroup::new("bytecode_source").required(true).args(["strings", "in_file"]))]
    Bytecode {
        #[arg(num_args = 1..)]
        strings: Vec<String>,
        /// Read md1 strings from FILE, one per line (SPEC §6b). `-` reads stdin; a file named `-` is `./-`.
        #[arg(long = "in", value_name = "FILE")]
        in_file: Option<std::path::PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Regenerate the project's test-vector corpus (maintainer tool).
    Vectors {
        #[arg(long, value_name = "DIR")]
        out: Option<String>,
    },
    /// Compile a sub-Miniscript-Policy expression into a BIP 388 template.
    Compile {
        expr: String,
        #[arg(long, value_name = "CTX", ignore_case = true, value_parser = ["tap", "segwitv0"], required = true)]
        context: String,
        /// Tap-context only: fallback unspendable internal key passed to
        /// miniscript's `compile_tr`. Defaults to BIP-341 NUMS H-point when
        /// omitted (auto-NUMS); supplying a value is rare. Rejected when
        /// --context segwitv0.
        #[arg(long, value_name = "KEY")]
        unspendable_key: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Lower an ORDERED list of spend paths to a BIP-388 template by FIXED rules
    /// (SPEC_wallet_policy_composer.md §5). The opposite of `compile`: no search,
    /// no cost model, the same text from every implementation.
    #[command(group = clap::ArgGroup::new("path_source").required(true).args(["paths", "scheme"]))]
    Compose {
        /// tr | wsh | sh-wsh | sh
        #[arg(long, value_name = "WRAPPER", required = true)]
        wrapper: String,
        /// One spend path in listed order: `<k>of<n>[,older=N|older=Nu|after=H|after=Tt][,<hash>=HEX][,unsorted]`
        /// or `keyless,<hash>=HEX[,older=..|after=..]`, where `<hash>` is one of
        /// `sha256`/`hash256` (64 hex) or `ripemd160`/`hash160` (40 hex), at most
        /// one per path. A hash is that of a secret of exactly 32 bytes; `ms hashlock`
        /// makes one. after=H is a block height and after=Tt a Unix time: the
        /// moment the lock opens, not a number of blocks to wait. Repeatable.
        /// Mutually exclusive with --scheme.
        // `--path` is the old spelling, kept as a hidden alias (the origin path is `--path` on every other md verb).
        #[arg(long = "spend-path", alias = "path", value_name = "SPEND_PATH", action = clap::ArgAction::Append)]
        paths: Vec<String>,
        /// One of the six named wallet schemes (SPEC_wallet_policy_composer.md
        /// §4d): `<name>[,<k>of<n>]*[,<param>=<value>]*`, e.g.
        /// `kofn-recovery,2of3,older=26280`. Mutually exclusive with --spend-path.
        /// For decaying-multisig, `older1` locks the FIRST (primary) tier and
        /// `older2` the second -- the primary tier does not spend immediately.
        /// A hash is that of a secret of exactly 32 bytes; `ms hashlock` makes one.
        // `--preset` is the old spelling, kept as a hidden alias.
        #[arg(long, value_name = "SCHEME", alias = "preset")]
        scheme: Option<String>,
        /// Admit key-less paths and unsorted-where-sorted-was-legal, with a warning.
        #[arg(long)]
        experimental: bool,
        /// Emit JSON: the origin-less template, the inline-origin template, the
        /// slot map, the taproot internal-key path, the EXPERIMENTAL marks, and
        /// (with --scheme) the resolved scheme name and parameters (JSON key
        /// `preset`, unchanged).
        #[arg(long)]
        json: bool,
        /// Which unspendable taproot internal key to use when no spend path supplies
        /// a real one: `nums` (the BIP-341 H-point — what every release before
        /// md-codec 0.47.0 produced, and what OMITTING this flag still produces) or
        /// `liana` (Liana's own derived key, SPEC §2 — required for Liana to import
        /// the wallet). Refused under `wsh`/`sh`/`sh-wsh`, where there is no taproot
        /// internal key to choose.
        // `Option<String>`, NOT a clap `default_value` (F-449 stage 2 plan, R2
        // NEW-I-1): the non-`tr` refusal must tell a flag the operator typed
        // from an omitted one, and this binary holds no `ArgMatches` to ask
        // clap which it was. `None` maps to `UnspendableKind::Nums` at the
        // call site.
        #[arg(long, value_name = "KIND")]
        unspendable: Option<String>,
        /// Compose even when every wallet coordinator md knows refuses the
        /// policy at every verified version. md can still rebuild such a
        /// wallet from the card; md cannot sign.
        #[arg(long)]
        md_only: bool,
    },
    /// Print a policy's shape key: the canonical, coordinator-independent
    /// summary the coordinator verdict table is keyed by (U+001F-separated:
    /// template, partitions, key-path kind).
    #[command(group = clap::ArgGroup::new("shape_key_input").required(true).args(["phrases", "descriptor"]))]
    ShapeKey {
        /// One or more md1 strings of one card, or `-` to read them from stdin.
        #[arg(num_args = 0.., conflicts_with = "descriptor")]
        phrases: Vec<String>,
        /// A multipath (`<0;1>`) BIP-380 descriptor instead of a card: a
        /// wallet's own export or `md descriptor`'s output.
        #[arg(long, value_name = "DESCRIPTOR")]
        descriptor: Option<String>,
    },
    /// Emit the CONCRETE output descriptor -- real keys, key origins and the
    /// BIP-380 checksum -- for pasting into a coordinator.
    ///
    /// Everything else this CLI prints for a wallet policy is a TEMPLATE (@0,
    /// @1, ...) or an address. Neither is what "paste your descriptor" means.
    /// Multipath (<0;1>) by default, which is the form a coordinator wants;
    /// --chain collapses it.
    ///
    /// The xpubs printed are the signers' own, character for character, when the
    /// card was made from them. A card made from a key whose parent fingerprint
    /// was not known states 00000000 there, and so does the xpub: the keys and
    /// the addresses are right, the xpub text is not the signer's.
    // R9 (`design/SPEC_mdcli_mini.md`): `from_mk1` joins this group, with
    // `.multiple(true)`, so `--from-mk1`'s mere presence satisfies
    // `required(true)` even when a swallowed positional leaves `phrases`
    // empty (see `cmd::build::check_from_mk1_arity`'s doc comment) --
    // WITHOUT making `phrases` and `from_mk1` mutually exclusive, since
    // `.multiple(true)` lifts the group's default at-most-one constraint and
    // the two are meant to be supplied TOGETHER on the S row. `template`
    // stays mutually exclusive with both via its own `conflicts_with`
    // attributes, unaffected by this group's `multiple` setting.
    #[command(after_long_help = "EXAMPLES:\n  $ md descriptor md1paxjrssqyqfdsssj5qqcqz6qu79mg9r23gqqqqqq9m5rru59s2su80l8mz3vym5gynl md1paxjrss84egz4ep5859p875x67p5s3wem7sgluxl3d2a3syx3m7halmt5tn6dm6njnn md1paxjrssfeh6reknylagmwyjycf8044xtt9flsdlkvt6f6cthyl9yq7w6895ffdvcm7\n  wpkh([73c5da0a/48'/0'/0'/2']xpub6DXuQW1Q2JpZxsEnFKrPvDuiRMmQgU4fzHU1wsvM5EqgGAWRJ3cmwbtS8u1HQjrEHg3YFb7XGnFovPydJ8qpaGNNd2hSEPoheWd27EABdGH/<0;1>/*)#78r8grf2",
              group = clap::ArgGroup::new("descriptor_input").required(true).multiple(true).args(["phrases", "template", "from_mk1"]))]
    Descriptor {
        /// One or more md1 phrases, or `-` to read them from stdin. Mutually exclusive with --template.
        #[arg(num_args = 0..)]
        phrases: Vec<String>,
        /// BIP 388 template. Requires at least one --key. Mutually exclusive with phrases.
        #[arg(long, value_name = "TEMPLATE", conflicts_with = "phrases")]
        template: Option<String>,
        /// Concrete xpub for placeholder @i, or the origin-notated
        /// @i=[fingerprint/path]xpub form (BIP-380). Repeatable. Requires
        /// --template. An origin-notated key's path must AGREE with the
        /// slot's inline template origin when both are present (never an
        /// override); its fingerprint must AGREE with --fingerprint when
        /// both name the same slot.
        #[arg(
            long = "key",
            value_name = "@i=XPUB|@i=[fp/path]XPUB",
            requires = "template",
            // REVIEW-converter-whole-diff-r1 I4 — the T-row flags have no
            // meaning on the S row. `requires = "template"` alone did NOT
            // refuse them: it fires only when the whole
            // `<PHRASES|--template>` group is absent, so with a policy card
            // supplied it was inert, and `--key`/`--fingerprint`/`--path`
            // were accepted and silently discarded on a SUCCESSFUL
            // composition (measured 2026-08-30: same descriptor, same
            // checksum `#9uzthz8n`, exit 0). Declared here so the conflict is
            // structural on every entrance rather than a runtime check one
            // route could forget.
            //
            // `phrases` is in the list for the same reason and it is the
            // PRE-EXISTING half: `md descriptor <keyed md1 card> --key @0=X`
            // also composed at exit 0 with the key discarded (measured
            // 2026-08-30 on the v-d-rt keyed card: byte-identical output with
            // and without the flag). Nothing legitimate is lost -- these three
            // flags already `requires = "template"`, and `--template` already
            // `conflicts_with = "phrases"`, so no valid invocation pairs them
            // with phrases; the declaration only makes the existing rule
            // actually fire.
            conflicts_with_all = ["phrases", "from_mk1", "from_mk1_file", "seats"],
        )]
        keys: Vec<String>,
        /// Master-key fingerprint for placeholder @i. Repeatable. Requires
        /// --template. Must AGREE with an origin-notated --key's own
        /// fingerprint when both name the same slot -- never a silent
        /// override.
        #[arg(
            long = "fingerprint",
            value_name = "@i=HEX",
            requires = "template",
            // REVIEW-converter-whole-diff-r1 I4 — the T-row flags have no
            // meaning on the S row. `requires = "template"` alone did NOT
            // refuse them: it fires only when the whole
            // `<PHRASES|--template>` group is absent, so with a policy card
            // supplied it was inert, and `--key`/`--fingerprint`/`--path`
            // were accepted and silently discarded on a SUCCESSFUL
            // composition (measured 2026-08-30: same descriptor, same
            // checksum `#9uzthz8n`, exit 0). Declared here so the conflict is
            // structural on every entrance rather than a runtime check one
            // route could forget.
            //
            // `phrases` is in the list for the same reason and it is the
            // PRE-EXISTING half: `md descriptor <keyed md1 card> --key @0=X`
            // also composed at exit 0 with the key discarded (measured
            // 2026-08-30 on the v-d-rt keyed card: byte-identical output with
            // and without the flag). Nothing legitimate is lost -- these three
            // flags already `requires = "template"`, and `--template` already
            // `conflicts_with = "phrases"`, so no valid invocation pairs them
            // with phrases; the declaration only makes the existing rule
            // actually fire.
            conflicts_with_all = ["phrases", "from_mk1", "from_mk1_file", "seats"],
        )]
        fingerprints: Vec<String>,
        /// Shared origin path, applied PER SLOT to whichever @i the
        /// template gave no inline origin -- a slot's inline template
        /// origin always wins. Same VALUE grammar as `md encode --path`
        /// (named, hex or literal) but NOT the same rule: `md encode
        /// --path` replaces the declaration wholesale, this fills only the
        /// slots that declared nothing. A slot with neither an inline
        /// origin nor this flag hits today's non-canonical-wrapper
        /// refusal.
        #[arg(
            long,
            value_name = "PATH",
            requires = "template",
            // REVIEW-converter-whole-diff-r1 I4 — the T-row flags have no
            // meaning on the S row. `requires = "template"` alone did NOT
            // refuse them: it fires only when the whole
            // `<PHRASES|--template>` group is absent, so with a policy card
            // supplied it was inert, and `--key`/`--fingerprint`/`--path`
            // were accepted and silently discarded on a SUCCESSFUL
            // composition (measured 2026-08-30: same descriptor, same
            // checksum `#9uzthz8n`, exit 0). Declared here so the conflict is
            // structural on every entrance rather than a runtime check one
            // route could forget.
            //
            // `phrases` is in the list for the same reason and it is the
            // PRE-EXISTING half: `md descriptor <keyed md1 card> --key @0=X`
            // also composed at exit 0 with the key discarded (measured
            // 2026-08-30 on the v-d-rt keyed card: byte-identical output with
            // and without the flag). Nothing legitimate is lost -- these three
            // flags already `requires = "template"`, and `--template` already
            // `conflicts_with = "phrases"`, so no valid invocation pairs them
            // with phrases; the declaration only makes the existing rule
            // actually fire.
            conflicts_with_all = ["phrases", "from_mk1", "from_mk1_file", "seats"],
        )]
        path: Option<String>,
        /// mk1 key-card string. Repeatable, and a single occurrence also
        /// takes several values (`--from-mk1 mk1a mk1b mk1c`) so a natural
        /// paste of a scanned card set works without repeating the flag.
        /// Supplied TOGETHER WITH the KEYLESS md1 phrases of a policy card:
        /// the seating engine matches each card to the slot whose declared
        /// origin it satisfies, then composes the concrete descriptor.
        /// Mutually exclusive with --template.
        #[arg(
            long = "from-mk1",
            value_name = "STRING",
            num_args = 1..,
            conflicts_with = "template"
        )]
        from_mk1: Vec<String>,
        /// Read mk1 key-card strings from FILE, one per line. Blank lines
        /// and `#` comments are skipped; any other line is refused rather
        /// than ignored. Combines with --from-mk1. `-` reads stdin; a file named `-` is `./-`.
        #[arg(
            long = "from-mk1-file",
            value_name = "FILE",
            conflicts_with = "template"
        )]
        from_mk1_file: Option<std::path::PathBuf>,
        // rustdoc reads `<chunk-set-id>` as an unclosed HTML tag and
        // `-D warnings` (CI's `doc` job) turns that into an error. The text is
        // a CLAP help string, not documentation prose — rewording it would
        // change `md descriptor --help`, the man page and the gui-schema — so
        // the lint is silenced here rather than the help text edited.
        #[allow(rustdoc::invalid_html_tags)]
        /// Assert the seating of one slot: --seat '@i=<chunk-set-id>',
        /// repeatable. The id is the FULL five-hex-digit label a seating
        /// refusal prints beside each card, never a prefix. If that id
        /// auto-partitioned into several collided cards, add '#<k>' (the
        /// 1-based ordinal from its own '<id>#<k>' label) to bind one
        /// specific carrier -- the bare id alone refuses as ambiguous
        /// among them. The named card must still satisfy the slot's
        /// declared origin, so --seat can only choose among seatings the
        /// engine already permits -- it never places a card the engine
        /// would not, never silences what the cards say of their wallet, and never fills a
        /// missing-card gap.
        #[arg(
            long = "seat",
            value_name = "@i=CHUNK-SET-ID[#K]",
            conflicts_with = "template"
        )]
        seats: Vec<String>,
        /// Network for xpub validation.
        #[arg(long, value_enum, default_value_t = CliNetwork::Mainnet)]
        network: CliNetwork,
        /// Collapse the multipath group to ONE chain (0 = receive, 1 = change).
        /// Omit for the multipath <0;1> form.
        #[arg(long)]
        chain: Option<u32>,
        /// Sugar for --chain 1.
        #[arg(long, conflicts_with = "chain")]
        change: bool,
        /// Put the KEYED md1 card on stdout instead of the concrete
        /// descriptor: `--emit md1`, minted from the seating result. Needs
        /// --from-mk1/--from-mk1-file input -- a template's minting tool is
        /// `md encode`, and a card on the positional is that artifact
        /// already. Changes the OUTPUT FORM only; every seating rule is
        /// unaffected.
        //
        // N2 (`design/SPEC_mdcli_mini.md`). `conflicts_with = "json"` because
        // `--json`'s envelope carries a `descriptor` field this form does not
        // produce; the cycle ships no new JSON envelope (SPEC "Non-goals"),
        // and a silently discarded flag on this verb is precisely
        // REVIEW-converter-whole-diff-r1 I4's finding.
        #[arg(
            long = "emit",
            value_name = "FORM",
            value_enum,
            conflicts_with = "json"
        )]
        emit: Option<cmd::descriptor::Emit>,
        /// Write the KEYED md1 artifact to FILE instead of stdout, CREATED
        /// 0600 -- mirrors `md encode --out` (F-244) byte for byte, which a
        /// shell redirect cannot do. OVERWRITES an existing file, and
        /// tightens its mode; with --verify-against, a NOT spend-equal verdict
        /// writes nothing to FILE. The file holds exactly what stdout would have
        /// (grouped only under `--group-size`); the chunk-set-id and the
        /// advisories still go to stderr. Refused (exit 8) when FILE is the
        /// --from-mk1-file or --verify-against file. Replacing an existing file prints
        /// `md: replaced FILE` on stderr. `--out -` is stdout; a file named `-` is `./-`. Only
        /// meaningful with `--emit
        /// md1` -- `requires = "emit"` refuses it structurally rather than
        /// silently discarding it on the plain descriptor row (the I4
        /// defect class this cycle keeps naming on this verb).
        #[arg(long = "out", value_name = "FILE", requires = "emit")]
        out_file: Option<std::path::PathBuf>,
        /// Group each md1 string on stdout every N characters, for hand
        /// engraving (0 = unbroken, the default) -- mirrors `md encode
        /// --group-size` exactly. Only meaningful with `--emit md1`; see
        /// `--out`'s note on `requires`.
        #[arg(long, default_value_t = 0, requires = "emit")]
        group_size: u16,
        /// Separator to use with `--group-size`: `space` (keyword) or the
        /// literal " " -- mirrors `md encode --separator` exactly. Whitespace
        /// only. Only meaningful with `--emit md1`; see `--out`'s note on
        /// `requires`.
        #[arg(
            long,
            default_value = "space",
            value_parser = parse_separator,
            requires = "emit"
        )]
        separator: char,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
        /// SPEND-EQUAL comparison target — an md1 string or a FILE holding
        /// one or more, one per line. Wires `seat::compose::spend_equal`:
        /// states SPEND-EQUAL or NOT, names the failing half (structure,
        /// values, use-sites), and states that origin metadata is excluded
        /// and why. `-` reads stdin; a file named `-` is `./-`.
        ///
        /// Exit codes: 0 = spend-equal; 1 = NOT spend-equal (a check said
        /// no); an input that does not decode is 2, and a file that cannot
        /// be read 32 -- so a mistyped input can never read as "not equal",
        /// the false signal that invites re-cutting a good plate.
        ///
        /// Admissible on every input mode that composes a descriptor here
        /// (the positional card, --from-mk1/--from-mk1-file seating,
        /// --template) — deliberately NOT the T-row `requires = "template"`
        /// plus `conflicts_with_all` pattern, which would make it unusable
        /// on exactly the two modes the FOLLOWUP exists for.
        #[arg(long = "verify-against", value_name = "md1|FILE")]
        verify_against: Option<String>,
        /// Accept a template with a spend path that requires no signature,
        /// mirroring `md encode --experimental`.
        ///
        /// Without this, a card authored with `--experimental` could be
        /// VERIFIED but never rendered: `md descriptor` and `md address` both
        /// refused it, and the refusal PRESCRIBED this flag, which did not
        /// exist here -- so the operator's next action was guaranteed to fail
        /// with a clap error (F-547). `md verify` already carries it for the
        /// same reason: holding a plate you cannot read is worse than not
        /// authoring it.
        #[arg(long)]
        experimental: bool,
        /// Render a CARD whose policy is not valid miniscript (an untyped
        /// tree, a non-B script root or tap leaf, an unsatisfiable tap leaf,
        /// or a violation of timelock range, placement, script size or satisfaction
        /// limits), which is refused without it. Prints a loud warning:
        /// funds sent to such a wallet may be unspendable or spendable
        /// without a signature. A card whose script md cannot build a
        /// descriptor from is refused with it too. It also renders a card that
        /// nobody can ever spend. No effect on another valid policy, or on
        /// --template, whose parse refuses such policies outright.
        #[arg(long = "allow-invalid-miniscript")]
        allow_invalid_miniscript: bool,
        #[arg(long = "accept-coin-type-mismatch", help = COIN_TYPE_HELP)]
        accept_coin_type_mismatch: bool,
        #[arg(long = "accept-tie-mismatch", help = TIE_HELP)]
        accept_tie_mismatch: bool,
    },

    /// Derive bitcoin addresses from a wallet-policy-mode descriptor.
    // R9 — see the identical comment on `descriptor_input` above.
    #[command(after_long_help = "EXAMPLES:\n  $ md address md1paxjrssqyqfdsssj5qqcqz6qu79mg9r23gqqqqqq9m5rru59s2su80l8mz3vym5gynl md1paxjrss84egz4ep5859p875x67p5s3wem7sgluxl3d2a3syx3m7halmt5tn6dm6njnn md1paxjrssfeh6reknylagmwyjycf8044xtt9flsdlkvt6f6cthyl9yq7w6895ffdvcm7\n  bc1qtncy45g8qy8laah6jvxn6ppvj0s9rluxj5uxf6",
              group = clap::ArgGroup::new("address_input").required(true).multiple(true).args(["phrases", "template", "from_mk1"]))]
    Address {
        /// One or more md1 phrases, or `-` to read them from stdin. Mutually exclusive with --template.
        #[arg(num_args = 0..)]
        phrases: Vec<String>,
        /// BIP 388 template. Requires at least one --key. Mutually exclusive with phrases.
        #[arg(long, value_name = "TEMPLATE", conflicts_with = "phrases")]
        template: Option<String>,
        /// Concrete xpub for placeholder @i, or the origin-notated
        /// @i=[fingerprint/path]xpub form (BIP-380). Repeatable. Requires
        /// --template. An origin-notated key's path must AGREE with the
        /// slot's inline template origin when both are present (never an
        /// override); its fingerprint must AGREE with --fingerprint when
        /// both name the same slot.
        #[arg(
            long = "key",
            value_name = "@i=XPUB|@i=[fp/path]XPUB",
            requires = "template",
            // REVIEW-converter-whole-diff-r1 I4 — the T-row flags have no
            // meaning on the S row. `requires = "template"` alone did NOT
            // refuse them: it fires only when the whole
            // `<PHRASES|--template>` group is absent, so with a policy card
            // supplied it was inert, and `--key`/`--fingerprint`/`--path`
            // were accepted and silently discarded on a SUCCESSFUL
            // composition (measured 2026-08-30: same descriptor, same
            // checksum `#9uzthz8n`, exit 0). Declared here so the conflict is
            // structural on every entrance rather than a runtime check one
            // route could forget.
            //
            // `phrases` is in the list for the same reason and it is the
            // PRE-EXISTING half: `md descriptor <keyed md1 card> --key @0=X`
            // also composed at exit 0 with the key discarded (measured
            // 2026-08-30 on the v-d-rt keyed card: byte-identical output with
            // and without the flag). Nothing legitimate is lost -- these three
            // flags already `requires = "template"`, and `--template` already
            // `conflicts_with = "phrases"`, so no valid invocation pairs them
            // with phrases; the declaration only makes the existing rule
            // actually fire.
            conflicts_with_all = ["phrases", "from_mk1", "from_mk1_file", "seats"],
        )]
        keys: Vec<String>,
        /// Master-key fingerprint for placeholder @i. Repeatable. Requires
        /// --template. Must AGREE with an origin-notated --key's own
        /// fingerprint when both name the same slot -- never a silent
        /// override.
        #[arg(
            long = "fingerprint",
            value_name = "@i=HEX",
            requires = "template",
            // REVIEW-converter-whole-diff-r1 I4 — the T-row flags have no
            // meaning on the S row. `requires = "template"` alone did NOT
            // refuse them: it fires only when the whole
            // `<PHRASES|--template>` group is absent, so with a policy card
            // supplied it was inert, and `--key`/`--fingerprint`/`--path`
            // were accepted and silently discarded on a SUCCESSFUL
            // composition (measured 2026-08-30: same descriptor, same
            // checksum `#9uzthz8n`, exit 0). Declared here so the conflict is
            // structural on every entrance rather than a runtime check one
            // route could forget.
            //
            // `phrases` is in the list for the same reason and it is the
            // PRE-EXISTING half: `md descriptor <keyed md1 card> --key @0=X`
            // also composed at exit 0 with the key discarded (measured
            // 2026-08-30 on the v-d-rt keyed card: byte-identical output with
            // and without the flag). Nothing legitimate is lost -- these three
            // flags already `requires = "template"`, and `--template` already
            // `conflicts_with = "phrases"`, so no valid invocation pairs them
            // with phrases; the declaration only makes the existing rule
            // actually fire.
            conflicts_with_all = ["phrases", "from_mk1", "from_mk1_file", "seats"],
        )]
        fingerprints: Vec<String>,
        /// Shared origin path, applied PER SLOT to whichever @i the template
        /// gave no inline origin -- a slot's inline template origin always
        /// wins. Accepts named (bip44|48|49|84|86), hex (0xNN), or literal
        /// (m/...) forms. Named forms use coin type 0' on mainnet and 1' on
        /// testnet, signet and regtest.
        /// A name fits one script and is refused on another: bip44 pkh, bip49
        /// sh(wpkh), bip84 wpkh, bip86 tr with one key, bip48 wsh (2') and
        /// sh(wsh) (1').
        ///
        /// Same VALUE grammar as `md encode --path` but NOT the same rule:
        /// `md encode --path` replaces the declaration wholesale, this fills
        /// only the slots that declared nothing. A slot with neither an
        /// inline origin nor this flag still hits "non-canonical wrapper
        /// requires explicit origin for @N".
        #[arg(
            long,
            value_name = "PATH",
            requires = "template",
            // REVIEW-converter-whole-diff-r1 I4 — the T-row flags have no
            // meaning on the S row. `requires = "template"` alone did NOT
            // refuse them: it fires only when the whole
            // `<PHRASES|--template>` group is absent, so with a policy card
            // supplied it was inert, and `--key`/`--fingerprint`/`--path`
            // were accepted and silently discarded on a SUCCESSFUL
            // composition (measured 2026-08-30: same descriptor, same
            // checksum `#9uzthz8n`, exit 0). Declared here so the conflict is
            // structural on every entrance rather than a runtime check one
            // route could forget.
            //
            // `phrases` is in the list for the same reason and it is the
            // PRE-EXISTING half: `md descriptor <keyed md1 card> --key @0=X`
            // also composed at exit 0 with the key discarded (measured
            // 2026-08-30 on the v-d-rt keyed card: byte-identical output with
            // and without the flag). Nothing legitimate is lost -- these three
            // flags already `requires = "template"`, and `--template` already
            // `conflicts_with = "phrases"`, so no valid invocation pairs them
            // with phrases; the declaration only makes the existing rule
            // actually fire.
            conflicts_with_all = ["phrases", "from_mk1", "from_mk1_file", "seats"],
        )]
        path: Option<String>,
        /// mk1 key-card string. Repeatable, and a single occurrence also
        /// takes several values (`--from-mk1 mk1a mk1b mk1c`) so a natural
        /// paste of a scanned card set works without repeating the flag.
        /// Supplied TOGETHER WITH the KEYLESS md1 phrases of a policy card:
        /// the seating engine matches each card to the slot whose declared
        /// origin it satisfies, then composes the concrete descriptor.
        /// Mutually exclusive with --template.
        #[arg(
            long = "from-mk1",
            value_name = "STRING",
            num_args = 1..,
            conflicts_with = "template"
        )]
        from_mk1: Vec<String>,
        /// Read mk1 key-card strings from FILE, one per line. Blank lines
        /// and `#` comments are skipped; any other line is refused rather
        /// than ignored. Combines with --from-mk1. `-` reads stdin; a file named `-` is `./-`.
        #[arg(
            long = "from-mk1-file",
            value_name = "FILE",
            conflicts_with = "template"
        )]
        from_mk1_file: Option<std::path::PathBuf>,
        // rustdoc reads `<chunk-set-id>` as an unclosed HTML tag and
        // `-D warnings` (CI's `doc` job) turns that into an error. The text is
        // a CLAP help string, not documentation prose — rewording it would
        // change `md descriptor --help`, the man page and the gui-schema — so
        // the lint is silenced here rather than the help text edited.
        #[allow(rustdoc::invalid_html_tags)]
        /// Assert the seating of one slot: --seat '@i=<chunk-set-id>',
        /// repeatable. The id is the FULL five-hex-digit label a seating
        /// refusal prints beside each card, never a prefix. If that id
        /// auto-partitioned into several collided cards, add '#<k>' (the
        /// 1-based ordinal from its own '<id>#<k>' label) to bind one
        /// specific carrier -- the bare id alone refuses as ambiguous
        /// among them. The named card must still satisfy the slot's
        /// declared origin, so --seat can only choose among seatings the
        /// engine already permits -- it never places a card the engine
        /// would not, never silences what the cards say of their wallet, and never fills a
        /// missing-card gap.
        #[arg(
            long = "seat",
            value_name = "@i=CHUNK-SET-ID[#K]",
            conflicts_with = "template"
        )]
        seats: Vec<String>,
        /// Network for xpub validation and address rendering.
        #[arg(long, value_enum, default_value_t = CliNetwork::Mainnet)]
        network: CliNetwork,
        /// Multipath alternative selector (0 = receive, 1 = change for canonical <0;1>/*).
        #[arg(long, default_value_t = 0)]
        chain: u32,
        /// Sugar for --chain 1.
        #[arg(long, conflicts_with = "chain")]
        change: bool,
        /// Starting index along the wildcard.
        #[arg(long, default_value_t = 0)]
        index: u32,
        /// Number of consecutive addresses to derive starting at --index.
        #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..=1000))]
        count: u32,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
        /// Accept a template with a spend path that requires no signature,
        /// mirroring `md encode --experimental`.
        ///
        /// Without this, a card authored with `--experimental` could be
        /// VERIFIED but never rendered: `md descriptor` and `md address` both
        /// refused it, and the refusal PRESCRIBED this flag, which did not
        /// exist here -- so the operator's next action was guaranteed to fail
        /// with a clap error (F-547). `md verify` already carries it for the
        /// same reason: holding a plate you cannot read is worse than not
        /// authoring it.
        #[arg(long)]
        experimental: bool,
        /// Render a CARD whose policy is not valid miniscript (an untyped
        /// tree, a non-B script root or tap leaf, an unsatisfiable tap leaf,
        /// or a violation of timelock range, placement, script size or satisfaction
        /// limits), which is refused without it. Prints a loud warning:
        /// funds sent to such a wallet may be unspendable or spendable
        /// without a signature. A card whose script md cannot build a
        /// descriptor from is refused with it too. It also renders a card that
        /// nobody can ever spend. No effect on another valid policy, or on
        /// --template, whose parse refuses such policies outright.
        #[arg(long = "allow-invalid-miniscript")]
        allow_invalid_miniscript: bool,
        #[arg(long = "accept-coin-type-mismatch", help = COIN_TYPE_HELP)]
        accept_coin_type_mismatch: bool,
        #[arg(long = "accept-tie-mismatch", help = TIE_HELP)]
        accept_tie_mismatch: bool,
    },
    /// Turn a CONCRETE output descriptor back into the pieces md engraves:
    /// the keyless BIP-388 template, one origin-notated key line per slot, and
    /// the per-slot --fingerprint flags.
    ///
    /// The inverse of `md descriptor`. Takes ONE descriptor — real xpubs, with
    /// or without a `#checksum`, multipath (`<0;1>`) or fixed-path (BIP-389's
    /// `/**` shorthand for `/<0;1>/*` is also accepted, on either spelling).
    /// Bitcoin Core's `listdescriptors` JSON and separate receive/change
    /// descriptor PAIRS are refused with guidance rather than parsed.
    #[command(
        after_long_help = "EXAMPLES:\n  $ md decompose \"wpkh([73c5da0a/48'/0'/0'/2']xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf/<0;1>/*)\" --emit template\n  wpkh(@0/48'/0'/0'/2'/<0;1>/*)"
    )]
    #[command(group = clap::ArgGroup::new("decompose_source").required(true).args(["descriptors", "in_file"]))]
    Decompose {
        /// The concrete output descriptor. Exactly one; two are refused with
        /// the receive/change-pair guidance. Use `-` to read it from stdin.
        #[arg(num_args = 1..)]
        descriptors: Vec<String>,
        /// Read the descriptor from FILE instead of argv — decompose's own
        /// input material (SPEC §6b). Blank lines and `#` comments are
        /// skipped; a file holding a receive/change PAIR draws the pair
        /// guidance, not a parse error. `-` reads stdin; a file named `-` is `./-`.
        #[arg(long = "in", value_name = "FILE")]
        in_file: Option<std::path::PathBuf>,
        /// Which artifact to print. `all` (the default) prints template, key
        /// lines and fingerprint flags under `#` headers; the single-section
        /// forms redirect straight into the file the next command wants.
        /// `commands` prints runnable `md encode` / `mk encode` lines for each
        /// mint route md has proven reproduces the descriptor, withholding any
        /// other route with one line, and REFUSES when any key states no origin
        /// (an mk1 card binds key to origin by design) or when no route
        /// reproduces the descriptor. `template` and `all` REFUSE when a key's
        /// use-site is one an md1 card cannot hold (a fixed step such as
        /// `/0/*`, or none).
        #[arg(long, value_enum, default_value_t = cmd::decompose::Emit::All)]
        emit: cmd::decompose::Emit,
        /// Network the descriptor's extended keys must belong to.
        #[arg(long, value_enum, default_value_t = CliNetwork::Mainnet)]
        network: CliNetwork,
        #[arg(long = "accept-coin-type-mismatch", help = COIN_TYPE_HELP)]
        accept_coin_type_mismatch: bool,
    },
    /// Emit a machine-readable JSON description of this CLI's flag surface
    /// (SPEC §7 of the mnemonic-gui v0.2 plan). Consumed by the mnemonic-gui
    /// overlay to bootstrap and drift-check per-subcommand widget schemas.
    #[cfg(feature = "json")]
    #[command(name = "gui-schema")]
    GuiSchema,
    /// Deprecated: use `mnemonic repair` (it takes the same md1 strings).
    ///
    /// BCH error-correction for md1 strings. Wraps `md_codec::decode_with_correction`
    /// and renders a per-chunk repair report.
    ///
    /// Exit codes (the constellation's bit sums; D26's meanings):
    ///   0  -- nothing to correct
    ///   16 -- a correction was applied and is verified by reassembly, or will
    ///         be when the rest of an incomplete chunk set is reassembled
    ///   20 -- a correction to a single string, which has no second check:
    ///         verify the card before trusting it
    ///   22 -- a corrected string, or set, that this release does not read; it is
    ///         printed
    ///   2  -- uncorrectable, or the strings are not a card (including a
    ///         chunk set with a repeated, stray or extra chunk); nothing is
    ///         printed and the failing chunk is named on stderr
    ///   32 -- the --in file or stdin could not be read; or stdout failed,
    ///         added to the code above
    ///   64 -- a bad command line
    #[command(
        hide = true,
        after_long_help = "ATOMIC SEMANTICS (multi-chunk):\n  When more than one md1 chunk is supplied, the call is atomic per plan\n  §1 D28: if ANY chunk fails BCH error-correction capacity (> 4 errors),\n  the WHOLE call exits 2 with the failing chunk index named on stderr.\n  NO partial corrected chunks are emitted on stdout.\n  An INCOMPLETE set (or one chunk of a larger set) is corrected chunk\n  by chunk and printed: exit 16 if a correction was applied, 0 if every\n  chunk was clean.\n\nINPUT FORMAT:\n  Accepts BOTH chunked-form md1 strings (those bearing a chunk header, as\n  emitted by `md encode --force-chunked` or by automatic chunking when the\n  payload exceeds 320 bits) AND non-chunked single-string md1 (those\n  emitted by plain `md encode` for small payloads). Since md-codec v0.35.0,\n  single-string md1 are repaired directly — no need to fall back to\n  `md decode`.\n\nEXAMPLES:\n  $ md repair md1pqpm6jz2qqvqlqvrt6fr6t3wd\n  $ md repair md1paxjrssqyqfdsssj5qqcqz6qu79mg9r23gqqqqqq9m5rru59s2su80l8mz3vym5gynl md1paxjrss84eg24ep5859p875x67p5s3wem7sgluxl3d2a3syx3m7halmt5tn6dm6njnn md1paxjrssfeh6reknylagmwyjycf8044xtt9flsdlkvt6f6cthyl9yq7w6895ffdvcm7\n  $ md repair --json md1pqpm6jz2qqvqlqvrt6fr6t3wd"
    )]
    Repair(cmd::repair::RepairArgs),
    /// Generate roff man pages for the whole `md` CLI tree into a directory.
    ///
    /// Writes one `<name>.1` page per (sub)command via `clap_mangen`, rendered
    /// directly from the compiled clap `Command` tree (binary-faithful by
    /// construction). `scripts/install.sh` invokes this post-install to drop
    /// pages into the user manpath (no sudo, no system files).
    #[command(name = "gen-man")]
    GenMan {
        /// Directory to write `*.1` man pages into (created if absent).
        #[arg(long, value_name = "DIR")]
        out: std::path::PathBuf,
    },
}

// The render verbs already take literal md1 values. Expand only a lone
// dash so template mode and existing multi-card argument lists stay intact.
fn render_cards(
    phrases: Vec<String>,
    mk_file: Option<&std::path::Path>,
    verify: Option<&str>,
) -> Result<Vec<String>, CliError> {
    if !phrases.iter().any(|p| p == "-") {
        return cmd::card::strings_of_args(&phrases, "- <");
    }
    if mk_file == Some(std::path::Path::new("-")) || verify == Some("-") {
        return Err(CliError::Usage(
            "The md1 card and another input both read stdin. Give `-` to only one input.".into(),
        ));
    }
    // These verbs have no `--in`: the terminal hint names the shell form.
    cmd::read_md1_strings(&phrases, "- <")
}

/// Merge `--from-mk1` values with `--from-mk1-file`'s lines. Both channels
/// feed ONE list; the input pipeline dedupes it, so overlapping channels are
/// harmless by construction rather than by a rule here (SPEC A3(a) step 1).
fn collect_mk1(inline: &[String], file: Option<&std::path::Path>) -> Result<Vec<String>, CliError> {
    let mut out = inline.to_vec();
    if let Some(p) = file {
        out.extend(seat::read_mk1_file(p)?);
    }
    Ok(out)
}

fn main() -> ExitCode {
    // argv-hardening: no core dumps. It does NOT hide /proc/$PID/cmdline.
    process_hardening::set_non_dumpable();
    argv_warn::announce(&Cli::command());
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            // --help and --version go to stdout under the same write-error
            // rule as the verbs (`out`); a parse error goes to stderr, in
            // md's own words: never the text of an argument (MDE-W1).
            if e.use_stderr() {
                let argv: Vec<String> = std::env::args_os()
                    .map(|a| a.to_string_lossy().into_owned())
                    .collect();
                let text = clap_text::clap_error_text(&Cli::command(), &e, &argv);
                let _ = std::io::stderr().write_all(text.as_bytes());
            } else if !out::read_only() {
                if let Err(w) = e.print() {
                    out::failed(&w);
                }
            }
            return ExitCode::from(out::exit_code(clap_exit_code(&e)));
        }
    };
    // SPEC_repair_move §6.1 (mnemonic-toolkit): `md repair` is hidden and
    // deprecated. Its note is printed once the verb has parsed, on success
    // and refusal alike, and last: md has no last-line contract.
    let deprecated_repair = matches!(cli.command, Command::Repair(_));
    let code = match dispatch(cli.command) {
        Ok(code) => code,
        Err(e) => {
            // Whatever a parser quoted from an argument is not printed back
            // (MDE-W5).
            eprintln!("md: {}", no_echo::shown(&e.to_string()));
            if let CliError::Codec(error) = &e {
                print_keep_card_note(error);
            }
            e.exit_code()
        }
    };
    if deprecated_repair {
        // A failed write of the note adds nothing to the exit status.
        let _ = writeln!(std::io::stderr(), "{REPAIR_DEPRECATION_NOTE}");
    }
    ExitCode::from(out::exit_code(code))
}

fn print_keep_card_note(error: &md_codec::Error) {
    match error {
        md_codec::Error::WireVersionMismatch { got } => eprintln!("{}", keep_card_note(*got)),
        md_codec::Error::UnknownTlv { .. } | md_codec::Error::VersionDisagrees { .. } => {
            eprintln!("note: Keep the card. Use a version of md that reads it.")
        }
        _ => {}
    }
}

/// What goes with the refusal of a card by its version. md 0.24.0 and earlier
/// had a flag beside the number in the first character, so their versions 4 and
/// 8 read as six numbers here. The number alone does not prove such a card.
fn keep_card_note(got: u8) -> &'static str {
    match got {
        4 | 8 | 9 | 17 | 20 | 24 => {
            "note: Keep the card. It may be an older one, which md 0.24.0 reads: \
             https://github.com/bg002h/descriptor-mnemonic/releases/tag/descriptor-mnemonic-md-cli-v0.24.0"
        }
        _ => "note: Keep the card. Use a version of md that reads it.",
    }
}

/// Whether `--network` was typed on this verb (the coin-type refusal of an md1
/// card says so, or says that the run is on the default). Only for a verb that
/// has the flag, after its arguments have parsed.
fn network_given() -> bool {
    Cli::command()
        .get_matches()
        .subcommand()
        .is_some_and(|(_, m)| {
            m.value_source("network") == Some(clap::parser::ValueSource::CommandLine)
        })
}

/// The one stderr line `md repair` prints (SPEC_repair_move §6.1).
pub(crate) const REPAIR_DEPRECATION_NOTE: &str = "note: `md repair` is deprecated and will be \
    removed in a later release; use `mnemonic repair`, which takes the same md1 strings and \
    exits the same way.";

/// The exit status of a clap outcome: 0 for `--help`/`--version`, else 64
/// (USAGE, spec decision 2) for every parse error -- an unknown verb or flag,
/// a missing argument, a conflict, a bad setting value, non-UTF-8 argv, and
/// `md` with no verb. md's input values (keys, fingerprints, templates, md1
/// strings) are free strings to clap and judged by the verbs, so no clap
/// value error is about an input (those would be 2).
fn clap_exit_code(e: &clap::Error) -> u8 {
    if e.exit_code() == 0 {
        exit::OK
    } else {
        exit::USAGE
    }
}

/// v0.18 Item G — reject `--unspendable-key` values that aren't the BIP-341
/// NUMS H-point literal hex. Empty-string and segwitv0-incompat checks fire
/// upstream of this guard; what reaches here is `Some(<non-empty-tap-value>)`.
#[cfg(feature = "cli-compiler")]
fn validate_unspendable_key_nums_only(uk: Option<&str>) -> Result<(), CliError> {
    if let Some(v) = uk {
        if v != parse::template::NUMS_H_POINT_X_ONLY_HEX {
            return Err(CliError::Input(
                "--unspendable-key currently only accepts the BIP-341 NUMS H-point literal hex \
                 (50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0) or omitted \
                 (auto-NUMS default). Other forms (xpub-style descriptor keys, arbitrary x-only \
                 hex) are deferred to a future version."
                    .into(),
            ));
        }
    }
    Ok(())
}

fn dispatch(c: Command) -> Result<u8, CliError> {
    #[cfg(not(feature = "json"))]
    if matches!(
        &c,
        Command::Encode { json: true, .. }
            | Command::Decode { json: true, .. }
            | Command::Inspect { json: true, .. }
            | Command::Bytecode { json: true, .. }
            | Command::Compile { json: true, .. }
            | Command::Compose { json: true, .. }
            | Command::Descriptor { json: true, .. }
            | Command::Address { json: true, .. }
    ) {
        return Err(CliError::Usage(
            "--json requires a build with the json feature".into(),
        ));
    }
    match c {
        Command::Encode {
            template,
            in_file,
            out_file,
            from_policy,
            context,
            unspendable_key,
            path,
            keys,
            fingerprints,
            network,
            force_chunked,
            group_size,
            separator,
            force_long_code,
            policy_id_fingerprint,
            json,
            experimental,
            accept_coin_type_mismatch,
        } => {
            // FIX_stdio_contract D10, D9 (§6j J6): `--out -` with `--json` is
            // refused before anything is read; otherwise `--out -` is "no --out",
            // mapped before the guard so no file named `-` is written.
            if json && out_file.as_deref() == Some(std::path::Path::new("-")) {
                return Err(CliError::Usage(
                    "--out - and --json both write to stdout; give --out FILE, or leave out --out."
                        .into(),
                ));
            }
            let out_file = out_file.filter(|p| p.as_os_str() != "-");
            // FIX_bh1119_md_out_names_input S2: the guard is the first statement.
            cmd::refuse_output_names_input(
                out_file.is_none() || json,
                out_file.as_deref(),
                json && out_file.is_some(),
                &cmd::InputName::in_or_stdin(in_file.as_deref(), &[]),
            )?;
            // R2: a usage error before `--in` is read.
            cmd::encode::refuse_force_long_code(force_long_code)?;
            let template_str: String = if let Some(expr) = from_policy {
                #[cfg(feature = "cli-compiler")]
                {
                    if unspendable_key.as_deref() == Some("") {
                        return Err(CliError::Input(
                            "--unspendable-key must not be empty (omit the flag for auto-NUMS default)".into()));
                    }
                    let ctx: compile::ScriptContext = context
                        .ok_or_else(|| {
                            CliError::Usage("--from-policy requires --context tap|segwitv0".into())
                        })?
                        .parse()
                        .map_err(|e: compile::CompileError| CliError::Compile(e.to_string()))?;
                    if matches!(ctx, compile::ScriptContext::SegwitV0) && unspendable_key.is_some()
                    {
                        return Err(CliError::Usage(
                            "--unspendable-key is only valid for --context tap (segwitv0 has no internal key)".into()));
                    }
                    validate_unspendable_key_nums_only(unspendable_key.as_deref())?;
                    compile::compile_policy_to_template(&expr, ctx, unspendable_key.as_deref())
                        .map_err(CliError::from)?
                }
                #[cfg(not(feature = "cli-compiler"))]
                {
                    let _ = (expr, context, unspendable_key);
                    return Err(CliError::Io(
                        "--from-policy requires the cli-compiler feature".into(),
                    ));
                }
            } else {
                if unspendable_key.is_some() {
                    return Err(CliError::Usage(
                        "--unspendable-key is only meaningful with --from-policy".into(),
                    ));
                }
                // P3 §6b: the template arrives on argv or from `--in FILE`.
                // clap declares the two mutually exclusive, so there is no
                // precedence rule to invent here.
                match (template, in_file.as_deref()) {
                    (Some(t), _) => t,
                    (None, Some(p)) => cmd::read_template_file(p)?,
                    (None, None) => {
                        return Err(CliError::Usage(
                            "encode: TEMPLATE required (on argv, via --in FILE, or use \
                             --from-policy with cli-compiler)"
                                .into(),
                        ));
                    }
                }
            };
            let lines = template_str.lines().count();
            let template_str = parse::template::without_white_space(&template_str)?;
            if json && group_size > 0 && out_file.is_none() {
                eprintln!("note: --group-size changes nothing here: --json prints whole strings.");
            }
            let done = cmd::encode::run(cmd::encode::EncodeArgs {
                template: &template_str,
                out_file: out_file.as_deref(),
                keys: &keys,
                fingerprints: &fingerprints,
                path: path.as_deref(),
                network: network.into(),
                network_str: network.as_str(),
                force_chunked,
                group_size: group_size as usize,
                separator,
                force_long_code,
                policy_id_fingerprint,
                json,
                experimental,
                accept_coin_type_mismatch,
            });
            if let Some(path) = in_file.as_deref().filter(|_| done.is_err() && lines > 1) {
                let source = if path == std::path::Path::new("-") {
                    "stdin"
                } else {
                    "input file"
                };
                eprintln!(
                    "note: {source} has multiple lines. md encode takes one template at a time."
                );
            }
            done
        }
        Command::Decode {
            strings,
            in_file,
            json,
        } => {
            cmd::refuse_output_names_input(
                true,
                None,
                false,
                &cmd::InputName::in_or_stdin(in_file.as_deref(), &strings),
            )?;
            cmd::decode::run(&strings, in_file.as_deref(), json)
        }
        Command::Verify {
            strings,
            in_file,
            template,
            keys,
            fingerprints,
            path,
            network,
            experimental,
        } => {
            cmd::refuse_output_names_input(
                true,
                None,
                false,
                &cmd::InputName::in_or_stdin(in_file.as_deref(), &strings),
            )?;
            let template = parse::template::without_white_space(&template)?;
            cmd::verify::run(cmd::verify::VerifyArgs {
                strings: &strings,
                in_file: in_file.as_deref(),
                template: &template,
                keys: &keys,
                fingerprints: &fingerprints,
                path: path.as_deref(),
                network: network.into(),
                experimental,
            })
        }
        Command::Inspect {
            strings,
            in_file,
            json,
        } => {
            cmd::refuse_output_names_input(
                true,
                None,
                false,
                &cmd::InputName::in_or_stdin(in_file.as_deref(), &strings),
            )?;
            cmd::inspect::run(&strings, in_file.as_deref(), json)
        }
        Command::Bytecode {
            strings,
            in_file,
            json,
        } => {
            cmd::refuse_output_names_input(
                true,
                None,
                false,
                &cmd::InputName::in_or_stdin(in_file.as_deref(), &strings),
            )?;
            cmd::bytecode::run(&strings, in_file.as_deref(), json)
        }
        Command::Vectors { out } => cmd::vectors::run(out),
        Command::Compile {
            expr,
            context,
            unspendable_key,
            json,
        } => {
            #[cfg(feature = "cli-compiler")]
            {
                if unspendable_key.as_deref() == Some("") {
                    return Err(CliError::Input(
                        "--unspendable-key must not be empty (omit the flag for auto-NUMS default)"
                            .into(),
                    ));
                }
                if context == "segwitv0" && unspendable_key.is_some() {
                    return Err(CliError::Usage(
                        "--unspendable-key is only valid for --context tap (segwitv0 has no internal key)".into()));
                }
                validate_unspendable_key_nums_only(unspendable_key.as_deref())?;
                cmd::compile::run(&expr, &context, unspendable_key.as_deref(), json)
            }
            #[cfg(not(feature = "cli-compiler"))]
            {
                let _ = (expr, context, unspendable_key, json);
                Err(CliError::Io(
                "compile requires the cli-compiler feature; rebuild with --features cli-compiler".into()))
            }
        }
        Command::Compose {
            wrapper,
            paths,
            scheme,
            experimental,
            json,
            unspendable,
            md_only,
        } => cmd::compose::run(
            &wrapper,
            &paths,
            scheme.as_deref(),
            experimental,
            json,
            unspendable.as_deref(),
            md_only,
        ),
        Command::ShapeKey {
            phrases,
            descriptor,
        } => {
            let phrases = if phrases.is_empty() {
                phrases
            } else {
                cmd::read_md1_strings(&phrases, "- <")?
            };
            cmd::shape_key::run(&phrases, descriptor.as_deref())
        }
        Command::Descriptor {
            phrases,
            template,
            keys,
            fingerprints,
            path,
            from_mk1,
            from_mk1_file,
            seats,
            network,
            chain,
            change,
            emit,
            out_file,
            group_size,
            separator,
            json,
            verify_against,
            experimental,
            allow_invalid_miniscript,
            accept_coin_type_mismatch,
            accept_tie_mismatch,
        } => {
            // FIX_stdio_contract D9 (§6j J6): `--out -` is "no --out".
            let out_file = out_file.filter(|p| p.as_os_str() != "-");
            // FIX_bh1119_md_out_names_input S2/S3: first statement. Inputs in
            // order: --from-mk1-file, then --verify-against when it is a file
            // (the `is_file` test `resolve_verify_against` uses).
            let mut inputs: Vec<cmd::InputName<'_>> = Vec::new();
            if let Some(p) = from_mk1_file.as_deref() {
                inputs.push(cmd::InputName::path("--from-mk1-file", p));
            }
            if let Some(v) = verify_against.as_deref() {
                let p = std::path::Path::new(v);
                if v == "-" {
                    inputs.push(cmd::InputName::stdin());
                } else if p.is_file() {
                    inputs.push(cmd::InputName::path("--verify-against", p));
                }
            }
            if phrases == ["-"] {
                inputs.push(cmd::InputName::stdin());
            }
            cmd::refuse_output_names_input(
                !(emit.is_some() && out_file.is_some()),
                out_file.as_deref(),
                false,
                &inputs,
            )?;
            // FIX_stdio_contract D3 (§6j J2): two stdin readers, refused before any read.
            if from_mk1_file.as_deref() == Some(std::path::Path::new("-"))
                && verify_against.as_deref() == Some("-")
            {
                return Err(CliError::Usage(
                    "--from-mk1-file and --verify-against both read stdin, and stdin can be read once. Give `-` to one of them and a file to the other."
                        .into(),
                ));
            }
            let chain = if change { Some(1) } else { chain };
            cmd::build::check_from_mk1_arity(
                &phrases,
                &from_mk1,
                from_mk1_file.is_some(),
                template.as_deref(),
                "descriptor",
            )?;
            let phrases =
                render_cards(phrases, from_mk1_file.as_deref(), verify_against.as_deref())?;
            let from_mk1 = collect_mk1(&from_mk1, from_mk1_file.as_deref())?;
            let template = template
                .map(|t| parse::template::without_white_space(&t))
                .transpose()?;
            if emit.is_some() && chain.is_some() {
                eprintln!(
                    "note: --chain and --change change nothing here: an md1 card holds both chains."
                );
            }
            cmd::descriptor::run(cmd::descriptor::DescriptorArgs {
                experimental,
                allow_invalid_miniscript,
                phrases: &phrases,
                template: template.as_deref(),
                keys: &keys,
                fingerprints: &fingerprints,
                path: path.as_deref(),
                from_mk1: &from_mk1,
                seats: &seats,
                network: network.into(),
                network_str: network.as_str(),
                chain,
                emit,
                out_file: out_file.as_deref(),
                group_size: group_size as usize,
                separator,
                json,
                verify_against: verify_against.as_deref(),
                accept_coin_type_mismatch,
                accept_tie_mismatch,
                network_given: network_given(),
            })
        }
        Command::Address {
            phrases,
            template,
            keys,
            fingerprints,
            path,
            from_mk1,
            from_mk1_file,
            seats,
            network,
            chain,
            change,
            index,
            count,
            json,
            experimental,
            allow_invalid_miniscript,
            accept_coin_type_mismatch,
            accept_tie_mismatch,
        } => {
            // FIX_bh1119_md_out_names_input S2/S3: first statement.
            let mut inputs: Vec<cmd::InputName<'_>> = from_mk1_file
                .as_deref()
                .map(|p| cmd::InputName::path("--from-mk1-file", p))
                .into_iter()
                .collect();
            if phrases == ["-"] {
                inputs.push(cmd::InputName::stdin());
            }
            cmd::refuse_output_names_input(true, None, false, &inputs)?;
            let chain = if change { 1 } else { chain };
            cmd::build::check_from_mk1_arity(
                &phrases,
                &from_mk1,
                from_mk1_file.is_some(),
                template.as_deref(),
                "address",
            )?;
            let phrases = render_cards(phrases, from_mk1_file.as_deref(), None)?;
            let from_mk1 = collect_mk1(&from_mk1, from_mk1_file.as_deref())?;
            let template = template
                .map(|t| parse::template::without_white_space(&t))
                .transpose()?;
            cmd::address::run(cmd::address::AddressArgs {
                experimental,
                allow_invalid_miniscript,
                phrases: &phrases,
                template: template.as_deref(),
                keys: &keys,
                path: path.as_deref(),
                fingerprints: &fingerprints,
                from_mk1: &from_mk1,
                seats: &seats,
                network: network.into(),
                network_str: network.as_str(),
                chain,
                index,
                count,
                json,
                accept_coin_type_mismatch,
                accept_tie_mismatch,
                network_given: network_given(),
            })
        }
        Command::Decompose {
            descriptors,
            in_file,
            emit,
            network,
            accept_coin_type_mismatch,
        } => {
            // FIX_bh1119_md_out_names_input S3: standard input only when the
            // positional is exactly one `-` (`cmd/decompose.rs:45`).
            let stdin_dash: &[String] = if descriptors.len() == 1 {
                &descriptors
            } else {
                &[]
            };
            cmd::refuse_output_names_input(
                true,
                None,
                false,
                &cmd::InputName::in_or_stdin(in_file.as_deref(), stdin_dash),
            )?;
            cmd::decompose::run(cmd::decompose::DecomposeArgs {
                descriptors: &descriptors,
                in_file: in_file.as_deref(),
                emit,
                network: network.into(),
                accept_coin_type_mismatch,
            })
        }
        #[cfg(feature = "json")]
        Command::GuiSchema => cmd::gui_schema::run(),
        Command::Repair(a) => cmd::repair::run(a),
        Command::GenMan { out } => cmd::gen_man::run(out),
    }
}
