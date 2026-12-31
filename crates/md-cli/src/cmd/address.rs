use crate::error::CliError;

pub struct AddressArgs<'a> {
    /// Brian's decision of 2026-11-26: render a card whose policy is not
    /// valid miniscript, with a loud warning (`build::gate_invalid_miniscript`).
    pub allow_invalid_miniscript: bool,
    /// Mirrors `md encode --experimental` (F-547): without it a card
    /// authored with that flag can be verified but never rendered.
    pub experimental: bool,
    pub phrases: &'a [String],
    pub template: Option<&'a str>,
    pub keys: &'a [String],
    pub fingerprints: &'a [String],
    /// Shared origin-path override, mirroring `md encode --path`.
    pub path: Option<&'a str>,
    /// mk1 key-card strings (P2). Non-empty routes to the seating engine.
    pub from_mk1: &'a [String],
    /// Raw `--seat '@i=<chunk-set-id>'` values (A5).
    pub seats: &'a [String],
    pub network: bitcoin::Network,
    pub network_str: &'static str,
    pub chain: u32,
    pub index: u32,
    pub count: u32,
    pub json: bool,
    pub accept_coin_type_mismatch: bool,
    /// V6: a wallet that no tied card names is seated with a warning.
    pub accept_tie_mismatch: bool,
    /// Whether `--network` was typed.
    pub network_given: bool,
}

pub fn run(args: AddressArgs<'_>) -> Result<u8, CliError> {
    // cc1205 md#1: a template render uses md encode's wording of the no-key warning.
    let card_verb = if args.template.is_some() {
        crate::keyless_advisory::Verb::Encode
    } else {
        crate::keyless_advisory::Verb::Decode
    };
    // R9 — checked before either branch below decides what to build; see
    // its own doc comment in cmd::build for why it must run first.
    crate::cmd::build::check_from_mk1_arity(
        args.phrases,
        args.from_mk1,
        false,
        args.template,
        "address",
    )?;

    // P2 — the S row, exactly as on `md descriptor`: the two commands must
    // seat identically or one of them derives a different wallet.
    let mut seating_notes: Vec<String> = Vec::new();
    let mut seated = None;
    let mut filled = Vec::new();
    let descriptor = if args.from_mk1.is_empty() {
        if !args.seats.is_empty() {
            return Err(CliError::Seat(
                "--seat asserts which mk1 key card fills a slot, so it needs \
                 --from-mk1/--from-mk1-file cards to choose among."
                    .into(),
            ));
        }
        crate::cmd::build::build_descriptor(&crate::cmd::build::DescriptorInput {
            experimental: args.experimental,
            phrases: args.phrases,
            template: args.template,
            keys: args.keys,
            fingerprints: args.fingerprints,
            path: args.path,
            network: args.network,
            cmd: "address",
        })?
    } else {
        let seating = crate::seat::run(&crate::seat::SeatingRequest {
            phrases: args.phrases,
            from_mk1: args.from_mk1,
            seats: args.seats,
            network: args.network,
            accept_tie_mismatch: args.accept_tie_mismatch,
            cmd: "address",
        })?;
        seating_notes = seating.notes;
        seated = Some(seating.coin_type_mismatches);
        filled = seating.filled;
        seating.descriptor
    };
    crate::cmd::build::gate_invalid_miniscript(
        &descriptor,
        args.allow_invalid_miniscript,
        "address",
        args.network,
    )?;
    if !descriptor.is_wallet_policy() {
        return Err(CliError::Input(
            "address requires wallet-policy mode (Pubkeys TLV): this card is a keyless \
             TEMPLATE. Supply the matching mk1 key cards with --from-mk1 <STRING> \
             (repeatable) or --from-mk1-file <FILE>, or rebuild the policy with \
             --template <T> --key @i=XPUB."
                .into(),
        ));
    }
    crate::output_advisory::emit_short_wait_warning(&descriptor, &mut std::io::stderr());
    crate::output_advisory::emit_wallet_notes(
        &descriptor.tree,
        args.network != bitcoin::Network::Bitcoin,
        crate::wallet_notes::Verb::Shows,
        &mut std::io::stderr(),
    );
    // md#1 (bug hunt 2026-11-25): addresses do not depend on the origin, but
    // a keyed CARD with none is said so loudly here too (not `--template`).
    if args.template.is_none() {
        crate::output_advisory::emit_missing_origin_warning(&descriptor, &mut std::io::stderr());
    }
    // A key card proves its key's place; a key on the md1 card does not.
    if args.template.is_none() && args.from_mk1.is_empty() {
        if let Some(line) = crate::origin_notes::carried_steps_line(&descriptor) {
            eprintln!("{line}");
        }
    }

    // Collect (chain, index, address) tuples first; then emit text or JSON.
    let mut rows: Vec<(u32, u32, String)> = Vec::with_capacity(args.count as usize);
    for k in 0..args.count {
        let i = args.index.checked_add(k).ok_or_else(|| {
            CliError::Usage(format!(
                "--index + --count overflows u32: {} + {}",
                args.index, args.count
            ))
        })?;
        if i > 0x7fff_ffff {
            return Err(CliError::Input(format!(
                "there is no address with index {i}: the last index of a wallet is 2147483647."
            )));
        }
        let addr = descriptor
            .derive_address(args.chain, i, args.network)?
            .assume_checked();
        rows.push((args.chain, i, addr.to_string()));
    }

    // After every other refusal, before the first output.
    crate::coin_type::gate_wallet(
        &descriptor,
        seated.as_deref(),
        args.template.is_some(),
        args.network,
        args.network_given,
        args.accept_coin_type_mismatch,
    )?;

    #[cfg(feature = "json")]
    if args.json {
        use crate::format::json::SCHEMA;
        let addresses: Vec<serde_json::Value> = rows
            .iter()
            .map(|(c, i, a)| serde_json::json!({ "chain": c, "index": i, "address": a }))
            .collect();
        let mut v = serde_json::json!({
            "schema": SCHEMA,
            "network": args.network_str,
            "addresses": addresses,
        });
        if let Some(f) = crate::origin_notes::filled_json(
            &descriptor,
            &filled,
            crate::origin_notes::SEATING_REMEDY,
        ) {
            v["filled_origins"] = f;
        }
        println!("{}", serde_json::to_string_pretty(&v).unwrap());
        crate::cmd::descriptor::emit_seating_notes(&seating_notes);
        crate::keyless_advisory::emit_card_advisories_as(
            &descriptor,
            card_verb,
            &mut std::io::stderr(),
        );
        return Ok(0);
    }
    let _ = args.json;
    let _ = &filled;

    // md1 records no network (Brian 2026-11-20): name the one these
    // addresses were rendered for, on stderr so stdout stays the bare list.
    if args.template.is_some() {
        eprintln!(
            "note: network {} (--network, default mainnet)",
            args.network_str
        );
    } else {
        eprintln!(
            "note: network {} (--network, default mainnet): an md1 card does not record its network",
            args.network_str
        );
    }
    for (_, _, addr) in &rows {
        println!("{addr}");
    }
    crate::cmd::descriptor::emit_seating_notes(&seating_notes);
    crate::keyless_advisory::emit_card_advisories_as(
        &descriptor,
        card_verb,
        &mut std::io::stderr(),
    );
    Ok(0)
}
