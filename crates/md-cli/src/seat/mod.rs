//! The seating engine (P2/A1-A5, B1-B2).
//!
//! C2 lands the engine under this doc comment; C0 landed the comment alone,
//! embedding plan section 1's
//! goal-and-gaps matrix per the operator's MATRIX-TRAVELS directive
//! (2026-08-30): the table below is byte-identical to
//! `design/IMPLEMENTATION_PLAN_wallet_form_converter.md` section 1, and
//! to `design/SPEC_wallet_form_converter.md`'s copy.
//!
//! ## Where each normative rule lives
//!
//! | SPEC rule | module |
//! | --- | --- |
//! | P2 input pipeline (A3(a): dedupe → group → reassemble) | [`input`] |
//! | A2 satisfaction, the two door checks, the two card-set checks | [`satisfy`] |
//! | A3 matchings + compose-canonicalise-compare + cap + tie-break | [`matching`] |
//! | A4 completeness (unfilled slots, leftover cards) | [`complete`] |
//! | A5 `--seat '@i=<chunk-set-id>'` | [`directive`] |
//! | B1 the verdict on the wallet the cards name, B2 oracles | [`disposition`] |
//! | composition, the comparison form, the spend-equality checker | [`compose`] |
//!
//! ## 1. The surface: one matrix
//!
//! **THE MATRIX TRAVELS (operator directive, 2026-08-30): this table is
//! the cycle's goal-and-gaps statement and is embedded, cells kept
//! current, in EVERY artifact — brainstorm, spec, this plan, and the
//! seating engine's module doc comment in the code. A document or module
//! missing it is incomplete.**
//!
//! Input forms (any COMPLETE wallet expression):
//!
//! - **D** — concrete descriptor (miniscript or plain), keys + origins inline
//! - **T** — BIP-388 template + per-slot keys/origins as flags
//! - **S** — the split card set: keyless md1 phrases + mk1 strings
//! - **K** — keyed md1 phrases (Pubkeys TLV)
//!
//! Output forms: concrete descriptor · addresses · keyed card · template +
//! origin-notated key lines. The keyed card reaches the D row through the
//! `md encode --key` bridge and the S row through `md descriptor --emit md1`,
//! which does not use that bridge and mints from the seating result instead
//! -- see the C4 retraction and the P5 flip note below.
//!
//! | in \ out | concrete descriptor | addresses | keyed card | keyless + mk1 cards |
//! | --- | --- | --- | --- | --- |
//! | **D** concrete descriptor | — | ✓ P3 (shipped this cycle) | ✓ P3+bridge (shipped this cycle) | ✓ P3 (the decomposer, shipped this cycle) |
//! | **T** template + key flags | ✓ P1 (shipped this cycle; inline template origins already worked — r1 I8) | ✓ P1 (shipped this cycle) | ✓ `md encode --key` (Divergent) | ✓ |
//! | **S** keyless card + mk1 strings | ✓ P2 (the seating engine, shipped this cycle) | ✓ P2 (shipped this cycle) | ✓ `md descriptor --emit md1` (mdcli-mini P5 — minted from the seating result, never through the depth-3/4 bridge) | — |
//! | **K** keyed card phrases | ✓ (round-tripped live) | ✓ | — | ✗ non-goal (first real need files it) |
//!
//! ✓ measured working; ⚠/✗ the gaps, tagged with the piece that closes
//! them.
//!
//! **Flipped at C4 close (2026-08-30)**, in the same commit as the acceptance
//! walks that prove them: the T row's two ⚠ P1 cells, the S row's
//! concrete-descriptor and addresses cells, and the whole D row. One cell
//! this cycle owned did NOT close, and was left ✗ at that close carrying its
//! measured reason: **S → keyed card**. `md encode --key` admits only a
//! depth-3/4 xpub, and a descriptor composed from mk1 cards carries depth-0
//! keys (md rebuilds them from the TLV entry, which has no depth), so the
//! bridge refuses — filed as `md-cannot-mint-a-keyed-card-from-a-split-set`.
//! Byte-identity of the four copies is machine-checked by
//! `scripts/matrix-identity-check.sh`.
//!
//! **S → keyed card FLIPPED ✓ (mdcli-mini cycle, P5, 2026-08-31)** — the one
//! cell the converter cycle left ✗. The bridge is not what closed it and its
//! admission rule is unchanged: `md descriptor … --from-mk1 --emit md1` never
//! calls `md encode --key`, it mints straight from the seating result, and a
//! keyed card's `Pubkeys` entry (parent fingerprint, chain code, public key)
//! has no depth field, so depth-0 seated keys lose nothing. The minted card
//! is byte-identical to the `md encode` mint of the same wallet, measured in
//! `crates/md-cli/tests/n2_emit_md1.rs`. Closes
//! `md-cannot-mint-a-keyed-card-from-a-split-set`.

pub(crate) mod canonical;
pub mod complete;
pub mod compose;
pub mod directive;
pub mod disposition;
pub mod input;
pub mod matching;
#[cfg(test)]
mod p0_shapes;
pub(crate) mod partition;
pub mod satisfy;
#[cfg(test)]
pub(crate) mod synth;

use crate::error::CliError;
use md_codec::encode::Descriptor;

/// Everything `md descriptor` / `md address` hand the engine.
pub struct SeatingRequest<'a> {
    /// The keyless policy card's md1 strings (the command's positionals).
    pub phrases: &'a [String],
    /// mk1 key-card strings, from `--from-mk1` and `--from-mk1-file`
    /// together.
    pub from_mk1: &'a [String],
    /// Raw `--seat '@i=<chunk-set-id>'` values, unparsed.
    pub seats: &'a [String],
    /// Network, for B2's address-0 note.
    pub network: bitcoin::Network,
    /// `--accept-tie-mismatch`: go on, with a warning, when tied cards name
    /// only other wallets than the one that the keys make.
    pub accept_tie_mismatch: bool,
    /// Names the calling subcommand so a refusal reads in the operator's
    /// terms.
    pub cmd: &'static str,
}

/// A successful seating: the composed descriptor, plus the PHASE B notes
/// that belong on stderr.
pub struct Seating {
    /// The composed wallet policy — stdout's machine contract.
    pub descriptor: Descriptor,
    /// B1's verdict on ties, then B2's address lines, in order.
    pub notes: Vec<String>,
    /// Cards whose own path says the other network than their key, for the
    /// verb to refuse or warn about before its first output.
    pub coin_type_mismatches: Vec<crate::coin_type::Mismatch>,
    /// Slots whose path md wrote because the policy card states none.
    pub filled: Vec<u8>,
}

/// A policy card that states no path, in a wrapper without a standard one: no
/// key card can be matched to a place by its path. The key cards carry their
/// paths, so the wallet can still be put together from the template.
fn no_path_way_out(e: CliError, phrases: &[String], cmd: &str) -> CliError {
    if !matches!(
        &e,
        CliError::Codec(md_codec::Error::MissingExplicitOrigin { .. })
    ) {
        return e;
    }
    let opts = md_codec::decode::DecodeOpts::partial();
    let Ok(d) = crate::cmd::card::read(phrases, opts) else {
        return e;
    };
    let Ok(template) = crate::format::text::descriptor_to_template(&d) else {
        return e;
    };
    let keys: Vec<String> = (0..d.n)
        .map(|i| format!(" --key '@{i}=[<fingerprint>/<path>]<xpub>'"))
        .collect();
    CliError::Seat(format!(
        "this policy card states no path for its keys, so a key card cannot be matched to its \
         place. The key cards state their paths: read each with `mk decode`, and run\n  \
         md {cmd} --template {}{}\nwith the fingerprint, path and xpub of one key card in each. \
         You must know which key belongs at which place: with the keys in another order this can \
         be another wallet, so compare the first address with one that your wallet has shown.",
        crate::cmd::decompose::sh_quote(&template),
        keys.concat()
    ))
}

/// Run the whole engine, in PHASE order.
///
/// PHASE A runs before any assignment is chosen; PHASE B after a total
/// assignment exists. Within PHASE A the order is itself normative — the
/// input pipeline first (A3(a)), then the checks that can be answered from
/// the DECLARATION alone, then the ones that need the card set, then A2's
/// graph, then A5's pins, then A3's decision. Each of those refusals is
/// accurate only where it sits: deferred past A3, V-IMPOSS would surface as
/// a leftover-card message about the wrong thing.
///
/// The wallet that the cards name plays no part before a total assignment
/// exists (SPEC_mk1_optional_wallet_tie v0.4, 5.1: the verdict is on the wallet
/// that all keys make together), but for V5 in [`matching::decide`].
pub fn run(req: &SeatingRequest<'_>) -> Result<Seating, CliError> {
    // Step 1 of the pipeline applies to the md1 side too: a policy card
    // scanned twice is one card.
    let phrases = input::dedupe_strings(&crate::cmd::strip_md1_inputs(req.phrases));
    let policy = crate::cmd::card::read(&phrases, md_codec::decode::DecodeOpts::default())
        .map_err(|e| no_path_way_out(e, &phrases, req.cmd))?;
    if policy.is_wallet_policy() {
        return Err(CliError::Seat(format!(
            "{} --from-mk1 seats key cards into a KEYLESS policy card, but these md1 \
             phrases already carry their keys (Pubkeys TLV). Drop --from-mk1 to render \
             this card directly.",
            req.cmd
        )));
    }

    let (cards, partition_notes) = input::decode_cards(req.from_mk1)?;
    // An mk1 card's xpub carries its network kind (mainnet or testnet-family).
    // Seating under a `--network` of the other kind would print the wrong
    // network's wallet at exit 0, so refuse it, as the T row's
    // `parse_key` does for `--key`.
    check_card_network_kinds(&cards, req.network)?;
    // Contract 6 — after a chunked group reassembles CLEANLY (immediately
    // above), recompute the operand and warn on stamped != derived. Ahead
    // of the door/card-set checks deliberately: this is a property of the
    // supplied cards themselves, not of how they satisfy this policy, so it
    // belongs with reassembly rather than with PHASE B's disposition notes.
    //
    // SPEC §5 / plan-r1 N3: a colliding group's AP1 note precedes only ITS
    // OWN group's R2 warnings, never a global prepend — `seat_notes`
    // interleaves both in one pass over `cards` (already ascending set-id
    // order), rather than computing the R2 list first and prepending every
    // note in front of it.
    let csid_warnings = input::seat_notes(&cards, &partition_notes);

    // Declaration-only door checks.
    satisfy::check_no_repeated_placeholder(&policy)?;
    let decls = satisfy::slot_declarations(&policy, req.network)?;
    satisfy::check_no_identical_fp_bearing_declarations(&decls)?;

    // A2 and A5: which cards fit which slot, narrowed by --seat.
    let seats = || -> Result<Vec<Vec<usize>>, CliError> {
        let directives: Vec<directive::SeatDirective> = req
            .seats
            .iter()
            .map(|s| directive::parse(s))
            .collect::<Result<_, _>>()?;
        let per_slot = matching::candidates(&decls, &cards);
        directive::apply(&directives, &decls, &cards, &per_slot)
    };

    // Card-set checks. Two keys under one origin are a fault however many
    // cards there are.
    satisfy::check_no_impossible_card_pair(&cards)?;

    // X1: more cards than places. One key on two cards is no fault here, since
    // each can name its own wallet (J8). Only two that the list by wallet does
    // not part are refused first: the list would advise to give both.
    if cards.len() > decls.len() {
        satisfy::check_no_repeated_xpub_in_one_group(&cards)?;
        seats()?;
        return Err(complete::more_cards_than_places(decls.len(), &cards));
    }
    satisfy::check_no_repeated_xpub(&cards)?;

    // A2, A5, A3.
    let per_slot = seats()?;
    let assignment =
        match matching::decide(&policy, &decls, &cards, &per_slot, req.accept_tie_mismatch)? {
            matching::Outcome::Seated(a) => a,
            matching::Outcome::NoOrderNamed(orders) => {
                return Err(disposition::no_order_named(
                    orders,
                    &cards,
                    (!req.seats.is_empty()).then_some(decls.as_slice()),
                ));
            }
            matching::Outcome::NoPerfectMatching => {
                if let Some(note) = complete::different_wallets_note(&cards) {
                    eprintln!("{note}");
                }
                return Err(complete::refusal(&decls, &cards, &per_slot));
            }
        };

    // PHASE B.
    let mut descriptor = compose::compose(&policy, &cards, &assignment)?;
    crate::cmd::build::refuse_key_reuse_across_slots(&descriptor, req.cmd)?;
    let filled = crate::cmd::encode::fill_canonical_origins(&mut descriptor, req.network);
    let mut notes = csid_warnings;
    notes.extend(disposition::verdict(
        &descriptor,
        &cards,
        req.network,
        req.accept_tie_mismatch,
        (!req.seats.is_empty()).then_some(decls.as_slice()),
    )?);
    // bh1125-r1-m4: every path md fills in is named.
    notes.extend(crate::origin_notes::filled_in_seating_line(
        &descriptor,
        &filled,
    ));
    let coin_type_mismatches = crate::coin_type::mismatches(
        req.network,
        cards.iter().map(|c| {
            (
                format!("--from-mk1 card {}", c.label()),
                c.card.origin_fingerprint.map(|f| f.to_bytes()),
                c.card.origin_path.clone(),
            )
        }),
    );
    Ok(Seating {
        descriptor,
        notes,
        coin_type_mismatches,
        filled,
    })
}

/// Refuse a card whose xpub network kind differs from `--network`.
fn check_card_network_kinds(
    cards: &[input::DecodedCard],
    network: bitcoin::Network,
) -> Result<(), CliError> {
    let is_main = |c: &&input::DecodedCard| c.card.xpub.network == bitcoin::NetworkKind::Main;
    // A set holding both kinds has no `--network` that seats it, so naming
    // one network would send the holder round in a loop.
    if let (Some(t), Some(m)) = (
        cards.iter().find(|c| !is_main(c)),
        cards.iter().find(is_main),
    ) {
        return Err(CliError::Network(format!(
            "seating refused: --from-mk1 card {} holds a testnet key but card {} holds a mainnet key, so no \
             --network seats this set. Replace the card minted on the wrong network.",
            t.label(),
            m.label()
        )));
    }
    let want_main = network == bitcoin::Network::Bitcoin;
    for c in cards {
        let is_main = c.card.xpub.network == bitcoin::NetworkKind::Main;
        if is_main == want_main {
            continue;
        }
        let net = crate::parse::keys::network_name(network);
        return Err(CliError::Network(if is_main {
            format!(
                "seating refused: --from-mk1 card {}: its xpub is a mainnet key, but --network says {net}. \
                 Re-run with `--network mainnet`.",
                c.label()
            )
        } else {
            format!(
                "seating refused: --from-mk1 card {}: its xpub is a testnet key, but --network says {net}. \
                 Re-run with `--network testnet`, `--network signet` or `--network regtest`.",
                c.label()
            )
        }));
    }
    Ok(())
}

/// Read one mk1 string per line from a file, for `--from-mk1-file`.
///
/// Blank lines and `#` comments are skipped, following `mk`'s own
/// `--from-md1-set` reader, so a card file carrying provenance works. Any
/// OTHER non-mk1 line refuses by name rather than being silently dropped —
/// a typo'd or truncated line is exactly the input a restore must not
/// quietly ignore.
pub fn read_mk1_file(path: &std::path::Path) -> Result<Vec<String>, CliError> {
    // `-` is stdin (§6j J1); its texts name `--from-mk1-file -`, not a file.
    let dash = path == std::path::Path::new("-");
    let text = if dash {
        crate::no_echo::read_stdin("the mk1 strings, one per line,", "--from-mk1-file")
            .map_err(|e| CliError::read_failure(format_args!("--from-mk1-file -"), &e))?
    } else {
        crate::no_echo::read_path(path)
            .map_err(|e| CliError::read_failure(format_args!("the --from-mk1-file file"), &e))?
    };
    let what = if dash {
        "--from-mk1-file -"
    } else {
        "the --from-mk1-file file"
    };
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let stripped: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
        if !stripped.starts_with("mk1") && !stripped.starts_with("MK1") {
            return Err(CliError::Seat(format!(
                "{what}: line {} is not an mk1 string (it does not start \
                 with mk1). Blank lines and `#` comments are skipped; anything else is \
                 refused rather than ignored.",
                n + 1
            )));
        }
        out.push(stripped);
    }
    if out.is_empty() {
        return Err(CliError::Seat(if dash {
            "--from-mk1-file -: no mk1 strings on stdin.".to_string()
        } else {
            "the --from-mk1-file file holds no mk1 strings.".to_string()
        }));
    }
    Ok(out)
}
