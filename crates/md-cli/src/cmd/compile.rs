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

    if let Ok(d) = crate::parse::template::parse_template(&template, &[], &[]) {
        if super::encode::check_over_non_key(&d.tree) {
            eprintln!(
                "note: md1 cannot carry this template because c: wraps more than a single key. For a new any-one-of-three segwitv0 wallet, try thresh(1,pk(@0),pk(@1),pk(@2)). This changes the script and addresses. Never substitute it for a funded wallet."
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
