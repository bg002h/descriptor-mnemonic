//! **A4 — completeness is total.**
//!
//! > Every slot filled, every supplied key seated. Unfilled slot: refuse
//! > naming the slot and its declared origin. Leftover key: refuse naming
//! > the card and the wallets it names (the drawer-scan operator's question is
//! > "which wallet do these extras belong to").
//!
//! MORE CARDS THAN PLACES is a refusal of its own ([`more_cards_than_places`],
//! SPEC_mk1_optional_wallet_tie v0.4, 5.3): no card is picked, and the cards are
//! sorted by the wallet they name. What follows is for a place without a card.
//!
//! A3 reports [`super::matching::Outcome::NoPerfectMatching`] without saying
//! WHY; this module answers that, and it is the half a restoring operator
//! actually reads. Both sides are reported in ONE refusal when both are
//! non-empty — a foreign card standing in for a missing genuine one produces
//! exactly that pair, and naming only one of them describes half of what
//! happened.
//!
//! The diagnosis runs off a MAXIMUM matching rather than off "slots with no
//! candidate at all". The cheap version is wrong on a Hall deficiency: three
//! slots and three cards where two cards fit only slot 0 has every slot
//! holding a candidate and every card holding a slot, and still no perfect
//! matching. Kuhn's algorithm over slots in index order, candidates in card
//! order, makes the answer both correct and deterministic.
//!
//! `--seat` NEVER fills a gap here (SPEC A5). It restricts a slot's
//! candidates; it cannot invent a card.

use crate::error::CliError;
use crate::seat::input::DecodedCard;
use crate::seat::satisfy::SlotDecl;
use std::collections::BTreeSet;

/// Kuhn's augmenting-path maximum bipartite matching. Returns
/// `slot -> Some(card index)` for every matched slot.
fn maximum_matching(per_slot: &[Vec<usize>], n_cards: usize) -> Vec<Option<usize>> {
    let mut card_to_slot: Vec<Option<usize>> = vec![None; n_cards];
    for slot in 0..per_slot.len() {
        let mut seen = vec![false; n_cards];
        try_augment(per_slot, slot, &mut seen, &mut card_to_slot);
    }
    let mut slot_to_card = vec![None; per_slot.len()];
    for (card, slot) in card_to_slot.iter().enumerate() {
        if let Some(s) = slot {
            slot_to_card[*s] = Some(card);
        }
    }
    slot_to_card
}

fn try_augment(
    per_slot: &[Vec<usize>],
    slot: usize,
    seen: &mut Vec<bool>,
    card_to_slot: &mut Vec<Option<usize>>,
) -> bool {
    for &card in &per_slot[slot] {
        if seen[card] {
            continue;
        }
        seen[card] = true;
        let free_or_reroutable = match card_to_slot[card] {
            None => true,
            Some(other) => try_augment(per_slot, other, seen, card_to_slot),
        };
        if free_or_reroutable {
            card_to_slot[card] = Some(slot);
            return true;
        }
    }
    false
}

/// X1 to X3: more key cards than places. No tool picks among cards, so they are
/// listed under the wallets they name, for the reader to choose: ties ascending,
/// cards in the order given, a card with several ties under each of them, and
/// the cards that name none last.
pub fn more_cards_than_places(places: usize, cards: &[DecodedCard]) -> CliError {
    let mut given: Vec<&DecodedCard> = cards.iter().collect();
    given.sort_by_key(|c| c.given);
    let names = |of: &dyn Fn(&DecodedCard) -> bool| -> String {
        given
            .iter()
            .filter(|c| of(c))
            .map(|c| c.name())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let ties: BTreeSet<[u8; 4]> = cards
        .iter()
        .flat_map(|c| c.card.wallet_ties.iter().copied())
        .collect();
    let mut groups: Vec<String> = ties
        .iter()
        .map(|t| {
            format!(
                "{}: {}",
                crate::format::text::hex(t),
                names(&|c| c.card.wallet_ties.contains(t))
            )
        })
        .collect();
    let untied = names(&|c| c.card.wallet_ties.is_empty());
    if !untied.is_empty() {
        groups.push(format!("none: {untied}"));
    }
    let plural = if places == 1 { "" } else { "s" };
    let end = if ties.is_empty() {
        format!(
            "None names its wallet, so md cannot tell which belong together. If you know an \
             address of the wallet and have one of its seeds, let mnemonic restore search: give \
             it the seed with --from, each other key card once with --cosigner, and \
             --search-cosigner-subset and --search-address. Without a seed, try {places} \
             card{plural} at a time and compare the first two addresses with ones you know."
        )
    } else {
        format!(
            "Give the cards of one wallet. A wallet made after its cards were cut can need cards \
             from another group: if a group has fewer than {places} card{plural}, try it with \
             cards of the others."
        )
    };
    CliError::Seat(format!(
        "{} key cards for {places} place{plural}. By the wallet they name: {}. {end}",
        cards.len(),
        groups.join("; ")
    ))
}

/// N1: the line before the refusal of a place without a card, when two tied
/// cards have no tie in common.
pub fn different_wallets_note(cards: &[DecodedCard]) -> Option<String> {
    let tied: Vec<&DecodedCard> = cards
        .iter()
        .filter(|c| !c.card.wallet_ties.is_empty())
        .collect();
    tied.iter().enumerate().find_map(|(i, a)| {
        let b = tied[i + 1..].iter().find(|b| {
            a.card
                .wallet_ties
                .iter()
                .all(|t| !b.card.wallet_ties.contains(t))
        })?;
        Some(format!(
            "note: key cards {} and {} name different wallets",
            a.name(),
            b.name()
        ))
    })
}

/// Build A4's refusal for a card set with no perfect matching.
pub fn refusal(decls: &[SlotDecl], cards: &[DecodedCard], per_slot: &[Vec<usize>]) -> CliError {
    let matched = maximum_matching(per_slot, cards.len());
    let unfilled: Vec<&SlotDecl> = decls
        .iter()
        .enumerate()
        .filter(|(i, _)| matched[*i].is_none())
        .map(|(_, d)| d)
        .collect();
    let seated: Vec<usize> = matched.iter().flatten().copied().collect();
    let leftover: Vec<&DecodedCard> = cards
        .iter()
        .enumerate()
        .filter(|(i, _)| !seated.contains(i))
        .map(|(_, c)| c)
        .collect();

    let mut out = format!(
        "this card set does not seat. Completeness is total: every slot must be filled and \
         every supplied card must be seated. {} slot(s) unfilled, {} card(s) left over \
         ({} slots, {} cards supplied).",
        unfilled.len(),
        leftover.len(),
        decls.len(),
        cards.len()
    );
    if !unfilled.is_empty() {
        out.push_str("\nUnfilled slots — no supplied card satisfies the declared origin:");
        for d in &unfilled {
            out.push_str(&format!("\n  {}", d.label()));
        }
    }
    if !leftover.is_empty() {
        out.push_str(
            "\nCards left over — which wallet do these belong to? Each is named by its full \
             chunk-set id and the wallet it names:",
        );
        for c in &leftover {
            let origin = match c.card.origin_fingerprint {
                Some(fp) => format!(
                    "[{fp}/{}]",
                    c.card.origin_path.to_string().trim_start_matches("m/")
                ),
                None => format!(
                    "[{}] (privacy-preserving, no fingerprint)",
                    c.card.origin_path.to_string().trim_start_matches("m/")
                ),
            };
            out.push_str(&format!("\n  {} declaring origin {origin}", c.label()));
        }
    }
    CliError::Seat(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seat::input::decode_cards;
    use crate::seat::matching::{Outcome, candidates, decide};
    use crate::seat::satisfy::fixture::*;
    use crate::seat::satisfy::slot_declarations;

    /// Run A3 then A4, the way the engine will.
    fn diagnose(policy_text: &str, mk1: &[String]) -> String {
        let policy = policy(policy_text);
        let decls = slot_declarations(&policy, bitcoin::Network::Bitcoin).unwrap();
        let (cards, _) = decode_cards(mk1).unwrap();
        let per_slot = candidates(&decls, &cards);
        match decide(&policy, &decls, &cards, &per_slot, false).unwrap() {
            Outcome::NoPerfectMatching => refusal(&decls, &cards, &per_slot).to_string(),
            other => panic!("this fixture must not seat for want of a card: {other:?}"),
        }
    }

    // ─── V-UNFILLED ─────────────────────────────────────────────────────

    #[test]
    fn v_unfilled_a_missing_card_names_the_slot_and_its_declared_origin() {
        // The fixture is the pathological set with the card for
        // [73c5da0a/48'/0'/3'/2'] removed — dropped by DECODING each card,
        // not by slicing lines (generate.sh; chunk membership is a
        // property of the string-layer header).
        let policy = policy(V_UNFILLED);
        let decls = slot_declarations(&policy, bitcoin::Network::Bitcoin).unwrap();
        let (cards, _) = decode_cards(&mk1_lines(V_UNFILLED)).unwrap();
        assert_eq!(cards.len(), 10, "ten of the eleven cards");
        let victim = decls
            .iter()
            .find(|d| {
                !cards.iter().any(|c| {
                    c.card.origin_path == d.path
                        && c.card.origin_fingerprint.map(|f| *f.as_bytes()) == d.fingerprint
                })
            })
            .expect("exactly one declaration has no card");

        let msg = diagnose(V_UNFILLED, &mk1_lines(V_UNFILLED));
        assert!(msg.contains("1 slot(s) unfilled"), "{msg}");
        assert!(msg.contains("0 card(s) left over"), "{msg}");
        assert!(msg.contains("11 slots, 10 cards supplied"), "{msg}");
        assert!(
            msg.contains(&victim.label()),
            "names the slot + origin: {msg}"
        );
        assert!(msg.contains("48'/0'/3'/2'"), "{msg}");
        assert!(
            msg.contains("Unfilled slots — no supplied card satisfies the declared origin"),
            "{msg}"
        );
    }

    // ─── V-LEFTOVER ─────────────────────────────────────────────────────

    #[test]
    fn v_leftover_more_cards_than_places_are_sorted_by_the_wallet_they_name() {
        let mut strings = mk1_lines(V_LEFTOVER);
        strings.extend(mk1_lines(PATHOLOGICAL));
        let (cards, _) = decode_cards(&strings).unwrap();
        let msg = more_cards_than_places(11, &cards).to_string();
        let start = "seating refused: 12 key cards for 11 places. By the wallet they name: ";
        assert!(msg.starts_with(start), "{msg}");
        let (extra, _) = decode_cards(&mk1_lines(V_LEFTOVER)).unwrap();
        assert!(
            msg.contains(&format!("{}: {}; ", extra[0].ties(), extra[0].name())),
            "{msg}"
        );
        // The eleven stand in the order given, which is not the order of their ids.
        let (first, _) = decode_cards(&mk1_lines(PATHOLOGICAL)[..2]).unwrap();
        assert!(
            msg.contains(&format!("d3fa9cc3: {}, ", first[0].name())),
            "{msg}"
        );
    }

    // ─── V-FPFREE-CARD (the refusal half) ───────────────────────────────

    #[test]
    fn v_fpfree_card_leaves_its_slot_unfilled_and_itself_over() {
        let msg = diagnose(V_FPFREE_CARD, &mk1_lines(V_FPFREE_CARD));
        assert!(msg.contains("1 slot(s) unfilled"), "{msg}");
        assert!(msg.contains("1 card(s) left over"), "{msg}");
        assert!(msg.contains("@0 [73c5da0a/48'/0'/0'/2']"), "{msg}");
        assert!(
            msg.contains("privacy-preserving, no fingerprint"),
            "the leftover card's own shape is named, which is the whole reason \
             the slot could not be filled: {msg}"
        );
    }

    // ─── the Hall-deficiency case the cheap diagnosis gets wrong ────────

    #[test]
    fn a4_diagnoses_a_hall_deficiency_where_every_slot_has_a_candidate() {
        // 3 slots, 3 cards; cards 0 and 1 fit ONLY slot 0. Every slot has a
        // candidate and every card has a slot, so a "no candidate at all"
        // diagnosis would report nothing at all.
        let per_slot = vec![vec![0, 1, 2], vec![2], vec![2]];
        let matched = maximum_matching(&per_slot, 3);
        assert_eq!(matched.iter().flatten().count(), 2);
        assert_eq!(
            matched.iter().filter(|m| m.is_none()).count(),
            1,
            "one slot must be reported unfilled"
        );
    }

    #[test]
    fn a4_maximum_matching_is_deterministic() {
        let per_slot = vec![vec![0, 1], vec![0, 1], vec![0, 1, 2]];
        let first = maximum_matching(&per_slot, 3);
        for _ in 0..5 {
            assert_eq!(maximum_matching(&per_slot, 3), first);
        }
    }
}
