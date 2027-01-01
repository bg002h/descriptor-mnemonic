use crate::error::CliError;
use crate::parse::keys::{parse_fingerprint, parse_key};
use crate::parse::path::apply_path_override;
use crate::parse::template::{ctx_for_template, parse_template_ext};
use md_codec::encode::encode_payload_unadmitted;

pub struct VerifyArgs<'a> {
    pub strings: &'a [String],
    /// P3 §6b — read the md1 strings from this file instead of argv.
    pub in_file: Option<&'a std::path::Path>,
    pub template: &'a str,
    pub keys: &'a [String],
    pub fingerprints: &'a [String],
    /// Shared origin-path override, mirroring `md encode --path`.
    pub path: Option<&'a str>,
    pub network: bitcoin::Network,
    /// Mirrors `md encode --experimental`.
    ///
    /// Verify must accept every template encode accepts, or a card authored
    /// with the flag becomes unverifiable — which is worse than not authoring
    /// it, because the operator has a plate and no way to check it.
    pub experimental: bool,
}

pub fn run(args: VerifyArgs<'_>) -> Result<u8, CliError> {
    // P3 §6b: argv, `--in FILE` or `-`; separators stripped on intake (§3.2).
    let strings = crate::cmd::read_md1_inputs(args.strings, args.in_file, "--in")?;
    let decoded = crate::cmd::card::read(&strings, md_codec::decode::DecodeOpts::default())?;
    let ctx = ctx_for_template(args.template);
    let parsed_keys = args
        .keys
        .iter()
        .map(|k| parse_key(k, ctx, args.network))
        .collect::<Result<Vec<_>, _>>()?;
    let parsed_fps = args
        .fingerprints
        .iter()
        .map(|s| parse_fingerprint(s))
        .collect::<Result<Vec<_>, _>>()?;
    crate::parse::keys::refuse_repeated_bare_slot_bindings(&parsed_keys, &parsed_fps)?;
    // N1's WARN disposition, not REFUSE. `verify` READS: an operator holding a
    // legacy plate that carries a shape this cycle newly refuses must still be
    // able to check it, or the refusal has taken away the only tool that could
    // tell them what they have (SPEC_mdcli_mini.md N1 "Verb dispositions", and
    // Acceptance 5 -- such plates exist, `tests/fixtures/n1/`).
    let mut expected = parse_template_ext(
        args.template,
        &parsed_keys,
        &parsed_fps,
        args.experimental,
        crate::parse::reuse::Disposition::Warn,
    )?;
    crate::parse::reuse::warn_one_key_in_two_slots(&decoded);
    // C-1 of the pre-release review: a template with a step below its key is of
    // another wallet than it seems. An `OK` would vouch for a card made from it.
    crate::cmd::build::refuse_typed_steps_below_a_key(args.template, &parsed_keys)?;
    // Mirrors `md encode --path`; see cmd/address.rs for why a verify without it
    // cannot reach a non-canonical wrapper at all.
    let replaced = apply_path_override(&mut expected, args.path, args.template, args.network)
        .map_err(|e| crate::parse::path::with_old_name(e, args.path, args.network))?;
    if args.path.is_some() {
        let refuse = crate::cmd::build::refuse_steps_that_path_drops;
        refuse(args.template, &expected, &parsed_keys)?;
    }
    for line in replaced {
        eprintln!("{line}");
    }
    crate::cmd::build::refuse_path_below_a_key(&expected, &parsed_keys)?;
    // md#1 (bug hunt 2026-11-25): `md encode` writes a keyed card's missing
    // canonical origin explicitly, so the template is expanded the same way
    // before comparing. A keyless template is unchanged.
    if args.path.is_none() {
        let filled = crate::cmd::encode::fill_canonical_origins(&mut expected, args.network);
        // bh1125-r1-m4: refuse a filled path the key's header contradicts, and
        // name the one md filled in. A path the user wrote is not judged here.
        let filled_keys: Vec<_> = parsed_keys
            .iter()
            .filter(|k| filled.contains(&k.i))
            .cloned()
            .collect();
        crate::cmd::encode::refuse_key_origin_contradiction(&expected, &filled_keys, &filled)?;
        if let Some(line) = crate::origin_notes::filled_in_verify_line(&expected, &filled) {
            eprintln!("{line}");
        }
    }
    // F-639 (F-449 stage 2): verify COMPARES two serialisations and mints
    // nothing, so neither side goes through mint-time admission policy --
    // the comment above says the same of the parse. A mint rule must never
    // decide whether an engraved card can be checked (the 2026-09-19 class,
    // `md_codec::encode::encode_payload_for_identity`). Structural errors
    // still surface: they come from the writers, not the policy.
    let (decoded_bytes, decoded_bits) = encode_payload_unadmitted(&decoded)?;
    let (expected_bytes, expected_bits) = encode_payload_unadmitted(&expected)?;
    // A legacy interpretation must be visible even when the bytes match.
    if crate::parse::template::has_implied_range(args.template) {
        eprintln!(
            "warning: verify used an implied trailing /* for each placeholder without a wildcard. \
             A match compares the ranged wallet, not a fixed key."
        );
    }
    crate::output_advisory::emit_missing_origin_warning(&decoded, &mut std::io::stderr());
    if decoded_bytes != expected_bytes || decoded_bits != expected_bits {
        // --path replaces every slot. Never suggest clearing an existing origin.
        if args.path.is_none()
            && decoded.is_wallet_policy()
            && crate::output_advisory::keyed_slots_without_origin(&decoded).len()
                == usize::from(decoded.path_decl.n)
        {
            let how = if crate::parse::path::template_states_a_path(args.template) {
                "take every path out of the template and pass --path m to verify"
            } else {
                "pass --path m to verify"
            };
            eprintln!(
                "note: this keyed card records no origin paths. To compare the stored \
                 representation, {how}. A match does not recover the signing path."
            );
        }
        // F-582: the message named two numbers and no cause, and the most
        // common cause is a flag the operator simply did not repeat.
        // Fingerprints are PART OF THE PAYLOAD, so verifying a plate minted
        // with `--fingerprint` against a template without it mismatches on
        // size -- on a plate set that is perfectly correct.
        //
        // The failure mode is the reaction, not the message: the operator who
        // makes verification pass by re-minting WITHOUT --fingerprint gets a
        // set two gates bless and a third had already condemned as unseatable.
        // So the hint points at the template side, never at re-minting.
        let lacking = card_holds_more(&decoded, &expected);
        let more;
        let hint = if lacking.iter().any(|(what, _)| *what != "fingerprints") {
            let whats: Vec<&str> = lacking.iter().map(|(what, _)| *what).collect();
            let hows: Vec<&str> = lacking.iter().map(|(_, how)| *how).collect();
            more = format!(
                "\n      The card holds {}, and the command gives none. Give the SAME ones to \
                 verify: {}. Do not make the card again without them to make this pass: that is \
                 another card.",
                whats.join(" and "),
                hows.join("; ")
            );
            more.as_str()
        } else if !lacking.is_empty() {
            "\n      The card is LARGER than the template. Fingerprints are part of the \
             payload, and none were given here: if this plate was minted with \
             --fingerprint, pass the SAME values to verify. Do not re-mint without \
             them to make this pass -- that is a different wallet, and its keys may \
             not be seatable."
        } else if let Some(only_parents) = only_parents_differ(&decoded, &expected) {
            more = only_parents;
            more.as_str()
        } else if decoded_bytes.len() == expected_bytes.len() && decoded_bits == expected_bits {
            // F-606: when only the CONTENT differs the message read
            // "expected 1447-bit payload, got 1447-bit (181 vs 181 bytes)" --
            // it offered two identical numbers as its evidence, at exactly the
            // moment the operator is standing over a plate and a descriptor
            // wanting to know WHICH field drifted. The verdict was right; the
            // evidence was vacuous.
            //
            // The first differing byte is the cheapest true thing available
            // here, and it localises the drift without decoding either side
            // again.
            let at = decoded_bytes
                .iter()
                .zip(expected_bytes.iter())
                .position(|(a, b)| a != b);
            match at {
                Some(i) => &format!(
                    "\n      Same SIZE, different CONTENT -- the byte counts above are not the \
                     difference. First byte that differs: offset {i} (template {:#04x}, card \
                     {:#04x}). A changed digest, key or path shows up exactly like this.",
                    expected_bytes[i], decoded_bytes[i]
                ),
                // Equal length, equal bytes, unequal bits: the tail bit-count
                // differs. Naming it beats repeating the byte counts.
                None => {
                    "\n      Same bytes and same size: the payloads differ only in their \
                         trailing BIT count."
                }
            }
        } else {
            ""
        };
        // N1 (MD-07): a named --path now follows the network, so a card made by an
        // earlier md may hold the coin-0 path. Say so after the MISMATCH line.
        let coin_note = args
            .path
            .and_then(|p| {
                let states = crate::parse::path::template_states_a_path(args.template);
                crate::parse::path::named_path_note(p, args.template, args.network, states)
            })
            .map(|n| format!("\n{n}"))
            .unwrap_or_default();
        return Err(CliError::Mismatch(format!(
            "expected {expected_bits}-bit payload, got {decoded_bits}-bit ({} vs {} bytes){hint}{coin_note}",
            expected_bytes.len(),
            decoded_bytes.len()
        )));
    }
    crate::output_advisory::emit_wallet_notes(
        &decoded.tree,
        args.network != bitcoin::Network::Bitcoin,
        crate::wallet_notes::Verb::Shows,
        &mut std::io::stderr(),
    );
    // The `OK` says that card and template agree, not that the wallet is safe.
    for line in
        crate::keyless_advisory::card_warnings(&decoded, crate::keyless_advisory::Verb::Decode)
    {
        eprintln!("{line}");
    }
    println!("OK");
    let keyed: Vec<u8> = parsed_keys.iter().map(|k| k.i).collect();
    for line in crate::coin_type::keyed_slot_mismatches(&expected, &keyed, args.network)
        .iter()
        .map(|m| m.verify_warning(args.network))
    {
        eprintln!("{line}");
    }
    Ok(0)
}

/// The hint for a card that differs from the command in nothing but the parent
/// fingerprints of its keys.
fn only_parents_differ(
    card: &md_codec::Descriptor,
    command: &md_codec::Descriptor,
) -> Option<String> {
    let (mut of_card, mut of_command) = (card.clone(), command.clone());
    let mut unknown = false;
    let mut lines = Vec::new();
    for ((i, a), (_, b)) in of_card
        .tlv
        .pubkeys
        .iter_mut()
        .flatten()
        .zip(of_command.tlv.pubkeys.iter_mut().flatten())
    {
        if a.parent_fingerprint != b.parent_fingerprint {
            unknown |= a.parent_fingerprint == [0; 4];
            lines.push(format!(
                "@{i} (card {}, command {})",
                crate::format::text::hex(&a.parent_fingerprint),
                crate::format::text::hex(&b.parent_fingerprint)
            ));
        }
        a.parent_fingerprint = b.parent_fingerprint;
    }
    if lines.is_empty() || of_card != of_command {
        return None;
    }
    Some(format!(
        "\n      Only the parent fingerprint of a key differs: {}. The keys, the paths and the \
         addresses are the same, the xpub text is not.{}",
        lines.join(", "),
        if unknown {
            " 00000000 means that it was not known when the card was made."
        } else {
            ""
        }
    ))
}

/// What the card holds and the command does not give, each with the way to give
/// it.
fn card_holds_more(
    card: &md_codec::Descriptor,
    given: &md_codec::Descriptor,
) -> Vec<(&'static str, &'static str)> {
    let paths = |d: &md_codec::Descriptor| {
        (0..d.n).any(|i| md_codec::validate::recorded_origin(d, i).is_some())
    };
    let some = |n: Option<usize>| n.unwrap_or(0) > 0;
    let keys = |d: &md_codec::Descriptor| some(d.tlv.pubkeys.as_ref().map(Vec::len));
    let fps = |d: &md_codec::Descriptor| some(d.tlv.fingerprints.as_ref().map(Vec::len));
    [
        (keys(card) && !keys(given), "keys", "--key '@i=<xpub>'"),
        (
            fps(card) && !fps(given),
            "fingerprints",
            "--fingerprint '@i=<8 hex>'",
        ),
        (
            paths(card) && !paths(given),
            "paths",
            "each path after its placeholder in the template (@i/PATH/<0;1>/*, with ' and not h)",
        ),
    ]
    .into_iter()
    .filter_map(|(lacks, what, how)| lacks.then_some((what, how)))
    .collect()
}

#[test]
fn known_card_parent_needs_no_zero_explanation() {
    use crate::parse::{keys::parse_key, template::parse_template};
    let key = parse_key("@0=tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M",crate::parse::keys::ScriptCtx::SingleSig, bitcoin::Network::Signet).unwrap();
    let mut card = parse_template("wpkh(@0/<0;1>/*)", &[key], &[]).unwrap();
    card.tlv.pubkeys.as_mut().unwrap()[0].1.parent_fingerprint = [1; 4];
    let mut command = card.clone();
    command.tlv.pubkeys.as_mut().unwrap()[0]
        .1
        .parent_fingerprint = [0; 4];
    assert!(
        !only_parents_differ(&card, &command)
            .unwrap()
            .contains("00000000 means")
    );
}
