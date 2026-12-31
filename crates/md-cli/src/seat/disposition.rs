//! **PHASE B — the wallet that the keys make, against the wallets that the
//! cards name** (SPEC_mk1_optional_wallet_tie v0.4, 5.1 and 5.2).
//!
//! Everything here needs a TOTAL assignment: the tie `T` of a wallet cannot
//! be worked out before every key is seated. The verdict is on the wallet
//! that all keys make together, never on one card alone.
//!
//! | rule | the cards | verdict |
//! | --- | --- | --- |
//! | V1 | at least one names `T` | right; that card vouches for every key. A card that names only other wallets gets a warning. |
//! | V2 | none names `T`, at least one is tied | refused, or a warning under `--accept-tie-mismatch` |
//! | V3 | none is tied | not known: a warning |
//!
//! V4 (a key is missing) never reaches this module, and V5 (several orders of
//! the cards make different wallets) is decided in [`super::matching`].
//!
//! A tie is a name, not a proof: it shows a mix-up. A person who has the other
//! public keys can make a card with any tie, so no text here says more than
//! that the card names the wallet.
//!
//! With no card that carries keys of its own there is nothing else to compare
//! with, so address 0 goes to stderr with the standing instruction. In V3, in
//! an accepted V2 and in V1 when a card names others, address 1 goes too: a
//! policy card that has `multi` in place of `sortedmulti` can share address 0.

use crate::error::CliError;
use crate::seat::input::DecodedCard;
use crate::seat::satisfy::SlotDecl;
use md_codec::encode::Descriptor;

/// The four bytes that name a wallet, as the texts write them.
fn hex4(b: [u8; 4]) -> String {
    crate::format::text::hex(&b)
}

/// `<id> names <ties>; <id> names no wallet; ...`, then what V2 may mean and
/// what lifts it. Both texts of V2 end like this.
fn facts(cards: &[DecodedCard]) -> String {
    cards
        .iter()
        .map(|c| format!("{} {}", c.name(), c.names_phrase()))
        .collect::<Vec<_>>()
        .join("; ")
}

const V2_END: &str = "A card of another wallet may be among them. If you know that these keys \
     belong together, add --accept-tie-mismatch, and compare the first two addresses before you \
     trust it.";

/// V2's end when `--seat` was given: right cards in a wrong place make a wallet
/// that no card names, and the flag would seat it.
const V2_END_SEATED: &str = "A card of another wallet may be among them, or --seat puts a card \
     in the wrong place: leave --seat out, and md takes the order that a key card names, if \
     there is one. If you know that these keys belong together and that each card is in its \
     place, add --accept-tie-mismatch, and compare the first two addresses before you trust it.";

const V2_ORDERS_END: &str = "A card of another wallet may be among them, or a card is in the \
     wrong place. If you know which place each card has, say it with --seat; if the wallet they \
     then make is still named by no card, --accept-tie-mismatch goes with it. Compare the first \
     two addresses before you trust it.";

const V2_ORDERS_END_SEATED: &str = "A card of another wallet may be among them, or --seat puts a \
     card in the wrong place: leave --seat out, and md takes the order that a key card names, if \
     there is one. If you know which place each card has, say it for every place with --seat; if \
     the wallet they then make is still named by no card, --accept-tie-mismatch goes with it. \
     Compare the first two addresses before you trust it.";

fn seated_advice(decls: &[SlotDecl], cards: &[DecodedCard], usual: &'static str) -> &'static str {
    if !super::matching::over_limit_without_seats(decls, cards) {
        return usual;
    }
    "Check for a card of another wallet and check each place against your records. \
     With more than 720 possible orders md needs --seat. Give each known place with --seat. \
     Only if you know that every card belongs in its place, add --accept-tie-mismatch. \
     Compare the first two addresses before you trust it."
}

/// V2's second text: the cards fit in several orders, and none of the wallets
/// that these make is named by a card. Pass the original declarations only with `--seat`.
pub fn no_order_named(
    orders: usize,
    cards: &[DecodedCard],
    manual: Option<&[SlotDecl]>,
) -> CliError {
    let end = if let Some(decls) = manual {
        seated_advice(decls, cards, V2_ORDERS_END_SEATED)
    } else {
        V2_ORDERS_END
    };
    CliError::Seat(format!(
        "in none of the {orders} orders in which they fit do the keys make a wallet that a key \
         card names: {}. {end}",
        facts(cards)
    ))
}

/// The verdict on seated keys: the lines for stderr, address lines included,
/// or V2's refusal. `manual` holds the declarations with `--seat`. A verdict that
/// asks for the first two addresses shows both.
pub fn verdict(
    seated: &Descriptor,
    cards: &[DecodedCard],
    network: bitcoin::Network,
    accept_tie_mismatch: bool,
    manual: Option<&[SlotDecl]>,
) -> Result<Vec<String>, CliError> {
    let address_zero = address_note(seated, 0, network)?;
    let tie = md_codec::compute_wallet_tie(seated)?;
    let t = hex4(tie);
    let one = cards.len() == 1;
    let naming: Vec<String> = cards
        .iter()
        .filter(|c| c.card.wallet_ties.contains(&tie))
        .map(DecodedCard::name)
        .collect();

    // V3
    if cards.iter().all(|c| c.card.wallet_ties.is_empty()) {
        let first = if one {
            "warning: the key card names no wallet, so nothing shows that it belongs to this \
             policy. Compare the first two addresses with ones you know before you trust it."
        } else {
            "warning: no key card names its wallet, so nothing shows that these keys belong \
             together. Compare the first two addresses with ones you know before you trust it."
        };
        return Ok(vec![
            first.to_string(),
            address_zero,
            address_note(seated, 1, network)?,
        ]);
    }

    // V2
    if naming.is_empty() {
        let said = format!(
            "the keys make wallet {t}, and no key card names it: {}.",
            facts(cards)
        );
        if !accept_tie_mismatch {
            let end = if let Some(decls) = manual {
                seated_advice(decls, cards, V2_END_SEATED)
            } else {
                V2_END
            };
            return Err(CliError::Seat(format!("{said} {end}")));
        }
        return Ok(vec![
            format!(
                "warning: {said} Accepted by --accept-tie-mismatch. Compare the first two \
                 addresses with ones you know before you trust it."
            ),
            address_zero,
            address_note(seated, 1, network)?,
        ]);
    }

    // V1
    let ids = naming.join(", ");
    let mut out = vec![if one {
        format!("note: the key makes wallet {t}, and the key card names it: {ids}")
    } else {
        format!(
            "note: the keys make wallet {t}, and {} of {} key cards name it: {ids}",
            naming.len(),
            cards.len()
        )
    }];
    for c in cards.iter().filter(|c| c.card.wallet_ties.is_empty()) {
        out.push(format!(
            "note: key card {} names no wallet; its key is one of this wallet's",
            c.name()
        ));
    }
    let mut others = false;
    for c in cards {
        if !c.card.wallet_ties.is_empty() && !c.card.wallet_ties.contains(&tie) {
            others = true;
            out.push(format!(
                "warning: key card {} names another wallet ({}), not the one that these keys \
                 make. That is right only if its key is also used in wallet {t}. Compare the \
                 first two addresses with ones you know before you trust it.",
                c.name(),
                c.ties()
            ));
        }
    }
    out.push(address_zero);
    if others {
        out.push(address_note(seated, 1, network)?);
    }
    Ok(out)
}

/// The receive address at `index`, for the human to compare.
fn address_note(
    seated: &Descriptor,
    index: u32,
    network: bitcoin::Network,
) -> Result<String, CliError> {
    let addr = seated.derive_address(0, index, network)?.assume_checked();
    Ok(format!(
        "note: address {index} (chain 0, index {index}) is {addr} — compare against your wallet \
         software before trusting."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seat::compose::{compose, spend_equal};
    use crate::seat::input::decode_cards;
    use crate::seat::matching::{Outcome, candidates, decide};
    use crate::seat::satisfy::fixture::*;
    use crate::seat::satisfy::slot_declarations;

    const NET: bitcoin::Network = bitcoin::Network::Bitcoin;

    /// Seat a fixture's own cards.
    fn seat(text: &str) -> (Descriptor, Vec<DecodedCard>) {
        seat_with(text, decode_cards(&mk1_lines(text)).unwrap().0)
    }

    fn seat_with(text: &str, cards: Vec<DecodedCard>) -> (Descriptor, Vec<DecodedCard>) {
        let policy = policy(text);
        let decls = slot_declarations(&policy, NET).unwrap();
        let per_slot = candidates(&decls, &cards);
        let Outcome::Seated(a) = decide(&policy, &decls, &cards, &per_slot, false).unwrap() else {
            panic!("this fixture must seat")
        };
        (compose(&policy, &cards, &a).unwrap(), cards)
    }

    fn untied(mut cards: Vec<DecodedCard>) -> Vec<DecodedCard> {
        for c in &mut cards {
            c.card.wallet_ties.clear();
        }
        cards
    }

    fn tie_of(seated: &Descriptor) -> String {
        hex4(md_codec::compute_wallet_tie(seated).unwrap())
    }

    // ─── V-B1-WALLET ────────────────────────────────────────────────────

    #[test]
    fn v_b1_wallet_cards_that_name_the_wallet_are_right() {
        for (text, n) in [(V_B1_WALLET, 2), (PATHOLOGICAL, 11)] {
            let (seated, cards) = seat(text);
            let lines = verdict(&seated, &cards, NET, false, None).unwrap();
            let first = format!(
                "note: the keys make wallet {}, and {n} of {n} key cards name it: ",
                tie_of(&seated)
            );
            assert!(lines[0].starts_with(&first), "{lines:?}");
            assert_eq!(lines.len(), 2, "the verdict, then address 0: {lines:?}");
            // The flag does nothing in V1.
            assert_eq!(verdict(&seated, &cards, NET, true, None).unwrap(), lines);
        }
    }

    // ─── V-B1-SHAPE ─────────────────────────────────────────────────────

    /// The value that a version 0 card made from a keyless policy card held:
    /// it fits every wallet of the shape, so it names none.
    #[test]
    fn v_b1_shape_a_template_id_names_no_wallet() {
        let (seated, cards) = seat(V_B1_SHAPE);
        let id = md_codec::compute_wallet_descriptor_template_id(&policy(V_B1_SHAPE)).unwrap();
        let start = crate::format::text::hex(&id.as_bytes()[..4]);
        assert!(cards.iter().all(|c| c.ties() == start));
        let refused = verdict(&seated, &cards, NET, false, None).unwrap_err();
        assert_eq!(refused.exit_code(), 2);
        assert!(refused.to_string().contains("no key card names it"));
    }

    // ─── V-B1-WARN ──────────────────────────────────────────────────────

    #[test]
    fn v_b1_warn_another_wallets_cards_are_refused_and_warned_of_with_the_flag() {
        let (seated, cards) = seat(V_B1_WARN);
        let t = tie_of(&seated);
        let named = format!(
            "{} names 232214e4; {} names 232214e4",
            cards[0].name(),
            cards[1].name()
        );
        assert_eq!(
            verdict(&seated, &cards, NET, false, None)
                .unwrap_err()
                .to_string(),
            format!(
                "seating refused: the keys make wallet {t}, and no key card names it: {named}. \
                 {V2_END}"
            )
        );
        let lines = verdict(&seated, &cards, NET, true, None).unwrap();
        assert_eq!(
            lines[0],
            format!(
                "warning: the keys make wallet {t}, and no key card names it: {named}. Accepted \
                 by --accept-tie-mismatch. Compare the first two addresses with ones you know \
                 before you trust it."
            )
        );
        assert!(lines[2].starts_with("note: address 1 (chain 0, index 1) is "));
        assert_eq!(lines.len(), 3, "{lines:?}");
    }

    // ─── V-B1-CROSS ─────────────────────────────────────────────────────

    #[test]
    fn v_b1_cross_cards_of_a_real_wallet_of_another_shape_are_refused() {
        let (seated, cards) = seat(V_B1_CROSS);
        // The tie is a REAL one, of the pathological wallet, so this row is
        // about cards of another wallet and not about a nonsense value.
        let other = tie_of(&seat(PATHOLOGICAL).0);
        assert!(cards.iter().all(|c| c.ties() == other));
        assert!(verdict(&seated, &cards, NET, false, None).is_err());
    }

    // ─── V-CE1 ──────────────────────────────────────────────────────────

    /// A foreign card at the right path of a policy that declares no
    /// fingerprint fits and makes another wallet. Tied, it is refused; untied,
    /// md warns.
    #[test]
    fn v_ce1_a_foreign_card_is_refused_when_tied_and_warned_of_when_not() {
        let (genuine, cards) = seat(V_CE1);
        assert!(verdict(&genuine, &cards, NET, false, None).is_ok());

        let mut swapped: Vec<DecodedCard> = cards
            .iter()
            .filter(|c| !c.card.origin_path.to_string().contains("0'/2'"))
            .cloned()
            .collect();
        swapped.extend(decode_cards(&mk1_lines(V_CE1_FOREIGN)).unwrap().0);
        assert_eq!(swapped.len(), 2);
        let (foreign, swapped) = seat_with(V_CE1, swapped);
        let address = |d: &Descriptor| d.derive_address(0, 0, NET).unwrap().assume_checked();
        assert_ne!(address(&genuine), address(&foreign), "another wallet");
        assert!(verdict(&foreign, &swapped, NET, false, None).is_err());

        let (foreign, swapped) = seat_with(V_CE1, untied(swapped));
        let lines = verdict(&foreign, &swapped, NET, false, None).unwrap();
        assert!(lines[0].starts_with("warning: no key card names its wallet, "));
        assert!(lines[1].starts_with("note: address 0 (chain 0, index 0) is "));
        assert!(lines[1].contains(&address(&foreign).to_string()));
        assert!(lines[2].starts_with("note: address 1 (chain 0, index 1) is "));
        assert_eq!(lines.len(), 3);
    }

    // ─── V-SPENDEQ, the cross-form half ─────────────────────────────────

    #[test]
    fn v_spendeq_the_split_set_and_the_keyed_card_are_spend_equal() {
        let (split, _) = seat(V_B1_WALLET);
        let keyed_strings = md1_lines(V_SPENDEQ_KEYED);
        let refs: Vec<&str> = keyed_strings.iter().map(String::as_str).collect();
        let keyed = if refs.len() == 1 {
            md_codec::decode_md1_string(refs[0]).unwrap()
        } else {
            md_codec::reassemble(&refs).unwrap()
        };
        assert!(keyed.is_wallet_policy(), "the keyed card carries its keys");

        // The two forms declare DIFFERENT origin metadata...
        assert_ne!(split.tlv.fingerprints, keyed.tlv.fingerprints);
        assert_ne!(
            md_codec::to_miniscript_descriptor_multipath(&split)
                .unwrap()
                .to_string(),
            md_codec::to_miniscript_descriptor_multipath(&keyed)
                .unwrap()
                .to_string(),
            "so the rendered descriptors differ"
        );
        // ...and are still SPEND-EQUAL, which is why acceptance 1 needs two
        // relations rather than one (r3 C2).
        assert!(spend_equal(&split, &keyed).unwrap());
        // Same addresses, as confirmation rather than as the definition.
        assert_eq!(
            split
                .derive_address(0, 0, bitcoin::Network::Bitcoin)
                .unwrap(),
            keyed
                .derive_address(0, 0, bitcoin::Network::Bitcoin)
                .unwrap()
        );
    }
}
