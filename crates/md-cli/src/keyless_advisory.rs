//! The `--experimental` no-key warning (bughunt-1119 `bh-md-I8`,
//! `design/FIX_bh1119_md_output_advisories.md` section 3): the one emitter `md encode` and
//! `md decode` both call. It names what opens a spend path that needs no key: a timelock alone
//! (no secret at all), or a preimage (bearer access), or nothing.

use miniscript::descriptor::ShInner;
use miniscript::miniscript::decode::Terminal;
use miniscript::policy::Liftable;
use miniscript::policy::semantic::Policy;
use miniscript::{DescriptorPublicKey, Miniscript, ScriptContext, Threshold};
use std::sync::Arc;

/// Which verb prints the line (the text differs, the analysis does not).
#[derive(Clone, Copy)]
pub enum Verb {
    /// `md encode --experimental`.
    Encode,
    /// What is read from a card: `md decode`, `md verify` and the others.
    Decode,
}

type Pol = Policy<DescriptorPublicKey>;

const S_T: &str = " A path there needs no secret at all: once its timelock condition is met, anyone who has this policy and its public keys can spend it.";
const S_H: &str = " Whoever learns a preimage named there can spend that path without a key once any timelock beside it is met. If such a preimage is engraved, THE PLATE IS BEARER ACCESS.";
const TAIL_E: &str =
    " Malleability, resource limits, repeated keys and timelock mixing were still checked.";
const TAIL_D: &str =
    " The card carries no record of how it was made; this is read from the policy itself.";
const NOT_MINISCRIPT: &str = "warning: the policy of this card is not valid miniscript (a type, timelock or script-limit rule is broken, or a taproot leaf can never be satisfied). Coins sent to this wallet may be impossible to spend, or anyone may be able to spend them. Do not fund it.";
const UNCHECKED: &str = "warning: md could not check whether this card can be spent with NO key. Check each spend path before you fund this wallet.";

/// The words of the SeedHammer (SHNOKEY-W7).
pub(crate) const NOBODY: &str = "NOBODY can ever spend from this card: every path in it asks for something that can never be met. Coins paid to it are lost";

fn is_hash(p: &Pol) -> bool {
    matches!(
        p,
        Policy::Sha256(_) | Policy::Hash256(_) | Policy::Ripemd160(_) | Policy::Hash160(_)
    )
}

/// `p` with every `Key` leaf (and, when `hashes`, every hash leaf) replaced by `Unsatisfiable`.
fn strip(p: &Pol, hashes: bool) -> Pol {
    match p {
        Policy::Key(_) => Policy::Unsatisfiable,
        other if hashes && is_hash(other) => Policy::Unsatisfiable,
        Policy::Thresh(t) => {
            let kids: Vec<Arc<Pol>> = t.iter().map(|c| Arc::new(strip(c, hashes))).collect();
            Policy::Thresh(Threshold::new(t.k(), kids).expect("same k, same n"))
        }
        other => other.clone(),
    }
}

fn has_hash(p: &Pol) -> bool {
    match p {
        Policy::Thresh(t) => t.iter().any(|c| has_hash(c)),
        other => is_hash(other),
    }
}

/// The lock leaves of `p`, in Display order, each once.
fn locks<'a>(p: &'a Pol, out: &mut Vec<&'a Pol>) {
    match p {
        Policy::After(_) | Policy::Older(_) => {
            if !out.contains(&p) {
                out.push(p);
            }
        }
        Policy::Thresh(t) => t.iter().for_each(|c| locks(c, out)),
        _ => {}
    }
}

fn lock_piece(p: &Pol) -> String {
    match p {
        Policy::After(a) => {
            let n = a.to_consensus_u32();
            if n < 500_000_000 {
                format!(
                    " after({n}) is block height {n}, not {n} blocks from now; md cannot see the chain, so if the chain is already past height {n}, this lock is open today."
                )
            } else {
                format!(
                    " after({n}) is Unix time {n}; once the chain's median time passes it, this lock is open."
                )
            }
        }
        Policy::Older(o) => {
            // BIP 68: the low 16 bits are the wait, bit 22 its unit; no other bit counts.
            // The words of the SeedHammer (SHNOKEY-W3), but "this lock" for "that path":
            // a hash or another lock can stand beside it.
            let n = o.to_consensus_u32();
            let wait = n & 0xffff;
            let time = n & (1 << 22) != 0;
            let (count, unit) = if time {
                (wait * 512, "seconds")
            } else {
                (wait, if wait == 1 { "block" } else { "blocks" })
            };
            let mut s = format!(" older({n}) is {count} {unit} after each coin confirms");
            s.push_str(if wait == 0 {
                ", so this lock is open at once."
            } else {
                "."
            });
            let bits = n & !(0xffff | (1 << 22));
            if bits != 0 {
                s.push_str(&format!(
                    " It has bits that BIP 68 does not count: 0x{bits:08x}."
                ));
            }
            s
        }
        _ => String::new(),
    }
}

fn fallback(verb: Verb) -> String {
    match verb {
        Verb::Encode => format!(
            "warning: --experimental relaxed the signature rule. rust-miniscript could not prove that every spend path here needs a signature, and md could not name a spend path without one. Check every spend path of this descriptor before funding it.{TAIL_E}"
        ),
        Verb::Decode => format!(
            "warning: this card's policy fails the rule that every spend path needs a signature, and md could not name a spend path without one. Check every spend path before funding it.{TAIL_D}"
        ),
    }
}

/// The warning for the (relaxed) template text; one line, no trailing newline.
pub fn render_keyless_warning(template: &str, verb: Verb) -> String {
    let lifted =
        crate::parse::template::relaxed_ms_descriptor(template).and_then(|d| d.lift().ok());
    render_from(lifted.as_ref(), verb)
}

/// The `K`/`T`/text work of `render_keyless_warning`, on an already-lifted policy.
pub fn render_from(lifted: Option<&Pol>, verb: Verb) -> String {
    let Some(p) = lifted else {
        return fallback(verb);
    };
    let k = strip(p, false).normalized();
    if k.is_unsatisfiable() {
        return fallback(verb);
    }
    let (head, tail) = match verb {
        Verb::Encode => (
            "warning: --experimental relaxed the signature rule. This descriptor",
            TAIL_E,
        ),
        Verb::Decode => ("warning: this card", TAIL_D),
    };
    if k.is_trivial() {
        return format!(
            "{head} can be spent with NO key, NO secret and NO timelock: anyone who has this policy and its public keys can spend it now.{tail}"
        );
    }
    let t = strip(p, true).normalized();
    let mut s = format!("{head} can be spent with NO key when: {k}.");
    if !t.is_unsatisfiable() {
        s.push_str(S_T);
    }
    if has_hash(&k) {
        s.push_str(S_H);
    }
    let mut ls = Vec::new();
    locks(&k, &mut ls);
    for l in ls {
        s.push_str(&lock_piece(l));
    }
    s.push_str(tail);
    s
}

/// The clocks that one input can have been held to, one bit for each of the nine
/// pairs `3 * relative + absolute`, where 0 is no lock, 1 blocks and 2 time.
/// An input has one sequence and a transaction one lock time (BIP 68, BIP 65),
/// so each of the two counts in blocks or in time, never in both.
type Clocks = u16;
const NO_LOCK: Clocks = 1;

/// Both `a` and `b` met by one input.
fn together(a: Clocks, b: Clocks) -> Clocks {
    let one = |x: u16, y: u16| (x == 0 || y == 0 || x == y).then_some(x.max(y));
    let mut out = 0;
    for x in (0..9).filter(|x| a & (1 << x) != 0) {
        for y in (0..9).filter(|y| b & (1 << y) != 0) {
            if let (Some(relative), Some(absolute)) = (one(x / 3, y / 3), one(x % 3, y % 3)) {
                out |= 1 << (3 * relative + absolute);
            }
        }
    }
    out
}

/// The clocks of every way to satisfy `ms` when all preimages are known, and all
/// keys (`keys`) or none. 0: there is no way.
fn clocks<C: ScriptContext>(ms: &Miniscript<DescriptorPublicKey, C>, keys: bool) -> Clocks {
    let signed = if keys { NO_LOCK } else { 0 };
    match &ms.node {
        Terminal::False => 0,
        Terminal::True
        | Terminal::Sha256(_)
        | Terminal::Hash256(_)
        | Terminal::Ripemd160(_)
        | Terminal::Hash160(_) => NO_LOCK,
        Terminal::PkK(_)
        | Terminal::PkH(_)
        | Terminal::RawPkH(_)
        | Terminal::Multi(_)
        | Terminal::SortedMulti(_)
        | Terminal::MultiA(_)
        | Terminal::SortedMultiA(_) => signed,
        Terminal::After(t) if t.is_block_height() => 1 << 1,
        Terminal::After(_) => 1 << 2,
        Terminal::Older(t) if t.is_height_locked() => 1 << 3,
        Terminal::Older(_) => 1 << 6,
        Terminal::Alt(x)
        | Terminal::Swap(x)
        | Terminal::Check(x)
        | Terminal::DupIf(x)
        | Terminal::Verify(x)
        | Terminal::NonZero(x)
        | Terminal::ZeroNotEqual(x) => clocks(x, keys),
        Terminal::AndV(a, b) | Terminal::AndB(a, b) => together(clocks(a, keys), clocks(b, keys)),
        Terminal::AndOr(a, b, c) => together(clocks(a, keys), clocks(b, keys)) | clocks(c, keys),
        Terminal::OrB(a, b) | Terminal::OrC(a, b) | Terminal::OrD(a, b) | Terminal::OrI(a, b) => {
            clocks(a, keys) | clocks(b, keys)
        }
        Terminal::Thresh(t) => {
            // `met[j]`: the clocks of the ways to meet j of the parts so far.
            let mut met = vec![0; t.k() + 1];
            met[0] = NO_LOCK;
            for part in t.iter() {
                let part = clocks(part, keys);
                for j in (1..met.len()).rev() {
                    met[j] |= together(met[j - 1], part);
                }
            }
            met[t.k()]
        }
    }
}

/// The policy of a card as miniscript; `None` where it is none.
fn miniscript_of(
    descriptor: &md_codec::encode::Descriptor,
) -> Option<miniscript::Descriptor<DescriptorPublicKey>> {
    let template = crate::format::text::descriptor_to_template(descriptor).ok()?;
    crate::parse::template::relaxed_ms_descriptor(&template)
}

/// It is certain that no one can spend from this card, with every key and every
/// preimage: each path needs a wait in blocks and one in time, or a `0`.
pub(crate) fn nobody_can_spend(descriptor: &md_codec::encode::Descriptor) -> bool {
    use md_codec::tree::{Body, InternalKey};
    use miniscript::Descriptor::{Sh, Tr, Wsh};
    if let Body::Tr {
        internal_key: InternalKey::Slot(_),
        ..
    } = &descriptor.tree.body
    {
        return false;
    }
    match miniscript_of(descriptor) {
        Some(Wsh(wsh)) => clocks(wsh.as_inner(), true) == 0,
        Some(Tr(tr)) => tr.leaves().all(|leaf| clocks(leaf.miniscript(), true) == 0),
        Some(Sh(sh)) => match sh.as_inner() {
            ShInner::Wsh(wsh) => clocks(wsh.as_inner(), true) == 0,
            ShInner::Ms(ms) => clocks(ms, true) == 0,
            ShInner::Wpkh(_) => false,
        },
        _ => false,
    }
}

/// The ways to spend `ms` without a key go to `open`. False: one cannot be checked.
/// miniscript gives no policy for a script with height and time locks in one path, so
/// then each branch is looked at alone.
fn check<C: ScriptContext>(ms: &Miniscript<DescriptorPublicKey, C>, open: &mut Vec<Pol>) -> bool {
    // Also a path that nobody can use, such as a wait in blocks and one in time.
    if clocks(ms, false) == 0 {
        return true;
    }
    if let Ok(policy) = ms.lift() {
        open.push(policy);
        return true;
    }
    match &ms.node {
        Terminal::Alt(x)
        | Terminal::Swap(x)
        | Terminal::Check(x)
        | Terminal::DupIf(x)
        | Terminal::Verify(x)
        | Terminal::NonZero(x)
        | Terminal::ZeroNotEqual(x) => check(x, open),
        // Both are looked at, also after one that cannot be checked.
        Terminal::OrB(a, b) | Terminal::OrC(a, b) | Terminal::OrD(a, b) | Terminal::OrI(a, b) => {
            check(a, open) & check(b, open)
        }
        Terminal::AndOr(a, b, c) => {
            check(c, open) & (together(clocks(a, false), clocks(b, false)) == 0)
        }
        _ => false,
    }
}

/// The policy of a card, as far as it can be read, and whether every way to spend
/// was checked. A way that needs a signature may be left out of the policy.
fn ways_to_spend(descriptor: &md_codec::encode::Descriptor) -> (Pol, bool) {
    use miniscript::Descriptor::{Sh, Tr, Wsh};
    let Some(built) = miniscript_of(descriptor) else {
        return (Policy::Unsatisfiable, false);
    };
    if let Ok(policy) = built.lift() {
        return (policy, true);
    }
    let mut open = Vec::new();
    let checked = match &built {
        Wsh(wsh) => check(wsh.as_inner(), &mut open),
        Tr(tr) => tr
            .leaves()
            .fold(true, |ok, leaf| check(leaf.miniscript(), &mut open) & ok),
        Sh(sh) => match sh.as_inner() {
            ShInner::Wsh(wsh) => check(wsh.as_inner(), &mut open),
            ShInner::Ms(ms) => check(ms, &mut open),
            ShInner::Wpkh(_) => true,
        },
        _ => false,
    };
    let policy = if open.is_empty() {
        Policy::Unsatisfiable
    } else {
        let ways = open.into_iter().map(Arc::new).collect();
        Policy::Thresh(Threshold::new(1, ways).expect("one of some"))
    };
    (policy, checked)
}

/// The warning for a card that nobody can spend, alone. Else the warnings for a
/// card that can be spent without a key, or that md cannot check for it; else one
/// for a policy that is no valid miniscript. None: every way to spend needs a
/// signature, and there is one. Also for a card that `md encode` does
/// not mint, whatever it is refused for: another program can have written it.
pub(crate) fn card_warnings(descriptor: &md_codec::encode::Descriptor, verb: Verb) -> Vec<String> {
    if nobody_can_spend(descriptor) {
        return vec![format!("warning: {NOBODY}.")];
    }
    let (policy, checked) = ways_to_spend(descriptor);
    let mut out = Vec::new();
    if !strip(&policy, false).normalized().is_unsatisfiable() {
        out.push(render_from(Some(&policy), verb));
    }
    if !checked {
        out.push(UNCHECKED.to_string());
    }
    if out.is_empty() && !md_codec::policy_shape::policy_type_checks(descriptor) {
        out.push(NOT_MINISCRIPT.to_string());
    }
    out
}

/// stderr of `md decode --json` and `md bytecode` (text and `--json`), bh-md-M5 and bh-md-I8:
/// the no-key warnings ([`card_warnings`]), then the class note. A card with keys and such a
/// warning gets it INSTEAD of the watch-only note (that would say "cannot spend" of a card that
/// anyone can spend, or that md could not check for it); a
/// keyless card keeps the template note; otherwise watch-only when the card carries keys.
pub(crate) fn emit_card_advisories(
    descriptor: &md_codec::encode::Descriptor,
    w: &mut impl std::io::Write,
) {
    advisories(descriptor, Verb::Decode, true, w);
}

/// A card with keys for some slots only. It is a designed thing (the other keys
/// travel on mk1 cards), but a forgotten `--key` makes the same card, and it
/// looks like the one that needs no key cards.
pub(crate) fn emit_partly_keyed_warning(
    descriptor: &md_codec::encode::Descriptor,
    verb: Verb,
    w: &mut impl std::io::Write,
) {
    let Some(keys) = descriptor.tlv.pubkeys.as_ref().filter(|k| !k.is_empty()) else {
        return;
    };
    let missing: Vec<u8> = (0..descriptor.n)
        .filter(|i| !keys.iter().any(|(k, _)| k == i))
        .collect();
    if missing.is_empty() {
        return;
    }
    let slots = crate::origin_notes::slots_text(&missing);
    let remedy = match verb {
        Verb::Encode => format!(
            "If you meant a card with every key, run the same command with {} as well.",
            missing
                .iter()
                .map(|i| format!("--key '@{i}=<xpub>'"))
                .collect::<Vec<_>>()
                .join(" ")
        ),
        Verb::Decode => "Keep the missing keys with it.".to_string(),
    };
    let _ = writeln!(
        w,
        "warning: this card holds no key for {slots}. Alone it gives no address and no \
         descriptor, and the wallet cannot be opened from it. {remedy}"
    );
}

/// `emit_card_advisories` with the no-key warning in `verb`'s wording (cc1205 md#1): `md descriptor
/// --template` and `md address --template` take a template plus `--key`, not a card, so they use
/// `md encode`'s wording.
pub(crate) fn emit_card_advisories_as(
    descriptor: &md_codec::encode::Descriptor,
    verb: Verb,
    w: &mut impl std::io::Write,
) {
    advisories(descriptor, verb, false, w);
}

/// `shown_card`: `decode`, `inspect` and `bytecode`, which show a card as it is.
fn advisories(
    descriptor: &md_codec::encode::Descriptor,
    verb: Verb,
    shown_card: bool,
    w: &mut impl std::io::Write,
) {
    use crate::output_advisory::{OutputClass, emit_output_class_advisory};
    emit_partly_keyed_warning(descriptor, verb, w);
    if shown_card {
        if let Some(line) = crate::origin_notes::carried_steps_line(descriptor) {
            let _ = writeln!(w, "{line}");
        }
    }
    let wallet = descriptor.is_wallet_policy();
    let warnings = card_warnings(descriptor, verb);
    for line in &warnings {
        let _ = writeln!(w, "{line}");
    }
    if wallet && !warnings.is_empty() {
        return;
    }
    let class = if wallet {
        OutputClass::WatchOnly
    } else {
        OutputClass::Template
    };
    emit_output_class_advisory(class, w);
}

/// cc1205 md#1 encode half: the class note after a mint, without the warning
/// (encode already printed its own): no watch-only note on a keyed card with a no-key path.
pub(crate) fn emit_mint_class_note(
    descriptor: &md_codec::encode::Descriptor,
    w: &mut impl std::io::Write,
) {
    use crate::output_advisory::{OutputClass, emit_output_class_advisory};
    emit_partly_keyed_warning(descriptor, Verb::Encode, w);
    let wallet = descriptor.is_wallet_policy();
    if wallet && !card_warnings(descriptor, Verb::Encode).is_empty() {
        return;
    }
    emit_output_class_advisory(
        if wallet {
            OutputClass::WatchOnly
        } else {
            OutputClass::Template
        },
        w,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    const KEY: &str = "tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M/<0;1>/*";

    fn want(verb: Verb) -> String {
        fallback(verb)
    }

    #[test]
    fn i8_u1_fallback_when_policy_cannot_be_lifted() {
        assert_eq!(
            render_from(None, Verb::Encode),
            "warning: --experimental relaxed the signature rule. rust-miniscript could not prove that every spend path here needs a signature, and md could not name a spend path without one. Check every spend path of this descriptor before funding it. Malleability, resource limits, repeated keys and timelock mixing were still checked."
        );
        assert_eq!(
            render_from(None, Verb::Decode),
            "warning: this card's policy fails the rule that every spend path needs a signature, and md could not name a spend path without one. Check every spend path before funding it. The card carries no record of how it was made; this is read from the policy itself."
        );
    }

    #[test]
    fn i8_u2_fallback_when_every_path_needs_a_key() {
        let p: Pol = Policy::Key(DescriptorPublicKey::from_str(KEY).unwrap());
        for v in [Verb::Encode, Verb::Decode] {
            assert_eq!(render_from(Some(&p), v), want(v));
        }
        assert_eq!(
            render_from(Some(&p), Verb::Decode),
            render_from(None, Verb::Decode)
        );
    }
}
