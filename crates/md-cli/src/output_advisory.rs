//! Output-class stderr advisory (Phase 2 sibling sweep).
//!
//! Byte-for-byte duplicate of mnemonic-toolkit's
//! `secret_advisory::emit_output_class_advisory`. md-cli is upstream of the
//! toolkit and cannot depend on it, so the helper is duplicated; cross-repo
//! byte parity is enforced by `tests/cli_output_class.rs::byte_parity_advisory_lines`.

use crate::wallet_notes::{self, Verb};
use std::collections::BTreeSet;
use std::io::Write;

/// Security class of what a command wrote to stdout. Byte-identical variant set
/// to mnemonic-toolkit's `secret_advisory::OutputClass`.
///
/// `#[allow(dead_code)]`: md-cli is a bin-only crate; `PrivateKeyMaterial` is
/// never constructed (md emits only `Template`/`WatchOnly`) but is kept for
/// advisory-text parity (guarded by the byte-parity test).
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputClass {
    PrivateKeyMaterial,
    WatchOnly,
    Template,
}

/// Emit the one-line stderr class advisory. Byte-identical to mnemonic-toolkit's
/// `secret_advisory::emit_output_class_advisory` (cross-repo parity — see the
/// byte-parity test). Inert outputs do NOT call this.
pub fn emit_output_class_advisory<W: Write>(class: OutputClass, stderr: &mut W) {
    let line = match class {
        OutputClass::PrivateKeyMaterial => {
            "warning: stdout carries private key material (can spend) \u{2014} encrypt it (e.g. '| age -e ...')"
        }
        OutputClass::WatchOnly => {
            "note: stdout is watch-only \u{2014} public keys only, cannot spend"
        }
        OutputClass::Template => "note: stdout is a keyless descriptor template (no keys)",
    };
    let _ = writeln!(stderr, "{line}");
}

/// What md says of a relative lock that waits some time, but less than its
/// number says (BIP-68: the network reads the low 16 bits, and bit 22 for the
/// unit). `None` where the number is what is enforced, or nothing is.
pub fn short_wait_text(v: u32) -> Option<String> {
    let wait = v & 0xffff;
    if wait == 0 || v & !(0xffff | (1 << 22)) == 0 {
        return None;
    }
    if v & (1 << 31) != 0 {
        return Some(format!(
            "older({v}) does not wait at all: it has bit 31, and the chain skips such a lock \
             (BIP 112)."
        ));
    }
    let unit = match (v & (1 << 22) != 0, wait == 1) {
        (false, true) => "block",
        (false, false) => "blocks",
        (true, true) => "unit of 512 seconds",
        (true, false) => "units of 512 seconds",
    };
    Some(format!(
        "older({v}) does not wait for {v}: the network reads only the low 16 bits (and bit 22 \
         for the unit), so this lock waits {wait} {unit}."
    ))
}

/// What each `after(n)` of the wallet means, smallest first, and what the secret
/// behind a hash path must be. `test_network` is true when the command was told a
/// network other than mainnet. stderr only.
pub fn emit_wallet_notes<W: Write>(
    tree: &md_codec::tree::Node,
    test_network: bool,
    verb: Verb,
    stderr: &mut W,
) {
    let mut after = BTreeSet::new();
    let mut hash = false;
    locks_and_hashes(tree, &mut after, &mut hash);
    emit_note_lines(&after, hash, test_network, verb, stderr);
}

/// The same for `md compile`, whose template is not always a tree: it is read
/// from the template's text.
#[cfg_attr(not(feature = "cli-compiler"), allow(dead_code))]
pub fn emit_wallet_notes_of_text<W: Write>(template: &str, stderr: &mut W) {
    let after = template
        .split("after(")
        .skip(1)
        .filter_map(|rest| rest.split(')').next()?.parse().ok())
        .collect();
    let hash = ["sha256(", "hash256(", "hash160(", "ripemd160("]
        .iter()
        .any(|kind| template.contains(kind));
    emit_note_lines(&after, hash, false, Verb::Makes, stderr);
}

fn emit_note_lines<W: Write>(
    after: &BTreeSet<u32>,
    hash: bool,
    test_network: bool,
    verb: Verb,
    stderr: &mut W,
) {
    let now = wallet_notes::clock_now();
    for &n in after {
        let line = wallet_notes::after_line(n, test_network, verb, now);
        let _ = writeln!(stderr, "{line}");
    }
    if hash {
        let _ = writeln!(stderr, "{}", wallet_notes::hash_line("md", verb));
    }
}

fn locks_and_hashes(node: &md_codec::tree::Node, after: &mut BTreeSet<u32>, hash: &mut bool) {
    use md_codec::tag::Tag;
    use md_codec::tree::Body;
    *hash |= matches!(
        node.tag,
        Tag::Sha256 | Tag::Hash256 | Tag::Hash160 | Tag::Ripemd160
    );
    match &node.body {
        Body::Timelock(v) if node.tag == Tag::After => {
            after.insert(*v);
        }
        Body::Children(c) | Body::Variable { children: c, .. } => {
            c.iter().for_each(|n| locks_and_hashes(n, after, hash));
        }
        Body::Tr { tree: Some(t), .. } => locks_and_hashes(t, after, hash),
        _ => {}
    }
}

/// `md encode` refuses to make a card whose lock waits less than typed; a verb
/// that shows a wallet, which may hold money, says the real wait and goes on.
pub fn emit_short_wait_warning<W: Write>(d: &md_codec::encode::Descriptor, stderr: &mut W) {
    let mut values = std::collections::BTreeSet::new();
    older_values(&d.tree, &mut values);
    if let Some(note) = md_codec::validate::zero_delay_warning(&d.tree) {
        for v in values.iter().filter(|v| **v & 0xffff == 0) {
            let _ = writeln!(stderr, "warning: older({v}): {note}");
        }
    }
    for text in values.into_iter().filter_map(short_wait_text) {
        let _ = writeln!(stderr, "warning: {text}");
    }
}

fn older_values(node: &md_codec::tree::Node, out: &mut std::collections::BTreeSet<u32>) {
    use md_codec::tree::Body;
    match &node.body {
        Body::Timelock(v) if node.tag == md_codec::tag::Tag::Older => {
            out.insert(*v);
        }
        Body::Children(c) | Body::Variable { children: c, .. } => {
            c.iter().for_each(|n| older_values(n, out));
        }
        Body::Tr { tree: Some(t), .. } => older_values(t, out),
        _ => {}
    }
}

/// Bug hunt 2026-11-25 md#6: the BIP's MUSTs on fingerprints
/// (`bip/bip-mnemonic-descriptor.mediawiki`, the `Fingerprints` TLV paragraph): "Recovery tools MUST
/// warn the user before including fingerprints" and "Decoders that surface
/// parsed fingerprints to the user MUST flag the data as privacy-sensitive".
/// Silent when the card carries no fingerprint. stderr only.
pub fn emit_fingerprint_privacy_note<W: Write>(
    d: &md_codec::encode::Descriptor,
    minting: bool,
    stderr: &mut W,
) {
    if d.tlv.fingerprints.as_deref().unwrap_or_default().is_empty() {
        return;
    }
    let line = if minting && d.is_wallet_policy() {
        "warning: this card will carry master-key fingerprints. A fingerprint identifies \
         the seed behind a key and links the card to that seed's other wallets: anyone who \
         reads the card learns it. Keep them on a card that holds the keys: a signing \
         device finds its own key by its fingerprint."
    } else if minting {
        "warning: this card will carry master-key fingerprints. A fingerprint identifies \
         the seed behind a key and links the card to that seed's other wallets: anyone who \
         reads the card learns it. Leave the fingerprints out if you do not need them to \
         tell slots apart."
    } else {
        "note: the fingerprints shown are privacy-sensitive: a fingerprint identifies the \
         seed behind a key and links this card to that seed's other wallets."
    };
    let _ = writeln!(stderr, "{line}");
}

/// A new keyed card that states no master fingerprint for some of its keys
/// (`00000000` says that it is not known). `remedy` is the sentence that says
/// how to give it to the command at hand. stderr only.
pub fn emit_no_fingerprint_warning<W: Write>(
    d: &md_codec::encode::Descriptor,
    remedy: &str,
    stderr: &mut W,
) {
    if !d.is_wallet_policy() {
        return;
    }
    let stated = d.tlv.fingerprints.as_deref().unwrap_or_default();
    let without: Vec<String> = (0..d.n)
        .filter(|i| !stated.iter().any(|(j, fp)| j == i && *fp != [0; 4]))
        .map(|i| format!("@{i}"))
        .collect();
    if without.is_empty() {
        return;
    }
    let _ = writeln!(
        stderr,
        "warning: this card states no master fingerprint for {0}. A signing device finds its own \
         key by it, so with this card alone no device can sign for {0}. {remedy}",
        without.join(", ")
    );
}

/// Bug hunt 2026-11-25 md#1 (Brian's ruling): the slots of a KEYED card that
/// carry no origin path. Empty for a keyless template, where an empty origin
/// on a canonical wrapper is an elision the BIP resolves to the canonical one.
pub fn keyed_slots_without_origin(d: &md_codec::encode::Descriptor) -> Vec<u8> {
    if !d.is_wallet_policy() {
        return Vec::new();
    }
    let mut idx = d.unresolved_origin_indices();
    if let Ok(expanded) = md_codec::canonicalize::expand_per_at_n(d) {
        idx.extend(
            expanded
                .iter()
                .filter(|e| e.origin_path.components.is_empty())
                .map(|e| e.idx),
        );
    }
    idx.sort_unstable();
    idx.dedup();
    idx
}

/// Bug hunt 2026-11-25 md#1: the loud warning a reader without the seed
/// prints for a keyed card that carries no origin path. md never guesses the
/// path (not the master node, not the shape's standard path). stderr only.
pub fn emit_missing_origin_warning<W: Write>(d: &md_codec::encode::Descriptor, stderr: &mut W) {
    emit_origin_warning(d, &[], stderr);
}

/// The same warning for the verbs that show a key's origin (`descriptor`,
/// `decode`, `inspect`): it also names each fingerprint they do not show.
pub fn emit_shown_origin_warning<W: Write>(d: &md_codec::encode::Descriptor, stderr: &mut W) {
    emit_origin_warning(d, &fingerprints_without_an_origin(d), stderr);
}

/// The fingerprints of a keyed card that md must not show as a key's origin:
/// the card carries no path for the slot, and the fingerprint is not that
/// key's own (HASH160 of the public key, first 4 bytes). `[fingerprint]key`
/// with no path says that the key is the master key (BIP-380).
pub fn fingerprints_without_an_origin(d: &md_codec::encode::Descriptor) -> Vec<(u8, [u8; 4])> {
    use bitcoin::hashes::{Hash, hash160};
    let missing = keyed_slots_without_origin(d);
    let keys = d.tlv.pubkeys.as_deref().unwrap_or_default();
    let is_own = |i: u8, fp: [u8; 4]| {
        keys.iter().any(|(j, key)| {
            *j == i && hash160::Hash::hash(&key.key[32..]).to_byte_array()[..4] == fp
        })
    };
    d.tlv
        .fingerprints
        .as_deref()
        .unwrap_or_default()
        .iter()
        .filter(|(i, fp)| missing.contains(i) && !is_own(*i, *fp))
        .copied()
        .collect()
}

fn emit_origin_warning<W: Write>(
    d: &md_codec::encode::Descriptor,
    left_out: &[(u8, [u8; 4])],
    stderr: &mut W,
) {
    let idx = keyed_slots_without_origin(d);
    if idx.is_empty() {
        return;
    }
    let slots = idx
        .iter()
        .map(|i| format!("@{i}"))
        .collect::<Vec<_>>()
        .join(", ");
    let omitted = if left_out.is_empty() {
        String::new()
    } else {
        let list = left_out
            .iter()
            // Its own hex: a test includes this file by path.
            .map(|(i, fp)| format!("@{i} (fingerprint {:08x})", u32::from_be_bytes(*fp)))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            " md gives no origin for {list}: the card does not carry the path, and a \
             fingerprint that is not the key's own cannot stand without one. A signing device \
             may not recognise its key."
        )
    };
    let _ = writeln!(
        stderr,
        "warning: the origin path of {slots} is NOT on this card, and md does not guess it \
         (check whether this is the master key or a derived key). A signer may need the \
         exact derivation path to recognise a derived key. Addresses do not \
         depend on the path.{omitted}"
    );
}
