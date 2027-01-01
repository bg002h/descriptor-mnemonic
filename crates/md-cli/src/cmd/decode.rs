use crate::cmd::partial::{
    ORIGIN_UNSPECIFIED_MARKER, emit_partial_stderr_note, print_unknown_fields, unless_unknown_field,
};
use crate::error::CliError;
use crate::format::text;
use md_codec::decode::DecodeOpts;

pub fn run(
    strings: &[String],
    in_file: Option<&std::path::Path>,
    json: bool,
) -> Result<u8, CliError> {
    // P3 §6b: argv, `--in FILE` or `-` for stdin. The reader strips mstring
    // display separators (SPEC §3.2) per line, so a grouped or unbroken card
    // both re-ingest through every one of the three.
    let strings = crate::cmd::read_md1_inputs(strings, in_file, "--in")?;
    // P1.1: decode via the partial-allowing entry — a `canonical_origin ==
    // None` dead shape with no explicit origin now decodes (instead of
    // hard-rejecting `MissingExplicitOrigin`); `unresolved_origin_indices()`
    // below tells us whether that happened.
    let mut opts = DecodeOpts::partial();
    // A showing command: a field this release does not know is printed and
    // then refused (exit 2).
    opts.allow_unknown_fields = true;
    let descriptor = crate::cmd::card::read(&strings, opts)?;
    // N1's WARN disposition on the CARD (plan P3 step 2, Acceptance 5). A
    // plate already carrying a shape this cycle newly refuses must still
    // READ, or the refusal has taken away the only tool that could tell its
    // holder what they have. Same predicate and same body as the refusal --
    // only the disposition differs (`crate::parse::reuse`).
    crate::parse::reuse::check_descriptor(&descriptor, crate::parse::reuse::Disposition::Warn)?;
    crate::output_advisory::emit_short_wait_warning(&descriptor, &mut std::io::stderr());
    crate::output_advisory::emit_wallet_notes(
        &descriptor.tree,
        false,
        crate::wallet_notes::Verb::Shows,
        &mut std::io::stderr(),
    );
    let unres = descriptor.unresolved_origin_indices();
    let partial = !unres.is_empty();

    #[cfg(feature = "json")]
    if json {
        use crate::format::json::SCHEMA;
        let mut obj = serde_json::Map::new();
        obj.insert("schema".into(), SCHEMA.into());
        obj.insert(
            "descriptor".into(),
            crate::format::json::card_descriptor(&descriptor),
        );
        if let Some(v) = crate::origin_notes::unstated_json(&descriptor) {
            obj.insert("unstated_origins".into(), v);
        }
        if partial {
            obj.insert(
                "partial".into(),
                serde_json::json!({
                    "reason": "missing_explicit_origin",
                    "unresolved_indices": unres,
                }),
            );
        }
        println!("{}", serde_json::to_string_pretty(&obj).unwrap());
        // bh-md-M5 / bh-md-I8: the no-key warning (JSON path too) and the class note.
        crate::keyless_advisory::emit_card_advisories(&descriptor, &mut std::io::stderr());
        crate::output_advisory::emit_shown_origin_warning(&descriptor, &mut std::io::stderr());
        crate::output_advisory::emit_fingerprint_privacy_note(
            &descriptor,
            false,
            &mut std::io::stderr(),
        );
        if partial {
            emit_partial_stderr_note(&unres, &mut std::io::stderr());
        }
        return unless_unknown_field(
            &descriptor,
            if partial {
                crate::exit::UNVERIFIED
            } else {
                crate::exit::OK
            },
        );
    }
    let _ = json;

    let template = text::descriptor_to_template(&descriptor)?;
    println!("{template}");
    if partial {
        println!("{ORIGIN_UNSPECIFIED_MARKER}");
    }

    print_unknown_fields(&descriptor);

    // F-610: `md encode --experimental` shouts "THE PLATE IS BEARER ACCESS" at
    // the person who MINTS. `md decode` is the verb the RESTORER runs --
    // possibly a different person, years later -- and it said nothing about a
    // spend path that needs no signature. encode.rs:76 names the gap itself:
    // "the card itself carries no record that a flag was used to create it —
    // the operator's memory and this line are the only trace."
    //
    // The key-less path IS visible in the template above, to a reader who can
    // read miniscript. The decode side is where the audience least able to do
    // that is standing.
    //
    // A card on which every way to spend needs a signature gets no line, so
    // this cannot become noise.
    for line in
        crate::keyless_advisory::card_warnings(&descriptor, crate::keyless_advisory::Verb::Decode)
    {
        eprintln!("{line}");
    }
    crate::keyless_advisory::emit_partly_keyed_warning(
        &descriptor,
        crate::keyless_advisory::Verb::Decode,
        &mut std::io::stderr(),
    );
    if let Some(line) = crate::origin_notes::carried_steps_line(&descriptor) {
        eprintln!("{line}");
    }
    // THE ORIGINS, ON STDERR (F-219).
    //
    // The rendered template writes `@0/<0;1>/*` — the per-key origin lives in
    // the payload and does not appear in that text, so an operator restoring a
    // plate reaches for the command named for the job and silently loses the
    // field a SIGNER uses to find its key. `md verify` proves the card carries
    // them; `md inspect` now prints them; and this is the command people
    // actually run.
    //
    // STDERR, not stdout, and deliberately: stdout is the template and is piped
    // into `md verify`, `md encode` and diffs. Adding lines there would break
    // every such pipeline to fix a display problem. This CLI already annotates
    // on stderr — the output-class advisory below is the precedent.
    //
    // NOT a fix for the deeper half: decode's stdout still does not round-trip,
    // because the rendered template omits the origins and re-encodes to a
    // different card. Rendering them inline means threading the resolved
    // origins through the whole normative renderer and rewriting every vector's
    // `.template`, which is a design change and is still filed under F-219.
    emit_origins_stderr(&descriptor, &mut std::io::stderr());
    if descriptor.tlv.unknown.is_empty() {
        crate::output_advisory::emit_output_class_advisory(
            crate::output_advisory::OutputClass::Template,
            &mut std::io::stderr(),
        );
    }
    crate::output_advisory::emit_shown_origin_warning(&descriptor, &mut std::io::stderr());
    crate::output_advisory::emit_fingerprint_privacy_note(
        &descriptor,
        false,
        &mut std::io::stderr(),
    );
    if partial {
        emit_partial_stderr_note(&unres, &mut std::io::stderr());
    }
    unless_unknown_field(
        &descriptor,
        if partial {
            crate::exit::UNVERIFIED
        } else {
            crate::exit::OK
        },
    )
}

/// Write the per-`@N` key origins the card carries, one per line, to `w`.
///
/// Silent when there is nothing to say — a single-key card whose origin is the
/// canonical default, or a descriptor whose keys cannot be expanded, gets no
/// note. A line per invocation that never varies is a line people stop reading.
fn emit_origins_stderr(d: &md_codec::encode::Descriptor, w: &mut impl std::io::Write) {
    use std::fmt::Write as _;
    let Ok(expanded) = md_codec::canonicalize::expand_per_at_n(d) else {
        return;
    };
    if expanded.is_empty() {
        return;
    }
    if expanded.len() == 1
        && expanded[0].fingerprint.is_none()
        && md_codec::canonical_origin::canonical_origin(&d.tree).as_ref()
            == Some(&expanded[0].origin_path)
    {
        return;
    }
    let mut out =
        String::from("note: key origins carried by this card (not shown in the template):\n");
    // md#1: a keyed slot with no origin is shown as having none, never as the
    // master node `m`.
    let missing = crate::output_advisory::keyed_slots_without_origin(d);
    let unstated = crate::origin_notes::unstated_slots(d);
    let standard = crate::origin_notes::unstated_text(d).unwrap_or_default();
    let left_out = crate::output_advisory::fingerprints_without_an_origin(d);
    for e in &expanded {
        if unstated.contains(&e.idx) {
            match e.fingerprint {
                Some(fp) => {
                    let hex = crate::format::text::hex(&fp);
                    let _ = writeln!(out, "  @{}: [{hex}] {standard}", e.idx);
                }
                None => {
                    let _ = writeln!(out, "  @{}: {standard}", e.idx);
                }
            }
            continue;
        }
        if missing.contains(&e.idx) {
            match e
                .fingerprint
                .filter(|_| left_out.iter().all(|(i, _)| *i != e.idx))
            {
                Some(fp) => {
                    let hex = crate::format::text::hex(&fp);
                    let _ = writeln!(out, "  @{}: [{hex}] (origin path not on the card)", e.idx);
                }
                None => {
                    let _ = writeln!(out, "  @{}: (origin path not on the card)", e.idx);
                }
            }
            continue;
        }
        let mut path = String::from("m");
        for c in &e.origin_path.components {
            let _ = write!(path, "/{}{}", c.value, if c.hardened { "'" } else { "" });
        }
        match e.fingerprint {
            Some(fp) => {
                let hex = crate::format::text::hex(&fp);
                let _ = writeln!(
                    out,
                    "  @{}: [{}/{}]",
                    e.idx,
                    hex,
                    path.trim_start_matches("m/")
                );
            }
            None => {
                let _ = writeln!(out, "  @{}: {path}", e.idx);
            }
        }
    }
    // F-595: the origin is on STDERR and the template on STDOUT, so the
    // pasteable half is missing exactly what the next verb needs --
    // `md address --template "$(md decode …)"` fails with "non-canonical
    // wrapper requires explicit origin for @0". The restoring operator has
    // plates, not the original policy file; that is the point of the backup.
    //
    // Naming the flag costs one line and was VERIFIED before being printed:
    // `md address --template <this stdout> --key @0=<xpub> --path m/84'/0'/0'`
    // returned bc1qdukhd56x6vy40sf65mrltzj0p7ydx3h0h48tlhv9kge8n84dueksklvjez.
    //
    // Only when every @N shares ONE origin: `--path` takes a single PATH, so
    // naming it for a card with divergent per-@N origins would be prescribing a
    // remedy that cannot carry them -- the F-581 defect.
    let shared: Vec<&_> = expanded.iter().collect();
    let one_origin = shared
        .first()
        .map(|h| shared.iter().all(|e| e.origin_path == h.origin_path))
        .unwrap_or(false);
    // md#1: never advise `--path m`. An empty origin is either elided on a
    // keyless canonical wrapper (the verbs resolve it themselves) or not on a
    // keyed card at all (and md does not guess it).
    let empty_origin = expanded[0].origin_path.components.is_empty();
    // A card with an unknown field gets no command to run: it would be of
    // another wallet than the card's.
    // Whether the template parses with or without `--experimental`; neither
    // means `md address --template` would refuse it, so no command is printed.
    let experimental = crate::format::text::descriptor_to_template(d)
        .ok()
        .and_then(|template| {
            [false, true].into_iter().find(|&experimental| {
                crate::parse::template::parse_template_ext(
                    &template,
                    &[],
                    &[],
                    experimental,
                    crate::parse::reuse::Disposition::Refuse,
                )
                .is_ok()
            })
        });
    let commandable = one_origin && !empty_origin && d.tlv.unknown.is_empty();
    if let Some(experimental) = experimental.filter(|_| commandable) {
        // `h`, not `'`, and quotes round the blanks: a shell takes the marks
        // out of an unquoted path or template.
        let mut path = String::from("m");
        for c in &expanded[0].origin_path.components {
            let _ = write!(path, "/{}{}", c.value, if c.hardened { "h" } else { "" });
        }
        let mut flags = String::new();
        if experimental {
            flags.push_str(" --experimental");
        }
        // Coin type 1h: test-network keys, and the card names no network.
        if <bitcoin::bip32::DerivationPath as std::str::FromStr>::from_str(&path)
            .is_ok_and(|p| crate::coin_type::coin_type(&p) == Some(1))
        {
            flags.push_str(" --network '<testnet|signet|regtest>'");
        }
        let _ = writeln!(
            out,
            "note: the template above does NOT carry the origin. Verbs that resolve a \
             non-canonical wrapper need it:\n      md address --template '<the line above>' \
             --key '@i=<xpub>' --path {path}{flags}"
        );
    }
    let _ = w.write_all(out.as_bytes());
}
