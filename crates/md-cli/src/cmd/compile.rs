use crate::compile::{ScriptContext, compile_policy_to_template};
use crate::error::CliError;

pub fn run(
    expr: &str,
    ctx_str: &str,
    unspendable_key: Option<&str>,
    json: bool,
) -> Result<u8, CliError> {
    let ctx: ScriptContext = ctx_str
        .parse()
        .map_err(|e: crate::compile::CompileError| CliError::Compile(e.to_string()))?;
    let template =
        compile_policy_to_template(expr, ctx, unspendable_key).map_err(CliError::from)?;

    // Read from the template's text: not every template parses as an md1 tree.
    let older: std::collections::BTreeSet<u32> = template
        .split("older(")
        .skip(1)
        .filter_map(|rest| rest.split(')').next()?.parse().ok())
        .collect();
    // A new wallet with a lock that does not wait is refused as `md encode`
    // refuses it (BIP-68 reads the low 16 bits, and bit 22 for the unit).
    if let Some(&v) = older.iter().find(|&&v| v & 0xffff == 0) {
        if v & !(0xffff | (1 << 22)) != 0 {
            return Err(md_codec::Error::RelativeTimelockTruncated {
                written: v,
                enforced: 0,
                units: if v & (1 << 22) != 0 {
                    "512-second units"
                } else {
                    "blocks"
                },
            }
            .into());
        }
        let zero = md_codec::authoring::AuthoringError::ZeroDelay(v);
        return Err(CliError::Refused(zero.to_string()));
    }
    for text in older
        .iter()
        .filter_map(|&v| crate::output_advisory::short_wait_text(v))
    {
        eprintln!("warning: {text} `md encode` refuses to make a card with it.");
    }
    crate::output_advisory::emit_wallet_notes_of_text(&template, &mut std::io::stderr());

    if let Ok(d) = crate::parse::template::parse_template(&template, &[], &[]) {
        if super::encode::check_over_non_key(&d.tree) {
            eprintln!(
                "note: md1 cannot carry this template because c: wraps more than a single key. {}",
                super::encode::CHECK_OVER_NON_KEY_REMEDY
            );
        }
    }

    #[cfg(feature = "json")]
    if json {
        use crate::format::json::SCHEMA;
        let v = serde_json::json!({ "schema": SCHEMA, "template": template, "context": ctx_str });
        println!("{}", serde_json::to_string_pretty(&v).unwrap());
        crate::output_advisory::emit_output_class_advisory(
            crate::output_advisory::OutputClass::Template,
            &mut std::io::stderr(),
        );
        return Ok(0);
    }
    let _ = json;

    println!("{template}");
    crate::output_advisory::emit_output_class_advisory(
        crate::output_advisory::OutputClass::Template,
        &mut std::io::stderr(),
    );
    Ok(0)
}
