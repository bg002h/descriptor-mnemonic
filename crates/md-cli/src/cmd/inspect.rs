use crate::cmd::partial::{
    ORIGIN_UNSPECIFIED_MARKER, emit_partial_stderr_note, print_unknown_fields, unless_unknown_field,
};
use crate::error::CliError;
use crate::format::text;

use md_codec::chunk::reassemble_with_opts;
use md_codec::decode::{DecodeOpts, decode_md1_string_with_opts};
use md_codec::identity::{
    WalletPolicyId, compute_md1_encoding_id, compute_wallet_descriptor_template_id,
    compute_wallet_policy_id,
};

pub fn run(
    strings: &[String],
    in_file: Option<&std::path::Path>,
    json: bool,
) -> Result<u8, CliError> {
    // P3 §6b: argv, `--in FILE` or `-`; separators stripped on intake (§3.2).
    let strings = crate::cmd::read_md1_inputs(strings, in_file, "--in")?;
    // P1.1: decode via the partial-allowing entry (see `cmd::decode` for the
    // full contract).
    let mut opts = DecodeOpts::partial();
    // A showing command: a field this release does not know is printed and
    // then refused (exit 2).
    opts.allow_unknown_fields = true;
    let descriptor = if strings.len() == 1 {
        decode_md1_string_with_opts(&strings[0], opts)?
    } else {
        let refs: Vec<&str> = strings.iter().map(String::as_str).collect();
        reassemble_with_opts(&refs, opts)?
    };
    // N1's WARN disposition on the CARD (plan P3 step 2, Acceptance 5). A
    // plate already carrying a shape this cycle newly refuses must still
    // READ, or the refusal has taken away the only tool that could tell its
    // holder what they have. Same predicate and same body as the refusal --
    // only the disposition differs (`crate::parse::reuse`).
    crate::parse::reuse::check_descriptor(&descriptor, crate::parse::reuse::Disposition::Warn)?;
    crate::output_advisory::emit_short_wait_warning(&descriptor, &mut std::io::stderr());
    let unres = descriptor.unresolved_origin_indices();
    let partial = !unres.is_empty();

    // With an unknown field no id is printed: it would be of another wallet
    // than the card's.
    let known = descriptor.tlv.unknown.is_empty();
    let ids = if known {
        Some((
            compute_md1_encoding_id(&descriptor)?,
            compute_wallet_descriptor_template_id(&descriptor)?,
        ))
    } else {
        None
    };
    // M-2 (funds-relevant): gate the COMPUTATION, not just the output.
    // `compute_wallet_policy_id` calls `expand_per_at_n` internally, which
    // stays strict/fail-closed and would raise `MissingExplicitOrigin` on a
    // partial descriptor — branch BEFORE calling it, never call it under
    // partial.
    let pid: Option<WalletPolicyId> = if partial || !known {
        None
    } else {
        Some(compute_wallet_policy_id(&descriptor)?)
    };

    // T3: the four bytes by which a key card names this wallet. It takes every
    // key and no path, so a partial card can have one. `Err` is a missing key
    // or a wallet without a computable first address.
    let tie = known.then(|| md_codec::compute_wallet_tie(&descriptor));

    #[cfg(feature = "json")]
    if json {
        use crate::format::json::{JsonHash, SCHEMA};
        let mut obj = serde_json::Map::new();
        obj.insert("schema".into(), SCHEMA.into());
        obj.insert(
            "descriptor".into(),
            crate::format::json::card_descriptor(&descriptor),
        );
        if let Some((md1, tpl)) = &ids {
            obj.insert(
                "md1_encoding_id".into(),
                serde_json::to_value(JsonHash::from(md1)).unwrap(),
            );
            obj.insert(
                "wallet_descriptor_template_id".into(),
                serde_json::to_value(JsonHash::from(tpl)).unwrap(),
            );
        }
        if let Some(pid) = &pid {
            obj.insert(
                "wallet_policy_id".into(),
                serde_json::to_value(JsonHash::from(pid)).unwrap(),
            );
        }
        obj.insert(
            "wallet_tie".into(),
            match &tie {
                Some(Ok(t)) => text::hex(t).into(),
                _ => serde_json::Value::Null,
            },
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

    println!("template: {}", text::descriptor_to_template(&descriptor)?);
    if partial {
        println!("{ORIGIN_UNSPECIFIED_MARKER}");
    }
    println!("n: {}", descriptor.n);
    println!("wallet-policy-mode: {}", descriptor.is_wallet_policy());
    if let Some((md1, tpl)) = &ids {
        println!("md1-encoding-id: {}", text::fmt_md1_id(md1));
        println!(
            "wallet-descriptor-template-id: {}",
            text::fmt_template_id(tpl)
        );
    }
    // THE ORIGINS, IN THE TEXT OUTPUT (F-219).
    //
    // `--json` has carried these all along, as `path_decl`; the text output —
    // the one an operator actually reads off a terminal — did not. The two
    // surfaces disagreed about what the card contains, and the origin is the
    // field a signer uses to FIND its key, so its absence is the difference
    // between a restorable backup and a puzzle.
    //
    // Printed per `@N` rather than as a `Shared`/`Divergent` tag, because that
    // is the question being asked: *where does slot N live?* A reader comparing
    // against a coordinator's key list should not have to know which encoding
    // the card happened to use.
    match md_codec::canonicalize::expand_per_at_n(&descriptor) {
        Ok(expanded) if !expanded.is_empty() => {
            println!("origins:");
            // md#1: a keyed slot with no origin is shown as having none,
            // never as the master node `m`.
            let missing = crate::output_advisory::keyed_slots_without_origin(&descriptor);
            let unstated = crate::origin_notes::unstated_slots(&descriptor);
            let standard = crate::origin_notes::unstated_text(&descriptor).unwrap_or_default();
            let left_out = crate::output_advisory::fingerprints_without_an_origin(&descriptor);
            for e in &expanded {
                let path = fmt_origin_path(&e.origin_path);
                if unstated.contains(&e.idx) {
                    match e.fingerprint {
                        Some(fp) => println!(
                            "  @{}: [{}] {standard}",
                            e.idx,
                            crate::format::text::hex(&fp)
                        ),
                        None => println!("  @{}: {standard}", e.idx),
                    }
                    continue;
                }
                if missing.contains(&e.idx) {
                    match e
                        .fingerprint
                        .filter(|_| left_out.iter().all(|(i, _)| *i != e.idx))
                    {
                        Some(fp) => println!(
                            "  @{}: [{}] (origin path not on the card)",
                            e.idx,
                            crate::format::text::hex(&fp)
                        ),
                        None => println!("  @{}: (origin path not on the card)", e.idx),
                    }
                    continue;
                }
                match e.fingerprint {
                    Some(fp) => println!(
                        "  @{}: [{}/{}]",
                        e.idx,
                        crate::format::text::hex(&fp),
                        path.trim_start_matches("m/")
                    ),
                    None => println!("  @{}: {path}", e.idx),
                }
            }
        }
        // An expansion failure is not this section's error to raise — a dead or
        // pathless card is reported by the markers above, and printing a second
        // complaint here would say the same thing in different words.
        _ => {}
    }
    if let Some(pid) = &pid {
        println!("wallet-policy-id: {}", text::fmt_policy_id(pid));
        println!(
            "wallet-policy-id-fingerprint: {}",
            text::fmt_policy_id_fingerprint(pid)
        );
    }
    match &tie {
        Some(Ok(t)) => println!("wallet-tie: {}", text::hex(t)),
        Some(Err(md_codec::Error::WalletTieKeysMissing { .. })) => {
            println!("wallet-tie: needs every key");
        }
        // Every key, but no address can be worked out from them; or a field
        // this release does not know.
        Some(Err(_)) | None => {}
    }
    print_unknown_fields(&descriptor);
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
    unless_unknown_field(
        &descriptor,
        if partial {
            crate::exit::UNVERIFIED
        } else {
            crate::exit::OK
        },
    )
}

/// Render an `OriginPath` in `m/...` notation.
///
/// Deliberately identical to `format::json::format_origin_path` — the whole
/// point of F-219's fix is that the text and JSON surfaces agree about what a
/// card says, so they must render it the same way. `OriginPath` implements no
/// `Display`, which is why each formats it locally.
fn fmt_origin_path(p: &md_codec::origin_path::OriginPath) -> String {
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
