use crate::cmd::partial::{ORIGIN_UNSPECIFIED_MARKER, emit_partial_stderr_note};
use crate::error::CliError;
use crate::format::text;
use std::fmt::Write as _;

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
    let opts = DecodeOpts::partial();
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
    let unres = descriptor.unresolved_origin_indices();
    let partial = !unres.is_empty();

    let md1 = compute_md1_encoding_id(&descriptor)?;
    let tpl = compute_wallet_descriptor_template_id(&descriptor)?;
    // M-2 (funds-relevant): gate the COMPUTATION, not just the output.
    // `compute_wallet_policy_id` calls `expand_per_at_n` internally, which
    // stays strict/fail-closed and would raise `MissingExplicitOrigin` on a
    // partial descriptor — branch BEFORE calling it, never call it under
    // partial.
    let pid: Option<WalletPolicyId> = if partial {
        None
    } else {
        Some(compute_wallet_policy_id(&descriptor)?)
    };

    #[cfg(feature = "json")]
    if json {
        use crate::format::json::{JsonDescriptor, JsonHash, SCHEMA};
        let mut obj = serde_json::Map::new();
        obj.insert("schema".into(), SCHEMA.into());
        obj.insert(
            "descriptor".into(),
            serde_json::to_value(JsonDescriptor::from(&descriptor)).unwrap(),
        );
        obj.insert(
            "md1_encoding_id".into(),
            serde_json::to_value(JsonHash::from(&md1)).unwrap(),
        );
        obj.insert(
            "wallet_descriptor_template_id".into(),
            serde_json::to_value(JsonHash::from(&tpl)).unwrap(),
        );
        if let Some(pid) = &pid {
            obj.insert(
                "wallet_policy_id".into(),
                serde_json::to_value(JsonHash::from(pid)).unwrap(),
            );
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
        let class = if descriptor.is_wallet_policy() {
            crate::output_advisory::OutputClass::WatchOnly
        } else {
            crate::output_advisory::OutputClass::Template
        };
        crate::output_advisory::emit_output_class_advisory(class, &mut std::io::stderr());
        crate::output_advisory::emit_missing_origin_warning(&descriptor, &mut std::io::stderr());
        crate::output_advisory::emit_fingerprint_privacy_note(
            &descriptor,
            false,
            &mut std::io::stderr(),
        );
        if partial {
            emit_partial_stderr_note(&unres, &mut std::io::stderr());
        }
        return Ok(if partial {
            crate::exit::UNVERIFIED
        } else {
            crate::exit::OK
        });
    }
    let _ = json;

    println!("template: {}", text::descriptor_to_template(&descriptor)?);
    if partial {
        println!("{ORIGIN_UNSPECIFIED_MARKER}");
    }
    println!("n: {}", descriptor.n);
    println!("wallet-policy-mode: {}", descriptor.is_wallet_policy());
    println!("md1-encoding-id: {}", text::fmt_md1_id(&md1));
    println!(
        "wallet-descriptor-template-id: {}",
        text::fmt_template_id(&tpl)
    );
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
            for e in &expanded {
                let path = fmt_origin_path(&e.origin_path);
                if missing.contains(&e.idx) {
                    match e.fingerprint {
                        Some(fp) => println!(
                            "  @{}: [{}] (origin path not on the card)",
                            e.idx,
                            fp.iter().fold(String::with_capacity(8), |mut a, b| {
                                let _ = write!(a, "{b:02x}");
                                a
                            })
                        ),
                        None => println!("  @{}: (origin path not on the card)", e.idx),
                    }
                    continue;
                }
                match e.fingerprint {
                    Some(fp) => println!(
                        "  @{}: [{}/{}]",
                        e.idx,
                        fp.iter().fold(String::with_capacity(8), |mut a, b| {
                            let _ = write!(a, "{b:02x}");
                            a
                        }),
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
    let class = if descriptor.is_wallet_policy() {
        crate::output_advisory::OutputClass::WatchOnly
    } else {
        crate::output_advisory::OutputClass::Template
    };
    crate::output_advisory::emit_output_class_advisory(class, &mut std::io::stderr());
    crate::output_advisory::emit_missing_origin_warning(&descriptor, &mut std::io::stderr());
    crate::output_advisory::emit_fingerprint_privacy_note(
        &descriptor,
        false,
        &mut std::io::stderr(),
    );
    if partial {
        emit_partial_stderr_note(&unres, &mut std::io::stderr());
    }
    Ok(if partial {
        crate::exit::UNVERIFIED
    } else {
        crate::exit::OK
    })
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
