//! `md descriptor` — emit the CONCRETE output descriptor for a wallet policy.
//!
//! Everything else this CLI prints for a wallet policy is either a *template*
//! (`@0`, `@1`, …) or an address. Neither is what a coordinator asks for when
//! it says "paste your descriptor": that is the concrete string, with real
//! xpubs, key origins, and its BIP-380 checksum.
//!
//! THE RENDERER ALREADY EXISTED. `md_codec::to_miniscript` has built these
//! since before this command — it is what every derived address goes through,
//! and what the conformance corpus stores per chain. What was missing was a way
//! for anyone but the maintainer vector exporter to see one. Worth stating
//! plainly, because the staged plan recorded the opposite ("concrete-key
//! rendering does not exist in md-codec at all") and ordered a whole stage
//! around writing it.
//!
//! MULTIPATH IS THE DEFAULT, and it is the form a coordinator wants: one
//! descriptor carrying `<0;1>` rather than two that a human has to keep in
//! step. `--chain N` collapses to a single path for the cases that need it.
//!
//! The output is rust-miniscript's `Display` — the same renderer Sparrow and
//! Nunchuk sit on — so a byte comparison against a coordinator is meaningful
//! rather than approximate.

use crate::cmd::build::{DescriptorInput, build_descriptor};
use crate::error::CliError;
use md_codec::encode::Descriptor;

/// What `--emit` puts on stdout instead of the concrete descriptor.
///
/// **N2, the S → K cell** (`design/SPEC_mdcli_mini.md`): the only value is
/// `md1`, the KEYED card minted from the seating result. It is not a second
/// route through `md encode --key` -- that bridge admits an account-level
/// xpub at depth 3 or 4, and a card composes depth-0 keys, which is what left
/// this cell ✗ for the whole converter cycle. Minting from the seating result
/// loses nothing: a keyed card's `Pubkeys` entry (parent fingerprint,
/// chain code, public key) has no depth field, so the depth the bridge wanted is
/// not part of what gets engraved.
///
/// **The flag-name reuse with `md decompose --emit` is deliberate** (SPEC N2):
/// per-verb value vocabularies, each documented in its own `--help`. This one
/// spells an OUTPUT FORM for one wallet; decompose's spells which of several
/// artifacts of one descriptor to print.
#[derive(Copy, Clone, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Emit {
    /// The keyed md1 card, minted from the seating result.
    Md1,
}

pub struct DescriptorArgs<'a> {
    /// Brian's decision of 2026-11-26: render a card whose policy is not
    /// valid miniscript, with a loud warning (`build::gate_invalid_miniscript`).
    pub allow_invalid_miniscript: bool,
    /// Mirrors `md encode --experimental` (F-547): without it a card
    /// authored with that flag can be verified but never rendered.
    pub experimental: bool,
    pub phrases: &'a [String],
    pub template: Option<&'a str>,
    pub keys: &'a [String],
    pub fingerprints: &'a [String],
    pub path: Option<&'a str>,
    /// mk1 key-card strings (P2). Non-empty routes to the seating engine.
    pub from_mk1: &'a [String],
    /// Raw `--seat '@i=<chunk-set-id>'` values (A5).
    pub seats: &'a [String],
    pub network: bitcoin::Network,
    pub network_str: &'static str,
    /// `None` = multipath (`<0;1>`); `Some(n)` = collapse to that chain.
    pub chain: Option<u32>,
    /// N2 — `Some(Emit::Md1)` replaces stdout's descriptor with the keyed
    /// card minted from the seating result. `None` is today's behaviour.
    pub emit: Option<Emit>,
    /// `emit-md1-has-no-transcribe-ready-form`: write the keyed md1
    /// artifact to this file (created 0600) instead of stdout when `emit ==
    /// Some(Emit::Md1)`. Mirrors `md encode`'s `--out` byte for byte
    /// (`crate::cmd::write_artifact`); the chunk-set-id and the advisories
    /// are unaffected. `None`/inert when
    /// `emit` is `None` -- the clap surface's `requires = "emit"` is what
    /// keeps that combination unreachable.
    pub out_file: Option<&'a std::path::Path>,
    /// mstring display-grouping for the `--emit md1` artifact, mirroring
    /// `md encode`'s `group_size`/`separator` exactly (same default, same
    /// meaning): insert `separator` every `group_size` chars (0 = unbroken).
    /// Applies to stdout and `--out`. Inert when `emit` is `None`.
    pub group_size: usize,
    pub separator: char,
    pub json: bool,
    /// R3 — `--verify-against <md1|FILE>`: an inline md1 string or an
    /// existing file path holding one or more, checked against the
    /// composed descriptor for SPEND-EQUALITY. `None` is today's behaviour.
    pub verify_against: Option<&'a str>,
    pub accept_coin_type_mismatch: bool,
    /// V6: a wallet that no tied card names is seated with a warning.
    pub accept_tie_mismatch: bool,
    /// Whether `--network` was typed.
    pub network_given: bool,
}

pub fn run(args: DescriptorArgs<'_>) -> Result<u8, CliError> {
    // cc1205 md#1: a template render uses md encode's wording of the no-key warning.
    let card_verb = if args.template.is_some() {
        crate::keyless_advisory::Verb::Encode
    } else {
        crate::keyless_advisory::Verb::Decode
    };
    // R9 — checked before either branch below decides what to build; see
    // its own doc comment in cmd::build for why it must run first.
    crate::cmd::build::check_from_mk1_arity(
        args.phrases,
        args.from_mk1,
        false,
        args.template,
        "descriptor",
    )?;

    // N2 — `--emit md1` is admissible on the S row and nowhere else, and the
    // check runs here, before either branch below decides what to build, so
    // the refusal names the input mode rather than whatever the wrong mode
    // happened to fail at later.
    if args.emit == Some(Emit::Md1) {
        check_emit_md1_input_mode(args.template, args.from_mk1, args.phrases)?;
    }

    // P2 — the S row. `--from-mk1` composes a keyless policy card with mk1
    // key cards through the seating engine. stdout stays the machine
    // contract (the descriptor and nothing else); every PHASE B note and
    // the B2 address go to stderr.
    let mut seating_notes: Vec<String> = Vec::new();
    let mut seated = None;
    let filled;
    let descriptor = if args.from_mk1.is_empty() {
        if !args.seats.is_empty() {
            return Err(CliError::Seat(
                "--seat asserts which mk1 key card fills a slot, so it needs \
                 --from-mk1/--from-mk1-file cards to choose among."
                    .into(),
            ));
        }
        let (descriptor, shown) = crate::cmd::build::build_with_origins(&DescriptorInput {
            experimental: args.experimental,
            phrases: args.phrases,
            template: args.template,
            keys: args.keys,
            fingerprints: args.fingerprints,
            path: args.path,
            network: args.network,
            cmd: "descriptor",
        })?;
        filled = shown;
        descriptor
    } else {
        let seating = crate::seat::run(&crate::seat::SeatingRequest {
            phrases: args.phrases,
            from_mk1: args.from_mk1,
            seats: args.seats,
            network: args.network,
            accept_tie_mismatch: args.accept_tie_mismatch,
            cmd: "descriptor",
        })?;
        seating_notes = seating.notes;
        seated = Some(seating.coin_type_mismatches);
        filled = seating.filled;
        seating.descriptor
    };
    crate::cmd::build::gate_invalid_miniscript(
        &descriptor,
        args.allow_invalid_miniscript,
        "descriptor",
        args.network,
    )?;

    // A TEMPLATE HAS NO CONCRETE FORM, and saying so is the whole point of the
    // check. Without keys there is nothing to substitute, and rendering
    // something anyway would hand a coordinator a string that looks like a
    // wallet and is not one. `md decode` is the command for that card.
    if !descriptor.is_wallet_policy() {
        return Err(CliError::Input(
            "descriptor requires wallet-policy mode (Pubkeys TLV): this card is a keyless \
             TEMPLATE, which has no concrete form. Supply the matching mk1 key cards with \
             --from-mk1 <STRING> (repeatable) or --from-mk1-file <FILE> and they will be \
             seated into it; or rebuild the policy from a template with --template <T> \
             --key @i=XPUB; or use `md decode` to see the template as it stands."
                .into(),
        ));
    }

    // G-1 caller (SPEC §4 / plan Step 4): `args.network` is already in
    // scope for this command (`--network`), so this switches to the
    // `_with_network` entry points rather than staying on the network-less
    // ones that would otherwise REFUSE any kind-1 (Liana unspendable)
    // wallet outright.
    //
    // Rendered BEFORE the `--verify-against` verdict (exit-code spec R2): a
    // `--chain` this card does not have is an invalid input (2), and it must
    // fail before a verdict is printed, never after it.
    // A card can hold a fingerprint for a key whose path it does not carry;
    // `[fingerprint]key` would name that key as the master key.
    let mut shown = descriptor.clone();
    if args.template.is_none() {
        let left_out = crate::output_advisory::fingerprints_without_an_origin(&shown);
        if let Some(fps) = &mut shown.tlv.fingerprints {
            fps.retain(|f| !left_out.contains(f));
        }
        shown.tlv.fingerprints = shown.tlv.fingerprints.filter(|fps| !fps.is_empty());
    }
    let rendered = if args.emit == Some(Emit::Md1) {
        None
    } else {
        Some(match args.chain {
            Some(chain) => {
                md_codec::to_miniscript_descriptor_with_network(&shown, chain, args.network)?
                    .to_string()
            }
            None => {
                md_codec::to_miniscript_descriptor_multipath_with_network(&shown, args.network)?
                    .to_string()
            }
        })
    };

    // After every refusal of the wallet itself, before the first output.
    crate::coin_type::gate_wallet(
        &descriptor,
        seated.as_deref(),
        args.template.is_some(),
        args.network,
        args.network_given,
        args.accept_coin_type_mismatch,
    )?;

    // R3 — `--verify-against`, admissible on every input mode that reaches
    // here (positional card, --from-mk1 seating, --template): checked once
    // the composed descriptor is final and BEFORE the `--emit` dispatch, so
    // it applies uniformly regardless of what `--emit` does with stdout. The
    // verdict is a stderr note (Acceptance 4's rendered-line contract) plus
    // an EXIT CODE override — 0 stays 0, a NOT-equal verdict becomes 1 (NO,
    // exit-code spec §3: a comparison that came out no) — that wins over
    // whatever the rest of this function would otherwise return. A mistyped
    // input is 2, so it is never mistaken for the verdict.
    let verify_exit: Option<u8> = match args.verify_against {
        Some(arg) => {
            let other = resolve_verify_against(arg)?;
            // The boolean entrance `spend_equal` decides equal/not; the
            // failing half is named ONLY when it says not, via the same
            // primitive `spend_equal` itself calls (`spend_equal_verdict`).
            let equal = crate::seat::compose::spend_equal(&descriptor, &other)?;
            let verdict = if equal {
                crate::seat::compose::SpendEqualVerdict::Equal
            } else {
                crate::seat::compose::spend_equal_verdict(&descriptor, &other)?
            };
            emit_verify_against_verdict(verdict);
            Some(if equal {
                crate::exit::OK
            } else {
                crate::exit::NO
            })
        }
        None => None,
    };

    // N2 — the S → K cell. `--emit` changes ONLY the output form: every A2/A3/
    // A4 seating rule above ran exactly as it does without the flag, and a
    // refusal there never reaches this line.
    if args.emit == Some(Emit::Md1) {
        if verify_exit == Some(crate::exit::NO) && args.out_file.is_some() {
            eprintln!(
                "md: the --out file was not written: the composition is NOT spend-equal to --verify-against."
            );
            return Ok(crate::exit::NO);
        }
        let code = emit_md1_card(
            &descriptor,
            &seating_notes,
            args.out_file,
            args.group_size,
            args.separator,
            args.network,
        )?;
        return Ok(verify_exit.unwrap_or(code));
    }
    crate::output_advisory::emit_short_wait_warning(&descriptor, &mut std::io::stderr());
    crate::output_advisory::emit_wallet_notes(
        &descriptor.tree,
        args.network != bitcoin::Network::Bitcoin,
        crate::wallet_notes::Verb::Shows,
        &mut std::io::stderr(),
    );
    // md#1 (bug hunt 2026-11-25): a keyed CARD with no origin path is
    // rendered without guessing one, and said so loudly. (`--template` input
    // is not a card; its origin is whatever the template and --path give.)
    if args.template.is_none() {
        crate::output_advisory::emit_shown_origin_warning(&descriptor, &mut std::io::stderr());
    }
    // A key card proves its key's place; a key on the md1 card does not.
    if args.template.is_none() && args.from_mk1.is_empty() {
        if let Some(line) = crate::origin_notes::carried_steps_line(&descriptor) {
            eprintln!("{line}");
        }
    }

    let rendered = rendered.expect("rendered above unless --emit md1");

    // F-601: `--help` promises "the CONCRETE output descriptor -- real xpubs,
    // key origins and the BIP-380 checksum -- for pasting into a coordinator".
    // With no `--fingerprint`, no `[fingerprint/path]` is emitted at all, and
    // the only stderr line was the generic watch-only note. A descriptor
    // without key origins CANNOT BE SIGNED: a signer has nothing to match
    // against its own master fingerprint, so it cannot tell that a key is its
    // own. It still imports, still derives the right addresses, and still
    // watches -- which is exactly what makes the silence dangerous. The
    // operator discovers it when they try to spend.
    //
    // Not a refusal: a watch-only descriptor is a legitimate thing to want,
    // and `md descriptor` is how you get one. It is a warning because the
    // artifact does less than the help says.
    //
    // Per key, not "no `[` anywhere": one key without an origin is one signer
    // that cannot sign. For a card the remedy is a whole command, since
    // `--fingerprint` does not go with a card.
    let slots = crate::origin_notes::slots_without_fingerprint(&descriptor);
    if !slots.is_empty() {
        let from_card = args.template.is_none();
        let command = from_card
            .then(|| origin_command(&descriptor, &rendered, &args))
            .flatten();
        eprintln!(
            "{}",
            crate::origin_notes::no_origin_text(&slots, from_card, command.as_deref())
        );
    }

    // Coordinator-compat plan 1b: the verdict for the spelling about to be
    // printed. `md descriptor` READS an existing card, usually one already
    // engraved, so it never refuses on a verdict (design §4, r2 C-4): the
    // notice is stderr only and the exit code is untouched.
    // S9: a wallet where no key has two or more branches prints no `<0;1>`, so
    // its verdict names no spelling.
    let has_branches = descriptor
        .use_site_path
        .multipath
        .as_ref()
        .is_some_and(|a| a.len() > 1)
        || descriptor
            .tlv
            .use_site_path_overrides
            .iter()
            .flatten()
            .any(|(_, p)| p.multipath.as_ref().is_some_and(|a| a.len() > 1));
    let form = if !has_branches {
        None
    } else {
        match args.chain {
            None => Some(md_codec::coordinator::Form::Multipath),
            Some(0) => Some(md_codec::coordinator::Form::Chain0),
            Some(1) => Some(md_codec::coordinator::Form::Chain1),
            Some(_) => None,
        }
    };
    let what = match form {
        Some(f) => format!("this descriptor, {} form", f.as_str()),
        None => "this descriptor".to_string(),
    };
    let _ = crate::cmd::verdict::notice(&descriptor, form, &what);
    if rendered.contains('[') {
        crate::output_advisory::emit_fingerprint_privacy_note(
            &descriptor,
            false,
            &mut std::io::stderr(),
        );
    }

    #[cfg(feature = "json")]
    if args.json {
        use crate::format::json::SCHEMA;
        let mut v = serde_json::json!({
            "schema": SCHEMA,
            "network": args.network_str,
            "chain": args.chain,
            "descriptor": rendered,
        });
        if let Some(f) = crate::origin_notes::filled_json(
            &descriptor,
            &filled,
            if args.template.is_some() {
                "if the key was derived elsewhere, give its own path with --key '@N=[<8 hex>/<path>]<xpub>' and omit --path"
            } else {
                crate::origin_notes::SEATING_REMEDY
            },
        ) {
            v["filled_origins"] = f;
        }
        println!("{}", serde_json::to_string_pretty(&v).unwrap());
        emit_seating_notes(&seating_notes);
        crate::keyless_advisory::emit_card_advisories_as(
            &descriptor,
            card_verb,
            &mut std::io::stderr(),
        );
        return Ok(verify_exit.unwrap_or(0));
    }
    let _ = args.json;
    let _ = &filled;
    // JSON already names its network. Keep the text descriptor alone on stdout.
    if args.template.is_none() {
        eprintln!(
            "note: network {} (--network, default mainnet): an md1 card does not record its network",
            args.network_str
        );
    } else {
        eprintln!(
            "note: network {} (--network, default mainnet)",
            args.network_str
        );
    }

    println!("{rendered}");
    emit_seating_notes(&seating_notes);
    crate::keyless_advisory::emit_card_advisories_as(
        &descriptor,
        card_verb,
        &mut std::io::stderr(),
    );
    Ok(verify_exit.unwrap_or(0))
}

/// The command that writes a card's key origins, with `<8 hex>` left for each
/// fingerprint the card does not hold. The same inputs are built here first, so
/// that a command md prints is one it runs: `None` where `--key` or the template
/// would be refused (a card with no path, or a path that is not 3 or 4 steps).
fn origin_command(d: &Descriptor, rendered: &str, args: &DescriptorArgs<'_>) -> Option<String> {
    if !d.tlv.unknown.is_empty() {
        return None;
    }
    let template = crate::format::text::descriptor_to_template(d).ok()?;
    let slots = md_codec::canonicalize::expand_per_at_n(d).ok()?;
    let printed: Vec<(&str, Vec<u8>)> = rendered
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter_map(|w| Some((w, bitcoin::base58::decode_check(w).ok()?)))
        .filter(|(_, bytes)| bytes.len() == 78)
        .collect();

    let mut keys = Vec::new();
    let mut words = Vec::new();
    for slot in &slots {
        let i = slot.idx;
        let path = md_codec::validate::recorded_origin(d, i)?;
        let path = crate::origin_notes::path_text(path).replace('\'', "h");
        let path = path.strip_prefix('m')?;
        let payload = slot.xpub?;
        let (xpub, _) = printed
            .iter()
            .find(|(_, bytes)| bytes[13..] == payload.key)?;
        let fp = slot
            .fingerprint
            .map(|f| format!("{:08x}", u32::from_be_bytes(f)));
        let dry_fp = fp.as_deref().unwrap_or("00000000");
        keys.push(format!("@{i}=[{dry_fp}{path}]{xpub}"));
        let fp = fp.as_deref().unwrap_or("<8 hex>");
        words.push(format!(" --key '@{i}=[{fp}{path}]{xpub}'"));
    }

    let builds = |experimental: bool| {
        let Ok(again) = build_descriptor(&DescriptorInput {
            experimental,
            phrases: &[],
            template: Some(&template),
            keys: &keys,
            fingerprints: &[],
            path: None,
            network: args.network,
            cmd: "descriptor",
        }) else {
            return false;
        };
        same_origin_wallet(d, &slots, &again)
            && (args.allow_invalid_miniscript || md_codec::policy_shape::policy_type_checks(&again))
    };
    let experimental = [false, true].into_iter().find(|&e| builds(e))?;

    let mut command = format!(
        "md descriptor --template {}",
        crate::cmd::decompose::sh_quote(&template)
    );
    command.extend(words);
    if experimental {
        command.push_str(" --experimental");
    }
    if args.allow_invalid_miniscript {
        command.push_str(" --allow-invalid-miniscript");
    }
    if args.accept_coin_type_mismatch {
        command.push_str(" --accept-coin-type-mismatch");
    }
    if let Some(chain) = args.chain {
        command.push_str(&format!(" --chain {chain}"));
    }
    command.push_str(&format!(" --network {}", args.network_str));
    Some(command)
}

fn same_origin_wallet(
    d: &Descriptor,
    slots: &[md_codec::canonicalize::ExpandedKey],
    again: &Descriptor,
) -> bool {
    let Ok(again_slots) = md_codec::canonicalize::expand_per_at_n(again) else {
        return false;
    };
    again.tree == d.tree
        && again_slots.len() == slots.len()
        && again_slots.iter().zip(slots).all(|(a, b)| {
            a.origin_path == b.origin_path && a.use_site_path == b.use_site_path && a.xpub == b.xpub
        })
}

#[test]
fn origin_command_requires_the_same_tree_even_with_identical_slots() {
    let parse = |s| crate::parse::template::parse_template(s, &[], &[]).unwrap();
    let original = parse("wsh(and_v(v:pk(@0/48'/1'/0'/2'/<0;1>/*),older(10)))");
    let changed = parse("wsh(and_v(v:pk(@0/48'/1'/0'/2'/<0;1>/*),older(11)))");
    let slots = md_codec::canonicalize::expand_per_at_n(&original).unwrap();
    assert!(same_origin_wallet(&original, &slots, &original));
    assert!(!same_origin_wallet(&original, &slots, &changed));
}

/// R3 — resolve `--verify-against`'s argument into a `Descriptor`. An
/// EXISTING path is read as a FILE (md1 string(s), one per line, the same
/// convention `--in`/`--from-mk1-file` already use); anything else is a
/// literal md1 string. A garbage value that is neither an existing file nor
/// a valid md1 string hits a decode error — `CliError::VerifyAgainstUnreadable`,
/// exit 2, never a spend-equality verdict (SPEC R3's garbage-argument row) —
/// that NAMES which branch ran (whole-diff review r1 N4). The bare
/// `CliError::Codec` passthrough this replaced said only "codec error:
/// … does not start with HRP md1", so an operator whose cwd happened to hold
/// a file matching their pasted md1 string saw md silently read that file
/// and reject ITS content, and an operator who mistyped a path saw md treat
/// the typo as a literal md1 string rather than say no such file exists.
/// `is_file` is checked once and the same boolean labels the eventual error
/// (`-` is tested before it and labels its own error), so the message
/// always matches the branch that actually ran.
fn resolve_verify_against(arg: &str) -> Result<Descriptor, CliError> {
    let is_dash = arg == "-";
    let is_file = !is_dash && std::path::Path::new(arg).is_file();
    let strings: Vec<String> = if is_dash {
        crate::cmd::read_md1_strings(&["-".to_string()], "--verify-against")?
    } else if is_file {
        crate::cmd::read_md1_inputs(&[], Some(std::path::Path::new(arg)), "--verify-against")?
    } else {
        vec![md_codec::encode::strip_display_separators(arg)]
    };
    let refs: Vec<&str> = strings.iter().map(String::as_str).collect();
    let decoded = if refs.len() == 1 {
        md_codec::decode::decode_md1_string(refs[0])
    } else {
        md_codec::chunk::reassemble(&refs)
    };
    decoded.map_err(|e| {
        if is_dash {
            CliError::VerifyAgainstUnreadable(format!(
                "--verify-against -: read from stdin (`-` is stdin), but its content did not \
                 decode: {e}"
            ))
        } else if is_file {
            CliError::VerifyAgainstUnreadable(format!(
                "--verify-against: a file exists at the path given and was read as one \
                 (same convention as --in/--from-mk1-file), but its content did not decode: {e}"
            ))
        } else {
            CliError::VerifyAgainstUnreadable(format!(
                "--verify-against: no file exists at the path given, so the value was read as a \
                 literal md1 string, which did not decode: {e}"
            ))
        }
    })
}

/// R3 — the SPEND-EQUAL/NOT verdict, rendered on stderr with the `md: `
/// prefix (Acceptance 4). Origin metadata is excluded from the comparison
/// because it is seating/signing guidance, not script content (SPEC
/// Acceptance 1) — stated plainly every time, per the FOLLOWUP.
fn emit_verify_against_verdict(verdict: crate::seat::compose::SpendEqualVerdict) {
    const ORIGIN_NOTE: &str = "Origin metadata (fingerprints, key origins, path declaration) is \
                                excluded from this comparison: it is seating/signing guidance, \
                                not script content.";
    if verdict.is_equal() {
        eprintln!(
            "md: --verify-against: SPEND-EQUAL — same template structure, per-slot key values \
             and per-slot use-site paths. {ORIGIN_NOTE}"
        );
    } else {
        eprintln!(
            "md: --verify-against: NOT spend-equal — the {} half differs. {ORIGIN_NOTE}",
            verdict.failing_half().to_uppercase()
        );
    }
}

/// PHASE B's notes belong on stderr: stdout is the machine contract a
/// coordinator pastes, and a note in it would corrupt exactly the consumer
/// the descriptor exists for.
pub fn emit_seating_notes(notes: &[String]) {
    for n in notes {
        eprintln!("{n}");
    }
}

/// N2's input-mode rule: `--emit md1` mints a card from a SEATING RESULT, so
/// it needs a seating request — the keyless policy card plus its mk1 key
/// cards. The other two input modes each already have their own answer, and
/// naming which one is the entire content of these refusals.
///
/// **`Usage` (exit 64), not a content refusal.** Every flag here is
/// spelled correctly and every value parses; what is wrong is the
/// COMBINATION, which is the class clap reports at exit 64 through its own
/// `conflicts_with`. Nothing is being said about the material.
fn check_emit_md1_input_mode(
    template: Option<&str>,
    from_mk1: &[String],
    phrases: &[String],
) -> Result<(), CliError> {
    const NEEDS: &str = "--emit md1 mints a keyed card from a SEATED card set, so it needs the \
                         keyless policy card together with its mk1 key cards (--from-mk1 \
                         <STRING>, repeatable, or --from-mk1-file <FILE>).";
    if template.is_some() {
        return Err(CliError::Usage(format!(
            "{NEEDS} Minting a card from a template plus keys is what `md encode \"<TEMPLATE>\" \
             --key '@i=XPUB'` does -- use that."
        )));
    }
    if from_mk1.is_empty() {
        // Reached with a card on the positional and no key cards. A KEYED
        // card is the re-emit the spec names: dropping --emit md1 renders it.
        // A KEYLESS card has no descriptor form without its key cards, so
        // its remedy is the missing --from-mk1, not dropping the flag. A card
        // that does not decode gets the keyed text; the decode error follows
        // on the next run.
        let ph = crate::cmd::strip_md1_inputs(phrases);
        let decoded = match ph.as_slice() {
            [one] => md_codec::decode::decode_md1_string(one).map(|d| !d.is_wallet_policy()),
            many => {
                let refs: Vec<&str> = many.iter().map(String::as_str).collect();
                md_codec::chunk::reassemble(&refs).map(|d| !d.is_wallet_policy())
            }
        };
        // A card this release does not read is refused as every command does.
        if let Err(
            e @ (md_codec::Error::WireVersionMismatch { .. }
            | md_codec::Error::VersionDisagrees { .. }
            | md_codec::Error::UnknownTlv { .. }),
        ) = decoded
        {
            return Err(e.into());
        }
        let keyless = decoded.unwrap_or(false);
        let tail = if keyless {
            "This card is keyless: add its mk1 key cards with --from-mk1 or --from-mk1-file."
        } else {
            "These md1 phrases are a card already, and re-emitting a card you are holding \
             would hand back what you pasted in. Drop --emit md1 to render this card as a \
             descriptor."
        };
        return Err(CliError::Usage(format!("{NEEDS} {tail}")));
    }
    Ok(())
}

/// Mint the seated policy as a keyed md1 card: the SAME transcribe-ready
/// output contract as `md encode` (`emit-md1-has-no-transcribe-ready-form`).
///
/// The cards come from [`crate::cmd::encode::mint_md1_cards`], and the text
/// from [`crate::cmd::encode::render_artifact`] -- the SAME two functions
/// `md encode` mints and renders through, so N2's byte-identity oracle is a
/// question about the composed `Descriptor` alone, and the two minting
/// surfaces cannot drift into two renderers.
///
/// Mirrors `md encode`'s §6a/§6b/§6c contract exactly (measured against the
/// binary, `design/agent-reports/IMPL-emit-md1-form.md`): stdout is the
/// artifact and nothing else, printed ONCE (grouped only when `--group-size`
/// asks), written to `out_file` when given (created 0600,
/// `crate::cmd::write_artifact`) instead of stdout; the chunk-set-id (when
/// chunked) goes to stderr -- exactly where `md encode` puts it. Only after
/// that does this diverge from `md encode`'s stderr shape, for
/// `emit_seating_notes` -- an S-row-only insertion with no `md encode`
/// counterpart -- before the advisories both surfaces share.
///
/// `--json` cannot arrive here: its envelope carries a `descriptor` field
/// this form does not produce, so the two flags are declared mutually
/// exclusive at the clap surface rather than one silently discarding the
/// other (REVIEW-converter-whole-diff-r1 I4's defect class, on this verb).
fn emit_md1_card(
    descriptor: &Descriptor,
    seating_notes: &[String],
    out_file: Option<&std::path::Path>,
    group_size: usize,
    separator: char,
    network: bitcoin::Network,
) -> Result<u8, CliError> {
    // THE AUTHORING GATE, for the same reason `md encode` runs it before it
    // mints (`cmd/encode.rs`): BIP-68 reads only bits 31, 22 and 0-15 of a
    // relative locktime, so a plate can assert a four-year lock the chain
    // releases in three months. This is a minting surface too, and which
    // command engraved the plate makes no difference to what it claims.
    md_codec::validate::validate_relative_timelocks(&descriptor.tree)?;

    let (cards, chunk_set_id) = crate::cmd::encode::mint_md1_cards(descriptor, false)?;
    if let Some(csid) = chunk_set_id {
        // The one thing that tells an operator which chunks belong to one
        // card, on stderr where `md encode` also puts it -- stdout stays the
        // artifact and nothing else.
        eprintln!("chunk-set-id: 0x{csid:05x}");
    }
    let body = crate::cmd::encode::render_artifact(&cards, group_size, separator);
    // `md encode --out`'s exact contract: FILE when given (created 0600, a
    // shell redirect cannot do that -- F-244), stdout otherwise.
    crate::output_advisory::emit_fingerprint_privacy_note(descriptor, true, &mut std::io::stderr());
    crate::output_advisory::emit_no_fingerprint_warning(
        descriptor,
        "Before you engrave, use key cards that state it.",
        &mut std::io::stderr(),
    );
    match out_file {
        Some(p) => crate::cmd::write_artifact(p, &body)?,
        None => print!("{body}"),
    }
    emit_seating_notes(seating_notes);
    // F-A4: legacy-P2SH-multisig footgun advisory, carried across from `md
    // encode` (review r1 I3) -- this is a minting surface too, and which
    // command engraved the plate makes no difference to what it claims.
    crate::cmd::encode::emit_legacy_p2sh_advisory(&descriptor.tree, &mut std::io::stderr());
    // P1.2: loud advisory when the SEATED descriptor still carries an
    // unresolvable origin (review r1 I3). F-227 (unseatable keyless
    // template) and F-410 (unhardened-origin note) are genuinely
    // inapplicable here and are deliberately NOT carried across: `--emit
    // md1` always produces a KEYED card (`check_emit_md1_input_mode` above
    // refuses every other input mode), so F-227's keyless-template case
    // cannot arise, and F-410 reads `args.template`, which this path never
    // has.
    crate::cmd::encode::emit_pathless_advisory(descriptor, &mut std::io::stderr());
    crate::output_advisory::emit_wallet_notes(
        &descriptor.tree,
        network != bitcoin::Network::Bitcoin,
        crate::wallet_notes::Verb::Makes,
        &mut std::io::stderr(),
    );
    // A keyed card is watch-only material: public keys only, no spend.
    crate::keyless_advisory::emit_card_advisories(descriptor, &mut std::io::stderr());
    Ok(0)
}
