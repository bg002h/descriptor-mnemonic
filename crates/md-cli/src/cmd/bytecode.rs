use crate::error::CliError;
use md_codec::chunk::reassemble;
use md_codec::decode::decode_md1_string;
use md_codec::encode::encode_payload_unadmitted;

pub fn run(
    strings: &[String],
    in_file: Option<&std::path::Path>,
    json: bool,
) -> Result<u8, CliError> {
    // P3 §6b: argv, `--in FILE` or `-`; separators stripped on intake (§3.2).
    let strings = crate::cmd::read_md1_inputs(strings, in_file, "--in")?;
    let decoded = if strings.len() == 1 {
        decode_md1_string(&strings[0])
    } else {
        let refs: Vec<&str> = strings.iter().map(String::as_str).collect();
        reassemble(&refs)
    };
    // F-594: the comment below says a plate "must still READ, or the refusal has
    // taken away the only tool that could tell its holder what they have". A
    // TEMPLATE card minted without `--path` fails here on "non-canonical wrapper
    // requires explicit origin for @0", while `md decode` reads the same card
    // and reports `origin: «unspecified — supply on restore»`. The card is not
    // corrupt, which is the operator's natural conclusion from a bare codec
    // error, and `md bytecode` has no flag that could supply the origin.
    //
    // Both routes below were RUN before being named: `md decode` on that exact
    // md1 prints the policy, and re-minting the same policy with each key's
    // path after its placeholder produces a card `md bytecode` reads. Never
    // `--path` here: it puts one path on every key.
    let descriptor = decoded.map_err(|e| {
        // The EXIT CODE and the error type do not move -- only the guidance is
        // added, on its own stderr line, so nothing downstream changes.
        if e.to_string().contains("requires explicit origin") {
            eprintln!(
                "md: this card is a TEMPLATE minted without an origin, and a non-canonical \
                 wrapper needs one to resolve.\n      \
                 It is NOT corrupt -- `md decode` reads this same card and shows the origin \
                 as «unspecified — supply on restore». `md bytecode` has no flag that can \
                 supply one, so either:\n      \
                 \x20   md decode {}    # read what it holds\n      \
                 \x20   md encode \"<policy>\"           # with each key's own path after its \
                 placeholder (@N/PATH/<0;1>/*, with ' and not h)",
                strings.join(" ")
            );
        }
        CliError::Codec(e)
    })?;
    // N1's WARN disposition on the CARD (plan P3 step 2, Acceptance 5). A
    // plate already carrying a shape this cycle newly refuses must still
    // READ, or the refusal has taken away the only tool that could tell its
    // holder what they have. Same predicate and same body as the refusal --
    // only the disposition differs (`crate::parse::reuse`).
    crate::parse::reuse::check_descriptor(&descriptor, crate::parse::reuse::Disposition::Warn)?;
    // The card already exists, so the rules for writing a new one do not apply.
    let (bytes, bit_len) = encode_payload_unadmitted(&descriptor)?;
    crate::output_advisory::emit_missing_origin_warning(&descriptor, &mut std::io::stderr());
    crate::output_advisory::emit_fingerprint_privacy_note(
        &descriptor,
        false,
        &mut std::io::stderr(),
    );

    #[cfg(feature = "json")]
    if json {
        use crate::format::json::SCHEMA;
        let hex = crate::format::text::hex(&bytes);
        let v = serde_json::json!({
            "schema": SCHEMA,
            "payload_bits": bit_len,
            "payload_bytes": bytes.len(),
            "hex": hex,
        });
        println!("{}", serde_json::to_string_pretty(&v).unwrap());
        crate::keyless_advisory::emit_card_advisories(&descriptor, &mut std::io::stderr());
        return Ok(0);
    }
    let _ = json;

    println!("payload-bits: {bit_len}");
    println!("payload-bytes: {}", bytes.len());
    print!("hex: ");
    for b in &bytes {
        print!("{b:02x}");
    }
    println!();
    crate::keyless_advisory::emit_card_advisories(&descriptor, &mut std::io::stderr());
    Ok(0)
}
