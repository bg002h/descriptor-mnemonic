//! Building a [`Descriptor`] from either input shape, in ONE place.
//!
//! Two commands now need it — `md address` and `md descriptor` — and they must
//! agree exactly. The `--path` override in particular is load-bearing: a
//! non-canonical wrapper refuses with "non-canonical wrapper requires explicit
//! origin for @N", so a command that forgot to apply it would refuse the very
//! shapes the flag exists for (taproot with a script tree, and the miniscript
//! wrappers generally). Two copies is how one of them ends up without it.

use crate::error::CliError;
use crate::parse::keys::{
    ParsedFingerprint, ParsedKey, ScriptCtx, parse_fingerprint, parse_key_with_origin,
};
use crate::parse::path::apply_path_override_per_slot;
use crate::parse::template::{ctx_for_template, lex_placeholders};
use bitcoin::bip32::{ChildNumber, DerivationPath};
use md_codec::encode::Descriptor;
use std::collections::{BTreeMap, BTreeSet};

/// The two ways a wallet policy reaches a command: as md1 phrases, or as a
/// template plus concrete keys.
pub struct DescriptorInput<'a> {
    pub phrases: &'a [String],
    pub template: Option<&'a str>,
    pub keys: &'a [String],
    pub fingerprints: &'a [String],
    /// Shared origin-path override, mirroring `md encode --path`.
    pub path: Option<&'a str>,
    pub network: bitcoin::Network,
    /// Names the calling subcommand, so a refusal reads in the operator's terms
    /// rather than in the shared helper's.
    pub cmd: &'static str,
    /// Mirrors `md encode --experimental` and `md verify --experimental`
    /// (F-547). Without it, a card authored with `--experimental` could be
    /// VERIFIED but never turned into a descriptor or an address -- the
    /// operator would hold a plate and have no way to learn where to send
    /// funds, which is worse than not authoring it. That is `md verify`'s own
    /// stated reasoning, and it applies unchanged to these two verbs.
    pub experimental: bool,
}

/// Brian's decision of 2026-11-26 (FOLLOWUPS `bh1125-r3-i1-address-for-unspendable-leaf`,
/// `bh1125-r4-i1-address-for-existing-unspendable-tr`): `md address` and `md descriptor` refuse
/// to render a wallet whose policy is not valid miniscript (md-codec `policy_type_checks`: an
/// untyped tree, a non-B script root or tap leaf, a tap leaf that can never be satisfied, a
/// timelock or script limit broken) or that nobody can ever spend, unless `--allow-invalid-miniscript` is given, and then
/// warn loudly. Such a wallet can be unspendable, or spendable with no signature, and md gives it
/// no summary. Runs on every input (card, seating, template); a template that passed the minting
/// parse is valid miniscript, so in practice it fires on cards. Reading verbs never call it.
pub fn gate_invalid_miniscript(
    descriptor: &Descriptor,
    allow: bool,
    cmd: &str,
    network: bitcoin::Network,
) -> Result<(), CliError> {
    // A keyless card has nothing to render: the caller's own refusal names that.
    if !descriptor.is_wallet_policy() {
        return Ok(());
    }
    let valid = md_codec::policy_shape::policy_type_checks(descriptor);
    let nobody = crate::keyless_advisory::nobody_can_spend(descriptor);
    if valid && !nobody {
        return Ok(());
    }
    if !allow {
        // Advise the flag only where it works: most untyped trees have no descriptor form at all.
        let advice = match md_codec::to_miniscript_descriptor_with_network(descriptor, 0, network) {
            Ok(_) => "To render it anyway, pass --allow-invalid-miniscript.",
            Err(_) => "No flag renders it: md cannot build a descriptor from this script.",
        };
        if nobody {
            return Err(CliError::Refused(format!(
                "{}, so `md {cmd}` will not render it. The card still decodes (`md decode`, \
                 `md inspect`). {advice}",
                crate::keyless_advisory::NOBODY
            )));
        }
        return Err(CliError::Refused(format!(
            "unsupported: this card's policy is not valid miniscript (it fails a miniscript type, timelock or \
             script-limit rule, or has a taproot leaf that can never be satisfied), so `md {cmd}` \
             will not render it: funds sent to it may be unspendable, or spendable without a \
             signature. The card still decodes (`md decode`, `md inspect`). {advice}"
        )));
    }
    // The caller prints the warning that nobody can spend, beside the address.
    if valid {
        return Ok(());
    }
    eprintln!(
        "WARNING: --allow-invalid-miniscript: this policy is NOT valid miniscript. Funds sent to \
         this wallet may be UNSPENDABLE, or spendable WITHOUT A SIGNATURE by anyone. md shows no \
         spend-path summary for it. Do not fund it unless you have checked the script yourself."
    );
    Ok(())
}

/// `/84'/1'/0'`.
fn steps_text(steps: &[ChildNumber]) -> String {
    steps
        .iter()
        .fold(String::new(), |acc, c| acc + "/" + &c.to_string())
}

/// The steps of `steps` below `key`, when the key's own depth proves that it
/// does not stand at that path and every step below it is one an xpub derives.
/// A hardened step below the key is [`refuse_key_origin_contradiction`]'s: no
/// xpub derives it.
///
/// [`refuse_key_origin_contradiction`]: crate::cmd::encode::refuse_key_origin_contradiction
fn steps_below_the_key<'a>(steps: &'a [ChildNumber], key: &ParsedKey) -> Option<&'a [ChildNumber]> {
    let below = steps.get(usize::from(key.depth)..)?;
    (key.depth > 0 && !below.is_empty() && !below.iter().any(ChildNumber::is_hardened))
        .then_some(below)
}

fn deeper_text(steps: &[ChildNumber], below: &[ChildNumber], key: &ParsedKey) -> String {
    let below = steps_text(below);
    format!(
        "@{}'s path runs DEEPER than the key given for it: `{}` is {} steps, but the key's \
         header says it stands {} steps below its master. md derives nothing through `{below}`: \
         it takes the whole path before the `/*` or `<...>` as the place the key comes from. The \
         result would NOT be the wallet that a descriptor with `{below}` after this key \
         describes, so md makes none.",
        key.i,
        steps_text(steps),
        steps.len(),
        key.depth,
    )
}

/// `wpkh(@0/84'/0'/0'/0/*)` with the account key: Bitcoin Core and Sparrow read
/// the `/0` as a derivation step, md reads it as part of the key's origin and
/// derives nothing through it, so a card, an address or a descriptor made from
/// it would be of another wallet. Refused by every verb that takes a template
/// and keys. The key's own depth proves it: a key of depth 3 does not stand at
/// 4 steps.
///
/// The TYPED path is judged, whatever `--path` puts in its place: `--path`
/// would drop the step without deriving it.
pub(crate) fn refuse_typed_steps_below_a_key(
    template: &str,
    keys: &[ParsedKey],
) -> Result<(), CliError> {
    for occ in &lex_placeholders(template)? {
        let (Some(path), Some(key)) =
            (occ.origin_path.as_ref(), keys.iter().find(|k| k.i == occ.i))
        else {
            continue;
        };
        let steps: &[ChildNumber] = path.as_ref();
        let Some(below) = steps_below_the_key(steps, key) else {
            continue;
        };
        let above = &steps[..usize::from(key.depth)];
        let mut why = deeper_text(steps, below, key);
        // A way out is offered only where the rest of the path can be the key's.
        if above.last().map(|c| u32::from(*c)) != Some(key.child_number) {
            why += " Write the path at which your wallet shows this key.";
            return Err(CliError::BadXpub { i: key.i, why });
        }
        let below = steps_text(below);
        let mut ways = Vec::new();
        // Only `/0/*` and `/1/*` are what `/<0;1>/*` stands for.
        if occ.multipath_alts.is_empty() && (below == "/0" || below == "/1") {
            ways.push(format!(
                " If `{below}` is meant as a derivation step, write `@{}{}/<0;1>/*` instead \
                 (receive 0, change 1).",
                key.i,
                steps_text(above)
            ));
        }
        // `parse_key` takes no key below depth 4.
        if steps.len() <= 4 {
            ways.push(format!(
                " If the key is meant to stand at `m{}`, give that key.",
                steps_text(steps)
            ));
        }
        if ways.is_empty() {
            ways.push(
                " md cannot write a wallet with such a step after the key: keep its descriptor, \
                 and open it in the program that made it."
                    .into(),
            );
        }
        why += &ways.concat();
        return Err(CliError::BadXpub { i: key.i, why });
    }
    Ok(())
}

/// The steps of a path on a card.
fn child_numbers(path: &md_codec::origin_path::OriginPath) -> Vec<ChildNumber> {
    let step = |c: &md_codec::origin_path::PathComponent| {
        if c.hardened {
            ChildNumber::Hardened { index: c.value }
        } else {
            ChildNumber::Normal { index: c.value }
        }
    };
    path.components.iter().map(step).collect()
}

/// `encode` and `verify` with `--path`: it replaces a typed path. A typed path
/// that ends in a plain step and is not the key's (its header says so) holds
/// steps to derive below the key, `wpkh(@0/0/*)`; `--path` would drop them, and
/// the wallet would be another one. `descriptor` has the new paths. A typed path
/// that differs from the new one only in its marks holds no such step.
pub(crate) fn refuse_steps_that_path_drops(
    template: &str,
    descriptor: &Descriptor,
    keys: &[ParsedKey],
) -> Result<(), CliError> {
    for occ in &lex_placeholders(template)? {
        let (Some(path), Some(key)) =
            (occ.origin_path.as_ref(), keys.iter().find(|k| k.i == occ.i))
        else {
            continue;
        };
        let steps: &[ChildNumber] = path.as_ref();
        let Some(last @ ChildNumber::Normal { .. }) = steps.last() else {
            continue;
        };
        if steps.len() == usize::from(key.depth) && u32::from(*last) == key.child_number {
            continue;
        }
        let new = md_codec::validate::recorded_origin(descriptor, key.i)
            .map(child_numbers)
            .unwrap_or_default();
        let number = |c: &ChildNumber| u32::from(*c) & !(1 << 31);
        if steps.iter().map(number).eq(new.iter().map(number)) {
            continue;
        }
        let dropped = steps_text(steps);
        let way = if occ.multipath_alts.is_empty() && (dropped == "/0" || dropped == "/1") {
            format!(
                "If `{dropped}` is meant as a derivation step, write `@{}/<0;1>/*` instead \
                 (receive 0, change 1).",
                key.i
            )
        } else {
            "If the wallet derives through it, md cannot write a wallet with such a step after \
             the key: keep its descriptor, and open it in the program that made it."
                .into()
        };
        return Err(CliError::BadXpub {
            i: key.i,
            why: format!(
                "--path would drop `{dropped}`, which the template has after @{}. The key's own \
                 header says that it does not stand at `m{dropped}`, and md derives nothing \
                 through it: the card would be of another wallet. {way}",
                key.i
            ),
        });
    }
    Ok(())
}

/// The same proof on the path that a slot is about to get, which can also come
/// from `--path` or from the bracket of `--key`. A slot whose typed path is at
/// fault was refused above, with its own way out.
pub(crate) fn refuse_path_below_a_key(
    descriptor: &Descriptor,
    keys: &[ParsedKey],
) -> Result<(), CliError> {
    for key in keys {
        let Some(path) = md_codec::validate::recorded_origin(descriptor, key.i) else {
            continue;
        };
        let steps = child_numbers(path);
        if let Some(below) = steps_below_the_key(&steps, key) {
            let mut why = deeper_text(&steps, below, key);
            why += &format!(
                " Give the path at which this key stands, which has {} steps",
                key.depth
            );
            why += &if steps.len() <= 4 {
                format!(
                    ", or give the key that stands at `m{}`.",
                    steps_text(&steps)
                )
            } else {
                ".".into()
            };
            return Err(CliError::BadXpub { i: key.i, why });
        }
    }
    Ok(())
}

pub fn build_descriptor(args: &DescriptorInput<'_>) -> Result<Descriptor, CliError> {
    build_with_origins(args).map(|(descriptor, _)| descriptor)
}

/// Return the same implicit origins we name on stderr, for descriptor JSON.
pub(super) fn build_with_origins(
    args: &DescriptorInput<'_>,
) -> Result<(Descriptor, Vec<u8>), CliError> {
    // Defense in depth — clap's ArgGroup::required(true) is the primary guard;
    // this catches the case where it ever fails (clap regression, a custom
    // invocation bypassing the parser) and routes to a clean exit-64 Usage
    // instead of a confusing codec error from reassemble(&[]).
    if args.phrases.is_empty() && args.template.is_none() {
        return Err(CliError::Usage(format!(
            "{} requires either positional <STRING>... or --template <T> --key @i=<XPUB>; \
             clap should have caught this — please report a bug",
            args.cmd
        )));
    }
    if let Some(template) = args.template {
        if args.keys.is_empty() {
            return Err(CliError::Usage(
                "--key @i=<XPUB> required when --template is supplied".into(),
            ));
        }
        let ctx = ctx_for_template(template);
        let (parsed_keys, parsed_fps, inline_declared, bracket_sourced) =
            resolve_keys_fingerprints_and_precedence(
                template,
                args.keys,
                args.fingerprints,
                args.path,
                ctx,
                args.network,
            )?;
        let mut descriptor = crate::parse::template::parse_template_ext(
            template,
            &parsed_keys,
            &parsed_fps,
            args.experimental,
            crate::parse::reuse::Disposition::Refuse,
        )?;
        refuse_typed_steps_below_a_key(template, &parsed_keys)?;
        apply_path_override_per_slot(
            &mut descriptor,
            args.path,
            template,
            args.network,
            &inline_declared,
            &bracket_sourced,
        )?;
        refuse_key_reuse_across_slots(&descriptor, args.cmd)?;
        // `md descriptor` prints `[fp/path]` for a key with a fingerprint. With no
        // path that reads as "this key is the master key" (BIP-380), so the
        // standard path is filled in as `md encode` does, and a key whose own
        // header contradicts it is refused. An address does not depend on it.
        let filled = if args.cmd == "descriptor" && args.path.is_none() && !parsed_fps.is_empty() {
            crate::cmd::encode::fill_canonical_origins(&mut descriptor, args.network)
        } else {
            Vec::new()
        };
        let has_fp = |i: u8| parsed_fps.iter().any(|f| f.i == i);
        // The fill shows only beside a fingerprint, so only those are judged.
        let judged: Vec<ParsedKey> = parsed_keys
            .iter()
            .filter(|k| !filled.contains(&k.i) || has_fp(k.i))
            .cloned()
            .collect();
        if let Err(error) =
            crate::cmd::encode::refuse_key_origin_contradiction(&descriptor, &judged, &filled)
        {
            if let Some(path) = args.path {
                let parsed = crate::parse::path::parse_path(path, template, args.network)?;
                crate::parse::path::refuse_lost_marks(&parsed)?;
            }
            return Err(error);
        }
        // `--path m` puts the key at the master itself. The descriptor would
        // print it anew as a key of depth 0, which no wallet exported.
        if args.path.is_some() {
            let at_master = |k: &&ParsedKey| {
                k.depth > 0 && md_codec::validate::recorded_origin(&descriptor, k.i).is_none()
            };
            if let Some(k) = parsed_keys.iter().find(at_master) {
                return Err(CliError::BadXpub {
                    i: k.i,
                    why: format!(
                        "--path m says that this key is the master key itself, but its header \
                         says it stands {} steps below it. Leave --path out, or give the path \
                         at which your wallet shows this key.",
                        k.depth
                    ),
                });
            }
        }
        if args.cmd == "descriptor" {
            // `--key` admits account-level xpubs only, so a key here is never
            // the master key: with a fingerprint it needs a path.
            for k in parsed_keys.iter().filter(|k| k.depth > 0 && has_fp(k.i)) {
                if md_codec::validate::recorded_origin(&descriptor, k.i).is_none() {
                    return Err(CliError::BadXpub {
                        i: k.i,
                        why: format!(
                            "a fingerprint and no path would name this key as the master key \
                             itself, but its header says it is {} steps below it. Give its path: \
                             --key '@{}=[<8 hex>/<path>]<xpub>'.",
                            k.depth, k.i
                        ),
                    });
                }
            }
            let shown: Vec<u8> = filled.into_iter().filter(|&i| has_fp(i)).collect();
            if let Some(line) = crate::origin_notes::filled_in_descriptor_line(&descriptor, &shown)
            {
                eprintln!("{line}");
            }
            return Ok((descriptor, shown));
        }
        return Ok((descriptor, Vec::new()));
    }
    // Phrase path. mstring display-grouping (SPEC §3.2): strip separators so a
    // grouped or unbroken card both re-ingest.
    let phrases = crate::cmd::strip_md1_inputs(args.phrases);
    let descriptor = crate::cmd::card::read(&phrases, md_codec::decode::DecodeOpts::default())?;
    // N1 on the CARD input (plan P3 step 1). `descriptor` and `address` are
    // on the REFUSE surface for BOTH of their inputs -- the template branch
    // above inherits it from `parse_template`, and until P3 this branch had
    // nothing at all: a card carrying a shape `md encode` now refuses still
    // composed a wallet at exit 0.
    //
    // It runs on the DECODED TEMPLATE, here, and NOT inside
    // `encode_payload`'s validator set -- the spec's placement constraint.
    // `md inspect` and `md verify` re-enter `encode_payload` on a decoded
    // card, so a check there would make the already-engraved plates in
    // `tests/fixtures/n1/` uninspectable and unverifiable, which is exactly
    // what Acceptance 5 forbids.
    crate::parse::reuse::check_descriptor(&descriptor, crate::parse::reuse::Disposition::Refuse)?;
    refuse_key_reuse_across_slots(&descriptor, args.cmd)?;
    Ok((descriptor, Vec::new()))
}

/// SPEC P1's per-datum precedence (`design/SPEC_wallet_form_converter.md`
/// "The three pieces"), WIDENED by N3 (`design/SPEC_mdcli_mini.md` "N3 —
/// the `--key` bracket path becomes a last-resort source"), resolved BEFORE
/// `parse_template` runs. Accepts the origin-notated `--key
/// '@i=[fp/path]xpub'` form (C0's `parse_key_with_origin`) alongside the
/// bare `@i=XPUB` form it already accepted (both go through the same parser
/// — a bare value just carries no bracket).
///
/// "the sources never overlap on the same datum, so precedence is
/// per-DATUM, not per-source":
///
/// - PATHS come from the inline template origin where present, else the
///   shared `--path`, else — as of N3 — an origin-notated `--key`'s bracket
///   path, applied afterward, per slot, by `apply_path_override_per_slot`;
///   a slot none of the three speaks for still hits today's
///   non-canonical-wrapper refusal. Precedence is inline > `--path` >
///   bracket: wherever inline or `--path` already wins the slot, the
///   bracket remains a CROSS-CHECK only (V-PATHAGREE/V-PATHEFF — agreement
///   is not an override, and disagreement refuses naming the slot and both
///   paths); it becomes a SOURCE only for a slot neither of the first two
///   supplies.
/// - FINGERPRINTS come from `--fingerprint @i=` or an origin-notated
///   `--key`'s bracket fingerprint; when BOTH name slot i they must AGREE
///   (V-FPAGREE) or refuse — never a silent override in either direction.
///
/// Returns `(parsed_keys, parsed_fingerprints, inline_declared,
/// bracket_sourced)` — the last two are the per-slot sets
/// `apply_path_override_per_slot` needs: `inline_declared` names the slots
/// `--path` may still fill in, `bracket_sourced` names the slots N3's
/// last-resort bracket path may fill in (by construction, disjoint from
/// `inline_declared` — see that function's doc comment).
type ResolvedKeysAndFingerprints = (
    Vec<ParsedKey>,
    Vec<ParsedFingerprint>,
    BTreeSet<u8>,
    BTreeMap<u8, DerivationPath>,
);

fn resolve_keys_fingerprints_and_precedence(
    template: &str,
    keys: &[String],
    fingerprints: &[String],
    path: Option<&str>,
    ctx: ScriptCtx,
    network: bitcoin::Network,
) -> Result<ResolvedKeysAndFingerprints, CliError> {
    let origin_keys = keys
        .iter()
        .map(|k| parse_key_with_origin(k, ctx, network))
        .collect::<Result<Vec<_>, _>>()?;
    let explicit_fps: Vec<ParsedFingerprint> = fingerprints
        .iter()
        .map(|s| parse_fingerprint(s))
        .collect::<Result<Vec<_>, _>>()?;
    // R1 (FIX bh1119 md-slot-bindings): one --key and one --fingerprint per slot, refused before
    // anything below reads them.
    let key_values: Vec<crate::parse::keys::SlotKeyValue> = origin_keys
        .iter()
        .map(|ok| (ok.i, ok.fingerprint, ok.path.clone(), ok.key.payload))
        .collect();
    crate::parse::keys::refuse_repeated_slot_bindings(&key_values, &explicit_fps)?;

    // Inline per-slot template origins, read BEFORE parse_template folds them
    // into path_decl's Shared/Divergent representation — which cannot answer
    // "did slot i declare one at all" once folded (see
    // apply_path_override_per_slot's doc comment for why).
    let occs = lex_placeholders(template)?;
    let mut inline_paths: BTreeMap<u8, DerivationPath> = BTreeMap::new();
    for occ in &occs {
        if let Some(p) = &occ.origin_path {
            inline_paths.entry(occ.i).or_insert_with(|| p.clone());
        }
    }
    let inline_declared: BTreeSet<u8> = inline_paths.keys().copied().collect();

    // V-PATHAGREE / V-PATHEFF: an origin-notated --key path is checked
    // against the path source that WINS for its slot.
    //
    // A key bracket with no path (a bare @i=XPUB, or [fp]xpub with no path
    // steps) has nothing to agree or disagree about: parse_key_with_origin
    // represents "no path given" as an empty DerivationPath. There is no
    // template or bracket syntax for an explicitly-empty-but-present path
    // (C0's parser refuses a bare trailing slash as BadOrigin before it ever
    // reaches here), so this is not a real ambiguity.
    //
    // WHICH SOURCE WINS is exactly what apply_path_override_per_slot decides:
    // the inline template origin for the slots that declared one, the shared
    // --path for the rest, and -- as of N3 -- the bracket path itself for a
    // slot neither of those speaks for. REVIEW-converter-whole-diff-r1 I1:
    // the check used to compare against the INLINE path only, so the two
    // cases below were unguarded --
    //
    //   * bracket vs --path. `--path` fills every slot not in
    //     `inline_declared`, and a bracket path never enters that set, so
    //     --path silently OVERRODE it. Measured: slot @1 declared
    //     [73c5da0a/48'/0'/0'/2'] for a key the operator had said was at
    //     48'/0'/1'/2'. A silent override on the path datum is precisely what
    //     P1 forbids on the fingerprint datum. STILL A REFUSAL under N3 --
    //     precedence is inline > --path > bracket, so wherever --path speaks
    //     for a slot the bracket is a cross-check only; disagreement still
    //     refuses (the regression row N3 adds alongside its new composing
    //     one).
    //   * bracket with NO winning source. Nothing filled the slot, so md
    //     composed it with no origin path at all -- and a slot carrying a
    //     fingerprint renders as `[fp]`, which BIP-380 reads as "this key IS
    //     master fp". Measured on the md decode -> md descriptor journey: three
    //     `[73c5da0a]` origins on depth-0 xpubs, exit 0, no warning. NO LONGER
    //     A REFUSAL under N3 (ruled 2026-08-31,
    //     design/FOLLOWUPS.md `descriptor-key-bracket-path-as-a-last-resort-source`):
    //     with nothing else supplying a path for this slot, the bracket path
    //     itself becomes the source -- recorded into `bracket_sourced` below
    //     rather than refused, so the slot renders its full origin instead of
    //     truncating to `[fp]` or refusing outright. A slot with NO bracket
    //     path either (a bare @i=XPUB, `ok.path.as_ref().is_empty()` above)
    //     is untouched by this arm and still falls through to the same
    //     non-canonical-wrapper refusal it always has -- N3 adds a SOURCE, it
    //     does not manufacture one.
    let shared_path = match path {
        Some(arg) => Some(crate::parse::path::parse_path(arg, template, network)?),
        None => None,
    };
    let mut bracket_sourced: BTreeMap<u8, DerivationPath> = BTreeMap::new();
    for ok in &origin_keys {
        if ok.path.as_ref().is_empty() {
            continue;
        }
        if let Some(inline) = inline_paths.get(&ok.i) {
            if &ok.path != inline {
                return Err(CliError::Input(format!(
                    "@{}: origin-notated --key path `{}` disagrees with the \
                     template's inline origin path `{}` for this slot (agreement \
                     is required; the --key path never overrides the template)",
                    ok.i, ok.path, inline
                )));
            }
            continue;
        }
        match &shared_path {
            // Agreement is not an override, exactly as for the inline pair.
            Some(shared) if &ok.path == shared => {}
            Some(shared) => {
                return Err(CliError::Input(format!(
                    "@{i}: origin-notated --key path `{bracket}` disagrees with \
                     --path `{shared}`. The template declares no inline origin for \
                     @{i}, so --path is the source that WINS for this slot and the \
                     descriptor would carry `{shared}`; the --key bracket path is \
                     never itself a source when --path speaks for the slot. \
                     Agreement is required — neither side silently overrides the \
                     other.",
                    i = ok.i,
                    bracket = ok.path,
                )));
            }
            None => {
                // N3: neither an inline template origin nor --path supplies
                // a path for @i, so the bracket becomes the last-resort
                // SOURCE. The slot-binding check at the top of this function
                // has already refused two --key values for one slot, so at
                // most one bracket reaches this arm per slot and
                // `or_insert_with` is never a choice.
                bracket_sourced
                    .entry(ok.i)
                    .or_insert_with(|| ok.path.clone());
            }
        }
    }

    // V-FPAGREE: merge --fingerprint and origin-notated --key fingerprints,
    // agreeing or refusing per slot — never a silent override.
    let mut fp_map: BTreeMap<u8, [u8; 4]> = BTreeMap::new();
    for f in &explicit_fps {
        fp_map.insert(f.i, f.fp);
    }
    for ok in &origin_keys {
        let Some(fp) = ok.fingerprint else {
            continue;
        };
        match fp_map.get(&ok.i) {
            Some(existing) if *existing != fp => {
                return Err(CliError::Input(format!(
                    "@{}: --fingerprint {} disagrees with the origin-notated --key \
                     fingerprint {} for this slot (agreement is required; neither \
                     side silently overrides the other)",
                    ok.i,
                    fp_hex(*existing),
                    fp_hex(fp)
                )));
            }
            Some(_) => {} // agree — no-op, never an override
            None => {
                fp_map.insert(ok.i, fp);
            }
        }
    }
    let parsed_fps: Vec<ParsedFingerprint> = fp_map
        .into_iter()
        .map(|(i, fp)| ParsedFingerprint { i, fp })
        .collect();
    let parsed_keys: Vec<ParsedKey> = origin_keys.into_iter().map(|ok| ok.key).collect();

    Ok((parsed_keys, parsed_fps, inline_declared, bracket_sourced))
}

/// **BIP 388's pairwise-distinctness rule on the T row** (REVIEW-converter-whole-diff-r1 C1).
///
/// SPEC A3 promises the converter "refuses BOTH forbidden shapes in BOTH
/// directions", and names shape (1) — one xpub filling two slots — as "the
/// reachable case where the engine's refusal binds". The S row delivered it
/// (`seat::satisfy::check_no_repeated_xpub`) and the D row delivered it
/// (`decompose::check_no_repeated_key`). This route did not: `md descriptor`
/// and `md address` build a `Descriptor` and RENDER it without ever encoding,
/// so `md_codec::validate::validate_no_duplicate_key_slots` — whose only call
/// site is `encode.rs:120` — never ran. Measured 2026-08-30 at `9d0c30dc`:
/// `--key @0=X --key @1=X --key @2=Y` emitted a checksummed `sortedmulti(2,X,X,Y)`
/// at exit 0, a 2-of-3 that X alone can spend, and `md decompose` then refused
/// the exact string `md descriptor` had just printed.
///
/// **THE DETECTION IS THE ENGINE'S OWN CALL, NOT A SECOND COPY**, so it cannot
/// drift from what `md encode` decides: two slots that give one public key at
/// one address, whatever their steps and depths (`md_codec::same_key`).
///
/// One xpub at `<0;1>` and at `<2;3>` is two keys and passes here. The BIP 388
/// rule about that spelling is R-N1d's ([`crate::parse::reuse`]), which is asked
/// first and has its own message.
///
/// **THE WORDING IS THIS SIDE'S OWN.** `md_codec::Error::DuplicateKeySlots`
/// is worded for the wire layer and cites no BIP; SPEC A3's diagnostic rule
/// for the converter is "cite BIP 388, say unsupported, never invalid", which
/// is what the S and D rows say. The citation itself comes from
/// [`crate::bip388`], shared byte-for-byte with the S row.
///
/// Two slots that hold one xpub at one use site keep the message that cites BIP
/// 388. Any other pair breaks no rule of BIP 388, and gets a message without it.
pub(crate) fn refuse_key_reuse_across_slots(d: &Descriptor, cmd: &str) -> Result<(), CliError> {
    match md_codec::validate::validate_no_duplicate_key_slots(d) {
        Ok(()) => Ok(()),
        Err(md_codec::Error::DuplicateKeySlots { a, b, n }) if slots_are_equal(d, a, b) => {
            Err(CliError::KeyReuse(format!(
                "@{a} and @{b} were given the SAME extended public key at the same use-site, so \
                 `md {cmd}` would emit a policy that names {n} cosigners and that ONE of them can \
                 satisfy alone — forbidden by BIP 388 (\"{rule}\"; {note}). UNSUPPORTED here, not \
                 a malformed input: supply one distinct key per slot. `md encode` and \
                 `md decompose` already refuse this wallet, so a card minted from it could never \
                 be read back.",
                rule = crate::bip388::PAIRWISE_DISTINCT_RULE,
                note = crate::bip388::REUSE_SECURITY_NOTE,
            )))
        }
        Err(md_codec::Error::DuplicateKeySlots { a, b, n }) => Err(CliError::KeyReuse(format!(
            "@{a} and @{b} give the SAME public key at the same address, so `md {cmd}` would \
             emit a policy that names {n} cosigners while one of them holds two of the seats. \
             UNSUPPORTED here, not a malformed input: supply one key per slot, none of them made \
             from the key of another slot. `md encode` and `md decompose` refuse this wallet too."
        ))),
        // The validator returns only that one variant.
        Err(e) => Err(CliError::from(e)),
    }
}

/// Whether two slots hold one xpub at one use site.
fn slots_are_equal(d: &Descriptor, a: u8, b: u8) -> bool {
    let key = |slot| d.tlv.pubkeys.iter().flatten().find(|(i, _)| *i == slot);
    let path = |slot| {
        let mut own = d.tlv.use_site_path_overrides.iter().flatten();
        own.find(|(i, _)| *i == slot)
            .map_or(&d.use_site_path, |(_, path)| path)
    };
    key(a).map(|(_, k)| k.key) == key(b).map(|(_, k)| k.key) && path(a) == path(b)
}

fn fp_hex(fp: [u8; 4]) -> String {
    crate::format::text::hex(&fp)
}

/// R9 (`design/SPEC_mdcli_mini.md` "R9 — `--from-mk1` arity"; FOLLOWUPS
/// `from-mk1-arity-spills-card-strings-into-the-md1-positional`).
///
/// `--from-mk1` widened to `num_args = 1..` (main.rs) so the natural
/// multi-value paste works, but a `Vec<String>` FLAG with unbounded arity
/// sitting next to a `Vec<String>` POSITIONAL with unbounded arity
/// (`phrases`) means clap's greedy multi-value consumption of the flag can
/// swallow a TRAILING md1 policy string that was meant for the positional --
/// leaving `phrases` empty. Reaching that state required widening
/// `descriptor_input`/`address_input`'s `ArgGroup` to admit `from_mk1` on
/// its own (main.rs), which closes one gap (the swallow no longer trips
/// clap's own missing-required-argument error) and opens another: clap no
/// longer refuses `--from-mk1 <keys...>` with NO policy phrase and no
/// `--template` at all, which used to be exactly what the group's
/// `required(true)` caught. Both gaps are CLI-input-resolution, not wire or
/// seating-engine concerns, so they are checked here, in code, BEFORE
/// either branch of `cmd::descriptor::run`/`cmd::address::run` decides what
/// to build:
///
/// 1. an mk1-prefixed string on the POSITIONAL is never right -- `phrases`
///    is md1 policy material only -- so it refuses BY NAME regardless of
///    how it got there (typed directly, or spilled from a swallow);
/// 2. an md1-prefixed string among `--from-mk1`'s VALUES is the swallow's
///    own signature (the trailing policy string a natural paste meant for
///    the positional), and refuses BY NAME pointing back at the positional;
/// 3. `--from-mk1` with values but no md1 policy phrase on the positional
///    and no `--template` is the group-relaxation's own gap: nothing failed
///    to parse, but nothing would compose either, and falling through would
///    have reached `seat::run`'s `reassemble(&[])` -- a bare "chunk set is
///    empty" codec error that names neither `--from-mk1` nor the missing
///    policy card, exactly the unnamed-diagnostic class this phase exists
///    to close.
///
/// Checked 1 then 2 then 3 deliberately: in the swallow scenario BOTH (2)'s
/// and (3)'s preconditions hold at once (`from_mk1` non-empty, `phrases`
/// empty), and (2) is the more specific, more actionable diagnosis, so it
/// must run first.
///
/// Runs on `phrases`/`from_mk1` with display separators stripped only --
/// before `strip_md1_inputs`' dedupe or `seat::run`'s own pipeline -- so a
/// grouped/copy-pasted card is recognised by prefix the same way the read
/// verbs already do.
///
/// `file_given` is true when `--from-mk1-file` is set and its lines are not
/// yet in `from_mk1`: `main` runs this check before reading that file (R2:
/// a usage error is 64 before any input is read), then the verb runs it
/// again on the merged list with `file_given` false.
pub fn check_from_mk1_arity(
    phrases: &[String],
    from_mk1: &[String],
    file_given: bool,
    template: Option<&str>,
    cmd: &'static str,
) -> Result<(), CliError> {
    if let Some(bad) = phrases
        .iter()
        .map(|s| md_codec::encode::strip_display_separators(s))
        .find(|s| s.starts_with("mk1"))
    {
        return Err(CliError::Seat(format!(
            "`{bad}` is an mk1 key-card string, not an md1 policy card, and does not belong \
             on {cmd}'s positional (that positional is for md1 policy phrases only). Pass key \
             cards via --from-mk1 <STRING> (repeatable) or --from-mk1-file <FILE>."
        )));
    }
    if let Some(bad) = from_mk1
        .iter()
        .map(|s| md_codec::encode::strip_display_separators(s))
        .find(|s| s.starts_with("md1"))
    {
        return Err(CliError::Seat(format!(
            "`{bad}` is an md1 policy-card string, not an mk1 key card, and does not belong \
             among --from-mk1's values. A single --from-mk1 can take several values now; if \
             this string trailed a run of key cards on one command line, put it back on \
             {cmd}'s positional instead, where the policy phrase belongs."
        )));
    }
    if phrases.is_empty() && template.is_none() && (file_given || !from_mk1.is_empty()) {
        return Err(CliError::Usage(format!(
            "{cmd} --from-mk1 supplies key cards, not the policy: no md1 policy phrase is on \
             the positional and no --template was given. Supply the keyless md1 policy \
             card(s) these keys seat into."
        )));
    }
    Ok(())
}
