//! `cargo xtask rekey-md1 FILE...`: stored test cards of the old keyed form
//! (field 0x02, 65 bytes a key) become cards of today's (field 0x06, 69
//! bytes). The parent fingerprint of such a key is not known: `00000000`.

use std::collections::{BTreeMap, HashSet};

use md_codec::bitstream::BitReader;
use md_codec::chunk::{ChunkHeader, reassemble_with_opts, split_unadmitted};
use md_codec::codex32::unwrap_string;
use md_codec::decode::DecodeOpts;
use md_codec::{AccountKey, Descriptor};

/// The field that held the keys before 0x06.
const OLD_PUBKEYS: u8 = 0x02;

/// The strings of `text` that read as one chunk of an md1 card, each once.
fn chunks(text: &str) -> Vec<(&str, ChunkHeader)> {
    let mut seen = HashSet::new();
    text.split(|c: char| !c.is_ascii_alphanumeric())
        // `\nmd1...`: the `n` of a line end that is written out.
        .map(|w| if w.starts_with("nmd1") { &w[1..] } else { w })
        .filter(|w| w.starts_with("md1") && seen.insert(*w))
        .filter_map(|w| {
            let (bytes, bits) = unwrap_string(w).ok()?;
            let head = ChunkHeader::read(&mut BitReader::with_bit_limit(&bytes, bits)).ok()?;
            Some((w, head))
        })
        .collect()
}

/// `card` with the keys of its old field in today's, or `None` when it has no
/// old field.
fn rekeyed(mut card: Descriptor) -> Result<Option<Descriptor>, String> {
    let Some(at) = card
        .tlv
        .unknown
        .iter()
        .position(|(t, _, _)| *t == OLD_PUBKEYS)
    else {
        return Ok(None);
    };
    let (_, bytes, bits) = card.tlv.unknown.remove(at);
    let width = card.key_index_width();
    let mut r = BitReader::with_bit_limit(&bytes, bits);
    let mut keys = Vec::new();
    while r.remaining_bits() >= usize::from(width) + 65 * 8 {
        let read = |r: &mut BitReader, n| r.read_bits(n).map_err(|e| e.to_string());
        let slot = read(&mut r, usize::from(width))? as u8;
        let mut key = [0u8; 65];
        for b in &mut key {
            *b = read(&mut r, 8)? as u8;
        }
        keys.push((slot, AccountKey::with_unknown_parent(key)));
    }
    card.tlv.pubkeys = Some(keys);
    Ok(Some(card))
}

/// What stands between two strings of a card in `text`, when it is only
/// spaces, line ends (also written as `\n`), quotes and commas.
fn gap<'a>(text: &'a str, before: &str, at: usize) -> Option<&'a str> {
    let end = text[..at].rfind(before)? + before.len();
    let gap = &text[end..at];
    let words = gap
        .replace("\\n", "")
        .contains(|c: char| c.is_alphanumeric());
    (!gap.is_empty() && !words).then_some(gap)
}

/// `text` with the strings `old` replaced by `new`, which may be more: the
/// further ones follow the last one, set apart as the strings before are.
/// `None` when the text gives no such place.
fn replaced(text: &str, old: &[&str], new: &[String]) -> Option<String> {
    let (last, more) = new.split_at(old.len());
    let mut out = text.to_owned();
    if !more.is_empty() {
        let [.., before, end] = old else { return None };
        out = String::new();
        let mut from = 0;
        for (at, _) in text.match_indices(end) {
            let gap = gap(text, before, at)?;
            out.push_str(&text[from..at + end.len()]);
            for word in more {
                out.push_str(gap);
                out.push_str(word);
            }
            from = at + end.len();
        }
        out.push_str(&text[from..]);
    }
    for (a, b) in old.iter().zip(last) {
        out = out.replace(a, b);
    }
    Some(out)
}

/// The strings of `text` by card: its chunk set id and count, then the index.
fn sets(text: &str) -> BTreeMap<(u32, u8), BTreeMap<u8, &str>> {
    let mut sets: BTreeMap<_, BTreeMap<_, _>> = BTreeMap::new();
    for (word, head) in chunks(text) {
        sets.entry((head.chunk_set_id, head.count))
            .or_default()
            .insert(head.index, word);
    }
    sets
}

/// The cards of which all strings stand in one text.
#[derive(Default)]
pub struct Whole(BTreeMap<(u32, u8), Vec<String>>);

impl Whole {
    pub fn add(&mut self, text: &str) {
        for ((id, count), strings) in sets(text) {
            if strings.len() == usize::from(count) {
                self.0
                    .entry((id, count))
                    .or_insert_with(|| strings.values().map(|s| (*s).to_owned()).collect());
            }
        }
    }
}

/// `text` with each old card made again, and a line for each card that a
/// person has to look at. Some strings of a card are made again only if they
/// are strings of a card in `whole`.
pub fn rekey(text: &str, whole: &Whole) -> (String, usize, Vec<String>) {
    let mut by_hand = Vec::new();
    let mut out = text.to_owned();
    let mut done = 0;
    for ((id, count), strings) in sets(text) {
        let some = strings.len();
        let part = some != usize::from(count);
        let old: Vec<&str> = if !part {
            strings.values().copied().collect()
        } else if let Some(all) = whole
            .0
            .get(&(id, count))
            .filter(|all| strings.iter().all(|(i, s)| all[usize::from(*i)] == **s))
        {
            all.iter().map(String::as_str).collect()
        } else {
            by_hand.push(format!("{id:05x}: {some} of {count} strings here"));
            continue;
        };
        let mut opts = DecodeOpts::partial();
        opts.allow_unknown_fields = true;
        let new = reassemble_with_opts(&old, opts)
            .map_err(|e| e.to_string())
            .and_then(rekeyed)
            .and_then(|c| {
                c.map(|c| split_unadmitted(&c).map_err(|e| e.to_string()))
                    .transpose()
            });
        match new {
            Ok(None) => {}
            Err(e) => by_hand.push(format!("{id:05x}: {e}")),
            Ok(Some(new)) => {
                let grown = new.len() != old.len();
                if part {
                    for (i, s) in &strings {
                        out = out.replace(s, &new[usize::from(*i)]);
                    }
                    done += 1;
                    if grown {
                        by_hand.push(format!(
                            "{id:05x}: {some} of {count} strings made again, the card has {} now: correct each count beside it",
                            new.len()
                        ));
                    }
                } else if let Some(text) = replaced(&out, &old, &new) {
                    out = text;
                    done += 1;
                    if grown {
                        by_hand.push(format!(
                            "{id:05x}: made again, {count} strings became {}: correct each count beside it",
                            new.len()
                        ));
                    }
                } else {
                    by_hand.push(format!(
                        "{id:05x}: {count} strings become {}: {}",
                        new.len(),
                        new.join(" ")
                    ));
                }
            }
        }
    }
    (out, done, by_hand)
}

#[cfg(test)]
mod tests {
    use super::{Whole, rekey};

    const OLD: [&str; 2] = [
        "md1p5ynvsgqyqfdsssj5qqcy8ppz4q3waqcl9pvz58pmltjs9tjrg0g2z0agd4urfpzanhaq3r7gewf9f44vtv",
        "md1p5ynvsg8lphut2hvvpp5wl4l0mn058ndxfl63kufyfsjwlt2vkk2nlqmlvch5n4shwf72g20ytyf68eafac",
    ];
    const NEW: [&str; 3] = [
        "md1p39ynssqyqfdsssj5qqcy8ppx4zsqqqqqqthgx8egtq4pcwl6u5pgav8y9wdhu37wc",
        "md1p39ynss9wgdpapgfl4pkhsdyytkwl5z8lphut2hvvpp5wl4l0mn0s9rrxe27fkx2a0",
        "md1p39ynss2reknylagmwyjycf8044xtt9flsdlkvt6f6cthyl9yqldkj7tvqmtk70",
    ];

    /// A card that grows by a string keeps the form of the list it stands in,
    /// and a card of today's form is left alone.
    #[test]
    fn rekey_a_card_that_grows() {
        let old = format!("[\n  \"{}\",\n  \"{}\"\n]", OLD[0], OLD[1]);
        let new = format!(
            "[\n  \"{}\",\n  \"{}\",\n  \"{}\"\n]",
            NEW[0], NEW[1], NEW[2]
        );
        let (text, done, look) = rekey(&old, &Whole::default());
        assert_eq!((text.as_str(), done), (new.as_str(), 1));
        assert_eq!(
            look,
            ["424d9: made again, 2 strings became 3: correct each count beside it"]
        );
        assert_eq!(rekey(&new, &Whole::default()), (new, 0, vec![]));

        let line = format!("printf '{}'", OLD.join("\\n"));
        let (text, ..) = rekey(&line, &Whole::default());
        assert_eq!(text, format!("printf '{}'", NEW.join("\\n")));
    }

    /// Nothing is changed where the place of the new string is not clear.
    #[test]
    fn rekey_leaves_what_it_can_not_place() {
        let one = format!("a {} b", OLD[0]);
        assert_eq!(
            rekey(&one, &Whole::default()),
            (
                one.clone(),
                0,
                vec!["424d9: 1 of 2 strings here".to_owned()]
            )
        );
        let apart = format!(
            "const A: &str = \"{}\";\nconst B: &str = \"{}\";",
            OLD[0], OLD[1]
        );
        let (text, done, look) = rekey(&apart, &Whole::default());
        assert_eq!((text, done), (apart, 0));
        assert_eq!(
            look,
            [format!(
                "424d9: 2 strings become 3: {} {} {}",
                NEW[0], NEW[1], NEW[2]
            )]
        );
    }

    /// A string that stands alone is made again when its card is known.
    #[test]
    fn rekey_a_string_of_a_known_card() {
        let mut whole = Whole::default();
        whole.add(&OLD.join("\n"));
        assert_eq!(
            rekey(&format!("a {} b", OLD[1]), &whole),
            (
                format!("a {} b", NEW[1]),
                1,
                vec![
                    "424d9: 1 of 2 strings made again, the card has 3 now: correct each count beside it"
                        .to_owned()
                ]
            )
        );
    }
}
