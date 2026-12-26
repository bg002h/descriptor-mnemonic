//! What md says about a derivation path that nobody gave it
//! (`bh1125-r1-m4-fill-unannounced`): every path md fills in itself is named,
//! with the value and the way to give the right one. A key's header carries
//! its depth and child number only, so md cannot tell a purpose or a script
//! type from the key; only the holder can.

use md_codec::encode::Descriptor;
use md_codec::origin_path::OriginPath;

/// `m/84'/0'/0'`, the form `md decode` and `md inspect` print.
pub fn path_text(p: &OriginPath) -> String {
    let mut s = String::from("m");
    for c in &p.components {
        s.push('/');
        s.push_str(&c.value.to_string());
        if c.hardened {
            s.push('\'');
        }
    }
    s
}

/// `@0, @1`.
pub fn slots_text(slots: &[u8]) -> String {
    slots
        .iter()
        .map(|i| format!("@{i}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The path written for the filled slots. md fills the one canonical path of
/// the wrapper, so every filled slot holds the same one.
fn filled_path(d: &Descriptor, filled: &[u8]) -> Option<String> {
    let expanded = md_codec::canonicalize::expand_per_at_n(d).ok()?;
    let first = filled.first()?;
    expanded
        .iter()
        .find(|e| e.idx == *first)
        .map(|e| path_text(&e.origin_path))
}

/// `md encode`: the card about to be written holds a path md chose.
pub fn filled_on_card_line(d: &Descriptor, filled: &[u8], network: &str) -> Option<String> {
    let path = filled_path(d, filled)?;
    let slots = slots_text(filled);
    Some(format!(
        "warning: no path was given for {slots}, so md wrote the standard one for this script \
         type, {path}, on the card (coin type for --network {network}). md cannot tell from the \
         key that it was derived there: a key of another purpose or script type is recorded under \
         a wrong path, and a signer will not find it. If {slots} was derived elsewhere, do not \
         keep this card: write that key's own path after {slots} in the template \
         (@N/PATH/<0;1>/*, with ' and not h) and encode again without --path, which puts one \
         path on every key."
    ))
}

/// The `filled_origins` member of `md encode --json`.
#[cfg(feature = "json")]
pub fn filled_json(d: &Descriptor, filled: &[u8], remedy: &str) -> Option<serde_json::Value> {
    let path = filled_path(d, filled)?;
    Some(serde_json::Value::Array(
        filled
            .iter()
            .map(|i| serde_json::json!({ "slot": i, "path": path, "remedy": remedy }))
            .collect(),
    ))
}

// ── f220: a card without keys that states no path ────────────────────────

/// The slots of a KEYLESS card that state no path, in a wrapper that has a
/// standard one. Keyed cards are `output_advisory`'s to speak for.
pub fn unstated_slots(d: &Descriptor) -> Vec<u8> {
    if d.is_wallet_policy() || md_codec::canonical_origin::canonical_origin(&d.tree).is_none() {
        return Vec::new();
    }
    let Ok(expanded) = md_codec::canonicalize::expand_per_at_n(d) else {
        return Vec::new();
    };
    expanded
        .iter()
        .filter(|e| e.origin_path.components.is_empty())
        .map(|e| e.idx)
        .collect()
}

/// The standard path of the wrapper, on mainnet and on a test network: the
/// card records no network.
fn standard_paths(d: &Descriptor) -> Option<(String, String)> {
    let mut p = md_codec::canonical_origin::canonical_origin(&d.tree)?;
    let main = path_text(&p);
    p.components.get_mut(1)?.value = 1;
    Some((main, path_text(&p)))
}

/// `m/84'/0'/0' (on a test network m/84'/1'/0')`.
pub fn standard_text(d: &Descriptor) -> Option<String> {
    let (main, test) = standard_paths(d)?;
    Some(format!("{main} (on a test network {test})"))
}

/// What `md inspect` and `md decode` print for such a slot instead of `m`.
pub fn unstated_text(d: &Descriptor) -> Option<String> {
    Some(format!(
        "(the card states no path; the standard one is {})",
        standard_text(d)?
    ))
}

/// `md encode`'s note.
pub fn unstated_line(d: &Descriptor) -> Option<String> {
    let slots = unstated_slots(d);
    if slots.is_empty() {
        return None;
    }
    let slots = slots_text(&slots);
    let standard = standard_text(d)?;
    Some(format!(
        "note: this card has no keys and states no path for {slots}. The standard path of this \
         script type is {standard}. If a key was derived elsewhere, write that key's own path \
         after its placeholder in the template (@N/PATH/<0;1>/*, with ' and not h) and encode \
         again without --path, which puts one path on every key."
    ))
}

/// The `unstated_origins` member of `--json`.
#[cfg(feature = "json")]
pub fn unstated_json(d: &Descriptor) -> Option<serde_json::Value> {
    let slots = unstated_slots(d);
    if slots.is_empty() {
        return None;
    }
    let (main, test) = standard_paths(d)?;
    Some(serde_json::Value::Array(
        slots
            .iter()
            .map(|i| {
                serde_json::json!({
                    "slot": i,
                    "standard_path": main,
                    "standard_path_test_network": test,
                })
            })
            .collect(),
    ))
}

pub const ENCODE_REMEDY: &str = "if the key was derived elsewhere, write its own path after its \
                                 placeholder in the template and encode again without --path, \
                                 which puts one path on every key";

/// `md verify`: the card was compared against a path md chose.
pub fn filled_in_verify_line(d: &Descriptor, filled: &[u8]) -> Option<String> {
    let path = filled_path(d, filled)?;
    let slots = slots_text(filled);
    Some(format!(
        "warning: no path was given for {slots}, so md compared the card against the standard one \
         for this script type, {path}. md cannot tell from the key that it was derived there. If \
         {slots} was derived elsewhere, a card with this path is wrong: write that key's own path \
         after {slots} in the template (@N/PATH/<0;1>/*, with ' and not h), verify without \
         --path, which puts one path on every key, and make a new card if that does not match."
    ))
}

/// The slots `md descriptor` prints with no `[fingerprint/path]`.
pub fn slots_without_fingerprint(d: &Descriptor) -> Vec<u8> {
    let fps = d.tlv.fingerprints.as_deref().unwrap_or_default();
    (0..d.n)
        .filter(|i| fps.iter().all(|(j, _)| j != i))
        .collect()
}

/// `md descriptor`: the keys printed with no origin, and the way to write one.
pub fn no_origin_text(slots: &[u8], from_card: bool, command: Option<&str>) -> String {
    let slots = slots_text(slots);
    let remedy = match command {
        Some(command) => format!(
            "To write the origins, run this with each key's master fingerprint in place of \
             <8 hex>:\n  {command}"
        ),
        None => format!(
            "To write an origin, {}give each of those keys as --key '@i=[<8 hex>/<path>]<xpub>'.",
            if from_card {
                "build the descriptor with --template and "
            } else {
                ""
            }
        ),
    };
    format!(
        "warning: this descriptor carries NO key origins for {slots}, so no signer can match \
         such a key to its own master fingerprint \u{2014} it will import and watch, but with \
         those keys it cannot be signed. {remedy}"
    )
}

/// `md descriptor --template`: the descriptor holds a path md chose.
pub fn filled_in_descriptor_line(d: &Descriptor, filled: &[u8]) -> Option<String> {
    let path = filled_path(d, filled)?.replace('\'', "h");
    let slots = slots_text(filled);
    Some(format!(
        "warning: no path was given for {slots}, so md wrote the standard one for this script \
         type, {path}, in the descriptor. md cannot tell from the key that it was derived there, \
         and a signer will not find a key under a wrong path. If {slots} was derived elsewhere, \
         run again with its own path: --key '@N=[<8 hex>/<path>]<xpub>', and without --path."
    ))
}

/// Seating: the policy card states no path, and md writes the standard one.
/// Seating admits a key card only at that path, so the key cards state it too.
pub fn filled_in_seating_line(d: &Descriptor, filled: &[u8]) -> Option<String> {
    let path = filled_path(d, filled)?;
    let slots = slots_text(filled);
    Some(format!(
        "note: the policy card states no path for {slots}, so md wrote {path} for {slots}, the \
         standard one for this script type. Each seated key card states that path; if a key was \
         derived elsewhere, make its key card again with the right path, and make the policy card \
         again with each key's path written after its placeholder (@N/PATH/<0;1>/*): this \
         policy card seats a key card at {path} only."
    ))
}

pub const SEATING_REMEDY: &str = "the seated key card states this path; if the key was derived \
                                  elsewhere, make the key card again with the right path, and the \
                                  policy card again with each key's path in its template";

pub const COMPOSE_REMEDY: &str = "before `md encode`, change the path after the placeholder in the \
                                  template to the one the key was derived at";

/// `md compose` writes a path after every placeholder of the template it
/// prints. Read back from that text, so the line names what was printed.
pub fn composed_paths(template: &str) -> Vec<(u8, String)> {
    let Ok(occurrences) = crate::parse::template::lex_placeholders(template) else {
        return Vec::new();
    };
    let mut paths = std::collections::BTreeMap::new();
    for occ in &occurrences {
        if let Some(p) = &occ.origin_path {
            paths.entry(occ.i).or_insert_with(|| format!("m/{p}"));
        }
    }
    paths.into_iter().collect()
}

pub fn composed_line(paths: &[(u8, String)]) -> Option<String> {
    if paths.is_empty() {
        return None;
    }
    let list = paths
        .iter()
        .map(|(i, p)| format!("@{i} {p}"))
        .collect::<Vec<_>>()
        .join(", ");
    Some(format!(
        "warning: md wrote these paths into the template: {list}. They are not read from any key, \
         and their coin type is mainnet's. Before `md encode`, check each against the path your \
         key was derived at, and change it in the template where it differs."
    ))
}
