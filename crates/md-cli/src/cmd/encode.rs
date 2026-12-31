use crate::error::CliError;
use crate::format::text;
use crate::parse::keys::{ParsedKey, parse_fingerprint, parse_key};
use crate::parse::path::apply_path_override;
use crate::parse::template::{ctx_for_template, parse_template_ext};

use bitcoin::bip32::ChildNumber;
use md_codec::chunk::{derive_chunk_set_id, split};
use md_codec::encode::{Descriptor, encode_md1_string, render_grouped};
use md_codec::identity::{compute_md1_encoding_id, compute_wallet_policy_id};
use md_codec::tag::Tag;
use md_codec::tree::{Body, Node};

pub struct EncodeArgs<'a> {
    pub template: &'a str,
    /// P3 §6b — write the artifact to this file (created 0600) instead of
    /// stdout. Affects the ARTIFACT only: the chunk-set-id and every advisory
    /// still go to stderr.
    pub out_file: Option<&'a std::path::Path>,
    pub keys: &'a [String],
    pub fingerprints: &'a [String],
    /// Override the inferred shared origin path. Accepts named (`bip44|48|49|84|86`),
    /// hex (`0xNN`), or literal (`m/...`) forms. When `Some`, replaces
    /// `descriptor.path_decl.paths` with `PathDeclPaths::Shared(parsed)`,
    /// preserving the placeholder count `n`.
    pub path: Option<&'a str>,
    pub network: bitcoin::Network,
    pub network_str: &'static str,
    pub force_chunked: bool,
    /// mstring display-grouping (SPEC §3): insert `separator` every `group_size`
    /// chars in the text emit (0 = unbroken). Display only — `--json` stays unbroken.
    pub group_size: usize,
    pub separator: char,
    pub force_long_code: bool,
    pub policy_id_fingerprint: bool,
    pub json: bool,
    /// Relax rust-miniscript's SIGNATURE sanity rule, admitting a spend path
    /// that requires no key (e.g. a hashlock + timelock recovery tier).
    ///
    /// Only `top_unsafe` is relaxed; malleability, resource limits, repeated
    /// keys and timelock mixing still apply. See `parse_template_ext`.
    pub experimental: bool,
    pub accept_coin_type_mismatch: bool,
}

/// The calls `md encode` makes, in its order, to turn a template plus its
/// `--key` / `--fingerprint` arguments into the descriptor it mints: script
/// context, `parse_key` per key, `parse_fingerprint` per fingerprint, then
/// `parse_template_ext` with the REFUSE disposition (N1).
///
/// Shared with `md decompose --emit commands`' route proofs
/// (`decompose::prove`), so the proof runs the very calls `md encode` runs and
/// cannot drift from them.
pub(crate) fn descriptor_for_mint(
    template: &str,
    keys: &[String],
    fingerprints: &[String],
    experimental: bool,
    network: bitcoin::Network,
) -> Result<
    (
        Descriptor,
        Vec<ParsedKey>,
        Vec<crate::parse::keys::ParsedFingerprint>,
    ),
    CliError,
> {
    let ctx = ctx_for_template(template);
    let parsed_keys = keys
        .iter()
        .map(|k| parse_key(k, ctx, network))
        .collect::<Result<Vec<_>, _>>()?;
    let parsed_fps = fingerprints
        .iter()
        .map(|s| parse_fingerprint(s))
        .collect::<Result<Vec<_>, _>>()?;
    crate::parse::keys::refuse_repeated_bare_slot_bindings(&parsed_keys, &parsed_fps)?;
    // N1's REFUSE disposition: `encode` MINTS, so a shape the taxonomy names
    // must never reach a plate (SPEC_mdcli_mini.md N1 "Verb dispositions").
    let descriptor = parse_template_ext(
        template,
        &parsed_keys,
        &parsed_fps,
        experimental,
        crate::parse::reuse::Disposition::Refuse,
    )?;
    crate::cmd::build::refuse_typed_steps_below_a_key(template, &parsed_keys)?;
    Ok((descriptor, parsed_keys, parsed_fps))
}

/// `--force-long-code` names a mode md no longer has: a usage error (64).
/// `main` checks it before `--in` is read (R2).
pub fn refuse_force_long_code(force_long_code: bool) -> Result<(), CliError> {
    if force_long_code {
        return Err(CliError::Usage(
            "the long BCH code was removed in v0.12.0; md1 is regular-code-only (payloads >400 bits are chunked)".into(),
        ));
    }
    Ok(())
}

pub fn run(args: EncodeArgs<'_>) -> Result<u8, CliError> {
    // F-A3: the long BCH code was removed in v0.12.0; md1 is regular-code-only
    // (payloads that don't fit a single string are chunked). The flag is kept
    // in the clap surface (no flag-NAME removal) but referencing it is now a
    // hard error rather than a silent no-op — a flag pointing at a nonexistent
    // mode must not exit 0.
    refuse_force_long_code(args.force_long_code)?;
    let (mut descriptor, parsed_keys, parsed_fps) = descriptor_for_mint(
        args.template,
        args.keys,
        args.fingerprints,
        args.experimental,
        args.network,
    )?;
    if args.experimental
        && md_codec::validate::validate_relative_timelocks(&descriptor.tree).is_ok()
    {
        // F-599: this warning used to fire on the FLAG and never consult the
        // DESCRIPTOR, so `md encode --in pk.tmpl --experimental` on
        // `wpkh(@0/<0;1>/*)` -- a single-key wallet whose one spend path needs
        // a signature -- announced "THE PLATE IS BEARER ACCESS". A warning
        // that cannot distinguish a bearer plate from a single-sig wallet
        // teaches the operator to ignore it, and the one time it is true is
        // the time that matters.
        //
        // `--experimental` relaxes EXACTLY ONE rule (`top_unsafe`, which is
        // rust-miniscript's `requires_sig()`; see `parse_template_ext`). So
        // the honest question is not "was the flag passed" but "did it change
        // the answer": re-parse the same template WITHOUT it. Parsing then is
        // proof the flag relaxed nothing here.
        let needed_the_flag = parse_template_ext(
            args.template,
            &parsed_keys,
            &parsed_fps,
            false,
            crate::parse::reuse::Disposition::Refuse,
        )
        .is_err();
        if needed_the_flag {
            // LOUD, on stderr, every time. This authors a card for a wallet
            // whose guarantees rust-miniscript declines to vouch for, and the
            // card itself carries no record that a flag was used to create it
            // — the operator's memory and this line are the only trace.
            eprintln!(
                "{}",
                crate::keyless_advisory::render_keyless_warning(
                    args.template,
                    crate::keyless_advisory::Verb::Encode
                )
            );
            if matches!(&descriptor.tree.body, Body::Tr { .. }) {
                eprintln!(
                    "warning: mnemonic restore refuses this Taproot policy because a path needs \
                     no signature. Do not fund a wallet that depends on that restore method."
                );
            }
        } else {
            eprintln!(
                "note: --experimental was not needed for this descriptor. Every spend path \
                 here requires a signature, so the flag relaxed nothing and this card is \
                 not bearer access. Re-run without it to get the same plate under the \
                 unrelaxed rules."
            );
        }
    }
    let replaced = apply_path_override(&mut descriptor, args.path, args.template, args.network)?;
    if args.path.is_some() {
        let refuse = crate::cmd::build::refuse_steps_that_path_drops;
        refuse(args.template, &descriptor, &parsed_keys)?;
    }
    for line in replaced {
        eprintln!("{line}");
    }
    let renumbered = crate::origin_notes::renumbered_line(args.template);
    // The written paths, before the canonical ones are filled in below. The
    // card drops each key's version, so this is the last place to compare.
    let keyed: Vec<u8> = parsed_keys.iter().map(|k| k.i).collect();
    let mismatched = crate::coin_type::keyed_slot_mismatches(&descriptor, &keyed, args.network);
    let coin_type_gate = || {
        crate::coin_type::gate(
            &mismatched,
            &crate::coin_type::Source::Key,
            args.network,
            args.accept_coin_type_mismatch,
        )
    };
    // Bug hunt 2026-11-25 md#1 (Brian's ruling): a KEYED card carries every
    // key's origin explicitly. With no `--path`, a canonical wrapper's slots
    // that declare none get the canonical origin written out; a keyless
    // template keeps eliding exactly as before.
    let filled = if args.path.is_none() {
        fill_canonical_origins(&mut descriptor, args.network)
    } else {
        Vec::new()
    };
    // Bug hunt 2026-11-25 md#2: after `--path` and the md#1 fill, so the
    // origin compared is the one the card will carry.
    refuse_key_origin_contradiction(&descriptor, &parsed_keys, &filled)?;
    // bh1125-r1-m4: name the path md filled in, after every refusal.
    let fill_line =
        crate::origin_notes::filled_on_card_line(&descriptor, &filled, args.network_str);

    #[cfg(feature = "json")]
    if args.json {
        use crate::format::json::SCHEMA;
        md_codec::validate::validate_relative_timelocks(&descriptor.tree)?;
        let mut obj = serde_json::Map::new();
        obj.insert("schema".into(), SCHEMA.into());
        obj.insert("network".into(), args.network_str.into());
        let (cards, chunk_set_id) = mint_md1_cards(&descriptor, args.force_chunked)?;
        match chunk_set_id {
            Some(csid) => {
                obj.insert("chunk_set_id".into(), format!("0x{csid:05x}").into());
                obj.insert("chunks".into(), serde_json::to_value(&cards).unwrap());
            }
            None => {
                obj.insert("phrase".into(), cards[0].clone().into());
            }
        }
        if args.policy_id_fingerprint {
            let id = compute_wallet_policy_id(&descriptor)?;
            obj.insert(
                "policy_id_fingerprint".into(),
                text::fmt_policy_id_fingerprint(&id).into(),
            );
        }
        if let Some(v) = crate::origin_notes::filled_json(
            &descriptor,
            &filled,
            crate::origin_notes::ENCODE_REMEDY,
        ) {
            obj.insert("filled_origins".into(), v);
        }
        if let Some(v) = crate::origin_notes::unstated_json(&descriptor) {
            obj.insert("unstated_origins".into(), v);
        }
        // After every other refusal, before anything is written or printed.
        coin_type_gate()?;
        for line in fill_line.iter().chain(&renumbered) {
            eprintln!("{line}");
        }
        crate::output_advisory::emit_fingerprint_privacy_note(
            &descriptor,
            true,
            &mut std::io::stderr(),
        );
        crate::output_advisory::emit_no_fingerprint_warning(
            &descriptor,
            FINGERPRINT_REMEDY,
            &mut std::io::stderr(),
        );
        // bh-md-I1 (R4): `--json --out FILE` writes FILE too, with exactly the
        // bytes the text branch writes, after every fallible step above and
        // before the JSON is printed.
        if let Some(p) = args.out_file {
            let body = render_artifact(&cards, args.group_size, args.separator);
            crate::cmd::write_artifact(p, &body)?;
        }
        println!("{}", serde_json::to_string_pretty(&obj).unwrap());
        // F-A4: legacy-P2SH-multisig footgun advisory (stderr, warn-only).
        // Must fire on the --json branch too (parity with the text branch).
        emit_legacy_p2sh_advisory(&descriptor.tree, &mut std::io::stderr());
        // P1.2 (pathless/dead-card partial-decode): loud advisory when the
        // FINAL descriptor (post `--path`) still has an unresolvable origin.
        // Must fire on the --json branch too (parity with the text branch).
        emit_pathless_advisory(&descriptor, &mut std::io::stderr());
        if let Some(line) = crate::origin_notes::unstated_line(&descriptor) {
            eprintln!("{line}");
        }
        // F-227: unseatable keyless template (stderr, warn-only).
        emit_unseatable_template_advisory(&descriptor, args.force_chunked, &mut std::io::stderr());
        // F-410: a placeholder origin with no hardened component. Must fire on
        // the --json branch too (parity with the text branch).
        emit_unhardened_origin_note(args.template, args.path.is_some(), &mut std::io::stderr());
        if let Some(line) = crate::origin_notes::open_steps_line(&descriptor) {
            eprintln!("{line}");
        }
        crate::output_advisory::emit_wallet_notes(
            &descriptor.tree,
            args.network != bitcoin::Network::Bitcoin,
            crate::wallet_notes::Verb::Makes,
            &mut std::io::stderr(),
        );
        // L19 (cycle-9): a keyed (wallet-policy) md1 is watch-only, not a
        // keyless template — branch the advisory on the Pubkeys TLV.
        crate::keyless_advisory::emit_mint_class_note(&descriptor, &mut std::io::stderr());
        return Ok(0);
    }

    // AUTHORING GATE: refuse an `older()` that consensus will not enforce.
    //
    // BIP-68 reads bit 31, bit 22 and bits 0-15 of a relative locktime and
    // discards the rest, so `older(210000)` locks for 13392 blocks and
    // `older(65536)` locks for nothing at all -- while rust-miniscript accepts
    // both and this codec round-trips them faithfully. That leniency is
    // deliberate and pinned (`proptest_to_miniscript`'s
    // `self_test_older_0x10000_miniscript_leniency`): a codec must represent
    // whatever the descriptor layer accepts.
    //
    // But `md encode` AUTHORS an artifact that gets engraved in metal and read
    // for years, and a plate asserting a four-year lock the chain releases in
    // three months is a funds-safety defect. `mnemonic-toolkit` already split
    // it exactly this way -- a blocking gate on its authoring surface
    // (SPEC_older_timelock_mask_gate.md) and a non-blocking advisory on intake
    // (SPEC_older_timelock_advisory.md, scoped "toolkit-only") -- and this is
    // the same gate on md's authoring surface.
    md_codec::validate::validate_relative_timelocks(&descriptor.tree)?;

    // P3 §6a. stdout is the artifact and nothing else, printed ONCE: unbroken
    // by default (`me sysw pack` classifies a grouped chunk as "not a form this
    // container can place" at exit 4), grouped when `--group-size` asks.
    let (cards, chunk_set_id) = mint_md1_cards(&descriptor, args.force_chunked)?;
    // bh-md-I7 (R3): every fallible step finishes before anything is written or
    // printed, so a failing run leaves `--out` and stdout untouched.
    let policy_id = if args.policy_id_fingerprint {
        Some(compute_wallet_policy_id(&descriptor)?)
    } else {
        None
    };
    // As in the JSON branch: after every other refusal, before any output.
    coin_type_gate()?;
    if let Some(csid) = chunk_set_id {
        // The chunk-set-id is not deleted -- it is the only thing that tells
        // an operator which chunks belong to one card. It goes to stderr.
        //
        // The fixture-file writer in `cmd/vectors.rs` still emits this same
        // text into a FILE and is deliberately untouched: §6a is a rule about
        // stdout, and a grep for the string finds two sites of which only this
        // one moves.
        eprintln!("chunk-set-id: 0x{csid:05x}");
    }
    // P3 §6b: the artifact goes to `--out FILE` when given, stdout otherwise --
    // "stdout is used when `--out` is not given", and the input channel has no
    // bearing on it. The file is CREATED 0600 through the shared crate's
    // `write_private`; a shell redirect cannot do that, which is why the flag
    // exists at all (F-244).
    let body = render_artifact(&cards, args.group_size, args.separator);
    for line in fill_line.iter().chain(&renumbered) {
        eprintln!("{line}");
    }
    crate::output_advisory::emit_fingerprint_privacy_note(
        &descriptor,
        true,
        &mut std::io::stderr(),
    );
    crate::output_advisory::emit_no_fingerprint_warning(
        &descriptor,
        FINGERPRINT_REMEDY,
        &mut std::io::stderr(),
    );
    match args.out_file {
        Some(p) => crate::cmd::write_artifact(p, &body)?,
        None => print!("{body}"),
    }
    if let Some(id) = policy_id {
        eprintln!(
            "policy-id-fingerprint: {}",
            text::fmt_policy_id_fingerprint(&id)
        );
    }

    // F-A4: legacy-P2SH-multisig footgun advisory (stderr, warn-only).
    emit_legacy_p2sh_advisory(&descriptor.tree, &mut std::io::stderr());
    // P1.2 (pathless/dead-card partial-decode): loud advisory when the FINAL
    // descriptor (post `--path`) still has an unresolvable origin.
    emit_pathless_advisory(&descriptor, &mut std::io::stderr());
    if let Some(line) = crate::origin_notes::unstated_line(&descriptor) {
        eprintln!("{line}");
    }
    // F-227: unseatable keyless template (stderr, warn-only).
    emit_unseatable_template_advisory(&descriptor, args.force_chunked, &mut std::io::stderr());
    // F-410: a placeholder origin with no hardened component (stderr, note-only).
    emit_unhardened_origin_note(args.template, args.path.is_some(), &mut std::io::stderr());
    if let Some(line) = crate::origin_notes::open_steps_line(&descriptor) {
        eprintln!("{line}");
    }
    crate::output_advisory::emit_wallet_notes(
        &descriptor.tree,
        args.network != bitcoin::Network::Bitcoin,
        crate::wallet_notes::Verb::Makes,
        &mut std::io::stderr(),
    );
    // L19 (cycle-9): a keyed (wallet-policy) md1 is watch-only, not a keyless
    // template — branch the advisory on the Pubkeys TLV.
    crate::keyless_advisory::emit_mint_class_note(&descriptor, &mut std::io::stderr());
    Ok(0)
}

/// Bug hunt 2026-11-25 md#2: refuse to mint a keyed card whose `--key` xpub
/// header provably contradicts the origin the card declares for that slot.
///
/// An md1 card carries a key's parent fingerprint, chain code and point; its depth
/// and child number are not on the wire, and a restore (`md descriptor`)
/// REBUILDS both from the declared origin. A key whose own header says it was
/// derived elsewhere therefore restores as a different xpub string, under an
/// origin the key was not derived at, and a signer deriving at that origin gets
/// a different key. `md decompose` and `mk encode` refuse the same record.
///
/// Refused, for the first `depth` components of the resolved origin:
///   * the origin is SHORTER than the key's depth;
///   * the component at position `depth` (1-based) is not the key's child
///     number (for an origin exactly as long as the depth: its last step);
///   * a component BEYOND the key's depth is hardened (an xpub at that depth
///     cannot be the key such an origin names);
///   * the origin is LONGER than the key's depth, with unhardened steps below
///     the key ([`crate::cmd::build::refuse_path_below_a_key`]). F-411 made that
///     a note; since 2026-12-25 it is a refusal, because the key's own depth
///     proves that it does not stand there.
///
/// NOT refused, deliberately: an EMPTY origin — after the md#1 fill
/// ([`fill_canonical_origins`]) only `--path m` or a non-canonical wrapper
/// leaves one, and the mint refuses both ([`refuse_unrestorable_card`]).
///
/// Mint-time only: nothing here runs on a decoded card.
pub(crate) fn refuse_key_origin_contradiction(
    descriptor: &Descriptor,
    keys: &[ParsedKey],
    filled: &[u8],
) -> Result<(), CliError> {
    // An unrelated placeholder can legitimately have no path yet. Check
    // each supplied key against its own recorded origin independently.
    // Missing origins are diagnosed by the existing mint checks.
    for key in keys {
        let Some(path) = md_codec::validate::recorded_origin(descriptor, key.i) else {
            continue;
        };
        let comps = &path.components;
        let depth = usize::from(key.depth);
        if depth == 0 {
            // `parse_key` admits only depth 3 or 4; nothing to compare.
            continue;
        }
        let raw = |c: &md_codec::origin_path::PathComponent| {
            if c.hardened {
                c.value | 0x8000_0000
            } else {
                c.value
            }
        };
        let step = |v: u32| {
            if v & 0x8000_0000 != 0 {
                format!("{}'", v & 0x7FFF_FFFF)
            } else {
                v.to_string()
            }
        };
        let origin = {
            let mut o = String::from("m");
            for c in comps {
                o.push('/');
                o.push_str(&step(raw(c)));
            }
            o
        };
        let why = if comps.len() < depth {
            Some(format!(
                "the extended key states depth {depth}, but the origin this card declares \
                 for @{i} is `{origin}`, {n} level(s)",
                i = key.i,
                n = comps.len()
            ))
        } else if raw(&comps[depth - 1]) != key.child_number {
            Some(format!(
                "the extended key states depth {depth} and child number {child}, but the \
                 origin this card declares for @{i} is `{origin}`, whose step {depth} is {at}",
                child = step(key.child_number),
                i = key.i,
                at = step(raw(&comps[depth - 1]))
            ))
        } else if comps[depth..].iter().any(|c| c.hardened) {
            Some(format!(
                "the extended key states depth {depth}, but the origin this card declares \
                 for @{i} is `{origin}`, which continues past depth {depth} with a hardened \
                 step that no xpub can derive",
                i = key.i
            ))
        } else {
            None
        };
        if let Some(why) = why {
            if filled.contains(&key.i) {
                return Err(CliError::BadXpub {
                    i: key.i,
                    why: format!(
                        "no origin was given for @{i}, so md would write this shape's standard \
                         origin `{origin}` on the card, but the key's own header (depth \
                         {depth}, child number {child}) says it was not derived there. A keyed \
                         card records each key's origin, and md will not record or confirm one \
                         the key contradicts. Write the path this key was derived at in the \
                         template after @{i}.",
                        i = key.i,
                        child = step(key.child_number)
                    ),
                });
            }
            return Err(CliError::BadXpub {
                i: key.i,
                why: format!(
                    "{why}. An md1 card does not carry a key's depth or child number: a restore \
                     rebuilds both from the declared origin, so this card would restore a \
                     different xpub under an origin this key was not derived at (`md decompose` \
                     and `mk encode` refuse the same record). Declare the origin this key was \
                     derived at, in the template."
                ),
            });
        }
    }
    crate::cmd::build::refuse_path_below_a_key(descriptor, keys)
}

/// cc1205 md#3: the canonical origin of the wrapper, coin `1'` off mainnet.
pub(crate) fn canonical_origin_for_network(
    descriptor: &Descriptor,
    network: bitcoin::Network,
) -> Option<md_codec::origin_path::OriginPath> {
    let mut canonical = md_codec::canonical_origin::canonical_origin(&descriptor.tree)?;
    if network != bitcoin::Network::Bitcoin {
        if let Some(coin) = canonical.components.get_mut(1) {
            coin.value = 1;
        }
    }
    Some(canonical)
}

/// cc1205 md#3: slot `i` has an OriginPathOverrides entry.
pub(crate) fn has_origin_override(descriptor: &Descriptor, i: u8) -> bool {
    descriptor
        .tlv
        .origin_path_overrides
        .as_deref()
        .unwrap_or_default()
        .iter()
        .any(|(j, _)| *j == i)
}

/// Bug hunt 2026-11-25 md#1 (Brian's ruling of 2026-11-25): on a KEYED card,
/// write the canonical origin of a canonical wrapper explicitly for every slot
/// that declares none, instead of eliding it. Returns the slots filled.
///
/// The coin type follows `network` (`0'` on mainnet, `1'` otherwise), the
/// same origin a wallet for that network derives at. A keyless template, a
/// wrapper with no canonical origin, and a slot that already declares an
/// origin are left exactly as they are. The wallet-policy id is unchanged on
/// mainnet: it already hashed an elided origin as the canonical one.
pub(crate) fn fill_canonical_origins(
    descriptor: &mut Descriptor,
    network: bitcoin::Network,
) -> Vec<u8> {
    use md_codec::origin_path::{OriginPath, PathDeclPaths};
    if !descriptor.is_wallet_policy() {
        return Vec::new();
    }
    let Some(canonical) = canonical_origin_for_network(descriptor, network) else {
        return Vec::new();
    };
    let overridden = |i: u8| has_origin_override(descriptor, i);
    let n = descriptor.path_decl.n;
    let current: Vec<OriginPath> = (0..n)
        .map(|i| match &descriptor.path_decl.paths {
            PathDeclPaths::Shared(p) => p.clone(),
            PathDeclPaths::Divergent(v) => v[usize::from(i)].clone(),
        })
        .collect();
    let filled: Vec<u8> = (0..n)
        .filter(|&i| current[usize::from(i)].components.is_empty() && !overridden(i))
        .collect();
    if filled.is_empty() {
        return filled;
    }
    let paths: Vec<OriginPath> = current
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            if filled.contains(&(i as u8)) {
                canonical.clone()
            } else {
                p
            }
        })
        .collect();
    descriptor.path_decl.paths = if paths.iter().all(|p| *p == paths[0]) {
        PathDeclPaths::Shared(paths[0].clone())
    } else {
        PathDeclPaths::Divergent(paths)
    };
    filled
}

/// The md1 artifact for a descriptor: ONE string when it fits the codex32
/// regular code, the chunk set when it does not. The second element is the
/// chunk-set id, `Some` exactly when the return is chunked.
///
/// **Single string when it fits, chunked when it does not -- AUTOMATICALLY.**
/// A payload over the codex32 regular code's 80-data-symbol cap used to be a
/// hard error telling the operator to retry with `--force-chunked`. Every
/// keyed wallet policy is over that cap (a 2-of-2 is 246 data symbols), so the
/// first encounter with a real multisig read as "this policy is unsupported".
/// Two places already described the dispatch as automatic -- that flag's own
/// help ("even for SHORT policies", implying long ones are automatic) and
/// `--force-long-code`'s ("payloads over 400 bits are chunked"). The
/// documentation was right about the intent; the encoder was what disagreed.
/// F-136.
///
/// `force_chunked` keeps `--force-chunked`'s documented meaning: chunk even
/// when a single string would fit.
///
/// The fallback matches ONLY the overflow error. Any other encode failure
/// still propagates -- silently chunking around an unrelated fault would turn
/// a diagnosable error into a surprising output shape.
///
/// **Shared by both minting surfaces so they cannot drift** (N2, plan P5):
/// `md encode` (the T and D rows) and `md descriptor … --emit md1` (the S
/// row). With one implementation, byte-identity of the two artifacts for one
/// wallet is a property of the `Descriptor` alone -- which is exactly what
/// N2's primary oracle row measures end to end.
pub fn mint_md1_cards(
    descriptor: &Descriptor,
    force_chunked: bool,
) -> Result<(Vec<String>, Option<u32>), CliError> {
    refuse_unrestorable_card(descriptor)?;
    // The new-card gate is shared by encode and descriptor --emit md1.
    // Preserve existing wire errors, including their exit classification.
    md_codec::authoring::validate(descriptor).map_err(|e| match e {
        md_codec::authoring::AuthoringError::Codec(error) => CliError::from(error),
        e @ md_codec::authoring::AuthoringError::RepeatedBranch(_) => {
            CliError::Input(e.to_string())
        }
        other => CliError::Refused(other.to_string()),
    })?;
    let single = if force_chunked {
        None
    } else {
        match encode_md1_string(descriptor) {
            Ok(s) => Some(s),
            Err(md_codec::error::Error::PayloadTooLongForSingleString { .. }) => None,
            Err(e) => return Err(e.into()),
        }
    };
    match single {
        Some(s) => Ok((vec![s], None)),
        None => {
            let chunks = split(descriptor)?;
            let csid = derive_chunk_set_id(&compute_md1_encoding_id(descriptor)?);
            Ok((chunks, Some(csid)))
        }
    }
}

pub(crate) const CHECK_OVER_NON_KEY_REMEDY: &str = "For a new wallet that any one key can \
    always spend, compile `thresh(1,pk(@0),pk(@1),pk(@2))`, with one `pk` per key. For any other \
    new wallet, keep the template and move the check onto each key: write \
    `or_i(pkh(A),pkh(B))` for `c:or_i(pk_h(A),pk_h(B))`, or `and_v(v:pk(A),pk(B))` for \
    `c:and_v(v:pk(A),pk_k(B))`. Either way the script and the addresses change: never use it for \
    a wallet that has received funds.";

pub(crate) fn check_over_non_key(n: &Node) -> bool {
    let kids: &[Node] = match &n.body {
        Body::Children(c) => c,
        Body::Variable { children, .. } => children,
        Body::Tr { tree: Some(t), .. } => std::slice::from_ref(t.as_ref()),
        _ => &[],
    };
    if n.tag == Tag::Check
        && !matches!(
            kids,
            [Node {
                tag: Tag::PkK | Tag::PkH,
                body: Body::KeyArg { .. },
            }]
        )
    {
        return true;
    }
    kids.iter().any(check_over_non_key)
}

/// Mint-time refusals (bug hunt 2026-11-25) for cards md would mint and then
/// could not turn back into a wallet. Run by [`mint_md1_cards`], so every md
/// minting surface (`md encode`, `md descriptor --emit md1`) applies them, and
/// `md decompose`'s route proofs see the same answer. Never run on a decoded
/// card: reading, hashing and re-emitting existing cards are unaffected.
///
/// * **md#4** — a `Tag::Check` (`c:`) over anything but a bare key. The walker
///   writes `c:pk_k(K)`/`c:pk_h(K)` as a bare key tag, and the decoder turns
///   every bare key tag back into `c:pk_k`/`c:pk_h` (type B), so a `c:` left on
///   the wire (`c:or_i(pk_k,pk_k)`, `c:and_v(v:pk,pk_k)`, `c:andor(..)`) wraps a
///   type-B fragment on decode and no address or descriptor can be produced.
/// * **md#5** — a keyed card whose use-site (shared or per-`@N`) has a hardened
///   wildcard (`/*h`): BIP 32 forbids hardened derivation from an xpub, so the
///   card's own keys can never derive an address. Keyless templates are not
///   affected (a restore from a seed can derive hardened children).
/// * **X4** — a keyed card carrying a key with an all-zero chain code: that is
///   how a WIF (a single fixed key) is written as an "xpub", and its children
///   are keys no wallet watches. `mk address`/`mk derive` refuse such a card.
pub(crate) fn refuse_unrestorable_card(descriptor: &Descriptor) -> Result<(), CliError> {
    if check_over_non_key(&descriptor.tree) {
        return Err(CliError::Unsupported(
            "this template wraps a fragment other than a single key in `c:` (for example \
             `c:or_i(pk_k(..),pk_k(..))` or `c:and_v(v:pk(..),pk_k(..))`). md1 writes \
             `c:pk_k(K)` as the bare key and reads every bare key back as `c:pk_k(K)`, so \
             the inner keys of such a `c:` come back already checked and the card could \
             never be turned into a descriptor or an address. md1 cannot carry this \
             script. "
                .to_string()
                + CHECK_OVER_NON_KEY_REMEDY,
        ));
    }
    if descriptor.is_wallet_policy() {
        // md#1 (Brian's ruling of 2026-11-25): a keyed card never carries an
        // empty origin. `md encode` writes the canonical one when no origin is
        // given; this catches every other way to reach a mint without one.
        {
            // A non-canonical wrapper's empty slots fail expansion and are
            // listed by `unresolved_origin_indices`; a canonical wrapper's
            // expand to an empty path.
            let mut idx = descriptor.unresolved_origin_indices();
            if let Ok(expanded) = md_codec::canonicalize::expand_per_at_n(descriptor) {
                idx.extend(
                    expanded
                        .iter()
                        .filter(|e| e.origin_path.components.is_empty())
                        .map(|e| e.idx),
                );
            }
            idx.sort_unstable();
            idx.dedup();
            let empty: Vec<String> = idx.iter().map(|i| format!("@{i}")).collect();
            if !empty.is_empty() {
                return Err(CliError::Unsupported(format!(
                    "{} would have no origin path on this keyed card. A keyed card records the \
                     path each key was derived at, so a signer can find it; md mints none \
                     without one (an empty origin, such as --path m, is not recorded). Write \
                     the path after the placeholder in the template.",
                    empty.join(", ")
                )));
            }
        }
        let mut hardened = Vec::new();
        if descriptor.use_site_path.wildcard_hardened {
            hardened.push("the shared use-site".to_string());
        }
        for (i, u) in descriptor
            .tlv
            .use_site_path_overrides
            .as_deref()
            .unwrap_or_default()
        {
            if u.wildcard_hardened {
                hardened.push(format!("@{i}'s use-site"));
            }
        }
        if !hardened.is_empty() {
            return Err(CliError::Unsupported(format!(
                "{} ends in a hardened wildcard (`*h`), and this card carries xpubs: BIP 32 \
                 forbids hardened derivation from an xpub, so the card could never derive an \
                 address from its own keys. Use an unhardened wildcard (`/<0;1>/*`), or mint a \
                 keyless template.",
                hardened.join(" and ")
            )));
        }
        for (i, entry) in descriptor.tlv.pubkeys.as_deref().unwrap_or_default() {
            if entry.key[..32].iter().all(|b| *b == 0) {
                return Err(CliError::Unsupported(format!(
                    "the key at @{i} has an all-zero chain code: it is one fixed key (this is \
                     how a WIF key is written as an extended key), not an HD account key, and \
                     the child keys a card derives from it are keys no wallet watches. md \
                     mints no card from it."
                )));
            }
        }
    }
    Ok(())
}

/// The artifact text: one md1 string per line, grouped every `group_size`
/// characters when asked (0 = unbroken). Printed ONCE, on stdout or to `--out`
/// (Brian 2026-11-22, reversing D4) -- there is no stderr engraving card.
///
/// `pub(crate)`: `cmd::descriptor::emit_md1_card` (`--emit md1`) renders
/// through this same function, so the two minting surfaces cannot drift.
pub(crate) fn render_artifact(cards: &[String], group_size: usize, separator: char) -> String {
    let mut body = String::new();
    for s in cards {
        body.push_str(&render_grouped(s, group_size, separator));
        body.push('\n');
    }
    body
}

/// F-A4: is `tree` a top-level bare legacy P2SH multisig — `sh(multi(...))`
/// or `sh(sortedmulti(...))` (the multi body directly under `sh`, NOT nested
/// in `wsh`)? These carry known footguns and are superseded by segwit forms.
fn is_legacy_p2sh_multisig(tree: &Node) -> bool {
    tree.tag == Tag::Sh
        && matches!(
            &tree.body,
            Body::Children(children)
                if children.len() == 1
                    && matches!(children[0].tag, Tag::Multi | Tag::SortedMulti)
        )
}

/// F-A4: emit the legacy-P2SH-multisig footgun advisory to `stderr` when
/// `tree` is a top-level bare `sh(multi)` / `sh(sortedmulti)`. Warn-only —
/// the card is still emitted on stdout. Modern forms (`wsh(multi)`, `wpkh`,
/// `tr`), `sh(wsh(...))`, and the canonical BIP44 `pkh` default are SILENT.
pub(crate) fn emit_legacy_p2sh_advisory<W: std::io::Write>(tree: &Node, stderr: &mut W) {
    if is_legacy_p2sh_multisig(tree) {
        let _ = writeln!(
            stderr,
            "warning: sh(multi)/sh(sortedmulti) is legacy P2SH multisig \u{2014} \
             susceptible to third-party txid malleability, the 520-byte redeemScript \
             limit caps you near ~15 keys, and it gets no segwit witness discount; \
             prefer wsh(...) or sh(wsh(...))"
        );
    }
}

/// How `md encode` is given a master fingerprint.
const FINGERPRINT_REMEDY: &str = "Before you engrave, pass --fingerprint @N=HEX for each (8 hex \
     digits, shown by the signing device).";

/// P1.2 (pathless/dead-card partial-decode): emit a loud stderr advisory
/// when the FINAL descriptor (`--path` already applied) still carries an
/// unresolvable origin — i.e. `descriptor.unresolved_origin_indices()` is
/// non-empty, the EXACT same P0 query `md decode`/`md inspect` use to decide
/// partial. This keys on actual resolvability, NOT a `canonical_origin ==
/// None` + `--path.is_none()` heuristic (I-1 whole-diff fix), so:
///   - an inline per-`@N` explicit origin (e.g.
///     `sh(sortedmulti(2,@0/48'/0'/0'/1'/<0;1>/*,…))`) with no `--path`
///     FULL-decodes (exit 0) and is therefore NOT falsely warned; and
///   - a `--path m` (zero-component) override on a dead shape, which still
///     partial-decodes at exit 4, IS warned (the footgun is not bypassed by
///     the presence of a `--path` flag alone).
///
/// A warned card still mints fine (exit 0, unchanged) — the advisory nudges
/// the encoder-side fix (a real `--path`) at mint time, mirroring the F-A4
/// footgun-advisory tone. Warn-only; never affects stdout or the exit code.
/// F-227: warn when a KEYLESS template's slots cannot be told apart.
///
/// A keyless template names its slots by origin and is restored by seating one
/// mk1 key card per slot. SeedHammer II's rule (`gui/key_card_seating.go`)
/// matches a card to a slot on the slot's declared **origin**, plus its
/// **fingerprint only when the template declares one**, and refuses every state
/// it cannot decide. So two slots sharing a declaration make the template
/// **unseatable**: every card matches both, the device refuses
/// (`errSeatSlotContested`), and the operator finds out on attempting a restore
/// — after the plate is cut.
///
/// THE PREDICATE IS THE DEVICE'S, not a heuristic. Slots collide iff
/// `(fingerprint-when-declared, origin path)` are equal. That is why declaring
/// a fingerprint on only SOME of a colliding group does not help: a slot with
/// no declaration still matches any card at that path.
///
/// WARN, DO NOT REFUSE. A bare template is legal, and an operator may
/// deliberately record slot order out of band. Exit stays 0 and the card is
/// still emitted, matching the pathless and legacy-P2SH advisories.
///
/// Keyed cards are exempt: they carry their own keys, so nothing is ever seated
/// onto them and the warning would be pure noise.
fn emit_unseatable_template_advisory<W: std::io::Write>(
    descriptor: &Descriptor,
    force_chunked: bool,
    stderr: &mut W,
) {
    if descriptor.is_wallet_policy() {
        return;
    }
    let Ok(expanded) = md_codec::canonicalize::expand_per_at_n(descriptor) else {
        // An expansion failure is not this advisory's error to raise — the
        // pathless advisory above already speaks for a dead or pathless card,
        // and a second complaint about the same defect is noise.
        return;
    };
    if expanded.len() < 2 {
        return;
    }

    // AMBIGUITY IS NOT EQUALITY OF DECLARATIONS, and getting that wrong is the
    // whole subtlety here. Two slots are ambiguous iff ONE CARD CAN MATCH BOTH:
    //
    //     same origin path, AND NOT (both declare a fingerprint and differ)
    //
    // because `slotMatchesCard` checks the fingerprint only when the slot
    // declares one. So an undeclared slot is ambiguous with EVERY slot at its
    // path, whatever they declare — grouping by `(fingerprint, path)` would
    // put them in different buckets and report nothing.
    //
    // Note the relation is not transitive: @0=[X], @1=[-], @2=[Y] at one path
    // has @0~@1 and @1~@2 but not @0~@2. Reported per PATH rather than as
    // components, because the path is what the operator has to act on and the
    // remedy — declare the missing fingerprints — is the same either way.
    /// Slots sharing one origin path: `(slot index, declared fingerprint)`.
    type SlotsAtPath = Vec<(u8, Option<[u8; 4]>)>;
    let mut by_path: std::collections::BTreeMap<String, SlotsAtPath> =
        std::collections::BTreeMap::new();
    for e in &expanded {
        let mut path = String::from("m");
        for c in &e.origin_path.components {
            path.push('/');
            path.push_str(&c.value.to_string());
            if c.hardened {
                path.push('\'');
            }
        }
        by_path
            .entry(path)
            .or_default()
            .push((e.idx, e.fingerprint));
    }

    let mut collisions: Vec<(String, Vec<u8>)> = Vec::new();
    for (path, slots) in &by_path {
        if slots.len() < 2 {
            continue;
        }
        let any_undeclared = slots.iter().any(|(_, fp)| fp.is_none());
        let ambiguous: Vec<u8> = if any_undeclared {
            // One undeclared slot is ambiguous with every other slot here, so
            // the whole path is undecidable.
            slots.iter().map(|(i, _)| *i).collect()
        } else {
            // All declared: only slots sharing a fingerprint collide.
            let mut counts: std::collections::BTreeMap<[u8; 4], usize> =
                std::collections::BTreeMap::new();
            for (_, fp) in slots {
                *counts.entry(fp.expect("checked declared")).or_default() += 1;
            }
            slots
                .iter()
                .filter(|(_, fp)| counts[&fp.expect("checked declared")] > 1)
                .map(|(i, _)| *i)
                .collect()
        };
        if ambiguous.len() > 1 {
            let mut idxs = ambiguous;
            idxs.sort_unstable();
            collisions.push((path.clone(), idxs));
        }
    }
    if collisions.is_empty() {
        let without: Vec<String> = expanded
            .iter()
            .filter(|e| e.fingerprint.is_none())
            .map(|e| format!("@{}", e.idx))
            .collect();
        if without.len() > 1 {
            let _ = writeln!(
                stderr,
                "note: this keyless card states no master fingerprint for {}, so it does not say \
                 which seed goes with those keys. That is right for a template that is used for many \
                 wallets. For one wallet, pass --fingerprint @N=HEX for each key, or keep its mk1 \
                 key cards.",
                without.join(", ")
            );
        }
        return;
    }
    collisions.sort_by_key(|(_, idxs)| idxs[0]);

    let detail = collisions
        .iter()
        .map(|(path, idxs)| {
            let slots = idxs
                .iter()
                .map(|i| format!("@{i}"))
                .collect::<Vec<_>>()
                .join(", ");
            // f220: an elided path is never shown as `m`.
            match crate::origin_notes::standard_text(descriptor) {
                Some(standard) if path == "m" => {
                    format!("{slots} all state no path (the standard one is {standard})")
                }
                _ => format!("{slots} all declare {path}"),
            }
        })
        .collect::<Vec<_>>()
        .join("; ");

    // C5: price the remedy before printing it. A trial card with a
    // fingerprint on every slot (the value does not change the size) either
    // fits md1's 64-chunk cap, and the warning states its exact cost, or does
    // not, and the warning names --seat instead.
    let mut trial = descriptor.clone();
    trial.tlv.fingerprints = Some((0..descriptor.n).map(|i| (i, [0, 0, 0, i])).collect());
    // Count what `md encode` would print (a single md1 string when the card
    // fits one, else the chunks), not the chunk split alone.
    let remedy = match (
        mint_md1_cards(descriptor, force_chunked),
        mint_md1_cards(&trial, force_chunked),
    ) {
        (Ok((now, _)), Ok((then, _))) => format!(
            "Pass one --fingerprint @N=HEX per slot to make them distinguishable; the card's md1 \
             chunk count becomes {} (now {}), and no path, key or policy changes.",
            then.len(),
            now.len()
        ),
        _ => "A fingerprint per slot would take this card past md1's 64-chunk cap, so \
              keep it as it is and, when restoring, seat each slot yourself with \
              --seat '@i=<chunk-set-id>'."
            .to_string(),
    };
    let _ = writeln!(
        stderr,
        "note: this keyless template's slots cannot be told apart \u{2014} {detail}. That is right \
         for a template that is used for many wallets. For one wallet: restoring seats one key card per slot by matching the slot's declared origin \
         (and its fingerprint, when declared), so a card here matches several slots and \
         a device that will not guess must refuse the whole set. {remedy}"
    );
}

/// F-410: note when a placeholder's declared ORIGIN can be misread as a
/// derivation step.
///
/// WHAT IS BEING SAID — an INTENT risk, not a codec defect. In an md template
/// the path written after `@i` IS that key's origin declaration: the same
/// grammatical slot that carries `@0/48'/0'/0'/2'`. So `wpkh(@0/0/*)` declares
/// the origin `m/0` with use site `/i`; nothing is relocated and nothing is
/// dropped. A reader arriving from descriptors, though, reads it as "derive
/// `/0/i` from the key I supply".
///
/// THE TWO READINGS AGREE ON A MASTER XPUB, which is exactly what lets the
/// misreading survive a spot check — unhardened steps commute, so both
/// spellings derive one address (measured, same xpub, same binary):
///
/// ```text
/// wpkh(@0/0/*)  ->  bc1qr932kkqd95r3chv9sh36wkjez4jvsmlf46xuc9
/// wpkh(@0/*)    ->  bc1qr932kkqd95r3chv9sh36wkjez4jvsmlf46xuc9
/// ```
///
/// They DIVERGE the moment a NON-master xpub is seated: the plate then backs
/// `X/i` where the reader meant `X/0/i`.
///
/// NARROW: the origin's every component must be unhardened. `84'/0'/0'/0`
/// without a key has its own line, `origin_notes::open_steps_line`. With a key
/// the key's own depth decides, and a path that runs below the key is refused
/// before this runs (F-411, changed on 2026-12-25:
/// `cmd::build::refuse_typed_steps_below_a_key`).
///
/// NOTE, NEVER A REFUSAL: `@0/0/*` is a legitimate origin declaration. stdout
/// and the exit code are untouched.
///
/// KEYED ON THE TEMPLATE'S OWN TEXT, not the final descriptor: it is the
/// spelling that gets misread, and `--path` replaces the declaration wholesale
/// rather than reinterpreting it. The F-412 ruling (mnemonic-engrave
/// design/agent-reports/RULING_f412_path_override_note.md): `--path` never
/// suppresses a note the spelling earns and never triggers one the template did
/// not write. Its PRESENCE (never its content) gates one trailing line, saying
/// that the minted card carries the override rather than the cited spelling.
fn emit_unhardened_origin_note<W: std::io::Write>(
    template: &str,
    path_overridden: bool,
    stderr: &mut W,
) {
    // The template has already parsed by the time this runs; a lex error here
    // is unreachable, and this note is not the surface that would report it.
    let Ok(occs) = crate::parse::template::lex_placeholders(template) else {
        return;
    };
    // Per DECLARATION, not per occurrence — a placeholder may appear several
    // times in one template and it is one declaration either way.
    let mut affected: std::collections::BTreeMap<u8, String> = std::collections::BTreeMap::new();
    for occ in &occs {
        let Some(path) = occ.origin_path.as_ref() else {
            continue; // no declaration at all — nothing to misread
        };
        let steps: &[ChildNumber] = path.as_ref();
        if !steps.is_empty() && !steps.iter().any(ChildNumber::is_hardened) {
            affected.entry(occ.i).or_insert_with(|| format!("/{path}"));
        }
    }
    if affected.is_empty() {
        return;
    }
    // Echo the caller's OWN path per slot, the way the descriptor-prefix reject
    // does: a canned example is wrong guidance for a template that wrote
    // something else.
    let detail = affected
        .iter()
        .map(|(i, path)| {
            format!(
                "`{path}` read as @{i}'s key ORIGIN, not a derivation step from the provided key"
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    let _ = writeln!(
        stderr,
        "note: {detail} \u{2014} the path after a placeholder IS that key's origin \
         declaration, the same slot that carries `@0/48'/0'/0'/2'`. An origin with no \
         hardened component is where that reading hides: it agrees with the pathless \
         spelling while the key seated here is a MASTER xpub (unhardened steps commute) \
         and DIVERGES for any other key, backing addresses one level above what a \
         descriptor-style reading intends. The card is well-formed either way \u{2014} \
         confirm the xpub you seat for each slot named is the one its origin descends FROM."
    );
    // F-412: a suffix to a fired note, never a note of its own, once per run.
    if path_overridden {
        let _ = writeln!(
            stderr,
            "note: --path replaced the origin declaration(s) cited above; the minted card \
             carries the override, not that spelling. This note reads the TEMPLATE's own \
             text, which --path supersedes but does not reinterpret: a step meant as \
             DERIVATION is not moved to the use-site tail by --path \u{2014} write it there \
             (`/<0;1>/*`) if that is what you meant."
        );
    }
}

pub(crate) fn emit_pathless_advisory<W: std::io::Write>(descriptor: &Descriptor, stderr: &mut W) {
    if descriptor.unresolved_origin_indices().is_empty() {
        return;
    }
    // Never `--path`: it puts one path on every key, and a keyless card says
    // nothing more about a key that was derived elsewhere.
    let _ = writeln!(
        stderr,
        "warning: this template's top-level wrapper has no canonical default derivation path \
         \u{2014} without an explicit origin, `md decode`/`md inspect` will only PARTIAL-DECODE \
         this card (origin unspecified, exit 4) and it cannot be reliably restored on its own; \
         write each key's path after its placeholder in the template (@N/PATH/<0;1>/*, with ' \
         and not h) and encode again without --path, which puts one path on every key"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const NARROW: &str = "key ORIGIN, not a derivation step";
    /// The F-412 trailing line's distinguishing phrase.
    const OVERRIDE: &str = "--path replaced the origin declaration";

    fn note(template: &str, path_overridden: bool) -> String {
        let mut buf: Vec<u8> = Vec::new();
        emit_unhardened_origin_note(template, path_overridden, &mut buf);
        String::from_utf8(buf).expect("advisory text is utf-8")
    }

    fn key_at_depth(i: u8, depth: u8) -> ParsedKey {
        ParsedKey {
            parent_fingerprint: [0; 4],
            i,
            depth,
            child_number: 0,
            payload: [0u8; 65],
        }
    }

    #[test]
    fn unresolved_placeholder_cannot_hide_another_keys_origin_mismatch() {
        use md_codec::{OriginPath, PathComponent};
        let mut d = crate::parse::template::parse_template(
            "wsh(or_d(pk(@0/<0;1>/*),pk(@1/<0;1>/*)))",
            &[],
            &[],
        )
        .unwrap();
        let path = OriginPath {
            components: [84, 0, 0]
                .into_iter()
                .map(|value| PathComponent {
                    value,
                    hardened: true,
                })
                .collect(),
        };
        d.tlv.origin_path_overrides = Some(vec![(1, path)]);
        assert!(matches!(
            md_codec::canonicalize::expand_per_at_n(&d),
            Err(md_codec::Error::MissingExplicitOrigin { idx: 0 })
        ));
        let mut key = key_at_depth(1, 3);
        assert!(refuse_key_origin_contradiction(&d, std::slice::from_ref(&key), &[]).is_err());
        key.child_number = 1 << 31;
        refuse_key_origin_contradiction(&d, &[key], &[]).unwrap();
        refuse_key_origin_contradiction(&d, &[], &[]).unwrap();
    }

    /// On a master key the two readings of `@0/0/1/*` are one wallet, so its
    /// depth proves nothing. `parse_key` takes no such key, so only this test
    /// reaches the guard; without it the path would be refused.
    #[test]
    fn a_master_key_is_not_refused_for_steps_below_it() {
        let refuse = crate::cmd::build::refuse_typed_steps_below_a_key;
        refuse("wpkh(@0/0/1/*)", &[key_at_depth(0, 0)]).unwrap();
        assert!(refuse("wpkh(@0/0/0/0/0/*)", &[key_at_depth(0, 3)]).is_err());
        // A key bound to another slot does not lend its depth to this one.
        let two = "wsh(multi(2,@0/0/0/0/0/<0;1>/*,@1/48'/0'/0'/2'/<0;1>/*))";
        refuse(two, &[key_at_depth(1, 4)]).unwrap();
    }

    /// F-412: the trailing line follows a note that the spelling earned. Named
    /// mutants: `if path_overridden { return; }` at the top, and the gate
    /// inverted, both go red here.
    #[test]
    fn override_appends_the_line_and_suppresses_nothing() {
        let out = note("wpkh(@0/0/*)", true);
        assert!(out.contains(NARROW) && out.contains(OVERRIDE), "{out}");
        let out = note("wpkh(@0/0/*)", false);
        assert!(out.contains(NARROW) && !out.contains(OVERRIDE), "{out}");
    }

    /// F-412: `--path` alone never triggers an advisory.
    #[test]
    fn override_alone_is_silent() {
        assert_eq!(note("wpkh(@0/*)", true), "");
        assert_eq!(note("wpkh(@0/84'/0'/0'/0/*)", true), "");
    }

    /// Once per run, not per slot.
    #[test]
    fn supersession_line_emitted_once() {
        let out = note("wsh(multi(2,@0/0/1/2/3/*,@1/0/1/2/3/*,@2/0/*))", true);
        assert_eq!(out.matches(OVERRIDE).count(), 1, "{out}");
        for slot in ["@0's", "@1's", "@2's"] {
            assert!(out.contains(slot), "{out}");
        }
    }
}

#[cfg(test)]
#[test]
fn cli_mint_checks_types_even_if_parsing_was_bypassed() {
    // Historical untyped_review_or_b_pk_pk fixture from md-codec.
    let d =
        md_codec::decode_md1_string("md1p6dw7sqq9p8rj5kwl9he470qqxp93g2s6548l4cuyzje5").unwrap();
    for chunked in [false, true] {
        assert!(
            matches!(mint_md1_cards(&d,chunked),Err(CliError::Refused(message)) if message.starts_with("the policy fails the miniscript type check:"))
        );
    }
}
