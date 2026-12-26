use crate::error::CliError;
use std::str::FromStr;

#[derive(Debug)]
pub enum CompileError {
    Parse(String),
    Compile(String),
    BadContext(String),
}
impl std::fmt::Display for CompileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CompileError::Parse(m) => write!(f, "parse: {m}"),
            CompileError::Compile(m) => write!(f, "compile: {m}"),
            CompileError::BadContext(m) => write!(f, "bad-context: {m}"),
        }
    }
}
impl From<CompileError> for CliError {
    fn from(e: CompileError) -> Self {
        CliError::Compile(e.to_string())
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ScriptContext {
    Tap,
    SegwitV0,
}
impl FromStr for ScriptContext {
    type Err = CompileError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "tap" => Ok(Self::Tap),
            "segwitv0" => Ok(Self::SegwitV0),
            _ => Err(CompileError::BadContext(s.into())),
        }
    }
}

/// The deepest `or` nesting handed to the policy compiler (C6). Each nested
/// `or` about doubles the compiler's time and memory (measured: 8 levels
/// answer in under 7 s, 11 do not answer in 60 s), and `Policy::compile` has
/// no bound of its own. `thresh(1,...)` states the same alternatives at no
/// such cost, so deeper policies are refused with that rewrite named. Only
/// `or` multiplies the compiler's work; side-by-side chains add their times
/// (`and`/`thresh` pass one context per child), so under this bound the work
/// grows with the policy's size, not exponentially.
pub const MAX_OR_DEPTH: usize = 8;

/// The most `or` nodes on any root-to-leaf path of `p`.
fn or_depth(p: &miniscript::policy::concrete::Policy<String>) -> usize {
    use miniscript::policy::concrete::Policy;
    match p {
        Policy::And(subs) => subs.iter().map(|s| or_depth(s)).max().unwrap_or(0),
        Policy::Or(subs) => 1 + subs.iter().map(|(_, s)| or_depth(s)).max().unwrap_or(0),
        Policy::Thresh(t) => t.iter().map(|s| or_depth(s)).max().unwrap_or(0),
        _ => 0,
    }
}

/// `or_depth` inside the taproot leaves: `compile_tr` splits root-level `or`
/// and `thresh(1,...)` into separate leaves (miniscript
/// `tapleaf_probability_iter`), so only the nesting inside one leaf counts.
fn leaf_or_depth(p: &miniscript::policy::concrete::Policy<String>) -> usize {
    use miniscript::policy::concrete::Policy;
    match p {
        Policy::Or(subs) => subs
            .iter()
            .map(|(_, s)| leaf_or_depth(s))
            .max()
            .unwrap_or(0),
        Policy::Thresh(t) if t.is_or() => t.iter().map(|s| leaf_or_depth(s)).max().unwrap_or(0),
        other => or_depth(other),
    }
}

fn check_or_depth(depth: usize, what: &str) -> Result<(), CompileError> {
    if depth > MAX_OR_DEPTH {
        return Err(CompileError::Compile(format!(
            "{what} nests {depth} `or`s; the policy compiler's time doubles with each nested \
             `or`, so more than {MAX_OR_DEPTH} is refused rather than left running. Write the \
             alternatives as one thresh(1,...): or(A,or(B,C)) is thresh(1,A,B,C). The device shows no summary when one of the alternatives is itself a compound condition. When an `and` \
             stands between the nested `or`s, thresh(1,...) cannot join them without repeating a \
             key; write the descriptor as a miniscript template instead and give it to md encode."
        )));
    }
    Ok(())
}

/// Fable review I-1: write BIP-388's canonical receive/change tail on every
/// bare placeholder of a policy, `@N` -> `@N/<0;1>/*`. BIP-388: "The `/**` in
/// the placeholder template represents commonly used paths for receive/change
/// addresses, and is equivalent to `/<0;1>/*`." A placeholder that already has
/// a tail (`@N/...`) is left as written.
///
/// Why here and not in the minting parse: md refuses a hand-typed bare `@N`
/// (r1 A2, owner ruling: `@0` names one fixed key, a different wallet from
/// `@0/*`), and that refusal stands. A POLICY carries no derivation at all --
/// `pk(@0)` in a policy means "key 0", not "a fixed key" -- so the compiler
/// gives each key the form BIP-388 calls standard, and its output mints.
fn canonical_tails(expr: &str) -> String {
    static BARE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let re = BARE.get_or_init(|| regex::Regex::new(r"@([0-9]+)(/)?").expect("static regex"));
    re.replace_all(expr, |c: &regex::Captures<'_>| {
        if c.get(2).is_some() {
            c[0].to_string()
        } else {
            format!("@{}/<0;1>/*", &c[1])
        }
    })
    .into_owned()
}

/// A hash in a policy is 32 or 20 bytes of hex. `Policy<String>` takes any
/// text for it and the template prints it back, so anything else is refused.
fn hashes_are_hex(p: &miniscript::policy::concrete::Policy<String>) -> bool {
    use miniscript::policy::concrete::Policy;
    let hex = |s: &str, len: usize| s.len() == len && s.bytes().all(|b| b.is_ascii_hexdigit());
    match p {
        Policy::Sha256(h) => hex(h, 64),
        Policy::Hash256(h) => hex(h, 64),
        Policy::Ripemd160(h) => hex(h, 40),
        Policy::Hash160(h) => hex(h, 40),
        Policy::And(subs) => subs.iter().all(|s| hashes_are_hex(s)),
        Policy::Or(subs) => subs.iter().all(|(_, s)| hashes_are_hex(s)),
        Policy::Thresh(t) => t.iter().all(|s| hashes_are_hex(s)),
        _ => true,
    }
}

/// Compile a high-level Concrete-Policy expression to a BIP-388 wallet-policy
/// template string. A bare `@N` is compiled as `@N/<0;1>/*`
/// ([`canonical_tails`]).
///
/// `expr` is a Concrete-Policy expression with `@N` placeholders (e.g.
/// `or(pk(@0), and(pk(@1), older(144)))`, `thresh(2,pk(@0),pk(@1),pk(@2))`).
/// `ctx` selects the script context — `Tap` for `tr()`, `SegwitV0` for `wsh()`.
///
/// `unspendable_key` is a Tap-context-only fallback hint passed to miniscript's
/// `compile_tr(unspendable_key)`. Two accepted forms (v0.18 Item G CLI guard):
/// `Some("<BIP-341 NUMS H-point hex>")` (the literal x-only hex
/// `50929b...e803ac0`) for explicit NUMS, or `None` to let md-cli auto-supply
/// the BIP-341 NUMS H-point. The CLI dispatch layer rejects any other value
/// (xpub-style descriptor keys, arbitrary x-only hex) with an `Input` refusal (exit 2) noting
/// that those forms are deferred to a future version. The auto-NUMS default
/// is strictly additive — miniscript's extract-first behavior preserves
/// single-key extraction when possible; auto-NUMS only kicks in when no
/// extraction is available (e.g. threshold-multisig). For `SegwitV0`, the
/// parameter is ignored (`wsh()` has no internal-key concept).
pub fn compile_policy_to_template(
    expr: &str,
    ctx: ScriptContext,
    unspendable_key: Option<&str>,
) -> Result<String, CompileError> {
    use miniscript::policy::concrete::Policy;
    if let Some(key) = unspendable_key {
        if matches!(ctx, ScriptContext::SegwitV0) {
            return Err(CompileError::Compile(
                "an internal key is only valid in tap context".into(),
            ));
        }
        if key != crate::parse::template::NUMS_H_POINT_X_ONLY_HEX {
            return Err(CompileError::Compile(
                "the fallback key must be the BIP-341 NUMS point".into(),
            ));
        }
    }
    let expr = canonical_tails(expr);
    let policy: Policy<String> = expr
        .parse()
        .map_err(|e| CompileError::Parse(format!("{e}")))?;
    // Concrete policies store keys as opaque strings, and the compiled
    // template prints them back. Every key must be a whole placeholder: text
    // left around one would ride into the template, and a key that is no
    // placeholder may be a private key or seed words, which must reach no
    // output. Neither refusal repeats what was typed. Weights (e.g. 9@pk) are
    // not keys.
    use miniscript::ForEachKey;
    if !policy.for_each_key(|k| {
        k.starts_with('@')
            && !k.contains(char::is_whitespace)
            && crate::parse::template::lex_placeholders(k)
                .is_ok_and(|occurrences| occurrences.len() == 1)
    }) {
        return Err(CompileError::Parse(
            "invalid key placeholder. Write @N, or @N with its path after it, for example \
             @0/48'/0'/0'/2'/<0;1>/*. Hardened steps end in ', and there is no white space."
                .into(),
        ));
    }
    if !hashes_are_hex(&policy) {
        return Err(CompileError::Parse(
            "invalid hash. sha256() and hash256() take 64 hex characters, ripemd160() and \
             hash160() take 40."
                .into(),
        ));
    }
    match ctx {
        ScriptContext::SegwitV0 => {
            check_or_depth(or_depth(&policy), "the policy")?;
            let ms = policy
                .compile::<miniscript::Segwitv0>()
                .map_err(|e| CompileError::Compile(format!("{e}")))?;
            Ok(format!("wsh({ms})"))
        }
        ScriptContext::Tap => {
            // Auto-NUMS default: when the caller doesn't supply an
            // unspendable_key, fall back to the canonical BIP-341 NUMS
            // H-point. miniscript's compile_tr is "extract-first; fallback
            // second" — so this default is strictly additive: it preserves
            // single-key extraction for policies like pk(@0) and only kicks
            // in when no extraction is possible (e.g. thresh(2,pk,pk,pk)).
            // See SPEC v0.17 § "--unspendable-key accepted forms".
            let unspendable = unspendable_key
                .map(String::from)
                .or_else(|| Some(crate::parse::template::NUMS_H_POINT_X_ONLY_HEX.to_string()));
            check_or_depth(leaf_or_depth(&policy), "a taproot leaf of the policy")?;
            let desc = policy
                .compile_tr(unspendable)
                .map_err(|e| CompileError::Compile(format!("{e}")))?;
            // Upstream `Descriptor::to_string()` (rust-miniscript PR #953,
            // pinned via the workspace `[patch.crates-io]` git rev) now
            // renders non-caterpillar taptrees correctly; the local
            // child-count-stack renderer this replaced is redundant. Upstream
            // still appends a BIP-380 `#checksum` that the old `format!`
            // build never produced, so it is stripped here to keep
            // md1's encode pipeline checksum-free (compile_strips_descriptor_checksum).
            let rendered = desc.to_string();
            Ok(rendered
                .split_once('#')
                .map(|(t, _)| t.to_string())
                .unwrap_or(rendered))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::template::NUMS_H_POINT_X_ONLY_HEX;

    #[test]
    fn compiler_rejects_non_nums_fallback_internally() {
        assert!(compile_policy_to_template("pk(@0)", ScriptContext::Tap, Some("@1")).is_err());
        assert!(
            compile_policy_to_template(
                "pk(@0)",
                ScriptContext::SegwitV0,
                Some(NUMS_H_POINT_X_ONLY_HEX)
            )
            .is_err()
        );
    }

    #[test]
    fn malformed_placeholder_does_not_gain_a_wildcard() {
        for expr in [
            "pk(@0abc)",
            "pk(foo@1)",
            "pk(@0/*abc)",
            "pk(@0 )",
            "pk(@0 abc)",
            "pk(@0/<0;1>/* x)",
            "pk(@0/48 )",
        ] {
            assert!(
                compile_policy_to_template(expr, ScriptContext::Tap, None).is_err(),
                "{expr}"
            );
        }
    }

    /// The path that the refusal above gives as its example compiles, and
    /// white space between the parts of a policy is not white space in a key.
    #[test]
    fn placeholder_refusal_names_a_form_that_compiles() {
        let refusal = compile_policy_to_template("pk(@0 )", ScriptContext::Tap, None)
            .unwrap_err()
            .to_string();
        assert!(refusal.contains("@0/48'/0'/0'/2'/<0;1>/*."), "{refusal}");
        assert_eq!(
            compile_policy_to_template("pk(@0/48'/0'/0'/2'/<0;1>/*)", ScriptContext::Tap, None)
                .unwrap(),
            "tr(@0/48'/0'/0'/2'/<0;1>/*)"
        );
    }

    /// The expected templates below are written with bare `@N` for
    /// readability; the compiler emits each with BIP-388's canonical tail
    /// (`compile_writes_the_canonical_tail_on_a_bare_placeholder` pins that
    /// literally).
    fn tailed(t: &str) -> String {
        canonical_tails(t)
    }

    #[test]
    fn compile_segwitv0_pk() {
        let s = compile_policy_to_template("pk(@0)", ScriptContext::SegwitV0, None).unwrap();
        assert!(s.starts_with("wsh("));
        assert!(s.contains("@0"));
    }

    /// Fable review I-1: a bare `@N` in the policy is emitted in BIP-388's
    /// canonical receive/change form, `@N/<0;1>/*` ("The `/**` in the
    /// placeholder template ... is equivalent to `/<0;1>/*`"), so the
    /// output mints. A placeholder that already has a tail is untouched.
    #[test]
    fn compile_writes_the_canonical_tail_on_a_bare_placeholder() {
        let s = compile_policy_to_template("or(pk(@0),pk(@1/<2;3>/*))", ScriptContext::Tap, None)
            .unwrap();
        assert!(s.contains("@0/<0;1>/*"), "{s}");
        assert!(s.contains("@1/<2;3>/*"), "{s}");
        assert!(!s.contains("@1/<0;1>/*"), "{s}");
        let s = compile_policy_to_template("pk(@10)", ScriptContext::SegwitV0, None).unwrap();
        assert_eq!(s, "wsh(pk(@10/<0;1>/*))");
    }

    /// The hand-typed bare `@N` is still refused at mint (r1 A2): only the
    /// compiler's own output is normalised.
    #[test]
    fn a_hand_typed_bare_placeholder_is_still_refused() {
        let err = crate::parse::template::parse_template("wsh(pk(@0))", &[], &[]).unwrap_err();
        assert!(err.to_string().contains("@0 has no use-site tail"), "{err}");
    }

    #[test]
    fn bad_context() {
        assert!("xpub".parse::<ScriptContext>().is_err());
    }

    /// Assert that what `compile_policy_to_template` emits actually re-parses.
    ///
    /// This is the property that was silently missing: the function returned
    /// `Ok(<malformed string>)` and the failure only surfaced downstream, in
    /// `parse_template`, as `miniscript parse failed: taptree branch must have
    /// 2 children, but found 1`.
    fn compiles_and_reparses(expr: &str) -> String {
        let t = compile_policy_to_template(expr, ScriptContext::Tap, None)
            .unwrap_or_else(|e| panic!("compile failed for {expr}: {e}"));
        crate::parse::template::parse_template(&t, &[], &[]).unwrap_or_else(|e| {
            panic!(
                "compile emitted an unparseable template for {expr}\n  emitted: {t}\n  error:   {e}"
            )
        });
        t
    }

    /// A plain **1-of-5 taproot wallet** — the smallest realistic trigger.
    ///
    /// `compile_tr` builds a taptree whose leaf-depth sequence DECREASES, and
    /// rust-miniscript 13.0.0's `Display` (which this module used to
    /// round-trip through) tracks only the depth change between ADJACENT
    /// leaves, so it emits a flat run of leaves under one brace pair. Fixed
    /// upstream by PR #953, which is merged but in no release through 13.1.0.
    #[test]
    fn compile_thresh_1_of_5_tap_reparses() {
        compiles_and_reparses("thresh(1,pk(@0),pk(@1),pk(@2),pk(@3),pk(@4))");
    }

    /// Right-skewed `or` chain over four keys — the other measured trigger.
    #[test]
    fn compile_or_chain_four_keys_tap_reparses() {
        compiles_and_reparses("or(pk(@0),or(pk(@1),or(pk(@2),pk(@3))))");
    }

    /// The shapes that already worked must keep working — these are
    /// caterpillar trees (leaf depths never decrease), which the buggy
    /// formatter happened to render correctly.
    #[test]
    fn compile_caterpillar_shapes_still_reparse() {
        assert_eq!(
            compiles_and_reparses("or(pk(@0),pk(@1))"),
            tailed("tr(@1,pk(@0))")
        );
        compiles_and_reparses("thresh(1,pk(@0),pk(@1),pk(@2))");
        compiles_and_reparses("or(4@pk(@0),1@or(pk(@1),pk(@2)))");
        compiles_and_reparses("or(1@or(pk(@0),pk(@1)),1@or(pk(@2),pk(@3)))");
    }

    /// Pin the EXACT rendering across the four topology classes, so a
    /// regression shows up as a wrong tree rather than merely a parse failure.
    ///
    /// The classes are chosen from the leaf-depth sequence, which is what
    /// upstream's pre-PR-#953 `Display` used to get wrong (see the workspace
    /// `Cargo.toml` `[patch.crates-io]` comment for that history):
    ///
    /// | policy | leaf depths | class |
    /// |---|---|---|
    /// | `or(pk,pk)` | `[0]` | single bare leaf |
    /// | `thresh(1,pk,pk,pk)` | `[1,1]` | flat pair |
    /// | `or(pk,or(pk,or(pk,pk)))` | `[2,2,1]` | **decreasing** |
    /// | `thresh(1,pk×5)` | `[2,2,2,2]` | **balanced** |
    ///
    /// The last two are the ones that were broken. Expected strings are
    /// checksum-free by construction (no `#`), which doubles as the gate for
    /// `compile_policy_to_template`'s Tap-branch checksum strip: if that strip
    /// were ever dropped, upstream's `Descriptor::to_string()` would append a
    /// BIP-380 `#checksum` and every case here would fail.
    #[test]
    fn tap_template_pins_every_topology_class() {
        let cases = [
            ("or(pk(@0),pk(@1))", "tr(@1,pk(@0))"),
            ("thresh(1,pk(@0),pk(@1),pk(@2))", "tr(@2,{pk(@1),pk(@0)})"),
            (
                "or(pk(@0),or(pk(@1),or(pk(@2),pk(@3))))",
                "tr(@0,{{pk(@3),pk(@2)},pk(@1)})",
            ),
            (
                "thresh(1,pk(@0),pk(@1),pk(@2),pk(@3),pk(@4))",
                "tr(@4,{{pk(@3),pk(@2)},{pk(@1),pk(@0)}})",
            ),
        ];
        for (policy, expected) in cases {
            let got = compile_policy_to_template(policy, ScriptContext::Tap, None)
                .unwrap_or_else(|e| panic!("compile failed for {policy}: {e}"));
            assert_eq!(
                got,
                tailed(expected),
                "wrong taptree rendering for {policy}"
            );
        }
    }

    /// Spike-verified: `pk(@0)` with auto-NUMS default → extract wins → `tr(@0)`.
    #[test]
    fn compile_pk_tap_keypath_only() {
        let s = compile_policy_to_template("pk(@0)", ScriptContext::Tap, None).unwrap();
        assert_eq!(
            s,
            tailed("tr(@0)"),
            "single-key tap should extract @0 as internal key"
        );
    }

    /// Spike-verified: `or(pk(@0),pk(@1))` → miniscript extracts @1 as internal,
    /// puts @0 as a script-path leaf. Auto-NUMS default ignored (extract wins).
    #[test]
    fn compile_or_two_keys_tap() {
        let s = compile_policy_to_template("or(pk(@0),pk(@1))", ScriptContext::Tap, None).unwrap();
        assert_eq!(s, tailed("tr(@1,pk(@0))"));
    }

    /// Spike-verified: `or(pk(@0),and(pk(@1),older(144)))` → inheritance pattern.
    /// Miniscript extracts @0; the and-branch becomes the script-path leaf.
    #[test]
    fn compile_or_pk_and_pk_older_tap() {
        let s = compile_policy_to_template(
            "or(pk(@0),and(pk(@1),older(144)))",
            ScriptContext::Tap,
            None,
        )
        .unwrap();
        assert_eq!(s, tailed("tr(@0,and_v(v:pk(@1),older(144)))"));
    }

    /// Spike-verified: `thresh(2,pk(@0),pk(@1),pk(@2))` → no key extractable;
    /// auto-NUMS default kicks in → `tr(<NUMS>, multi_a(2,@0,@1,@2))`.
    #[test]
    fn compile_thresh_2_of_3_tap_auto_nums() {
        let s =
            compile_policy_to_template("thresh(2,pk(@0),pk(@1),pk(@2))", ScriptContext::Tap, None)
                .unwrap();
        assert_eq!(
            s,
            tailed(&format!(
                "tr({NUMS_H_POINT_X_ONLY_HEX},multi_a(2,@0,@1,@2))"
            ))
        );
    }

    /// Spike-verified: `and(pk(@0),pk(@1))` → no single-key extractable;
    /// auto-NUMS default → `tr(<NUMS>, and_v(v:pk(@0),pk(@1)))`.
    #[test]
    fn compile_and_pk_pk_tap_auto_nums() {
        let s = compile_policy_to_template("and(pk(@0),pk(@1))", ScriptContext::Tap, None).unwrap();
        assert_eq!(
            s,
            tailed(&format!(
                "tr({NUMS_H_POINT_X_ONLY_HEX},and_v(v:pk(@0),pk(@1)))"
            ))
        );
    }

    /// Explicit NUMS override: `pk(@0)` with `--unspendable-key <NUMS>` forces
    /// script-path-only by passing NUMS as the fallback hint. miniscript's
    /// compile_tr extract-first still picks @0 here (the policy has an
    /// extractable key); explicit NUMS is therefore silently ignored.
    /// (Spike pass 2 verified: `pk(@0)` with `Some("NUMS")` → `tr(@0)`.)
    #[test]
    fn compile_pk_tap_explicit_nums_extract_still_wins() {
        let s =
            compile_policy_to_template("pk(@0)", ScriptContext::Tap, Some(NUMS_H_POINT_X_ONLY_HEX))
                .unwrap();
        // Same as auto-NUMS default — extract-first behavior holds.
        assert_eq!(s, tailed("tr(@0)"));
    }

    /// No `#<8-char-checksum>` may reach md1's encode pipeline.
    ///
    /// Since P1 deleted the local `render_tr_template` renderer, the Tap
    /// branch of `compile_policy_to_template` renders via upstream
    /// `Descriptor::to_string()` for every shape — keypath-only (`tr(@0)`)
    /// and taptree alike, both through the same code path — and upstream
    /// DOES append a BIP-380 `#checksum`. This test guards the
    /// `split_once('#')` strip that follows it; `tap_template_pins_every_topology_class`
    /// guards the same strip for taptree shapes via its checksum-free
    /// expected strings.
    #[test]
    fn compile_strips_descriptor_checksum() {
        let s = compile_policy_to_template("pk(@0)", ScriptContext::Tap, None).unwrap();
        assert!(
            !s.contains('#'),
            "compile_policy_to_template output must not include #<checksum>; got {s:?}"
        );
    }
}
