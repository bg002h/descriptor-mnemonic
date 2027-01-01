use crate::error::CliError;

/// BIP-341 §"Constructing and spending Taproot outputs" NUMS H-point — the
/// canonical x-only public key with no known discrete log. Used as the
/// taproot internal key when a descriptor has no extractable single-key
/// spend. v0.30 encodes this via the explicit `Body::Tr { is_nums: true, .. }`
/// flag per SPEC §7: when the descriptor's `tr()` internal key is exactly
/// this value, encoders MUST set `is_nums = true`. v0.18's reserved-sentinel
/// `key_index = n` scheme was replaced in v0.30 by a 1-bit in-band flag.
///
/// Lives in `parse/template.rs` (unconditional) rather than `compile.rs`
/// (feature-gated `cli-compiler`) so it is available to all consumers
/// (`format/text.rs` rendering, `walk_tr` recognition, plus `compile.rs`
/// when the feature is enabled).
pub(crate) const NUMS_H_POINT_X_ONLY_HEX: &str =
    "50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0";
use bitcoin::bip32::DerivationPath;
use regex::Regex;
use std::str::FromStr;
use std::sync::OnceLock;

/// One occurrence of a `@i/...` placeholder in the raw template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceholderOccurrence {
    pub i: u8,
    pub origin_path: Option<DerivationPath>,
    pub multipath_alts: Vec<u32>,
    pub wildcard_hardened: bool,
}

/// The `@i/...` suffix set that ENDS a placeholder. A consumed placeholder is
/// always followed by a descriptor terminator, a separator, or end-of-input;
/// anything else is unconsumed path residue. Shared by the `/**` desugaring
/// below and M5's residue reject, so the two cannot disagree about where a
/// placeholder stops.
fn terminates_placeholder(next: Option<char>) -> bool {
    match next {
        None => true,
        Some(c) => matches!(c, ')' | ',' | '}') || c.is_whitespace(),
    }
}

/// BIP-388 §"Key placeholders" defines `/**` as shorthand for `/<0;1>/*`.
/// Rewrite it to that canonical spelling BEFORE anything else reads the
/// input — a TEMPLATE's `@i` placeholder here, and (R6,
/// `design/SPEC_mdcli_mini.md`) a CONCRETE descriptor's key expression in
/// `decompose::parse_descriptor`, which read `@0/**` fine on `md encode`
/// while refusing the identical shorthand on a wallet's own exported
/// descriptor (`md-decompose-rejects-double-wildcard-input`) — "reuse the
/// shipped desugar" was false, because this function was anchored on `@i`
/// alone and is a NO-OP on a bare xpub.
///
/// WHY IT WAS REFUSED (the template side). `@0/**` used to error with
/// "derivation steps after the multipath group are not representable in
/// md1" — a message wrong on its face, since `/**` carries no derivation
/// steps and no multipath group. It was a LEXER ACCIDENT: the placeholder
/// regex's group 4 (`/\*(?:'|h)?`) consumed `/*` and left the second `*` as
/// unconsumed residue, so M5's post-multipath residue check fired on a
/// template that has no multipath group at all.
///
/// WHY DESUGAR RATHER THAN TEACH THE REGEXES. Two regexes read a template —
/// the lexer's, which decides the recorded `UseSitePath`, and
/// `substitute_synthetic`'s, which decides what miniscript parses. They
/// already carry a standing "keep these in sync" obligation, and a card
/// whose use-site path and structural tree disagree is exactly the
/// divergence class M5's belt exists to catch. Rewriting the text once,
/// upstream of both, makes `@i/**` mint BYTE-IDENTICAL output to
/// `@i/<0;1>/*` by CONSTRUCTION rather than by two patterns continuing to
/// agree. **R6 extends the same argument to the two CALLERS rather than to
/// the two REGEXES inside one caller**: [`desugar_double_wildcard`] and
/// [`desugar_double_wildcard_descriptor`] share ONE core
/// ([`rewrite_double_wildcard`]) and differ ONLY in which anchor pattern
/// they hand it — a template's `@\d+`, or a concrete descriptor's `xpub`/
/// `tpub` extended-key token — so there is still nothing to keep in sync.
///
/// SCOPE: only a `/**` that ENDS the key expression is sugar. `@0/**/0` and
/// `@0/**'` are not BIP-388 forms and are left alone, so the residue reject
/// (template side) or rust-miniscript's own parser (descriptor side) still
/// refuses them rather than a rewrite quietly turning them into something
/// that parses. This is why the anchor is NOT dropped in favour of matching
/// a bare `/**` anywhere: an UNANCHORED regex would also rewrite
/// `@0/<0;1>/**` into the malformed double-multipath `@0/<0;1>/<0;1>/*`,
/// because `(?:/\d+'?)*` can match ZERO steps and let the search restart
/// right at the `/**` — measured while drafting this function. The anchor
/// is what forces the match to start at the key expression's true
/// beginning, so anything between it and `/**` that is NOT a plain
/// (optionally hardened) numeric step — a multipath group, in particular —
/// makes the WHOLE match fail rather than being silently skipped.
fn desugar_double_wildcard(template: &str) -> std::borrow::Cow<'_, str> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| wildcard_regex(r"@\d+"));
    rewrite_double_wildcard(template, re)
}

/// R6's second front-end: the SAME desugar, anchored on a concrete
/// descriptor's key expression — an `xpub`/`tpub` extended-key token
/// (BIP-380 descriptors never write the SLIP-132 `ypub`/`zpub` family; those
/// are a wallet-UI convention, not descriptor grammar) — instead of a
/// template's `@i`. An origin bracket, if present, is simply copied
/// unchanged as part of the untouched prefix: the anchor only needs to find
/// where the KEY's own derivation-path suffix begins, and that is always
/// the extended key itself, bracket or not.
pub(crate) fn desugar_double_wildcard_descriptor(descriptor: &str) -> std::borrow::Cow<'_, str> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| wildcard_regex(r"[xt]pub[1-9A-HJ-NP-Za-km-z]*"));
    rewrite_double_wildcard(descriptor, re)
}

/// Build a `/**`-desugar regex for the given key-expression ANCHOR: the
/// anchor, then zero or more numeric (optionally hardened) derivation
/// steps, then the literal `/**`.
fn wildcard_regex(anchor: &str) -> Regex {
    Regex::new(&format!(r"{anchor}(?:/\d+'?)*/\*\*")).expect("static regex compiles")
}

/// The shared desugar core both front-ends call: find every ANCHORED span
/// ending in `/**` that terminates its key expression ([`terminates_placeholder`],
/// shared with the residue reject so the two cannot disagree about where a
/// placeholder stops), and rewrite `/**` to `/<0;1>/*` in place.
fn rewrite_double_wildcard<'a>(text: &'a str, re: &Regex) -> std::borrow::Cow<'a, str> {
    if !text.contains("**") {
        return std::borrow::Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len() + 8);
    let mut last = 0usize;
    for m in re.find_iter(text) {
        if !terminates_placeholder(text[m.end()..].chars().next()) {
            continue;
        }
        out.push_str(&text[last..m.start()]);
        out.push_str(
            m.as_str()
                .strip_suffix("/**")
                .expect("the regex matches only spans ending in `/**`"),
        );
        out.push_str("/<0;1>/*");
        last = m.end();
    }
    if last == 0 {
        return std::borrow::Cow::Borrowed(text);
    }
    out.push_str(&text[last..]);
    std::borrow::Cow::Owned(out)
}

/// The placeholder lexer regex [`lex_placeholders`] uses (shared with the
/// bug hunt 2026-11-25 md#3 wildcard checks so the two cannot disagree).
fn placeholder_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        // Captures:
        //   1: @i index digits
        //   2: optional origin path (e.g. "/48'/0'/0'/2'")
        //   3: optional multipath body — captured PERMISSIVELY (`[^>]*`)
        //      whenever a `/<…>` delimiter is present, then STRICTLY validated
        //      in the parse loop below.
        //   4: wildcard with optional hardening (e.g. "*", "*'", "*h")
        //
        // H13 (cycle-1) + C1 fix (impl-review round-1): a PRESENT `<…>`
        // multipath delimiter is MUST-be-valid. A prior strict-alternation
        // capture inside the OPTIONAL group skip-matched empty on a malformed
        // body (e.g. `<0'';1>`, `<0'h;1>`) — the placeholder then lexed as if
        // there were no multipath, and the residual `<…>` got silently stripped
        // downstream, SILENTLY COLLAPSING to a bare `/*` single-path key
        // (wrong-address / un-restorable). Capturing the body permissively
        // guarantees the validator below SEES every present body and can REJECT
        // it (typed `TemplateParse`) — covering hardened (`<0';1'>`), malformed
        // double-marker (`<0'';1>`), and any other non-`[0-9;]` residue, while
        // still ACCEPTING valid `<0;1>` / `<0;1;2>`. A hardened multipath is
        // un-derivable on an xpub (BIP-32), so it can NEVER fail open.
        // Group 2 accepts BOTH hardening spellings (`'` and `h`) so an
        // h-spelled origin step is CONSUMED here rather than left as
        // unconsumed residue — see the h-spelling refusal immediately below,
        // which is what actually rejects it. Before this widening, `/48h`
        // fell through to M5's residue check and drew an unrelated
        // "derivation steps after the multipath group" complaint (SPEC P1
        // r2 M4, the F-420 class): the message named a multipath group that
        // did not exist. Widening the capture lets the origin-path block see
        // the WHOLE step text and refuse it BY NAME, pointing at the `'`
        // requirement, instead of misdirecting through M5.
        Regex::new(r"@(\d+)((?:/\d+(?:'|h)?)*)(?:/<([^>]*)>)?(/\*(?:'|h)?)?")
            .expect("static regex compiles")
    })
}

/// A legacy comparison assumes a range if the placeholder omitted its
/// wildcard. Use the same token and wildcard grammar as the mint check.
pub(crate) fn has_implied_range(template: &str) -> bool {
    placeholder_regex()
        .captures_iter(&desugar_double_wildcard(template))
        .any(|c| c.get(4).is_none())
}

/// Bug hunt 2026-11-25 md#3 and r1 A2 (owner ruling 2026-11-25): REFUSE,
/// when minting, a placeholder with no trailing wildcard. With a multipath
/// group (`@0/<0;1>`) that is two FIXED keys; with no use-site tail at all
/// (`@0`, `@0/84'/0'/0'`) it is one fixed key. Either way it is a different
/// wallet from the ranged form an md1 card records (`@0/<0;1>/*`, `@0/*`): the
/// use-site block cannot hold a fixed key (see `md_codec::use_site_path`), and
/// `md decompose` refuses the same shape on a concrete descriptor. Called
/// only under the minting disposition, so reading verbs and existing cards
/// (including bare-`@N` cards minted before A2 as `/*`) are unaffected.
pub(crate) fn refuse_placeholder_without_wildcard(template: &str) -> Result<(), CliError> {
    let desugared = desugar_double_wildcard(template);
    for c in placeholder_regex().captures_iter(&desugared) {
        if c.get(4).is_some() {
            continue;
        }
        let i = &c[1];
        return Err(CliError::Unsupported(match c.get(3) {
            Some(m) => {
                let alts = m.as_str();
                format!(
                    "@{i} has use-site `/<{alts}>` with no trailing `/*`, which an md1 card \
                     cannot hold: the card records every key as ranged, so this \
                     template would describe `@{i}/<{alts}>/*`, a different wallet. Write \
                     `@{i}/<{alts}>/*` if that is the wallet you mean."
                )
            }
            None => format!(
                "@{i} has no use-site tail, which an md1 card cannot hold: the card records \
                 every key as ranged, so the template would describe \
                 `@{i}/*`, a different wallet from the single key `@{i}` names. Write \
                 `@{i}/<0;1>/*` for a receive and change pair, or `@{i}/*` for one ranged \
                 chain."
            ),
        }));
    }
    Ok(())
}

/// Pass A: extract every `@i/...` placeholder from the raw template string.
pub fn lex_placeholders(template: &str) -> Result<Vec<PlaceholderOccurrence>, CliError> {
    // BIP-388 `/**` sugar, resolved before ANY other pass reads the template.
    let desugared = desugar_double_wildcard(template);
    let template: &str = &desugared;
    let re = placeholder_regex();

    // REFUSE a descriptor-style origin PREFIX before it can confuse anyone.
    //
    // md templates carry a key's origin AFTER the placeholder — `@0/48'/0'/0'/2'`
    // — captured by group 2 above. A caller who writes the DESCRIPTOR form
    // instead, `[fingerprint/48'/0'/0'/2']@0/…`, is not using this syntax at all.
    //
    // Without this check the prefix survives placeholder substitution, miniscript
    // parses it as a real origin, and the failure surfaces far downstream in
    // `lookup_key` as `internal: synthetic key [fingerprint not found in key map`
    // — because splitting the rendered key on '/' lands inside the origin path.
    // That message is actively misleading: `internal:` reads as a tool bug rather
    // than a rejected input, and it appears only AFTER md has rendered the
    // descriptor correctly, so everything looks right up to the failure. It cost
    // a downstream consumer a wrong conclusion — that md could not encode
    // divergent origins at all — when the capability was there all along.
    //
    // NOT "helpfully" accepted. Stripping the bracket would make md encode the
    // template with the origins SILENTLY DROPPED (`path_decl` comes back empty),
    // turning a loud wrong-syntax error into a quiet wrong-policy on an encoder
    // that describes where money lives. Refusing is the safe direction.
    static BRACKETED_ORIGIN: OnceLock<Regex> = OnceLock::new();
    let bracketed = BRACKETED_ORIGIN
        .get_or_init(|| Regex::new(r"\[([^\]]*)\]@(\d+)").expect("static regex compiles"));
    if let Some(c) = bracketed.captures(template) {
        let inner = &c[1];
        let i = &c[2];
        // Echo the caller's OWN path back rather than a canned BIP-48 one: a
        // hardcoded `48'/0'/0'/2'` is wrong guidance for a wpkh or tr template
        // and invites pasting a path the caller did not mean.
        //
        // A descriptor prefix is `[FINGERPRINT/path]`, so split the fingerprint
        // off before suggesting the remainder. No '/' means the bracket is a
        // bare fingerprint and there is no path to echo.
        let (fp, path) = match inner.split_once('/') {
            Some((fp, path)) => (fp, Some(path)),
            None => (inner, None),
        };
        let suggestion = match path {
            Some(p) => format!("`@{i}/{}/…`", p.replace(['h', 'H'], "'")),
            None => format!("`@{i}/<origin path>/…`"),
        };
        // Name the fingerprint half explicitly. A reader who moves only the path
        // silently abandons the fingerprint the bracket also carried — md models
        // it separately, so it does NOT travel with the origin.
        return Err(CliError::TemplateParse(format!(
            "@{i} carries a descriptor-style origin prefix `[{inner}]`; md \
             templates take the origin AFTER the placeholder — write \
             {suggestion} (per-key origins may differ; that is how a Divergent \
             path declaration is expressed). The fingerprint `{fp}` is NOT part \
             of the template: pass it as `--fingerprint @{i}={fp}`."
        )));
    }

    let mut out = Vec::new();
    for caps in re.captures_iter(template) {
        let i: u8 = caps[1].parse().map_err(|_| {
            CliError::TemplateParse(format!("@i index out of range: @{}", &caps[1]))
        })?;
        let origin_path = if let Some(m) = caps.get(2) {
            let s = m.as_str();
            if s.is_empty() {
                None
            } else {
                // H-SPELL refusal (SPEC P1 r2 M4 / the F-420 class): md's
                // INLINE TEMPLATE origin syntax accepts only the `'`
                // hardened spelling. `h` is refused BY NAME here, pointing
                // at the `'` requirement, rather than reaching
                // `DerivationPath::from_str` below — which, unlike this
                // syntax, DOES accept `h` (see `parse_key_with_origin`'s
                // doc comment: it inherits `bitcoin::bip32::ChildNumber
                // ::from_str`'s BIP-380 leniency for the `--key
                // @i=[fp/path]xpub` bracket form). The two syntaxes are
                // deliberately not required to agree: this is a template
                // placeholder origin, not a `--key` origin bracket.
                if let Some(step) = s.split('/').find(|step| step.ends_with('h')) {
                    return Err(CliError::TemplateParse(format!(
                        "@{i} origin step `{step}` uses `h` hardening; md's inline \
                         template origin syntax requires the `'` spelling — write \
                         `{}'` (the `--key @i=[fp/path]xpub` origin-notation form \
                         accepts either spelling; this is a template placeholder \
                         origin, not that form)",
                        step.trim_end_matches('h')
                    )));
                }
                Some(
                    DerivationPath::from_str(s.trim_start_matches('/')).map_err(|e| {
                        CliError::TemplateParse(format!("@{i} origin path `{s}`: {e}"))
                    })?,
                )
            }
        } else {
            None
        };
        let multipath_alts = if let Some(m) = caps.get(3) {
            // C1 fix: the body is captured PERMISSIVELY, so a PRESENT `<…>` is
            // validated STRICTLY here. Every `;`-split alternative MUST be a
            // bare, non-empty unsigned integer with NO hardened marker and no
            // stray residue. This single robust check rejects hardened
            // (`<0';1'>`), malformed double-marker (`<0'';1>`, `<0'h;1>`,
            // `<0h';1>`), and any other non-`[0-9;]` residue — fail-closed and
            // loud — while accepting valid `<0;1>` / `<0;1;2>`. md1 cosigner
            // keys are xpubs (watch-only) and BIP-32 forbids hardened public
            // derivation, so a hardened-multipath card is permanently
            // un-restorable: NEVER silently collapse to a bare `/*`.
            m.as_str()
                .split(';')
                .map(|n| {
                    if n.ends_with('\'')
                        || n.ends_with('h')
                        || n.parse::<u32>().is_ok_and(|v| v >= 0x8000_0000)
                    {
                        return Err(CliError::TemplateParse(format!(
                            "@{i} multipath alt `{n}` is hardened; hardened derivation is \
                             impossible on a watch-only (xpub) card"
                        )));
                    }
                    // Bare unsigned integer only: rejects empty alts and any
                    // residue (e.g. the leading `0'` of a malformed `0'';1`
                    // splits into `0'` (hardened, caught above) — but a body
                    // like `0x;1` or `0 ;1` lands here as a non-`u32` reject).
                    n.parse::<u32>().map_err(|_| {
                        CliError::TemplateParse(format!(
                            "@{i} multipath alt `{n}` is not a bare unsigned integer"
                        ))
                    })
                })
                .collect::<Result<Vec<_>, _>>()?
        } else {
            Vec::new()
        };
        // M5 (cycle-9, FUNDS): reject any unconsumed path residue after the
        // placeholder match. The lexer regex stops at `>` for a post-multipath
        // fixed step (`@0/<2;3>/0'/*` → residue `/0'/*`) and at the first
        // non-origin char for an `h`-bearing origin step (`@0/48h/…` → residue
        // `h/…`); the trailing steps are silently dropped while the lexer still
        // records the multipath, producing a DIVERGENT card. md1's UseSitePath
        // models the multipath as the single final pre-wildcard step and has no
        // field for post-multipath fixed steps, so the form is un-representable
        // → fail-closed REJECT (an md1/UseSitePath limit, NOT a BIP-389 ban).
        //
        // PLACED AFTER the group-3 validator above so a hardened/malformed body
        // (`<0'';1>/0'/*`) hits H13's typed reject FIRST (ordering guarantee);
        // this check operates ONLY on path text OUTSIDE `<…>` — the residue
        // after the matched span. A legitimately-consumed placeholder is always
        // followed by a descriptor terminator (`)`, `,`, `}`) or end-of-string;
        // anything else (`/`, a digit, `'`, `h`, `<`, …) is unconsumed path
        // residue.
        let match_end = caps.get(0).map(|m| m.end()).unwrap_or(0);
        {
            let next = template[match_end..].chars().next();
            if !terminates_placeholder(next) {
                return Err(CliError::TemplateParse(format!(
                    "@{i}: derivation steps after the multipath group are not \
                     representable in md1; the multipath `<…>` must be the final \
                     derivation step before the wildcard"
                )));
            }
        }
        let wildcard_hardened = caps
            .get(4)
            .map(|m| m.as_str().ends_with('\'') || m.as_str().ends_with('h'))
            .unwrap_or(false);
        out.push(PlaceholderOccurrence {
            i,
            origin_path,
            multipath_alts,
            wildcard_hardened,
        });
    }
    if out.is_empty() {
        return Err(CliError::TemplateParse(no_placeholders_message(template)));
    }
    Ok(out)
}

/// The `md decompose` referral for a concrete descriptor whose keys are all
/// xpub (`net` empty) or all tpub (`net` the `--network` placeholder).
///
/// Every `md decompose <DESCRIPTOR> ...` line printed here must run as printed
/// (exit 0), so this runs the same decomposition the line would run and prints
/// a line only when it succeeds; otherwise it prints decompose's own refusal.
/// A tpub decomposes and proves alike under testnet, signet and regtest (the
/// version bytes are shared; only route 1's `--network` text differs), so
/// signet stands in for the placeholder.
fn decompose_referral(template: &str, net: &str, liana_hint: &str) -> String {
    const HEAD: &str = "this is a concrete wallet descriptor (it carries a real extended key), not \
         an md1 template — `md encode` takes a template whose keys are `@i` placeholders. md \
         reads descriptors with `md decompose`";
    // Brian 2026-11-22 (md #4): the text for a key whose origin states no path.
    const NO_PATH: &str = "Its mint commands (--emit commands) also need each key at account \
         level with its origin, [fingerprint/path] before the key; this descriptor has a key \
         without one.";
    let network = if net.is_empty() {
        bitcoin::Network::Bitcoin
    } else {
        bitcoin::Network::Signet
    };
    let why = |e: CliError| match e {
        CliError::Decompose(m) => m,
        e => e.to_string(),
    };
    let d = match crate::decompose::decompose(&[template.to_string()], network) {
        Ok(d) => d,
        Err(e) => return format!("{HEAD}, which refuses this one: {}{liana_hint}", why(e)),
    };
    let no_path = d
        .occurrences
        .iter()
        .any(|o| !matches!(&o.origin, Some((_, p)) if !p.is_empty()));
    if let Some(m) = &d.template_refusal {
        let also = if no_path {
            format!("\n{NO_PATH}")
        } else {
            String::new()
        };
        return format!("{HEAD}, which prints no template for this one: {m}{also}{liana_hint}");
    }
    match crate::cmd::decompose::commands(&d, network) {
        Ok(_) => format!(
            "{HEAD}:\n    \
             md decompose \"<DESCRIPTOR>\" --emit commands{net}   # the mint commands, ready to run\n    \
             md decompose \"<DESCRIPTOR>\" --emit template{net}   # or just the @i template for --template\
             {liana_hint}"
        ),
        Err(e) => {
            let reason = if no_path {
                NO_PATH.to_string()
            } else {
                format!("Its mint commands are not printed: {}", why(e))
            };
            format!(
                "{HEAD}:\n    \
                 md decompose \"<DESCRIPTOR>\" --emit template{net}   # the @i template for --template\n\
                 {reason}{liana_hint}"
            )
        }
    }
}

/// F-420 (mnemonic-engrave FOLLOWUPS, 2026-08-28 journey walk W2): `md` is the
/// tool NAMED for descriptors, so the natural wrong inputs here are a concrete
/// descriptor and a BlueWallet `Key: value` export — both refuse on this arm.
/// When the placeholder-less input carries one of those two shapes, name what
/// it is and refer to the tool that takes it; anything else keeps the terse
/// refusal.
///
/// **THE TWO ARMS REFER TO TWO DIFFERENT TOOLS**
/// (REVIEW-converter-whole-diff-r1 I3). When F-420 shipped, md could not read
/// a descriptor at all and both arms pointed at `me sysw pack` in a sibling
/// repo. The wallet-form-converter cycle shipped `md decompose`, so md IS the
/// tool that takes a concrete descriptor — sending its holder to another
/// binary is a false record at the exact moment they need the feature this
/// cycle exists to ship. The BlueWallet arm is UNCHANGED and still correct:
/// `decompose` takes a descriptor, not a `Key: value` export, so that input
/// still needs `me`. That arm's referral names `--as`, which shipped with
/// `me`'s S1 — it MUST NOT predate that flag.
fn no_placeholders_message(template: &str) -> String {
    static BW_LINE: OnceLock<Regex> = OnceLock::new();
    static CONCRETE_KEY: OnceLock<Regex> = OnceLock::new();
    // A BlueWallet header line: `Name: x`, `Policy: 2 of 3`, `DC567276: xpub…`.
    // Template text cannot match: miniscript's `:` wrappers (`c:pk_h(…)`) have
    // no following space and sit after `(`, which the class excludes.
    let bw = BW_LINE.get_or_init(|| {
        Regex::new(r"(?m)^[A-Za-z0-9_][A-Za-z0-9_ ]{0,31}:[ \t]+\S").expect("static regex compiles")
    });
    // An extended-key token in any of the network/SLIP-132 spellings, public
    // or private — 20+ base58 chars is far past any placeholder fragment.
    let key = CONCRETE_KEY.get_or_init(|| {
        Regex::new(r"[xtyzuvXTYZUV]p(?:ub|rv)[1-9A-HJ-NP-Za-km-z]{20,}")
            .expect("static regex compiles")
    });
    // File shape first: a BlueWallet export CONTAINS xpubs, and the file is
    // the more specific diagnosis.
    if bw.is_match(template) {
        "this looks like a BlueWallet `Key: value` setup file, not an md1 template — \
         `md encode` takes a template whose keys are `@i` placeholders. A wallet \
         export is packed by the engraver's own converter:\n    \
         me sysw pack --as descriptor --in '<your export file>'\n\
         To make a card, use --as md1 in place of --as descriptor."
            .into()
    } else if key.is_match(template) {
        // SPEC §4a: for a `tr(...)` descriptor specifically, name the
        // Liana-unspendable-internal-key spelling ALONGSIDE `md decompose` —
        // `md encode` cannot recompute SPEC §2's recipe from a literal xpub
        // (`substitute_synthetic` already turned every leaf `@i` into a
        // synthetic placeholder by the time an internal key would be
        // compared), so a caller pasting a Liana-shaped `tr()` descriptor
        // here needs the OTHER working route named, not just "this is
        // concrete, go decompose it". Not printed for non-`tr()` shapes,
        // which have no internal-key position at all.
        let liana_hint = if template.trim_start().starts_with("tr(") {
            format!(
                "\n\nIf this wallet's internal key is Liana's derived unspendable key (SPEC \
                 §2), the md1 template spelling for it is `{marker}` — write that in place of \
                 the literal xpub instead of decomposing.",
                marker = md_codec::nums::LIANA_UNSPENDABLE_MARKER
            )
        } else {
            String::new()
        };
        // `md decompose` reads xpub and tpub keys only, defaults to mainnet and
        // refuses a test-network key without `--network`. Print the two lines
        // only when every extended key is an xpub (as printed) or every one a
        // tpub (with `--network`); a SLIP-132 or private-key spelling, or a mix,
        // fails decompose under any flag, so it is named instead.
        let mut prefixes: Vec<&str> = Vec::new();
        for m in key.find_iter(template) {
            if !prefixes.contains(&&m.as_str()[..4]) {
                prefixes.push(&m.as_str()[..4]);
            }
        }
        let net = if prefixes.iter().all(|p| *p == "xpub") {
            Some("")
        } else if prefixes.iter().all(|p| *p == "tpub") {
            Some(" --network '<testnet|signet|regtest>'")
        } else {
            None
        };
        match net {
            Some(net) => decompose_referral(template, net, &liana_hint),
            None => format!(
                "this is a concrete wallet descriptor (it carries a real extended key), not \
                 an md1 template — `md encode` takes a template whose keys are `@i` \
                 placeholders. md reads descriptors with `md decompose`, which takes xpub \
                 keys (mainnet) or tpub keys (testnet, signet, regtest), all of one kind; \
                 this one has {}. Export the descriptor again with xpub or tpub keys and give \
                 it to `md decompose`.{liana_hint}",
                prefixes.join(", ")
            ),
        }
    } else {
        "template contains no @i placeholders".into()
    }
}

#[cfg(test)]
mod lex_tests {
    use super::*;

    /// F-420: a concrete descriptor — the tool named for descriptors gets
    /// handed real ones — earns the referral, not the terse refusal. Since
    /// REVIEW-converter-whole-diff-r1 I3 that referral is `md decompose`,
    /// this binary, not a sibling repo's.
    #[test]
    fn f420_concrete_descriptor_refers_to_md_decompose() {
        let err = lex_placeholders(
            "wpkh([4bbaa801/84'/0'/0']xpub6CUGRUonZSQ4TWtTMmzXdrXDtypWKiKrhko4egpiMZbpiaQL2jkwSB1icqYh2cfDfVxdx4df189oLKnC5fSwqPfgyP3hooxujYzAu3fDVmz/<0;1>/*)",
        )
        .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("md decompose"), "got: {msg}");
        assert!(!msg.contains("me sysw pack"), "got: {msg}");
        assert!(msg.contains("concrete wallet descriptor"), "got: {msg}");
    }

    /// F-420: a BlueWallet `Key: value` export earns the file-shaped referral —
    /// checked BEFORE the concrete-key shape, because the export contains xpubs
    /// and the file is the more specific diagnosis.
    #[test]
    fn f420_bluewallet_file_refers_to_me_sysw_pack() {
        let err = lex_placeholders(
            "Name: our wallet\nPolicy: 2 of 2\nDerivation: m/48'/0'/0'/2'\nFormat: P2WSH\nDC567276: xpub6CUGRUonZSQ4TWtTMmzXdrXDtypWKiKrhko4egpiMZbpiaQL2jkwSB1icqYh2cfDfVxdx4df189oLKnC5fSwqPfgyP3hooxujYzAu3fDVmz\n",
        )
        .unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("me sysw pack --as descriptor --in '<your export file>'"),
            "got: {msg}"
        );
        assert!(msg.contains("BlueWallet"), "got: {msg}");
    }

    /// F-420 control: input that is neither shape keeps the terse refusal and
    /// gains no referral — the message names a tool only when it knows why.
    #[test]
    fn f420_plain_garbage_keeps_the_terse_refusal() {
        let err = lex_placeholders("hello world").unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("template contains no @i placeholders"),
            "got: {msg}"
        );
        assert!(!msg.contains("me sysw pack"), "got: {msg}");
    }

    #[test]
    fn single_at0_no_multipath() {
        let v = lex_placeholders("wpkh(@0/*)").unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].i, 0);
        assert_eq!(v[0].multipath_alts, Vec::<u32>::new());
        assert!(!v[0].wildcard_hardened);
    }

    #[test]
    fn at0_hardened_wildcard() {
        let v = lex_placeholders("wpkh(@0/*')").unwrap();
        assert!(v[0].wildcard_hardened);
    }

    #[test]
    fn at0_hardened_wildcard_h_form() {
        let v = lex_placeholders("wpkh(@0/*h)").unwrap();
        assert!(v[0].wildcard_hardened);
    }

    #[test]
    fn multipath_arity_2() {
        let v = lex_placeholders("wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*))").unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].multipath_alts, vec![0, 1]);
        assert_eq!(v[1].multipath_alts, vec![0, 1]);
    }

    #[test]
    fn multipath_arity_3() {
        let v = lex_placeholders("wpkh(@0/<0;1;2>/*)").unwrap();
        assert_eq!(v[0].multipath_alts, vec![0, 1, 2]);
    }

    #[test]
    fn origin_path_extracted() {
        let v = lex_placeholders("wpkh(@0/48'/0'/0'/2'/<0;1>/*)").unwrap();
        assert_eq!(
            v[0].origin_path.as_ref().unwrap().to_string(),
            "48'/0'/0'/2'"
        );
    }

    #[test]
    fn multiple_at_i_collected() {
        let v = lex_placeholders("wsh(multi(3,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*))").unwrap();
        assert_eq!(v.len(), 3);
        assert_eq!(v.iter().map(|p| p.i).collect::<Vec<_>>(), vec![0, 1, 2]);
    }

    #[test]
    fn rejects_template_with_no_placeholders() {
        assert!(lex_placeholders("wpkh(xpubAAAAA)").is_err());
    }

    // ─── H13: hardened multipath alternative → typed REJECT (cycle-1) ─────
    // A `<...>` multipath body carrying a hardened marker (`'` or `h`) cannot
    // be derived from an xpub (BIP-32 forbids hardened public derivation), so
    // it must be captured at lex and rejected with a typed `TemplateParse` —
    // never silently collapsed to a bare `/*` single-path key.

    #[test]
    fn lex_rejects_hardened_multipath_apostrophe() {
        let err = lex_placeholders("wsh(multi(2,@0/<0';1'>/*,@1/<0';1'>/*))").unwrap_err();
        assert!(
            matches!(err, CliError::TemplateParse(_)),
            "expected TemplateParse, got {err:?}"
        );
        let msg = format!("{err}");
        assert!(
            msg.contains("hardened"),
            "error must name the hardened alt; got: {msg}"
        );
    }

    #[test]
    fn lex_rejects_hardened_multipath_h_form() {
        let err = lex_placeholders("wsh(multi(2,@0/<0h;1h>/*,@1/<0h;1h>/*))").unwrap_err();
        assert!(
            matches!(err, CliError::TemplateParse(_)),
            "expected TemplateParse, got {err:?}"
        );
        assert!(format!("{err}").contains("hardened"));
    }

    #[test]
    fn lex_rejects_mixed_hardened_multipath() {
        // Only the second alt is hardened; reject if ANY alt is hardened.
        let err = lex_placeholders("wpkh(@0/<0;1'>/*)").unwrap_err();
        assert!(matches!(err, CliError::TemplateParse(_)));
    }

    #[test]
    fn lex_rejects_malformed_double_marker_multipath() {
        // C1 (H13 impl-review round-1): MALFORMED double-marker bodies
        // (`<0'';1>`, `<0'h;1>`, `<0h';1>`) must be a typed REJECT at lex —
        // never silently skip-match + strip to a bare `/*` collapse. The
        // permissive capture `/<([^>]*)>` guarantees the validator SEES the body
        // even when it does not match the strict integer-alternation shape.
        for body in ["<0'';1>", "<0'h;1>", "<0h';1>"] {
            let template = format!("wsh(multi(2,@0/{body}/*,@1/{body}/*))");
            match lex_placeholders(&template) {
                Ok(v) => panic!("malformed body `{body}` lexed OK: {v:?}"),
                Err(err) => assert!(
                    matches!(err, CliError::TemplateParse(_)),
                    "malformed body `{body}`: expected TemplateParse, got {err:?}"
                ),
            }
        }
    }

    #[test]
    fn lex_accepts_nonhardened_multipath() {
        // CLEAN-NEGATIVE: non-hardened multipath must NOT be over-rejected.
        let v = lex_placeholders("wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*))").unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].multipath_alts, vec![0, 1]);
        assert_eq!(v[1].multipath_alts, vec![0, 1]);
    }

    #[test]
    fn make_use_site_path_nonhardened_alts_are_normal() {
        // The construction path is now reached only by non-hardened bodies; the
        // built `Alternative`s carry `hardened: false`.
        let occ = PlaceholderOccurrence {
            i: 0,
            origin_path: None,
            multipath_alts: vec![0, 1],
            wildcard_hardened: false,
        };
        let usp = make_use_site_path(&occ).unwrap();
        let alts = usp.multipath.unwrap();
        assert_eq!(alts.len(), 2);
        assert!(alts.iter().all(|a| !a.hardened));
        assert_eq!(alts.iter().map(|a| a.value).collect::<Vec<_>>(), vec![0, 1]);
    }

    // ─── M5 (cycle-9, FUNDS): multipath-not-last / unconsumed suffix REJECT ──
    // The lexer regex match ends at `>` for a post-multipath fixed step like
    // `@0/<2;3>/0'/*`; the trailing `/0'/*` is left unconsumed and the lexer
    // records multipath=[2,3] over a key the substitution renders single-path.
    // md1's UseSitePath cannot represent post-multipath fixed steps, so the form
    // is REJECTED (fail-closed) rather than silently mis-encoded. NOTE: this is
    // an md1/UseSitePath representability limit, NOT a BIP-389 prohibition.

    #[test]
    fn lex_rejects_post_multipath_fixed_step() {
        let err = lex_placeholders("wpkh(@0/<2;3>/0'/*)").unwrap_err();
        assert!(
            matches!(err, CliError::TemplateParse(_)),
            "expected TemplateParse, got {err:?}"
        );
        let msg = format!("{err}");
        assert!(
            msg.contains("multipath") && msg.contains("final"),
            "error must name the multipath-not-final cause; got: {msg}"
        );
    }

    #[test]
    fn lex_rejects_post_multipath_normal_step() {
        // Non-hardened post-multipath step `/0/*` is equally un-representable.
        let err = lex_placeholders("wpkh(@0/<2;3>/0/*)").unwrap_err();
        assert!(matches!(err, CliError::TemplateParse(_)), "{err:?}");
    }

    // ─── V-HSPELL (C1, SPEC P1 r2 M4): inline `h`-spelled origin steps ────────
    // WAS the "unrelated multipath complaint" (F-420 class): origin class was
    // `/\d+'?` (apostrophe only), so `/48h` left `h…` as unconsumed residue and
    // M5's post-multipath-suffix check fired on a template with no multipath
    // group at all. Group 2 now CONSUMES both spellings so the h-spelling
    // refusal (immediately below the capture, in `lex_placeholders`) fires by
    // name instead.

    #[test]
    fn v_hspell_named_refusal_points_at_apostrophe_requirement() {
        let err = lex_placeholders("wpkh(@0/48h/0h/0h/<0;1>/*)").unwrap_err();
        assert!(matches!(err, CliError::TemplateParse(_)), "{err:?}");
        let msg = format!("{err}");
        assert!(
            msg.contains("`h` hardening") && msg.contains("requires the `'` spelling"),
            "refusal must point at the `'` requirement; got: {msg}"
        );
        // THE FIX: the old misdirect named a multipath group that does not
        // exist in this template at all. It must be gone.
        assert!(
            !msg.contains("multipath") && !msg.contains("derivation steps after"),
            "the old unrelated multipath complaint must not survive; got: {msg}"
        );
    }

    #[test]
    fn v_hspell_mixed_apostrophe_and_h_still_names_the_h_step() {
        // A single offending step is enough to refuse, even mid-path.
        let err = lex_placeholders("wpkh(@0/48'/0h/0'/2'/<0;1>/*)").unwrap_err();
        let msg = format!("{err}");
        assert!(
            msg.contains("`0h`"),
            "must name the offending step; got: {msg}"
        );
    }

    /// POSITIVE CONTROL: the `'`-only spelling this refusal exists to require
    /// is completely unaffected by the widened capture group.
    #[test]
    fn v_hspell_apostrophe_spelling_still_accepted() {
        let v = lex_placeholders("wpkh(@0/48'/0'/0'/2'/<0;1>/*)").unwrap();
        assert_eq!(
            v[0].origin_path.as_ref().unwrap().to_string(),
            "48'/0'/0'/2'"
        );
    }

    #[test]
    fn lex_fused_hardened_body_with_suffix_hits_h13_first() {
        // ORDERING GUARANTEE: a hardened/malformed body `<0'';1>` followed by a
        // post-multipath suffix `/0'/*` must error with H13's hardened/malformed
        // message (group-3 validator fires FIRST), NOT the M5 suffix message.
        let err = lex_placeholders("wsh(multi(2,@0/<0'';1>/0'/*,@1/<0'';1>/0'/*))").unwrap_err();
        assert!(matches!(err, CliError::TemplateParse(_)), "{err:?}");
        let msg = format!("{err}");
        assert!(
            msg.contains("hardened") || msg.contains("bare unsigned integer"),
            "fused case must hit H13's group-3 validator first; got: {msg}"
        );
        assert!(
            !msg.contains("final derivation step"),
            "fused case must NOT surface the M5 suffix message; got: {msg}"
        );
    }

    // ─── F-410 item 1: BIP-388 `/**` sugar ────────────────────────────────
    // BIP-388 defines `/**` as shorthand for `/<0;1>/*`. It used to be REFUSED
    // here, and refused with a message that was wrong on its face ("derivation
    // steps after the multipath group") — a lexer accident: group 4 consumed
    // `/*` and left the second `*` as unconsumed residue, so M5's post-multipath
    // check fired on a template with no multipath group at all.
    //
    // The equality below is the point. `/**` is SUGAR, so the lexed view must
    // be the SAME VALUE as the desugared spelling, not merely "not an error".

    #[test]
    fn lex_accepts_bip388_double_wildcard() {
        assert_eq!(
            lex_placeholders("wpkh(@0/**)").unwrap(),
            lex_placeholders("wpkh(@0/<0;1>/*)").unwrap(),
        );
    }

    #[test]
    fn lex_double_wildcard_after_origin_equals_desugared() {
        assert_eq!(
            lex_placeholders("wsh(multi(2,@0/48'/0'/0'/2'/**,@1/48'/0'/0'/2'/**))").unwrap(),
            lex_placeholders("wsh(multi(2,@0/48'/0'/0'/2'/<0;1>/*,@1/48'/0'/0'/2'/<0;1>/*))")
                .unwrap(),
        );
    }

    #[test]
    fn lex_double_wildcard_mixed_with_explicit_spelling() {
        // Desugaring is per PLACEHOLDER, not per template.
        let v = lex_placeholders("wsh(multi(2,@0/**,@1/<0;1>/*))").unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].multipath_alts, vec![0, 1]);
        assert_eq!(v[1].multipath_alts, vec![0, 1]);
    }

    #[test]
    fn lex_rejects_double_wildcard_that_is_not_final() {
        // The sugar is only sugar when `/**` ENDS the placeholder. `/**/0` and
        // `/**'` are not BIP-388 forms; they must keep hitting the residue
        // reject rather than being quietly rewritten into something that parses.
        for t in ["wpkh(@0/**/0)", "wpkh(@0/**')", "wpkh(@0/<0;1>/**)"] {
            let err = lex_placeholders(t).unwrap_err();
            assert!(
                matches!(err, CliError::TemplateParse(_)),
                "`{t}` must stay a TemplateParse reject, got {err:?}"
            );
        }
    }

    #[test]
    fn lex_accepts_multipath_last_no_residue() {
        // POSITIVE CONTROL: canonical multipath-last has no post-`>` residue.
        let v = lex_placeholders("wpkh(@0/<0;1>/*)").unwrap();
        assert_eq!(v[0].multipath_alts, vec![0, 1]);
        let v = lex_placeholders("wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*))").unwrap();
        assert_eq!(v.len(), 2);
        // Origin path BEFORE the multipath is still fine (consumed by group-2).
        let v = lex_placeholders("wpkh(@0/48'/0'/0'/2'/<0;1>/*)").unwrap();
        assert_eq!(v[0].multipath_alts, vec![0, 1]);
    }
}

use bitcoin::bip32::ChildNumber;
use md_codec::AccountKey;
use md_codec::origin_path::{OriginPath, PathComponent, PathDecl, PathDeclPaths};
use md_codec::use_site_path::{Alternative, UseSitePath};

/// Resolved per-`@i` view after consistency checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPlaceholders {
    pub n: u8,
    pub path_decl: PathDecl,
    pub use_site_path: UseSitePath,
    pub use_site_path_overrides: Vec<(u8, UseSitePath)>,
}

pub fn resolve_placeholders(
    occs: &[PlaceholderOccurrence],
) -> Result<ResolvedPlaceholders, CliError> {
    // Collapse same-@i occurrences; reject if conflicting.
    let mut by_i: std::collections::BTreeMap<u8, &PlaceholderOccurrence> =
        std::collections::BTreeMap::new();
    for occ in occs {
        if let Some(prev) = by_i.get(&occ.i) {
            if prev.multipath_alts != occ.multipath_alts
                || prev.wildcard_hardened != occ.wildcard_hardened
                || prev.origin_path != occ.origin_path
            {
                return Err(CliError::TemplateParse(format!(
                    "@{} appears with inconsistent path/multipath/hardening",
                    occ.i
                )));
            }
        } else {
            by_i.insert(occ.i, occ);
        }
    }
    // M2 (cycle-9): bound the max index BEFORE the `as u8` cast. `n` is the
    // placeholder COUNT (max + 1); for max=255, `(255 + 1) as u8` wraps to 0,
    // the density loop below becomes 0..0 (skipped), and `by_i[&0]` panics
    // (@0 absent) or n=0 collapses silently into the encoder (@0 present). A
    // template may declare at most 255 keys: @0..=@254.
    let max = by_i
        .keys()
        .max()
        .copied()
        .ok_or_else(|| CliError::TemplateParse("no placeholders".into()))?;
    // `max` is a u8, so `max == 255` is the only count that overflows the
    // `(max + 1) as u8` placeholder-count cast (256 wraps to 0).
    if max == 255 {
        return Err(CliError::TemplateParse(format!(
            "placeholder index @{max} out of range: at most @254 \
             (a template may declare at most 255 keys, @0..=@254)"
        )));
    }
    let n = (max as usize + 1) as u8;
    for i in 0..n {
        if !by_i.contains_key(&i) {
            return Err(CliError::TemplateParse(format!(
                "@{i} not present; placeholders must be dense 0..n"
            )));
        }
    }
    // Defense-in-depth (M2): checked gets instead of bracket-index panics, in
    // case any future path reaches here with a sparse map.
    let at0 = *by_i.get(&0).ok_or_else(|| {
        CliError::TemplateParse("internal: @0 missing after density check".into())
    })?;
    let use_site_path = make_use_site_path(at0)?;
    let mut use_site_path_overrides = Vec::new();
    for i in 1..n {
        let occ = *by_i.get(&i).ok_or_else(|| {
            CliError::TemplateParse(format!("internal: @{i} missing after density check"))
        })?;
        let usp_i = make_use_site_path(occ)?;
        if usp_i != use_site_path {
            use_site_path_overrides.push((i, usp_i));
        }
    }
    let path_decl = make_path_decl(&by_i, n, at0)?;
    Ok(ResolvedPlaceholders {
        n,
        path_decl,
        use_site_path,
        use_site_path_overrides,
    })
}

fn make_use_site_path(occ: &PlaceholderOccurrence) -> Result<UseSitePath, CliError> {
    // H13 (cycle-1): the literal `hardened: false` is sound because a hardened
    // multipath alt is rejected upstream in `lex_placeholders` (typed
    // `TemplateParse`) — only genuinely non-hardened bodies reach construction
    // here, so this is no longer a silent hardened→non-hardened collapse.
    let alts: Vec<Alternative> = occ
        .multipath_alts
        .iter()
        .map(|v| Alternative {
            hardened: false,
            value: *v,
        })
        .collect();
    Ok(UseSitePath {
        multipath: if alts.is_empty() { None } else { Some(alts) },
        wildcard_hardened: occ.wildcard_hardened,
    })
}

/// Convert a `bitcoin::DerivationPath` (or absence-of-path) into an `OriginPath`.
/// `None` becomes the empty origin (depth 0); otherwise each child becomes a
/// `PathComponent { hardened, value }`.
pub(crate) fn to_origin_path(p: Option<&bitcoin::bip32::DerivationPath>) -> OriginPath {
    let components = match p {
        None => Vec::new(),
        Some(dp) => dp
            .into_iter()
            .map(|c| match c {
                ChildNumber::Normal { index } => PathComponent {
                    hardened: false,
                    value: *index,
                },
                ChildNumber::Hardened { index } => PathComponent {
                    hardened: true,
                    value: *index,
                },
            })
            .collect(),
    };
    OriginPath { components }
}

fn make_path_decl(
    by_i: &std::collections::BTreeMap<u8, &PlaceholderOccurrence>,
    n: u8,
    at0: &PlaceholderOccurrence,
) -> Result<PathDecl, CliError> {
    let all_same = (0..n).all(|i| by_i[&i].origin_path == at0.origin_path);
    let paths = if all_same {
        PathDeclPaths::Shared(to_origin_path(at0.origin_path.as_ref()))
    } else {
        let v: Vec<OriginPath> = (0..n)
            .map(|i| to_origin_path(by_i[&i].origin_path.as_ref()))
            .collect();
        PathDeclPaths::Divergent(v)
    };
    Ok(PathDecl { n, paths })
}

#[cfg(test)]
mod resolve_tests {
    use super::*;

    #[test]
    fn shared_use_site_path_when_all_match() {
        let occs = lex_placeholders("wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*))").unwrap();
        let r = resolve_placeholders(&occs).unwrap();
        assert_eq!(r.n, 2);
        assert!(r.use_site_path_overrides.is_empty());
    }

    #[test]
    fn divergent_use_site_path_when_at1_differs() {
        let occs = lex_placeholders("wsh(multi(2,@0/<0;1>/*,@1/<2;3>/*))").unwrap();
        let r = resolve_placeholders(&occs).unwrap();
        assert_eq!(r.n, 2);
        assert_eq!(r.use_site_path_overrides.len(), 1);
        assert_eq!(r.use_site_path_overrides[0].0, 1);
    }

    #[test]
    fn rejects_nondense_placeholders() {
        let occs = lex_placeholders("wsh(multi(2,@0/<0;1>/*,@2/<0;1>/*))").unwrap();
        let err = resolve_placeholders(&occs).unwrap_err();
        let msg = format!("{err:?}");
        assert!(msg.contains("dense"), "got: {msg}");
    }

    #[test]
    fn rejects_same_at_i_conflicting() {
        // Synthesize directly, lexer would also accept these as separate occurrences.
        let occs = vec![
            PlaceholderOccurrence {
                i: 0,
                origin_path: None,
                multipath_alts: vec![0, 1],
                wildcard_hardened: false,
            },
            PlaceholderOccurrence {
                i: 0,
                origin_path: None,
                multipath_alts: vec![2, 3],
                wildcard_hardened: false,
            },
        ];
        let err = resolve_placeholders(&occs).unwrap_err();
        let msg = format!("{err:?}");
        assert!(msg.contains("inconsistent"), "got: {msg}");
    }

    // ─── M2 (cycle-9): @255 placeholder-count u8 overflow → panic ─────────
    // `n = (max + 1) as u8` wraps to 0 for max=255, the density loop is
    // skipped, and `by_i[&0]` bracket-indexes panic (@0 absent) or silently
    // collapse n=0 into the encoder (@0 present). Fix: bound max <= 254 BEFORE
    // the cast + checked gets. A previously-panicking input now errors cleanly.

    #[test]
    fn rejects_at255_no_panic_at0_absent() {
        // @255 present, @0 absent: today panics at `by_i[&0]`.
        let occs = lex_placeholders("wpkh(@255/*)").unwrap();
        let err = resolve_placeholders(&occs).unwrap_err();
        let msg = format!("{err}");
        assert!(
            matches!(err, CliError::TemplateParse(_)),
            "expected TemplateParse, got {err:?}"
        );
        assert!(
            msg.contains("254") && msg.contains("out of range"),
            "error must name the @254 bound; got: {msg}"
        );
    }

    #[test]
    fn rejects_at255_no_silent_n0_at0_present() {
        // @0 present too (dense-looking): must still reject at the bound, not
        // silently flow n=0 into the encoder.
        let occs = lex_placeholders("wsh(multi(2,@0/*,@255/*))").unwrap();
        let err = resolve_placeholders(&occs).unwrap_err();
        assert!(
            matches!(err, CliError::TemplateParse(_)),
            "expected TemplateParse, got {err:?}"
        );
        assert!(format!("{err}").contains("254"));
    }

    #[test]
    fn accepts_at254_boundary() {
        // @254 is the highest legal index (255 keys, @0..=@254). Build a dense
        // @0..=@254 occurrence set directly (lexing 255 placeholders is verbose).
        let occs: Vec<PlaceholderOccurrence> = (0u32..=254)
            .map(|i| PlaceholderOccurrence {
                i: i as u8,
                origin_path: None,
                multipath_alts: vec![0, 1],
                wildcard_hardened: false,
            })
            .collect();
        let r = resolve_placeholders(&occs).unwrap();
        assert_eq!(r.n, 255);
    }
}

use crate::parse::keys::{MAINNET_XPUB_VERSION, ScriptCtx};

/// A synthetic xpub keyed by placeholder index `i` and the outer script context.
/// Depth tracks BIP 388 expectation: depth 3 for single-sig (wpkh/pkh), depth
/// 4 for multisig/taproot. Deterministic, never emitted to wire.
///
/// The pubkey is a real secp256k1 point derived from a deterministic seed so
/// that miniscript's parser (which validates curve membership) accepts it.
fn synthetic_xpub_for(i: u8, ctx: ScriptCtx) -> String {
    use bitcoin::base58;
    use bitcoin::hashes::{Hash, sha256};
    use bitcoin::secp256k1::{Secp256k1, SecretKey};
    let depth = match ctx {
        ScriptCtx::SingleSig => 3u8,
        ScriptCtx::MultiSig => 4u8,
    };
    // Deterministic per (i, depth); domain-separated tag keeps test fixtures stable.
    let seed = sha256::Hash::hash(&[b'm', b'd', b'-', b'v', b'0', b'.', b'1', b'5', i, depth]);
    let chain_code = sha256::Hash::hash(&[b'c', b'c', i, depth]).to_byte_array();
    // DEFENSIVE-UNIFORMITY scrub (FOLLOWUP `md-cli-synthetic-xpub-secretkey-not-zeroized`).
    // `secret` here is NOT secret material: it is a fully deterministic,
    // domain-separated PUBLIC placeholder scalar (no entropy, no user seed),
    // reproducible from this source, used only to satisfy miniscript's
    // curve-membership parser. We still scrub the transient scalar bytes — the
    // `SecretKey` itself and the 32-byte source array — to hold a consistent
    // "no bare SecretKey left un-zeroized on the stack" line, so any future copy
    // of this pattern into a real-key path is caught. This does NOT change the
    // emitted (public) xpub; see `synthetic_xpub_goldens_are_stable`.
    let mut seed_bytes = seed.to_byte_array();
    let mut secret = SecretKey::from_slice(&seed_bytes).expect("hash is valid scalar");
    let pubkey = secret.public_key(&Secp256k1::new()).serialize(); // 33-byte compressed
    secret.non_secure_erase(); // secp256k1 in-place scalar wipe (secret no longer used)
    seed_bytes.fill(0); // scrub the transient source bytes too
    let mut bytes = [0u8; 78];
    bytes[0..4].copy_from_slice(&MAINNET_XPUB_VERSION);
    bytes[4] = depth;
    // parent fp, child number left as zeros — bip32 has no cryptographic check on these.
    bytes[13..45].copy_from_slice(&chain_code);
    bytes[45..78].copy_from_slice(&pubkey);
    base58::encode_check(&bytes)
}

/// Reserved synthetic x-only hex standing in for `UNSPENDABLE(liana)` (SPEC
/// §4a's taproot-internal-key marker) across `substitute_synthetic`'s
/// `Descriptor::from_str` pass, which rejects the literal marker text as a
/// key expression outright. `walk_tr` recognises the SAME hex right back,
/// beside its existing `NUMS_H_POINT_X_ONLY_HEX` comparison, and turns it
/// into `InternalKey::LianaUnspendable` — this string never reaches the wire,
/// it exists only inside one `parse_template` call's parse<->walk boundary.
///
/// A REAL point (the parser checks curve membership), derived the same
/// seed→scalar→point construction `synthetic_xpub_for` uses for leaf
/// placeholders, but under its OWN domain tag so it cannot coincide with any
/// leaf's synthetic xpub or with the BIP-341 NUMS H-point. Cached: the parse
/// side and the walk side must see the identical value, and the value is
/// pure/deterministic so caching changes nothing observable.
fn liana_synthetic_internal_key_hex() -> &'static str {
    static HEX: OnceLock<String> = OnceLock::new();
    HEX.get_or_init(|| {
        use bitcoin::hashes::{Hash, sha256};
        use bitcoin::secp256k1::{Secp256k1, SecretKey};
        let seed = sha256::Hash::hash(b"md-v0.15-liana-unspendable-internal-key-marker");
        let mut seed_bytes = seed.to_byte_array();
        let mut secret = SecretKey::from_slice(&seed_bytes).expect("hash is valid scalar");
        let compressed = secret.public_key(&Secp256k1::new()).serialize(); // 33 bytes
        secret.non_secure_erase();
        seed_bytes.fill(0);
        crate::format::text::hex(&compressed[1..])
    })
    .as_str()
}

/// I-1 fix (whole-branch review, Important): `UNSPENDABLE(liana)` is
/// meaningful ONLY as a `tr()` descriptor's own internal key — the FIRST
/// argument of the root `tr(`. Refuses every occurrence that is not at that
/// exact position, BEFORE `substitute_synthetic`'s text-replace ever runs
/// (which has no notion of position and would otherwise rewrite a misplaced
/// marker into the same synthetic hex as a genuine one, reaching
/// `lookup_key` downstream and leaking the internal key-map-miss message).
///
/// **STRUCTURAL, not textual (F-641, F-449 stage 2).** The first version
/// asked whether the three bytes before the marker were `tr(`, and that is a
/// question about text: `wsh(tr(MARKER,…))` (a NESTED `tr`) and
/// `xtr(MARKER,…)` (any identifier ENDING in `tr`) both answered yes, and
/// then failed downstream naming the 64-hex synthetic key the operator never
/// wrote. The structure consulted now is rust-miniscript's own expression
/// tree (`miniscript::expression::Tree`, the parser `Descriptor::from_str`
/// itself builds on, already used by the `--experimental` path below): every
/// occurrence of the marker text must be a WHOLE marker node, that node must
/// BE the root node's first child, and the root node's name must be exactly
/// `tr`. Nodes are identified by their byte position in the parsed text, so
/// a second marker elsewhere cannot borrow the first one's legitimacy, and a
/// marker embedded in a longer token is not a node at all.
///
/// If the text does not parse as an expression tree at all, that parse
/// error is the refusal -- it names the operator's own text, and the
/// downstream `Descriptor::from_str` runs the same parser over the same
/// structure (substitution changes no parenthesis, brace or comma), so no
/// input that could have succeeded is refused here.
fn validate_marker_position(template: &str) -> Result<(), CliError> {
    let marker = md_codec::nums::LIANA_UNSPENDABLE_MARKER;
    if !template.contains(marker) {
        return Ok(());
    }
    let tree = miniscript::expression::Tree::from_str(template)
        .map_err(|e| CliError::TemplateParse(format!("miniscript parse failed: {e}")))?;
    let root = tree.root();
    let (marker_name, marker_arg) = marker
        .strip_suffix(')')
        .and_then(|m| m.split_once('('))
        .expect("LIANA_UNSPENDABLE_MARKER is `NAME(arg)`");
    // Byte positions (`name_pos` is a byte offset into `template`) of every
    // node that IS the marker: named `UNSPENDABLE` with the one child `liana`.
    let marker_nodes: std::collections::BTreeSet<usize> = root
        .pre_order_iter()
        .filter(|n| {
            n.name() == marker_name
                && n.n_children() == 1
                && n.first_child().map(|c| c.name()) == Some(marker_arg)
        })
        .map(|n| n.name_pos())
        .collect();
    // The one legitimate position: the root node's first child, when the
    // root node is named exactly `tr`.
    let allowed = (root.name() == "tr")
        .then(|| root.first_child().map(|c| c.name_pos()))
        .flatten();
    // Every TEXTUAL occurrence must be a whole marker node AT that position.
    // Checking nodes alone would miss a marker embedded in a larger token
    // (`pk(xUNSPENDABLE(liana))` parses as a node named `xUNSPENDABLE`),
    // which `substitute_synthetic`'s `str::replace` would still rewrite.
    for (pos, _) in template.match_indices(marker) {
        if !marker_nodes.contains(&pos) || Some(pos) != allowed {
            return Err(CliError::TemplateParse(format!(
                "`{marker}` is meaningful only as a tr() descriptor's own internal key — the \
                 FIRST argument, immediately after `tr(` — but it appears somewhere else here \
                 (a tapleaf, inside `multi_a(...)`/`multi(...)`, inside `wsh(...)`/`sh(...)`, \
                 or anywhere not that exact position). Write `{marker}` only as \
                 `tr({marker},...)`; use a real key, hash, or timelock fragment everywhere else."
            )));
        }
    }
    Ok(())
}

/// The template without the white space that people and pages put beside its
/// punctuation. White space between two words is refused by its place: md does
/// not guess whether they are one. A text without a placeholder is no template
/// and is left to the refusal that says what it is.
pub(crate) fn without_white_space(template: &str) -> Result<String, CliError> {
    let placeholder = |w: &[u8]| w[0] == b'@' && w[1].is_ascii_digit();
    if !template.as_bytes().windows(2).any(placeholder) {
        return Ok(template.to_string());
    }
    let beside = |c: Option<&char>| c.is_none_or(|c| "(){}[],;<>/#".contains(*c));
    let chars: Vec<char> = template.chars().collect();
    let mut out = String::with_capacity(template.len());
    for (n, c) in chars.iter().enumerate() {
        if !c.is_whitespace() {
            out.push(*c);
            continue;
        }
        let before = chars[..n].iter().rev().find(|c| !c.is_whitespace());
        let after = chars[n..].iter().find(|c| !c.is_whitespace());
        if !beside(before) && !beside(after) {
            return Err(CliError::TemplateParse(format!(
                "there is white space inside a word of the template (not echoed), at character \
                 {}. Take it out, or check that nothing is missing there.",
                n + 1
            )));
        }
    }
    Ok(out)
}

/// F-646: verify a BIP-380 `#checksum` over the text the holder typed — before
/// the `/**` desugar, the marker rewrite or the synthetic-key substitution
/// change it — and return the template without it. A character outside
/// BIP-380's charset is left for the parser below to name. What follows `#` is
/// never printed back.
fn strip_typed_checksum(template: &str) -> Result<&str, CliError> {
    let Some((body, supplied)) = template.rsplit_once('#') else {
        return Ok(template);
    };
    let mut engine = miniscript::descriptor::checksum::Engine::new();
    if engine.input(body).is_err() {
        return Ok(template);
    }
    let expected = engine.checksum();
    if supplied != expected {
        return Err(CliError::TemplateParse(
            "the checksum after `#` does not belong to the template before it: a character was \
             changed or lost, in the template or in the checksum (8 lowercase letters or digits, \
             with nothing after them). Compare every character with the source of the template, \
             or copy it again."
                .into(),
        ));
    }
    Ok(body)
}

/// Substitute each `@i/...` with a synthetic xpub. Returns substituted template
/// + map (synthetic-xpub-string → placeholder index).
fn substitute_synthetic(
    template: &str,
    ctx: ScriptCtx,
) -> Result<(String, std::collections::BTreeMap<String, u8>), CliError> {
    // The checksum goes first: it is over the typed text (F-646), and no
    // later rewrite or parser may see it.
    let template = strip_typed_checksum(template)?;
    // Same desugaring as `lex_placeholders`, for the same reason: the two
    // passes must see ONE syntax, or a `/**` template's use-site path and its
    // structural tree could disagree.
    let desugared = desugar_double_wildcard(template);
    // I-1 fix (whole-branch review, Important): the production entry point
    // (`parse_template_ext`) calls `validate_marker_position` BEFORE
    // `lex_placeholders` even runs, so a template whose ONLY marker
    // occurrence is misplaced (no `@i` anywhere at all — exactly the
    // review's `wsh(pk(UNSPENDABLE(liana)))` shape) is already refused by
    // the time this function is reached in production. Re-checked here too:
    // `substitute_synthetic` is the function whose blind `str::replace`
    // actually has no notion of "internal-key position", so a future direct
    // caller that skips `parse_template_ext`'s gate (several exist in this
    // file's own unit tests, calling this function directly) still gets the
    // same refusal rather than the leaked key-map-miss message.
    validate_marker_position(&desugared)?;
    // SPEC §4a: rewrite the `UNSPENDABLE(liana)` marker to the reserved
    // synthetic x-only hex above BEFORE the @i pass below — the two cannot
    // collide (the @i regex only matches `@\d`) — so `Descriptor::from_str`
    // accepts the internal-key position at all.
    let marker_substituted = desugared.replace(
        md_codec::nums::LIANA_UNSPENDABLE_MARKER,
        liana_synthetic_internal_key_hex(),
    );
    let template: &str = &marker_substituted;
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        // C1 fix (impl-review round-1): the multipath strip class is `[0-9;]`
        // (REVERTED from the H13 widening to `[0-9;'h]`). The widening was the
        // direct silencer of the malformed-double-marker regression — it
        // matched-and-stripped a residual `<0'';1>` cleanly, turning a loud
        // error into a silent bare-`/*` collapse. It is moot now that the lexer
        // (`lex_placeholders`) rejects hardened / malformed bodies FIRST with a
        // typed `CliError::TemplateParse`: on the production `parse_template`
        // path (lex → resolve → substitute_synthetic) this strip never sees a
        // marker-bearing body. Keep this class in sync with the group-3 lexer
        // ACCEPT set (`[0-9;]`) — both reject the same residue.
        Regex::new(r"@(\d+)((?:/\d+'?)*)(?:/<[0-9;]+>)?(?:/\*(?:'|h)?)?")
            .expect("static regex compiles")
    });
    let mut key_map = std::collections::BTreeMap::new();
    let mut keys_seen = std::collections::HashSet::new();
    let out = re
        .replace_all(template, |caps: &regex::Captures| {
            let i: u8 = caps[1].parse().unwrap_or(0);
            let xpub = synthetic_xpub_for(i, ctx);
            if keys_seen.insert(i) {
                key_map.insert(xpub.clone(), i);
            }
            xpub
        })
        .into_owned();
    Ok((out, key_map))
}

#[cfg(test)]
mod sub_tests {
    use super::*;

    #[test]
    fn synthetic_for_0_and_1_differ() {
        assert_ne!(
            synthetic_xpub_for(0, ScriptCtx::MultiSig),
            synthetic_xpub_for(1, ScriptCtx::MultiSig)
        );
    }

    #[test]
    fn synthetic_for_0_is_stable() {
        assert_eq!(
            synthetic_xpub_for(0, ScriptCtx::MultiSig),
            synthetic_xpub_for(0, ScriptCtx::MultiSig)
        );
    }

    #[test]
    fn singlesig_synthetic_uses_depth_3() {
        // Cross-context xpubs must differ — depth byte 4 is 3 vs 4.
        assert_ne!(
            synthetic_xpub_for(0, ScriptCtx::SingleSig),
            synthetic_xpub_for(0, ScriptCtx::MultiSig)
        );
    }

    #[test]
    fn substitution_strips_at_i_suffix() {
        let (s, _) =
            substitute_synthetic("wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*))", ScriptCtx::MultiSig)
                .unwrap();
        assert!(!s.contains('@'));
        assert!(!s.contains('<'));
        assert!(!s.contains('*'));
    }

    #[test]
    fn substitution_emits_consistent_keys_per_index() {
        let (s, km) = substitute_synthetic(
            "wsh(or_d(pk(@0/<0;1>/*),pk(@0/<0;1>/*)))",
            ScriptCtx::MultiSig,
        )
        .unwrap();
        assert_eq!(km.len(), 1);
        let key = synthetic_xpub_for(0, ScriptCtx::MultiSig);
        assert_eq!(s.matches(&key).count(), 2);
    }

    /// Golden no-behavior-change guard for the defensive transient-scrub
    /// (`md-cli-synthetic-xpub-secretkey-not-zeroized`). The synthetic xpub is a
    /// fully deterministic, domain-separated PUBLIC placeholder; scrubbing the
    /// transient secret-scalar bytes after the public-key multiply MUST NOT
    /// change the emitted xpub. These three goldens pin the exact pre-scrub
    /// strings across both depths and indices so any drift fails loudly.
    #[test]
    fn synthetic_xpub_goldens_are_stable() {
        assert_eq!(
            synthetic_xpub_for(0, ScriptCtx::MultiSig),
            "xpub6DXuQW1FgeHbfmexToxaz2g1mAAGf1sV2Kd38U6yKMU6oqgww1T3rFuHqLs5p8WjcgzE5PDx8Q97evkWfksE2jnMddmQwrrjz7B5aEXCWAX",
        );
        assert_eq!(
            synthetic_xpub_for(1, ScriptCtx::MultiSig),
            "xpub6DXuQW1FgeHbgJuoYhP5anCiJz9fqn4xNA2SXgzXV1S8JZbrsB7gnMZrJGDBuGR6BwmnRL6Ytu8YnCteVjTFjkCGsQvMXkhMhS4bhDQeURQ",
        );
        assert_eq!(
            synthetic_xpub_for(0, ScriptCtx::SingleSig),
            "xpub6BemYiVEULcbqF34sTQgz3c2MzCoNmz8ZJieEwjH6HwnZ54tYQmnFgEwRb24pDkUsqbvoXtQh78jGD4PUVmW5Eh9VL5c1PckfFfsT37MBR2",
        );
    }
}

use md_codec::tag::Tag;
use md_codec::tree::{Body, InternalKey, Node};
use miniscript::{Descriptor as MsDescriptor, DescriptorPublicKey};

/// Walk the miniscript Descriptor's outermost wrapper and emit a `Node`.
///
/// MIRRORED in `mnemonic-toolkit` `crates/mnemonic-toolkit/src/parse_descriptor.rs`
/// (the descriptor walker and `make_use_site_path`). Both expand `/**` before
/// walking: `expand_literal_double_star` in the toolkit, `desugar_double_wildcard`
/// here. The two must agree on the md1 bytes they emit. A change to
/// this walker or those helpers needs the same change there (see
/// `design/FOLLOWUPS.md` `toolkit-check-pkk-non-tap-non-canonical`).
fn walk_root(
    desc: &MsDescriptor<DescriptorPublicKey>,
    key_map: &std::collections::BTreeMap<String, u8>,
) -> Result<Node, CliError> {
    use miniscript::Descriptor::*;
    match desc {
        Wpkh(w) => Ok(Node {
            tag: Tag::Wpkh,
            body: Body::KeyArg {
                index: lookup_key(&w.as_inner().to_string(), key_map)?,
            },
        }),
        Pkh(p) => Ok(Node {
            tag: Tag::Pkh,
            body: Body::KeyArg {
                index: lookup_key(&p.as_inner().to_string(), key_map)?,
            },
        }),
        Wsh(w) => walk_wsh(w, key_map),
        Sh(s) => walk_sh(s, key_map),
        Tr(t) => walk_tr(t, key_map),
        _ => Err(CliError::TemplateParse(format!(
            "unsupported descriptor wrapper: {desc}"
        ))),
    }
}

fn lookup_key(
    key_str: &str,
    key_map: &std::collections::BTreeMap<String, u8>,
) -> Result<u8, CliError> {
    // miniscript may render the key with derivation suffix; strip suffix for lookup.
    let base = key_str.split('/').next().unwrap_or(key_str);
    key_map.get(base).copied().ok_or_else(|| {
        CliError::TemplateParse(
            "a key is written out in the template (not shown). An md template names every key by \
             its placeholder, @0, @1 and so on: put a placeholder where the key stands, and give \
             the key itself with --key '@i=<xpub>'."
                .into(),
        )
    })
}

/// Wrap an inner `Node` under a single-arity wrapper tag like `Wsh`/`Sh`.
fn wrap_children(tag: Tag, inner: Node) -> Node {
    Node {
        tag,
        body: Body::Children(vec![inner]),
    }
}

/// Build `multi`/`sortedmulti` style: `Tag::Multi` (or `SortedMulti`) wrapping
/// each key as a `PkK` child. Use `MultiA`/`SortedMultiA` inside Tap context.
///
/// Rejects `k` outside `1..=32` with a typed error before narrowing to `u8`,
/// so callers see a CLI-layer message rather than a silent truncation. Mirrors
/// the bounds-check the v0.18 Phase 4a Thresh walker arm performs at the same
/// site. md-codec's `tree.rs::write_node` already returns `ThresholdOutOfRange`
/// for the same range, so this is UX polish — corruption is impossible.
fn build_multi_node(
    tag: Tag,
    k: usize,
    keys: &[&DescriptorPublicKey],
    km: &std::collections::BTreeMap<String, u8>,
) -> Result<Node, CliError> {
    if !(1..=32).contains(&k) {
        return Err(CliError::TemplateParse(format!(
            "multi/sortedmulti/multi_a threshold k={k} out of range 1..=32"
        )));
    }
    let indices: Vec<u8> = keys
        .iter()
        .map(|kk| lookup_key(&kk.to_string(), km))
        .collect::<Result<_, CliError>>()?;
    Ok(Node {
        tag,
        body: Body::MultiKeys {
            k: k as u8,
            indices,
        },
    })
}

fn walk_wsh(
    w: &miniscript::descriptor::Wsh<DescriptorPublicKey>,
    km: &std::collections::BTreeMap<String, u8>,
) -> Result<Node, CliError> {
    let inner = walk_wsh_inner(w, km)?;
    Ok(wrap_children(Tag::Wsh, inner))
}

fn walk_sh(
    s: &miniscript::descriptor::Sh<DescriptorPublicKey>,
    km: &std::collections::BTreeMap<String, u8>,
) -> Result<Node, CliError> {
    use miniscript::descriptor::ShInner;
    let inner = match s.as_inner() {
        ShInner::Wsh(w) => Node {
            tag: Tag::Wsh,
            body: Body::Children(vec![walk_wsh_inner(w, km)?]),
        },
        ShInner::Wpkh(wp) => Node {
            tag: Tag::Wpkh,
            body: Body::KeyArg {
                index: lookup_key(&wp.as_inner().to_string(), km)?,
            },
        },
        ShInner::Ms(ms) => walk_script_root(ms, km)?,
    };
    Ok(wrap_children(Tag::Sh, inner))
}

fn walk_wsh_inner(
    w: &miniscript::descriptor::Wsh<DescriptorPublicKey>,
    km: &std::collections::BTreeMap<String, u8>,
) -> Result<Node, CliError> {
    // `WshInner` NO LONGER EXISTS (PR #915): `Wsh` holds the miniscript
    // directly, and `sortedmulti` arrives as a Terminal at its root instead of
    // as a descriptor-level enum variant.
    walk_script_root(w.as_inner(), km)
}

/// Walk a miniscript that sits at a SCRIPT ROOT — the sole child of `wsh`/`sh`,
/// or a taproot leaf — where the sorted-multi forms are legitimate.
///
/// THIS FUNCTION IS WHERE A BIP RULE IS STRUCTURAL RATHER THAN CHECKED.
/// BIP-388 l.138 admits `sortedmulti` "(inside `sh` or `wsh` only)", BIP-383
/// l.37 says the same, and BIP-379 does not list it as a Miniscript fragment at
/// all; BIP-386 puts `sortedmulti_a` in BIP-387's category, a sibling of the
/// Miniscript fragments, and it is legitimate at a taproot LEAF (as a sibling
/// of miniscript expressions in the tree, never nested inside one).
///
/// So the sorted forms are accepted HERE, at the only positions that can reach
/// this function, and `walk_miniscript_node` refuses them everywhere else. A
/// depth counter would have been a check that could be got wrong; making the
/// position unreachable cannot be.
///
/// Upstream at `ff4732e` is MORE PERMISSIVE than the standard — it dispatches
/// `sortedmulti` through its generic recursive expression parser with no depth
/// guard — so this is a place the implementation must not be followed.
fn walk_script_root<C: miniscript::ScriptContext>(
    ms: &miniscript::Miniscript<DescriptorPublicKey, C>,
    km: &std::collections::BTreeMap<String, u8>,
) -> Result<Node, CliError> {
    use miniscript::miniscript::decode::Terminal;
    // Which of the two can appear is settled by the script context upstream
    // already type-checked: `sortedmulti` is segwitv0/legacy, `sortedmulti_a`
    // is tapscript. Both are matched here because they share one enum.
    match &ms.node {
        Terminal::SortedMulti(thresh) => build_multi_node(
            Tag::SortedMulti,
            thresh.k(),
            &thresh.data().iter().collect::<Vec<_>>(),
            km,
        ),
        Terminal::SortedMultiA(thresh) => build_multi_node(
            Tag::SortedMultiA,
            thresh.k(),
            &thresh.data().iter().collect::<Vec<_>>(),
            km,
        ),
        _ => walk_miniscript_node(ms, km),
    }
}

fn walk_miniscript_node<C: miniscript::ScriptContext>(
    ms: &miniscript::Miniscript<DescriptorPublicKey, C>,
    km: &std::collections::BTreeMap<String, u8>,
) -> Result<Node, CliError> {
    use bitcoin::hashes::Hash;
    use miniscript::miniscript::decode::Terminal;
    match &ms.node {
        Terminal::PkK(k) => Ok(Node {
            tag: Tag::PkK,
            body: Body::KeyArg {
                index: lookup_key(&k.to_string(), km)?,
            },
        }),
        Terminal::PkH(k) => Ok(Node {
            tag: Tag::PkH,
            body: Body::KeyArg {
                index: lookup_key(&k.to_string(), km)?,
            },
        }),
        Terminal::Multi(thresh) => build_multi_node(
            Tag::Multi,
            thresh.k(),
            &thresh.data().iter().collect::<Vec<_>>(),
            km,
        ),
        Terminal::MultiA(thresh) => build_multi_node(
            Tag::MultiA,
            thresh.k(),
            &thresh.data().iter().collect::<Vec<_>>(),
            km,
        ),
        // REFUSED AT DEPTH, BY THE STANDARD AND NOT BY PREFERENCE. `sortedmulti`
        // is admitted by BIP-388 l.138 "(inside sh or wsh only)" and is not a
        // BIP-379 Miniscript fragment; `sortedmulti_a` belongs to BIP-387 and is
        // legitimate at a taproot LEAF. Reaching either here means it is nested
        // inside a combinator, which no BIP permits — and which rust-miniscript
        // itself will now parse, because #915 left its recursive parser without
        // a depth guard. `walk_script_root` accepts them at the positions that
        // are legal.
        Terminal::SortedMulti(_) => Err(CliError::Input(
            "sortedmulti() is valid only as the sole child of sh() or wsh() \
             (BIP-388 §Descriptor Templates, BIP-383); it cannot be nested \
             inside a miniscript fragment"
                .into(),
        )),
        Terminal::SortedMultiA(_) => Err(CliError::Input(
            "sortedmulti_a() is valid only as a taproot leaf (BIP-386/387); it \
             cannot be nested inside a miniscript fragment"
                .into(),
        )),
        // `c:` wrapper. v0.30 SPEC §5.1 (Q12 — walker normalization): emit
        // bare `Tag::PkK` / `Tag::PkH` at every key-check position regardless
        // of context (tap-leaf and segwitv0 alike). `Tag::Check` is only
        // emitted wrapping non-key children. Renderer reconstructs the
        // `pk(K)` / `pkh(K)` shorthand from bare PkK/PkH per SPEC §5.2.
        Terminal::Check(inner) => {
            if let Terminal::PkK(k) = &inner.node {
                return Ok(Node {
                    tag: Tag::PkK,
                    body: Body::KeyArg {
                        index: lookup_key(&k.to_string(), km)?,
                    },
                });
            }
            if let Terminal::PkH(k) = &inner.node {
                return Ok(Node {
                    tag: Tag::PkH,
                    body: Body::KeyArg {
                        index: lookup_key(&k.to_string(), km)?,
                    },
                });
            }
            Ok(Node {
                tag: Tag::Check,
                body: Body::Children(vec![walk_miniscript_node(inner, km)?]),
            })
        }
        // `v:` wrapper. Used inside and_v(v:pk(K), ...) shapes that
        // miniscript's policy compiler emits for and-conjunctions and
        // for any "must-also-sign" sub-expression.
        Terminal::Verify(inner) => Ok(Node {
            tag: Tag::Verify,
            body: Body::Children(vec![walk_miniscript_node(inner, km)?]),
        }),
        // `and_v` — and-conjunction with verify-promotion semantics.
        Terminal::AndV(l, r) => Ok(Node {
            tag: Tag::AndV,
            body: Body::Children(vec![
                walk_miniscript_node(l, km)?,
                walk_miniscript_node(r, km)?,
            ]),
        }),
        // `older` — relative timelock. miniscript carries `Sequence`; we
        // unwrap to consensus u32 for the BIP 388 wire body.
        Terminal::Older(seq) => Ok(Node {
            tag: Tag::Older,
            body: Body::Timelock(seq.to_consensus_u32()),
        }),
        // `after` — absolute timelock (BIP-65 `OP_CHECKLOCKTIMEVERIFY`).
        // miniscript carries `AbsLockTime`; convert to consensus u32 (preserves
        // BIP-65's height-vs-timestamp boundary at 500_000_000).
        Terminal::After(abs) => Ok(Node {
            tag: Tag::After,
            body: Body::Timelock(abs.to_consensus_u32()),
        }),
        // `and_b` — and-conjunction via boolean stack (no verify-promotion).
        Terminal::AndB(l, r) => Ok(Node {
            tag: Tag::AndB,
            body: Body::Children(vec![
                walk_miniscript_node(l, km)?,
                walk_miniscript_node(r, km)?,
            ]),
        }),
        // `andor(a, b, c)` — ternary "if a then b else c" pattern. The only
        // ternary fragment in miniscript; emits md-codec's Tag::AndOr with
        // Body::Children of length 3.
        Terminal::AndOr(a, b, c) => Ok(Node {
            tag: Tag::AndOr,
            body: Body::Children(vec![
                walk_miniscript_node(a, km)?,
                walk_miniscript_node(b, km)?,
                walk_miniscript_node(c, km)?,
            ]),
        }),
        // `or_b` — or-disjunction via BOOLOR. Both branches must produce a
        // canonical boolean stack value.
        Terminal::OrB(l, r) => Ok(Node {
            tag: Tag::OrB,
            body: Body::Children(vec![
                walk_miniscript_node(l, km)?,
                walk_miniscript_node(r, km)?,
            ]),
        }),
        // `or_c` — or-disjunction via NOTIF (right branch is verify-promoted).
        Terminal::OrC(l, r) => Ok(Node {
            tag: Tag::OrC,
            body: Body::Children(vec![
                walk_miniscript_node(l, km)?,
                walk_miniscript_node(r, km)?,
            ]),
        }),
        // `or_d` — or-disjunction via IFDUP. Common in recovery patterns
        // (e.g. or_d(pk(@0), and_v(v:pk(@1), older(N))) for BOLT-3-style
        // hot-cold recovery).
        Terminal::OrD(l, r) => Ok(Node {
            tag: Tag::OrD,
            body: Body::Children(vec![
                walk_miniscript_node(l, km)?,
                walk_miniscript_node(r, km)?,
            ]),
        }),
        // `or_i` — or-disjunction via IF/ELSE/ENDIF. Either branch may be a
        // full descriptor expression.
        Terminal::OrI(l, r) => Ok(Node {
            tag: Tag::OrI,
            body: Body::Children(vec![
                walk_miniscript_node(l, km)?,
                walk_miniscript_node(r, km)?,
            ]),
        }),
        // Hash preimage locks. miniscript carries arrays of bytes via newtypes
        // (Sha256/Hash256/Ripemd160/Hash160 wrappers); we project to raw byte
        // arrays for the BIP 388 wire body. SHA256 + HASH256 are 32-byte;
        // RIPEMD160 + HASH160 are 20-byte.
        Terminal::Sha256(h) => Ok(Node {
            tag: Tag::Sha256,
            body: Body::Hash256Body(h.to_byte_array()),
        }),
        Terminal::Hash256(h) => Ok(Node {
            tag: Tag::Hash256,
            body: Body::Hash256Body(h.to_byte_array()),
        }),
        Terminal::Ripemd160(h) => Ok(Node {
            tag: Tag::Ripemd160,
            body: Body::Hash160Body(h.to_byte_array()),
        }),
        Terminal::Hash160(h) => Ok(Node {
            tag: Tag::Hash160,
            body: Body::Hash160Body(h.to_byte_array()),
        }),
        Terminal::RawPkH(h) => Ok(Node {
            tag: Tag::RawPkH,
            body: Body::Hash160Body(h.to_byte_array()),
        }),
        // Single-arity stack-permutation / control-flow wrappers. Each takes
        // Body::Children([1]). These unblock the more interesting fragments
        // — Thresh / OrB / AndB position-2+ children all get s:-wrapped by
        // miniscript's typecheck.
        Terminal::Swap(inner) => Ok(Node {
            tag: Tag::Swap,
            body: Body::Children(vec![walk_miniscript_node(inner, km)?]),
        }),
        Terminal::Alt(inner) => Ok(Node {
            tag: Tag::Alt,
            body: Body::Children(vec![walk_miniscript_node(inner, km)?]),
        }),
        Terminal::DupIf(inner) => Ok(Node {
            tag: Tag::DupIf,
            body: Body::Children(vec![walk_miniscript_node(inner, km)?]),
        }),
        Terminal::NonZero(inner) => Ok(Node {
            tag: Tag::NonZero,
            body: Body::Children(vec![walk_miniscript_node(inner, km)?]),
        }),
        Terminal::ZeroNotEqual(inner) => Ok(Node {
            tag: Tag::ZeroNotEqual,
            body: Body::Children(vec![walk_miniscript_node(inner, km)?]),
        }),
        // Boolean literals. Reachable inside compound fragments —
        // miniscript's `t:X` is sugar for `and_v(X, 1)`, so True appears
        // wherever a script consumer wants to promote V → T. False appears
        // less commonly but is structurally valid (e.g., as a never-spendable
        // branch of `or_i`). Both have empty bodies on the wire.
        Terminal::True => Ok(Node {
            tag: Tag::True,
            body: Body::Empty,
        }),
        Terminal::False => Ok(Node {
            tag: Tag::False,
            body: Body::Empty,
        }),
        // `thresh(k, c1, c2, ..., cn)` — k-of-n threshold over arbitrary
        // miniscript fragments (not just keys; distinct from Multi/MultiA).
        // Each child is recursively walked.
        Terminal::Thresh(thresh) => {
            // Bounds-check k BEFORE narrowing to u8: md-codec encodes k-1 in 5
            // bits (range 1..=32). Without this guard, a hypothetical k > 32
            // would silently truncate before reaching the codec's
            // ThresholdOutOfRange check, producing a corrupt encoding instead
            // of a clean error.
            let k = thresh.k();
            if !(1..=32).contains(&k) {
                return Err(CliError::TemplateParse(format!(
                    "thresh k={k} out of md1 wire-format range 1..=32"
                )));
            }
            let children: Vec<Node> = thresh
                .data()
                .iter()
                .map(|c| walk_miniscript_node(c, km))
                .collect::<Result<_, CliError>>()?;
            Ok(Node {
                tag: Tag::Thresh,
                body: Body::Variable {
                    k: k as u8,
                    children,
                },
            })
        }
        // Other miniscript fragments — TemplateParse error until BIP 388 templates need them.
        // RawPkH was the LAST uncovered `Terminal` variant (miniscript 13.0.0's
        // `Terminal` is NOT `#[non_exhaustive]`), so this catch-all is now provably
        // unreachable. Retained behind `#[allow(unreachable_patterns)]` so a future
        // miniscript variant still lands on a graceful `TemplateParse` error rather
        // than a hard compile failure under `-D warnings`.
        #[allow(unreachable_patterns)]
        _ => Err(CliError::TemplateParse(format!(
            "unsupported miniscript fragment: {ms}"
        ))),
    }
}

fn walk_tr(
    t: &miniscript::descriptor::Tr<DescriptorPublicKey>,
    km: &std::collections::BTreeMap<String, u8>,
) -> Result<Node, CliError> {
    let key_str = t.internal_key().to_string();
    let tree: Option<Box<Node>> = match t.tap_tree() {
        None => None,
        Some(tt) => Some(Box::new(walk_tap_tree(tt, km)?)),
    };
    // SPEC v0.30 §7: emit Tag::Tr with `is_nums = true` iff the internal key
    // is exactly the BIP-341 NUMS H-point. Stage 1b SPEC §4a adds a second
    // recognised sentinel beside it: the reserved hex `substitute_synthetic`
    // rewrote `UNSPENDABLE(liana)` to. Otherwise the internal key MUST be a
    // placeholder-derived synthetic xpub (i.e. an @N).
    if key_str == NUMS_H_POINT_X_ONLY_HEX {
        return Ok(Node {
            tag: Tag::Tr,
            body: Body::Tr {
                internal_key: InternalKey::NumsPoint,
                tree,
            },
        });
    }
    if key_str == liana_synthetic_internal_key_hex() {
        return Ok(Node {
            tag: Tag::Tr,
            body: Body::Tr {
                internal_key: InternalKey::LianaUnspendable,
                tree,
            },
        });
    }
    let key_index = lookup_key(&key_str, km).map_err(|orig_err| {
        // If the internal key isn't in the placeholder map AND looks like a
        // literal x-only hex, surface a clearer error than the generic
        // "synthetic key not found" message — md1 does not encode arbitrary
        // literal x-only keys in the tr() internal-key position.
        if is_x_only_hex(&key_str) {
            CliError::TemplateParse(format!(
                "unsupported internal-key form: literal hex `{key_str}` other than \
                 BIP-341 NUMS H-point. Use an @N placeholder (backed by an xpub via \
                 --key) for the internal key, or the BIP-341 NUMS H-point \
                 ({NUMS_H_POINT_X_ONLY_HEX}) for the v0.30 NUMS-flag encoding."
            ))
        } else if matches!(
            t.internal_key(),
            DescriptorPublicKey::XPub(_) | DescriptorPublicKey::MultiXPub(_)
        ) {
            // SPEC §4a: `md encode` cannot recompute Liana's unspendable-key
            // recipe (SPEC §2) from a literal xpub. `substitute_synthetic`
            // has already replaced every leaf `@i` with a synthetic
            // placeholder by the time this internal key is walked, so a byte
            // match against the recipe can never succeed here — even when
            // this literal xpub IS Liana's own derived key. Only `md
            // decompose` still holds the real leaf keys a recipe match needs
            // (`decompose/walk.rs`'s recogniser). Name both working
            // spellings rather than leaking the key-map-miss message.
            CliError::TemplateParse(format!(
                "unsupported internal-key form: a literal extended key `{key_str}` in the \
                 tr() internal-key position. md encode cannot derive Liana's unspendable \
                 internal key (SPEC §2) from a literal xpub — write `{marker}` in the \
                 template instead (md derives the key from the template's own leaves at \
                 mint time), or run `md decompose` on the concrete descriptor directly.",
                marker = md_codec::nums::LIANA_UNSPENDABLE_MARKER
            ))
        } else {
            orig_err
        }
    })?;
    Ok(Node {
        tag: Tag::Tr,
        body: Body::Tr {
            internal_key: InternalKey::Slot(key_index),
            tree,
        },
    })
}

/// Returns `true` if `s` is exactly 64 ASCII hex digits — the shape of a
/// BIP-340 x-only public key. Used to distinguish "literal hex internal
/// key that md1 doesn't know how to encode" from generic key-map-miss
/// errors.
fn is_x_only_hex(s: &str) -> bool {
    s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit())
}

/// Walk miniscript 13's `TapTree` and produce an md1 wire-tree node.
///
/// miniscript represents a `TapTree` as `Vec<(depth, leaf-Miniscript)>` in
/// depth-first preorder. md1's wire format is a binary tree of `Tag::TapTree`
/// internal nodes (each carrying `Body::Children([left, right])`) with the
/// actual miniscript fragments at the leaves.
///
/// **Algorithm — stack-based depth-marked preorder reconstruction:** for
/// each leaf in iteration order, push `(depth, leaf-Node)` onto a stack;
/// while the top two entries share the same depth, pop them and wrap as a
/// new `Tag::TapTree` branch at depth-1, then push the parent back. After
/// all leaves are consumed, the stack holds exactly `[(0, root)]`.
///
/// **Single-leaf compatibility:** a single-leaf input `[(0, leaf)]` triggers
/// no merge, ends with `[(0, leaf)]`, and returns `leaf` directly with NO
/// `Tag::TapTree` wrap. This preserves the v0.18 single-leaf wire encoding
/// bit-identically — `tr(@0, pk(@1))` continues to round-trip.
///
/// **Defensive end-state checks:** miniscript's type system prevents
/// malformed `TapTree` values (`combine` is the only non-`leaf` constructor
/// and caps at depth 128 with a typed error), but if a future regression
/// breaks the invariant, surface a typed `CliError::TemplateParse` rather
/// than panic.
fn walk_tap_tree(
    tt: &miniscript::descriptor::TapTree<DescriptorPublicKey>,
    km: &std::collections::BTreeMap<String, u8>,
) -> Result<Node, CliError> {
    let mut stack: Vec<(u8, Node)> = Vec::new();
    for leaf in tt.leaves() {
        // A TAP LEAF IS A SCRIPT ROOT, which is the one position BIP-386/387
        // makes `sortedmulti_a` legitimate in.
        let leaf_node = walk_script_root(leaf.miniscript(), km)?;
        stack.push((leaf.depth(), leaf_node));
        // Coalesce: while top two stack entries share the same depth, wrap
        // them as a Tag::TapTree branch at depth-1. miniscript's TapTree
        // always produces a complete binary tree in depth-first preorder,
        // so the merge sequence is deterministic.
        while stack.len() >= 2 && stack[stack.len() - 1].0 == stack[stack.len() - 2].0 {
            let (d, right) = stack.pop().unwrap();
            let (_, left) = stack.pop().unwrap();
            let parent_depth = d.checked_sub(1).ok_or_else(|| {
                CliError::TemplateParse(
                    "tap tree shape invariant violated: \
                     two adjacent leaves at depth 0"
                        .into(),
                )
            })?;
            stack.push((
                parent_depth,
                Node {
                    tag: Tag::TapTree,
                    body: Body::Children(vec![left, right]),
                },
            ));
        }
    }
    if stack.is_empty() {
        return Err(CliError::TemplateParse(
            "tap tree present but contains no leaves".into(),
        ));
    }
    if stack.len() != 1 || stack[0].0 != 0 {
        return Err(CliError::TemplateParse(format!(
            "tap tree shape invariant violated: stack ended with {} entries; \
             root entry depth was {}",
            stack.len(),
            stack[0].0,
        )));
    }
    Ok(stack.pop().unwrap().1)
}

#[cfg(test)]
mod root_tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn wpkh_root() {
        let (s, km) = substitute_synthetic("wpkh(@0/<0;1>/*)", ScriptCtx::SingleSig).unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        assert_eq!(root.tag, Tag::Wpkh);
        assert!(matches!(root.body, Body::KeyArg { index: 0 }));
    }

    #[test]
    fn pkh_root() {
        let (s, km) = substitute_synthetic("pkh(@0/<0;1>/*)", ScriptCtx::SingleSig).unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        assert_eq!(root.tag, Tag::Pkh);
    }

    /// v0.20 — `build_multi_node` must reject k outside `1..=32` with a
    /// CliError, mirroring the v0.18 Phase 4a Thresh walker bounds-check.
    /// Keys are unreachable past the bounds-check at function entry, so an
    /// empty keys slice is sufficient.
    #[test]
    fn build_multi_node_rejects_k_zero() {
        let km = std::collections::BTreeMap::new();
        let err = build_multi_node(Tag::Multi, 0, &[], &km).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("k=0 out of range 1..=32"), "got: {msg}");
    }

    #[test]
    fn build_multi_node_rejects_k_above_thirty_two() {
        let km = std::collections::BTreeMap::new();
        let err = build_multi_node(Tag::SortedMultiA, 33, &[], &km).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("k=33 out of range 1..=32"), "got: {msg}");
    }

    /// v0.10.0 — `Terminal::RawPkH` walker arm. `wsh(c:expr_raw_pkh(<hash>))`
    /// PARSES through miniscript 13.0.0's descriptor parser and walks to
    /// `Wsh → Check → RawPkH` (the `c:`/Check wrapper does NOT collapse for a
    /// RawPkH child — only for PkK/PkH). Closes the encode half of the round-trip
    /// whose render half already ships (md-cli format/text.rs Tag::RawPkH arm).
    /// NOTE: this form has no `@N` placeholder, so it CANNOT go through
    /// `parse_template` (that path refuses "template contains no @i placeholders");
    /// the walker is reached via `MsDescriptor::from_str` + `walk_root`, mirroring
    /// `wpkh_root`.
    #[test]
    fn walk_rawpkh_wsh_check_emits_rawpkh_node() {
        let s = "wsh(c:expr_raw_pkh(0000000000000000000000000000000000000000))";
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(s).expect("parse");
        let km = std::collections::BTreeMap::<String, u8>::new();
        let root = walk_root(&d, &km).expect("walk_root must succeed post-RawPkH-arm");
        assert_eq!(root.tag, Tag::Wsh);
        // Wsh → Check → RawPkH
        let check = match &root.body {
            Body::Children(ch) => ch[0].clone(),
            _ => panic!("Wsh body must be Children"),
        };
        assert_eq!(check.tag, Tag::Check);
        let rawpkh = match &check.body {
            Body::Children(ch) => ch[0].clone(),
            _ => panic!("Check body must be Children"),
        };
        assert_eq!(rawpkh.tag, Tag::RawPkH);
        assert!(matches!(rawpkh.body, Body::Hash160Body(h) if h == [0u8; 20]));
    }
}

#[cfg(test)]
mod wsh_tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn wsh_multi_2of2() {
        let (s, km) =
            substitute_synthetic("wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*))", ScriptCtx::MultiSig)
                .unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        assert_eq!(root.tag, Tag::Wsh);
        let inner = match root.body {
            Body::Children(ref v) if v.len() == 1 => &v[0],
            _ => panic!("expected Wsh.Children([inner])"),
        };
        assert_eq!(inner.tag, Tag::Multi);
        match &inner.body {
            Body::MultiKeys { k, indices } => {
                assert_eq!(*k, 2);
                assert_eq!(indices, &vec![0, 1]);
            }
            _ => panic!("expected Body::MultiKeys"),
        }
    }

    #[test]
    fn wsh_sortedmulti_2of3() {
        let (s, km) = substitute_synthetic(
            "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*))",
            ScriptCtx::MultiSig,
        )
        .unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        assert_eq!(root.tag, Tag::Wsh);
        let inner = match root.body {
            Body::Children(ref v) if v.len() == 1 => &v[0],
            _ => panic!("expected Wsh.Children([inner])"),
        };
        assert_eq!(inner.tag, Tag::SortedMulti);
        match &inner.body {
            Body::MultiKeys { k, indices } => {
                assert_eq!(*k, 2);
                assert_eq!(indices.len(), 3);
            }
            _ => panic!("expected Body::MultiKeys"),
        }
    }

    #[test]
    fn sh_wpkh_nested() {
        let (s, km) = substitute_synthetic("sh(wpkh(@0/<0;1>/*))", ScriptCtx::SingleSig).unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        assert_eq!(root.tag, Tag::Sh);
        let inner = match root.body {
            Body::Children(ref v) if v.len() == 1 => &v[0],
            _ => panic!("expected Sh.Children([inner])"),
        };
        assert_eq!(inner.tag, Tag::Wpkh);
        assert!(matches!(inner.body, Body::KeyArg { index: 0 }));
    }

    #[test]
    fn sh_wsh_multi_nested() {
        let (s, km) = substitute_synthetic(
            "sh(wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*)))",
            ScriptCtx::MultiSig,
        )
        .unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        assert_eq!(root.tag, Tag::Sh);
        let inner = match root.body {
            Body::Children(ref v) if v.len() == 1 => &v[0],
            _ => panic!("expected Sh.Children([inner])"),
        };
        assert_eq!(inner.tag, Tag::Wsh);
    }
}

#[cfg(test)]
mod tr_tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn tr_key_only() {
        let (s, km) = substitute_synthetic("tr(@0/<0;1>/*)", ScriptCtx::MultiSig).unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        assert_eq!(root.tag, Tag::Tr);
        match root.body {
            Body::Tr { internal_key, tree } => {
                assert_eq!(internal_key, InternalKey::Slot(0));
                assert!(tree.is_none());
            }
            _ => panic!("expected Body::Tr"),
        }
    }

    #[test]
    fn tr_with_one_leaf() {
        let (s, km) =
            substitute_synthetic("tr(@0/<0;1>/*,pk(@1/<0;1>/*))", ScriptCtx::MultiSig).unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        assert_eq!(root.tag, Tag::Tr);
        match root.body {
            Body::Tr { internal_key, tree } => {
                assert_eq!(internal_key, InternalKey::Slot(0));
                let leaf = tree.unwrap();
                assert_eq!(leaf.tag, Tag::PkK);
                assert!(matches!(leaf.body, Body::KeyArg { index: 1 }));
            }
            _ => panic!("expected Body::Tr"),
        }
    }

    /// Inheritance pattern: `tr(@0, and_v(v:pk(@1), older(144)))`.
    /// Exercises the v0.17 walker arms for Terminal::AndV, Terminal::Verify,
    /// and Terminal::Older. Spike-verified that `Policy::compile_tr(None)`
    /// emits this shape from `or(pk(@0), and(pk(@1), older(144)))`.
    #[test]
    fn tr_with_and_v_verify_older_inheritance() {
        let (s, km) = substitute_synthetic(
            "tr(@0/<0;1>/*,and_v(v:pk(@1/<0;1>/*),older(144)))",
            ScriptCtx::MultiSig,
        )
        .unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        assert_eq!(root.tag, Tag::Tr);
        let leaf = match root.body {
            Body::Tr { internal_key, tree } => {
                assert_eq!(internal_key, InternalKey::Slot(0));
                tree.expect("tap tree must be present")
            }
            _ => panic!("expected Body::Tr"),
        };
        // Leaf is and_v(<verify-child>, <older-child>)
        assert_eq!(leaf.tag, Tag::AndV);
        let kids = match &leaf.body {
            Body::Children(v) if v.len() == 2 => v,
            _ => panic!("expected and_v.Children([verify, older])"),
        };
        // First child: v:pk(@1) → Tag::Verify wrapping bare Tag::PkK
        assert_eq!(kids[0].tag, Tag::Verify);
        let verify_inner = match &kids[0].body {
            Body::Children(v) if v.len() == 1 => &v[0],
            _ => panic!("expected Verify.Children([pkk])"),
        };
        assert_eq!(verify_inner.tag, Tag::PkK);
        assert!(matches!(verify_inner.body, Body::KeyArg { index: 1 }));
        // Second child: older(144) → Tag::Older with Body::Timelock(144)
        assert_eq!(kids[1].tag, Tag::Older);
        assert!(matches!(kids[1].body, Body::Timelock(144)));
    }

    /// v0.30 — NUMS H-point internal key emits Tag::Tr with the explicit
    /// `is_nums = true` flag (per SPEC §7; replaces v0.18's sentinel
    /// `key_index = n`). Confirms walk_tr emits the flag, not a sentinel.
    /// Note: substitute_synthetic does NOT touch the literal NUMS hex (the
    /// regex matches `@N`-prefixed tokens only); the hex flows through into
    /// the parsed Descriptor's internal_key field as a literal x-only key.
    #[test]
    fn tr_with_nums_internal_key_emits_is_nums_flag() {
        let template =
            format!("tr({NUMS_H_POINT_X_ONLY_HEX},multi_a(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*))");
        let (s, km) = substitute_synthetic(&template, ScriptCtx::MultiSig).unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        assert_eq!(
            root.tag,
            Tag::Tr,
            "NUMS internal key MUST emit Tag::Tr with is_nums = true"
        );
        let tree = match root.body {
            Body::Tr { internal_key, tree } => {
                assert_eq!(
                    internal_key,
                    InternalKey::NumsPoint,
                    "NUMS internal key must be InternalKey::NumsPoint"
                );
                tree.expect("multi_a leaf must be present")
            }
            _ => panic!("expected Body::Tr"),
        };
        assert_eq!(tree.tag, Tag::MultiA);
        match &tree.body {
            Body::MultiKeys { k, indices } => {
                assert_eq!(*k, 2);
                assert_eq!(indices, &vec![0, 1, 2]);
            }
            _ => panic!("expected Body::MultiKeys"),
        }
    }

    /// v0.30 — `tr(<NUMS>)` key-path-only (no tap tree) is a valid
    /// frozen/unspendable output. Confirms walk_tr emits Tag::Tr with
    /// `is_nums = true` and `tree: None`.
    #[test]
    fn tr_with_nums_key_only_no_tree_emits_is_nums_with_none_tree() {
        let template = format!("tr({NUMS_H_POINT_X_ONLY_HEX})");
        let (s, km) = substitute_synthetic(&template, ScriptCtx::MultiSig).unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        assert_eq!(root.tag, Tag::Tr);
        match root.body {
            Body::Tr { internal_key, tree } => {
                assert_eq!(
                    internal_key,
                    InternalKey::NumsPoint,
                    "NUMS internal key must be InternalKey::NumsPoint"
                );
                assert!(
                    tree.is_none(),
                    "tree must be None for tr(<NUMS>) with no script arg"
                );
            }
            _ => panic!("expected Body::Tr"),
        }
    }

    /// v0.17 Phase 3 — arbitrary x-only hex internal keys other than NUMS are
    /// rejected at the walker layer with a clear error message. md1 v0.17's
    /// wire format only supports @N placeholders or the BIP-341 NUMS sentinel
    /// in the tr() internal-key position. Non-NUMS literal hex would require
    /// a Tag::TrLiteralKey wire-format extension that v0.17 does not include.
    #[test]
    fn tr_with_non_nums_literal_hex_rejected_with_clear_message() {
        // secp256k1 generator point's x-coordinate — a guaranteed-valid
        // x-only public key that is NOT the BIP-341 NUMS H-point. miniscript
        // accepts it at parse time; walk_tr must reject it at the walker
        // layer with a clear error.
        let non_nums_hex = "79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";
        let template = format!("tr({non_nums_hex},pk(@0/<0;1>/*))");
        let (s, km) = substitute_synthetic(&template, ScriptCtx::MultiSig).unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let err = walk_root(&d, &km).unwrap_err();
        match err {
            CliError::TemplateParse(msg) => {
                assert!(
                    msg.contains("unsupported internal-key form: literal hex"),
                    "expected v0.17 non-NUMS-hex error, got: {msg}"
                );
                assert!(
                    msg.contains(non_nums_hex),
                    "error must surface the offending hex"
                );
                assert!(
                    msg.contains(NUMS_H_POINT_X_ONLY_HEX),
                    "error must show the NUMS alternative"
                );
            }
            other => panic!("expected TemplateParse, got {other:?}"),
        }
    }

    /// Multi-branch tap trees error with the new v0.17 message (no longer
    /// v0.19 — multi-branch tap tree, 2 leaves balanced.
    /// `tr(@0,{pk(@1),pk(@2)})` walks to `Body::Tr { tree:
    /// Some(TapTree { children: [PkK@1, PkK@2] }) }`. Replaces the v0.18-era
    /// `tr_multi_branch_rejected_with_v0_17_error_message` test using the
    /// SAME input string (unambiguous reject→accept transition in git diff).
    #[test]
    fn tr_multi_branch_two_leaf_balanced() {
        let (s, km) = substitute_synthetic(
            "tr(@0/<0;1>/*,{pk(@1/<0;1>/*),pk(@2/<0;1>/*)})",
            ScriptCtx::MultiSig,
        )
        .unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        assert_eq!(root.tag, Tag::Tr);
        let tree = match root.body {
            Body::Tr { internal_key, tree } => {
                assert_eq!(internal_key, InternalKey::Slot(0), "internal key is @0");
                tree.expect("tap tree must be present")
            }
            _ => panic!("expected Body::Tr"),
        };
        assert_eq!(tree.tag, Tag::TapTree);
        let kids = match &tree.body {
            Body::Children(v) if v.len() == 2 => v,
            _ => panic!("expected TapTree.Children([2])"),
        };
        assert_eq!(kids[0].tag, Tag::PkK);
        assert!(matches!(kids[0].body, Body::KeyArg { index: 1 }));
        assert_eq!(kids[1].tag, Tag::PkK);
        assert!(matches!(kids[1].body, Body::KeyArg { index: 2 }));
    }

    /// v0.19 — 4-leaf balanced: `tr(@0,{{pk(@1),pk(@2)},{pk(@3),pk(@4)}})`
    /// → `TapTree { TapTree { PkK@1, PkK@2 }, TapTree { PkK@3, PkK@4 } }`.
    #[test]
    fn tr_multi_branch_four_leaf_balanced() {
        let (s, km) = substitute_synthetic(
            "tr(@0/<0;1>/*,{{pk(@1/<0;1>/*),pk(@2/<0;1>/*)},{pk(@3/<0;1>/*),pk(@4/<0;1>/*)}})",
            ScriptCtx::MultiSig,
        )
        .unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        let tree = match root.body {
            Body::Tr { tree, .. } => tree.expect("tap tree must be present"),
            _ => panic!("expected Body::Tr"),
        };
        assert_eq!(tree.tag, Tag::TapTree);
        let top_kids = match &tree.body {
            Body::Children(v) if v.len() == 2 => v,
            _ => panic!("expected TapTree.Children([2])"),
        };
        // Both top-level children are themselves TapTree branches.
        for (i, branch) in top_kids.iter().enumerate() {
            assert_eq!(branch.tag, Tag::TapTree, "top child {i} must be TapTree");
            let leaves = match &branch.body {
                Body::Children(v) if v.len() == 2 => v,
                _ => panic!("expected nested TapTree.Children([2])"),
            };
            assert_eq!(leaves[0].tag, Tag::PkK);
            assert_eq!(leaves[1].tag, Tag::PkK);
        }
        // Verify @N indices in document order: @1, @2, @3, @4.
        let expect_indices = [(0, 0, 1), (0, 1, 2), (1, 0, 3), (1, 1, 4)];
        for (top_i, leaf_i, expected_idx) in expect_indices {
            let branch = match &top_kids[top_i].body {
                Body::Children(v) => v,
                _ => unreachable!(),
            };
            assert!(
                matches!(branch[leaf_i].body, Body::KeyArg { index: i } if i == expected_idx),
                "top[{top_i}].leaf[{leaf_i}] must be @{expected_idx}",
            );
        }
    }

    /// v0.19 — 3-leaf left-unbalanced: depths `[1,2,2]`.
    /// `tr(@0,{pk(@1),{pk(@2),pk(@3)}})` →
    /// `TapTree { PkK@1, TapTree { PkK@2, PkK@3 } }`.
    #[test]
    fn tr_multi_branch_three_leaf_left_unbalanced() {
        let (s, km) = substitute_synthetic(
            "tr(@0/<0;1>/*,{pk(@1/<0;1>/*),{pk(@2/<0;1>/*),pk(@3/<0;1>/*)}})",
            ScriptCtx::MultiSig,
        )
        .unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        let tree = match root.body {
            Body::Tr { tree, .. } => tree.expect("tap tree must be present"),
            _ => panic!("expected Body::Tr"),
        };
        assert_eq!(tree.tag, Tag::TapTree);
        let top_kids = match &tree.body {
            Body::Children(v) if v.len() == 2 => v,
            _ => panic!("expected TapTree.Children([2])"),
        };
        // Left: leaf PkK@1.
        assert_eq!(top_kids[0].tag, Tag::PkK);
        assert!(matches!(top_kids[0].body, Body::KeyArg { index: 1 }));
        // Right: TapTree { PkK@2, PkK@3 }.
        assert_eq!(top_kids[1].tag, Tag::TapTree);
        let right_kids = match &top_kids[1].body {
            Body::Children(v) if v.len() == 2 => v,
            _ => panic!("expected nested TapTree.Children([2])"),
        };
        assert!(matches!(right_kids[0].body, Body::KeyArg { index: 2 }));
        assert!(matches!(right_kids[1].body, Body::KeyArg { index: 3 }));
    }

    /// v0.19 — 3-leaf right-unbalanced: depths `[2,2,1]`.
    /// `tr(@0,{{pk(@1),pk(@2)},pk(@3)})` →
    /// `TapTree { TapTree { PkK@1, PkK@2 }, PkK@3 }`.
    #[test]
    fn tr_multi_branch_three_leaf_right_unbalanced() {
        let (s, km) = substitute_synthetic(
            "tr(@0/<0;1>/*,{{pk(@1/<0;1>/*),pk(@2/<0;1>/*)},pk(@3/<0;1>/*)})",
            ScriptCtx::MultiSig,
        )
        .unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        let tree = match root.body {
            Body::Tr { tree, .. } => tree.expect("tap tree must be present"),
            _ => panic!("expected Body::Tr"),
        };
        let top_kids = match &tree.body {
            Body::Children(v) if v.len() == 2 => v,
            _ => panic!("expected TapTree.Children([2])"),
        };
        // Left: TapTree { PkK@1, PkK@2 }.
        assert_eq!(top_kids[0].tag, Tag::TapTree);
        let left_kids = match &top_kids[0].body {
            Body::Children(v) if v.len() == 2 => v,
            _ => panic!("expected nested TapTree.Children([2])"),
        };
        assert!(matches!(left_kids[0].body, Body::KeyArg { index: 1 }));
        assert!(matches!(left_kids[1].body, Body::KeyArg { index: 2 }));
        // Right: leaf PkK@3.
        assert_eq!(top_kids[1].tag, Tag::PkK);
        assert!(matches!(top_kids[1].body, Body::KeyArg { index: 3 }));
    }

    /// v0.19 — multi-branch with non-trivial leaf. Verifies the recursive
    /// `walk_miniscript_node` call inside the stack-reconstruction loop.
    /// `tr(@0,{pk(@1),and_v(v:pk(@2),older(144))})`.
    #[test]
    fn tr_multi_branch_with_complex_leaves() {
        let (s, km) = substitute_synthetic(
            "tr(@0/<0;1>/*,{pk(@1/<0;1>/*),and_v(v:pk(@2/<0;1>/*),older(144))})",
            ScriptCtx::MultiSig,
        )
        .unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        let tree = match root.body {
            Body::Tr { tree, .. } => tree.expect("tap tree must be present"),
            _ => panic!("expected Body::Tr"),
        };
        let kids = match &tree.body {
            Body::Children(v) if v.len() == 2 => v,
            _ => panic!("expected TapTree.Children([2])"),
        };
        assert_eq!(kids[0].tag, Tag::PkK);
        assert!(matches!(kids[0].body, Body::KeyArg { index: 1 }));
        // Right leaf is and_v(Verify(PkK@2), Older(144)).
        assert_eq!(kids[1].tag, Tag::AndV);
        let andv_kids = match &kids[1].body {
            Body::Children(v) if v.len() == 2 => v,
            _ => panic!("expected and_v.Children([2])"),
        };
        assert_eq!(andv_kids[0].tag, Tag::Verify);
        assert_eq!(andv_kids[1].tag, Tag::Older);
        assert!(matches!(andv_kids[1].body, Body::Timelock(144)));
    }

    /// v0.30 — NUMS flag + 2-leaf multi-branch. Verifies orthogonality of
    /// the `is_nums` flag (SPEC §7) and the tree shape:
    /// `tr(<NUMS_HEX>,{pk(@0),pk(@1)})` → `is_nums = true` plus a 2-leaf TapTree.
    #[test]
    fn tr_nums_flag_with_two_leaf_multi_branch() {
        let template = format!("tr({NUMS_H_POINT_X_ONLY_HEX},{{pk(@0/<0;1>/*),pk(@1/<0;1>/*)}})",);
        let (s, km) = substitute_synthetic(&template, ScriptCtx::MultiSig).unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        let tree = match root.body {
            Body::Tr { internal_key, tree } => {
                assert_eq!(
                    internal_key,
                    InternalKey::NumsPoint,
                    "NUMS internal key must be InternalKey::NumsPoint"
                );
                tree.expect("tap tree must be present")
            }
            _ => panic!("expected Body::Tr"),
        };
        assert_eq!(tree.tag, Tag::TapTree);
        let kids = match &tree.body {
            Body::Children(v) if v.len() == 2 => v,
            _ => panic!("expected TapTree.Children([2])"),
        };
        assert!(matches!(kids[0].body, Body::KeyArg { index: 0 }));
        assert!(matches!(kids[1].body, Body::KeyArg { index: 1 }));
    }

    /// v0.30 — NUMS flag + 3-leaf multi-branch. Verifies walk_tr emits
    /// `is_nums = true` regardless of placeholder count (the v0.18 sentinel
    /// `key_index = n` was a count-dependent value; v0.30's flag is binary).
    #[test]
    fn tr_nums_flag_with_three_leaf_multi_branch() {
        let template = format!(
            "tr({NUMS_H_POINT_X_ONLY_HEX},{{pk(@0/<0;1>/*),{{pk(@1/<0;1>/*),pk(@2/<0;1>/*)}}}})",
        );
        let (s, km) = substitute_synthetic(&template, ScriptCtx::MultiSig).unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        let tree = match root.body {
            Body::Tr { internal_key, tree } => {
                assert_eq!(
                    internal_key,
                    InternalKey::NumsPoint,
                    "NUMS internal key must be InternalKey::NumsPoint"
                );
                tree.expect("tap tree must be present")
            }
            _ => panic!("expected Body::Tr"),
        };
        assert_eq!(tree.tag, Tag::TapTree);
    }

    /// v0.18 Phase 4a — andor ternary structural assertion. The only ternary
    /// fragment in miniscript; verify Body::Children has exactly 3 elements.
    /// Round-trip in format/text.rs covers the rendering side; this test
    /// pins the wire-level Body shape.
    #[test]
    fn tr_with_and_or_ternary_emits_three_children() {
        let (s, km) = substitute_synthetic(
            "tr(@0/<0;1>/*,andor(pk(@1/<0;1>/*),pk(@2/<0;1>/*),pk(@3/<0;1>/*)))",
            ScriptCtx::MultiSig,
        )
        .unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        let leaf = match root.body {
            Body::Tr { tree, .. } => tree.expect("tap tree must be present"),
            _ => panic!("expected Body::Tr"),
        };
        assert_eq!(leaf.tag, Tag::AndOr);
        match &leaf.body {
            Body::Children(v) => {
                assert_eq!(v.len(), 3, "andor must have exactly 3 children");
                for (i, child) in v.iter().enumerate() {
                    assert_eq!(child.tag, Tag::PkK);
                    assert!(
                        matches!(child.body, Body::KeyArg { index: ix } if ix as usize == i + 1)
                    );
                }
            }
            _ => panic!("expected Body::Children"),
        }
    }

    /// v0.18 Phase 4a — `after()` (BIP-65 absolute timelock) walker
    /// emits Body::Timelock with the consensus u32 value. Distinct
    /// from `older()` (BIP-112 relative timelock) which already shipped
    /// in v0.17 Phase 2.
    #[test]
    fn tr_with_after_absolute_timelock_emits_timelock_body() {
        let (s, km) = substitute_synthetic(
            "tr(@0/<0;1>/*,and_v(v:pk(@1/<0;1>/*),after(700000)))",
            ScriptCtx::MultiSig,
        )
        .unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        let leaf = match root.body {
            Body::Tr { tree, .. } => tree.expect("tap tree must be present"),
            _ => panic!("expected Body::Tr"),
        };
        assert_eq!(leaf.tag, Tag::AndV);
        let kids = match &leaf.body {
            Body::Children(v) if v.len() == 2 => v,
            _ => panic!("expected and_v.Children([2])"),
        };
        assert_eq!(kids[1].tag, Tag::After);
        assert!(
            matches!(kids[1].body, Body::Timelock(700000)),
            "after(700000) must emit Body::Timelock(700000); got {:?}",
            kids[1].body
        );
    }

    /// v0.18 Phase 4a — `thresh(k, ...)` walker emits Body::Variable (distinct
    /// from Body::Children that binary fragments use). 1-of-1 form chosen
    /// because miniscript's typecheck demands W-typed children for thresh
    /// position 2+, which require Swap (Phase 4b). 1-of-1 is the structurally
    /// simplest case that does not need wrappers; multi-child Thresh tests
    /// land in Phase 4b alongside the wrapper coverage.
    #[test]
    fn tr_with_thresh_1_of_1_emits_variable_body() {
        let (s, km) = substitute_synthetic(
            "tr(@0/<0;1>/*,thresh(1,pk(@1/<0;1>/*)))",
            ScriptCtx::MultiSig,
        )
        .unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        let leaf = match root.body {
            Body::Tr { tree, .. } => tree.expect("tap tree must be present"),
            _ => panic!("expected Body::Tr"),
        };
        assert_eq!(leaf.tag, Tag::Thresh);
        match &leaf.body {
            Body::Variable { k, children } => {
                assert_eq!(*k, 1);
                assert_eq!(children.len(), 1);
                assert_eq!(children[0].tag, Tag::PkK);
                assert!(matches!(children[0].body, Body::KeyArg { index: 1 }));
            }
            _ => panic!("expected Body::Variable, got {:?}", leaf.body),
        }
    }

    /// v0.18 Phase 4b — sha256 walker emits Body::Hash256Body(32 bytes).
    /// Pinned hash is the canonical "trivial" 32-byte value.
    #[test]
    fn tr_with_sha256_emits_hash256_body() {
        let (s, km) = substitute_synthetic(
            "tr(@0/<0;1>/*,and_v(v:pk(@1/<0;1>/*),sha256(0000000000000000000000000000000000000000000000000000000000000001)))",
            ScriptCtx::MultiSig,
        )
        .unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        let leaf = match root.body {
            Body::Tr { tree, .. } => tree.expect("tap tree must be present"),
            _ => panic!("expected Body::Tr"),
        };
        assert_eq!(leaf.tag, Tag::AndV);
        let kids = match &leaf.body {
            Body::Children(v) if v.len() == 2 => v,
            _ => panic!("expected and_v.Children([2])"),
        };
        assert_eq!(kids[1].tag, Tag::Sha256);
        match &kids[1].body {
            Body::Hash256Body(h) => {
                let mut expected = [0u8; 32];
                expected[31] = 1;
                assert_eq!(*h, expected);
            }
            _ => panic!("expected Body::Hash256Body"),
        }
    }

    /// v0.18 Phase 4b — `s:` (Swap) wrapper walker emits Body::Children([1]).
    /// Tests one of the 5 prefix wrappers; the others (a:, d:, j:, n:)
    /// follow the same code path.
    #[test]
    fn wsh_thresh_with_swap_wrapper_emits_children_one() {
        let (s, km) = substitute_synthetic(
            "wsh(and_b(pk(@0/<0;1>/*),s:pk(@1/<0;1>/*)))",
            ScriptCtx::MultiSig,
        )
        .unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        // Wsh wraps the and_b which has a c:pk_k (B-typed) and s:c:pk_k (W-typed)
        let inner = match root.body {
            Body::Children(ref v) if v.len() == 1 => &v[0],
            _ => panic!("expected Wsh.Children([inner])"),
        };
        assert_eq!(inner.tag, Tag::AndB);
        let kids = match &inner.body {
            Body::Children(v) if v.len() == 2 => v,
            _ => panic!("expected and_b.Children([2])"),
        };
        // Second child has the Swap wrapper.
        assert_eq!(kids[1].tag, Tag::Swap);
        match &kids[1].body {
            Body::Children(v) if v.len() == 1 => {
                // v0.30 SPEC §5.1: c:pk_k(@1) emits bare Tag::PkK (no
                // enclosing Tag::Check) regardless of context. Pre-v0.30 this
                // arm asserted Tag::Check; the walker normalization collapses
                // the wrapper at the key-leaf position.
                assert_eq!(v[0].tag, Tag::PkK);
                assert!(matches!(v[0].body, Body::KeyArg { index: 1 }));
            }
            _ => panic!("expected Swap.Children([1])"),
        }
    }

    /// v0.30 Phase E (Q12) — `wsh(pkh(@0))` parses as
    /// `Terminal::Check(Terminal::PkH(K))` in segwitv0; v0.30 SPEC §5.1
    /// requires the walker to emit bare `Tag::PkH` (not `Tag::Check(PkH)`)
    /// at the key-leaf position. Companion to the integration round-trip in
    /// `tests/template_roundtrip.rs::wsh_pkh_shorthand_collapse_round_trips`.
    #[test]
    fn pkh_key_leaf_bare_on_wire() {
        let (s, km) = substitute_synthetic("wsh(pkh(@0/<0;1>/*))", ScriptCtx::MultiSig).unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        let inner = match &root.body {
            Body::Children(v) if v.len() == 1 => &v[0],
            _ => panic!("expected Wsh.Children([1])"),
        };
        assert_eq!(inner.tag, Tag::PkH, "expected bare Tag::PkH, no Check wrap");
        assert!(matches!(inner.body, Body::KeyArg { index: 0 }));
    }

    /// v0.30 Phase E (Q12) — Tr tap-leaf `pk(@1)` (= `c:pk_k(@1)` post-
    /// desugar) emits bare `Tag::PkK` (no enclosing `Tag::Check`). Matches
    /// the historical tap-context collapse; v0.30 lifts the same collapse to
    /// segwitv0 too, but this test pins the tap-leaf invariant explicitly so
    /// future regressions surface here.
    #[test]
    fn tr_tap_leaf_bare_pk_on_wire() {
        let (s, km) =
            substitute_synthetic("tr(@0/<0;1>/*,pk(@1/<0;1>/*))", ScriptCtx::MultiSig).unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        let leaf = match root.body {
            Body::Tr { tree, .. } => tree.expect("tap tree must be present"),
            _ => panic!("expected Body::Tr"),
        };
        assert_eq!(leaf.tag, Tag::PkK, "expected bare Tag::PkK in tap leaf");
        assert!(matches!(leaf.body, Body::KeyArg { index: 1 }));
    }

    /// v0.18 Phase 4b — Terminal::True (reachable via miniscript's `t:` sugar
    /// = and_v(X, 1)) emits Tag::True with Body::Empty. Confirms that True
    /// is NOT rejected by the walker; the originally-planned negative test
    /// "walker_rejects_true_in_tap_top_level_context" was wrong.
    #[test]
    fn tr_t_or_c_walker_emits_true_in_and_v_subtree() {
        let (s, km) = substitute_synthetic(
            "tr(@0/<0;1>/*,t:or_c(pk(@1/<0;1>/*),v:pk(@2/<0;1>/*)))",
            ScriptCtx::MultiSig,
        )
        .unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        let leaf = match root.body {
            Body::Tr { tree, .. } => tree.expect("tap tree must be present"),
            _ => panic!("expected Body::Tr"),
        };
        // t:or_c(...) desugars to and_v(or_c(...), 1)
        assert_eq!(leaf.tag, Tag::AndV);
        let kids = match &leaf.body {
            Body::Children(v) if v.len() == 2 => v,
            _ => panic!("expected and_v.Children([2])"),
        };
        assert_eq!(kids[0].tag, Tag::OrC);
        assert_eq!(kids[1].tag, Tag::True);
        assert!(matches!(kids[1].body, Body::Empty));
    }

    /// v0.18 Phase 4a — or_d recovery pattern walker structural assertion.
    /// Body shape: or_d(pk(@N), and_v(v:pk(@M), older(K))).
    #[test]
    fn tr_with_or_d_recovery_pattern_walker_shape() {
        let (s, km) = substitute_synthetic(
            "tr(@0/<0;1>/*,or_d(pk(@1/<0;1>/*),and_v(v:pk(@2/<0;1>/*),older(144))))",
            ScriptCtx::MultiSig,
        )
        .unwrap();
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&s).unwrap();
        let root = walk_root(&d, &km).unwrap();
        let leaf = match root.body {
            Body::Tr { tree, .. } => tree.expect("tap tree must be present"),
            _ => panic!("expected Body::Tr"),
        };
        assert_eq!(leaf.tag, Tag::OrD);
        let kids = match &leaf.body {
            Body::Children(v) if v.len() == 2 => v,
            _ => panic!("expected or_d.Children([2])"),
        };
        assert_eq!(kids[0].tag, Tag::PkK);
        assert_eq!(kids[1].tag, Tag::AndV);
    }
}

use crate::parse::keys::{ParsedFingerprint, ParsedKey};
use md_codec::encode::Descriptor;
use md_codec::tlv::TlvSection;
use miniscript::ForEachKey;

/// Refuse a `--key`/`--fingerprint` bound to a placeholder the template never
/// uses (F-213).
///
/// WHY THIS IS FAIL-CLOSED AND NOT A WARNING. Without it, `md encode` accepted
/// `--key @2=<xpub>` on a two-placeholder template and minted a card whose
/// Pubkeys TLV carried three entries against `n = 2`. The card looks normal, and
/// the SeedHammer fork refuses to read it ("override order violation") — so the
/// failure surfaces at RESTORE, long after the card is steel. The irreversible
/// step sits between the mistake and its discovery.
///
/// A key bound to no placeholder is not partial data, it is meaningless data:
/// there is nothing for it to bind to, no way to render it, and no way for a
/// decoder to attribute it. Dropping it silently would be worse than refusing —
/// an operator who typed `@2` meant something, and guessing which slot they
/// meant is not this tool's job.
///
/// The check is on the LEXED placeholder set rather than `n`, so it is exact for
/// a template that skips an index instead of merely counting them.
fn reject_unreferenced_bindings(
    occs: &[PlaceholderOccurrence],
    keys: &[ParsedKey],
    fingerprints: &[ParsedFingerprint],
) -> Result<(), CliError> {
    let present: std::collections::BTreeSet<u8> = occs.iter().map(|o| o.i).collect();
    let mut named: Vec<String> = present.iter().map(|i| format!("@{i}")).collect();
    named.sort();
    let listed = named.join(", ");
    for k in keys {
        if !present.contains(&k.i) {
            return Err(CliError::Input(format!(
                "--key @{} does not appear in this template (it uses {}); a key bound to no \
                 placeholder cannot be encoded, and a card carrying one is rejected on decode",
                k.i, listed
            )));
        }
    }
    for f in fingerprints {
        if !present.contains(&f.i) {
            return Err(CliError::Input(format!(
                "--fingerprint @{} does not appear in this template (it uses {})",
                f.i, listed
            )));
        }
    }
    Ok(())
}

/// Parse a template on the MINT/COMPOSE surface: N1's admission taxonomy runs
/// with the REFUSE disposition (`md descriptor --template`, `md address
/// --template` via `cmd::build`, and `md vectors`' generator, which therefore
/// refuses a future forbidden-shape manifest entry fail-closed).
///
/// A reading verb wants the WARN disposition instead and calls
/// [`parse_template_ext`] directly with it.
pub fn parse_template(
    template: &str,
    keys: &[ParsedKey],
    fingerprints: &[ParsedFingerprint],
) -> Result<Descriptor, CliError> {
    parse_template_ext(
        template,
        keys,
        fingerprints,
        false,
        crate::parse::reuse::Disposition::Refuse,
    )
}

/// `parse_template`, with an opt-out from rust-miniscript's SIGNATURE rule.
///
/// `Descriptor::from_str` runs `sanity_check()` plus a per-leaf
/// `ext_check(ExtParams::sane())`, and the first rule applied is
/// `requires_sig()` — so a spend path with no key is refused with "All spend
/// paths must require a signature".
///
/// That is a SAFETY POLICY, not a property of the language.
/// `and_v(v:after(N),sha256(H))` is well-formed miniscript that compiles to
/// valid script; rust-miniscript says as much beside the check ("Most functions
/// of the library would still work, but results cannot be relied upon") and
/// ships `ExtParams` precisely so individual rules can be relaxed. Note also
/// the upstream FIXME at the call site: the gate runs only for `tr`, which
/// rust-miniscript itself calls "weird/broken behavior from 12.x" (issue #734).
///
/// With `experimental`, ONLY `top_unsafe` is relaxed. Malleability, resource
/// limits, repeated keys and timelock mixing are still enforced per leaf —
/// relaxing those would admit scripts that are UNSPENDABLE rather than merely
/// unguaranteed, which is a different and worse class of mistake.
///
/// Callers must warn loudly; see `md encode --experimental`.
///
/// `reuse` is N1's per-verb disposition ([`crate::parse::reuse`]): REFUSE on
/// the mint/compose surface, WARN on the read surface. It is a parameter and
/// never a second implementation of the predicate — that is the spec's
/// single-source rule, and it is why a refusal and a warning about one wallet
/// say the same thing about it.
pub fn parse_template_ext(
    template: &str,
    keys: &[ParsedKey],
    fingerprints: &[ParsedFingerprint],
    experimental: bool,
    reuse: crate::parse::reuse::Disposition,
) -> Result<Descriptor, CliError> {
    // I-1 fix (whole-branch review, Important): checked FIRST, before
    // `lex_placeholders` below — which refuses ANY template carrying no `@i`
    // placeholder outright, so a template whose only `UNSPENDABLE(liana)`
    // occurrence is misplaced AND carries no `@i` anywhere (e.g.
    // `wsh(pk(UNSPENDABLE(liana)))`) would otherwise never reach
    // `substitute_synthetic`'s own copy of this check at all, and would be
    // refused with the unrelated, generic "no @i placeholders" message
    // instead of one naming the marker.
    let template = strip_typed_checksum(template)?;
    validate_marker_position(template)?;
    let ctx = ctx_for_template(template);
    let occs = lex_placeholders(template)?;
    if matches!(reuse, crate::parse::reuse::Disposition::Refuse) {
        refuse_placeholder_without_wildcard(template)?;
    }
    reject_unreferenced_bindings(&occs, keys, fingerprints)?;
    // N1 (SPEC_mdcli_mini.md §N1) runs on the OCCURRENCE LIST, so it must sit
    // ahead of `resolve_placeholders` — which collapses same-`@i` occurrences
    // and, for every Family-1 case except R-N1a, refuses them first with one
    // generic "inconsistent path/multipath/hardening" that names neither the
    // axis nor the authority. It is also, deliberately, nowhere near
    // `encode_payload`'s validator set: `md inspect` and `md verify` re-enter
    // that set on a DECODED card, so a check there would make already-engraved
    // plates of newly-refused shapes uninspectable (the C1 placement
    // constraint; such plates exist — `tests/fixtures/n1/`).
    crate::parse::reuse::check(&occs, keys, reuse)?;
    let resolved = resolve_placeholders(&occs)?;

    let (substituted, key_map) = substitute_synthetic(template, ctx)?;
    // NonTopLevel carries the complete Debug tree after synthetic key substitution.
    let parse_failure = |e: miniscript::Error| -> String {
        match e {
            miniscript::Error::NonTopLevel(_) => {
                "miniscript parse failed: the top level must have type B (boolean)".into()
            }
            other => {
                let mut msg = format!("miniscript parse failed: {other}");
                for (key, slot) in &key_map {
                    msg = msg.replace(key.as_str(), &format!("@{slot}"));
                }
                msg
            }
        }
    };
    let ms_desc = if experimental {
        // Parse the tree WITHOUT `from_str`'s tr-only sanity gate, then re-apply
        // every rule except `top_unsafe` ourselves -- per leaf for `tr`, on the
        // one script for `wsh`, `sh(wsh)` and `sh`.
        let tree = miniscript::expression::Tree::from_str(&substituted)
            .map_err(|e| CliError::TemplateParse(format!("miniscript parse failed: {e}")))?;
        let d = <MsDescriptor<DescriptorPublicKey> as miniscript::expression::FromTree>::from_tree(
            tree.root(),
        )
        .map_err(|e| CliError::TemplateParse(parse_failure(e)))?;
        let relaxed = miniscript::miniscript::analyzable::ExtParams::new().top_unsafe();
        // `ext_check` returns miniscript's analysis error, not `miniscript::Error`;
        // a generic helper takes whatever it is.
        fn relaxed_err<E: std::fmt::Display>(e: E) -> CliError {
            CliError::TemplateParse(format!(
                "miniscript parse failed even with --experimental: {e} \
                 (--experimental relaxes ONLY the signature rule; malleability, \
                 resource limits, repeated keys and timelock mixing still apply)"
            ))
        }
        // MINTING verbs only (`Disposition::Refuse`: encode). Reading verbs
        // (`Warn`: verify, inspect) must keep reading already-engraved plates
        // whose shapes the sanity rules reject -- the N1 C1 placement
        // constraint; measured: an unconditional check here made `md verify`
        // refuse a legacy `sh(multi(1,@0/**,@0/**))` plate (repeated keys),
        // failing n1_admission_taxonomy's two reading-verb tests.
        let minting = matches!(reuse, crate::parse::reuse::Disposition::Refuse);
        match &d {
            MsDescriptor::Tr(inner) => {
                for item in inner.leaves() {
                    item.miniscript().ext_check(&relaxed).map_err(relaxed_err)?;
                }
            }
            MsDescriptor::Wsh(w) if minting => {
                w.as_inner().ext_check(&relaxed).map_err(relaxed_err)?
            }
            MsDescriptor::Sh(sh) if minting => match sh.as_inner() {
                miniscript::descriptor::ShInner::Wsh(w) => {
                    w.as_inner().ext_check(&relaxed).map_err(relaxed_err)?
                }
                miniscript::descriptor::ShInner::Ms(ms) => {
                    ms.ext_check(&relaxed).map_err(relaxed_err)?
                }
                miniscript::descriptor::ShInner::Wpkh(_) => {}
            },
            _ => {}
        }
        d
    } else {
        let d = MsDescriptor::<DescriptorPublicKey>::from_str(&substituted)
            .map_err(|e| unsafe_or_parse(parse_failure(e)))?;
        // `from_str` runs the sanity gate for `tr` only; `md compose` refuses a
        // signature-free path under every wrapper, and `encode` must agree
        // (follow-up md-encode-keyless-template-sigless-path-not-gated). MINTING
        // verbs only, for the reason given in the experimental branch above.
        if matches!(reuse, crate::parse::reuse::Disposition::Refuse) {
            d.sanity_check().map_err(|e| {
                // The signature rule is the one `--experimental` relaxes; say so,
                // the way `md compose` does, instead of only the library's line.
                let hint = if e.to_string().contains("require a signature") {
                    " -- a spend path that needs no key. Anyone who can meet its conditions can \
                     spend by that path. --experimental relaxes only the signature rule. It \
                     still rejects timelock mixing, malleability, repeated keys and resource \
                     limit violations."
                } else {
                    ""
                };
                unsafe_or_parse(format!("miniscript parse failed: {e}{hint}"))
            })?;
        }
        d
    };
    // md review r4 I-1, MINTING verbs only: a tap leaf with no satisfaction
    // is a spend path that does not exist (with no other path, the wallet
    // cannot be spent). rust-miniscript's sanity and `ext_check` rules miss
    // it in `tr` (its `Tap` limits check reads `sat_data` only when present);
    // they refuse the same shape in `wsh`/`sh`. Reading verbs and existing
    // cards are unchanged.
    if matches!(reuse, crate::parse::reuse::Disposition::Refuse) {
        if let MsDescriptor::Tr(inner) = &ms_desc {
            use miniscript::ScriptContext as _;
            let n = inner.leaves().count();
            for (i, item) in inner.leaves().enumerate() {
                if miniscript::Tap::max_satisfaction_size(item.miniscript()).is_none() {
                    // The leaf's text would show the synthetic keys, so name
                    // it by position (taptree order, left to right).
                    return Err(CliError::TemplateParse(format!(
                        "a taproot leaf can never be satisfied (leaf {} of {n}): it is not a \
                         spend path, and md refuses a taproot wallet with any such leaf; remove \
                         it",
                        i + 1
                    )));
                }
            }
        }
    }
    let tree = walk_root(&ms_desc, &key_map)?;

    // M5 (cycle-9, D4) — lexer/substitution cross-validation belt. Edit-1's
    // residue reject is the real fix; this is the checkable drift guard against
    // future regex drift between the lexer (`:55`) and substitution (`:498`)
    // regexes. ARCHITECTURE NOTE: `substitute_synthetic` strips EVERY
    // placeholder suffix (`/<…>` multipath + `/*` wildcard + origin steps) and
    // replaces the whole span with a BARE synthetic xpub, so the multipath is
    // carried ONLY by the lexer view (`use_site_path`), never by the
    // substituted `DescriptorPublicKey`s — every substituted key is single-path
    // (`XPub`/`Single`), and the per-key multipath count is structurally 0 (see
    // `substitution_strips_at_i_suffix`). The constructible, non-vacuous drift
    // invariant is therefore: NO substituted key may be a `MultiXPub`. A
    // surviving `MultiXPub` means the substitution regex failed to strip a
    // `<…>` body the lexer recorded (or the two regexes matched divergent
    // spans) — exactly the divergence class M5 guards. Refuse rather than ship
    // a card whose use-site path and structural tree disagree. (The spec's
    // edit-2 framing as "compare the substituted key's multipath-step count to
    // the lexer alt-count" is unconstructible here precisely because
    // substitution drops the multipath; this `MultiXPub`-survivor check is the
    // faithful, non-vacuous realization of D4's drift-belt intent.)
    let mut survivor: Option<u8> = None;
    ms_desc.for_each_key(|k| {
        if matches!(k, DescriptorPublicKey::MultiXPub(_)) {
            // Map the survivor back to its @i for the message (best-effort).
            let rendered = k.to_string();
            let base = rendered.split('/').next().unwrap_or(&rendered);
            survivor = Some(key_map.get(base).copied().unwrap_or(0));
            return false; // stop early
        }
        true
    });
    if let Some(i) = survivor {
        return Err(CliError::TemplateParse(format!(
            "internal: lexer/substitution divergence for @{i} — a multipath key \
             survived substitution; refusing to emit a divergent card"
        )));
    }

    // TLV encoder (md_codec::tlv) requires strict ascending @i; sort before populating.
    let pubkeys = if keys.is_empty() {
        None
    } else {
        let mut v: Vec<_> = keys
            .iter()
            .map(|k| {
                let entry = AccountKey {
                    parent_fingerprint: k.parent_fingerprint,
                    key: k.payload,
                };
                (k.i, entry)
            })
            .collect();
        v.sort_by_key(|(i, _)| *i);
        Some(v)
    };
    let fp_vec = if fingerprints.is_empty() {
        None
    } else {
        let mut v: Vec<_> = fingerprints.iter().map(|f| (f.i, f.fp)).collect();
        v.sort_by_key(|(i, _)| *i);
        Some(v)
    };
    let use_site_path_overrides = if resolved.use_site_path_overrides.is_empty() {
        None
    } else {
        Some(resolved.use_site_path_overrides)
    };

    // TlvSection has no Default derive; populate via new_empty + field assignment.
    let mut tlv = TlvSection::new_empty();
    tlv.use_site_path_overrides = use_site_path_overrides;
    tlv.fingerprints = fp_vec;
    tlv.pubkeys = pubkeys;

    Ok(Descriptor {
        n: resolved.n,
        path_decl: resolved.path_decl,
        use_site_path: resolved.use_site_path,
        tree,
        tlv,
    })
}

/// Convenience: derive script-context expectation from the template's outer wrapper.
pub fn ctx_for_template(template: &str) -> ScriptCtx {
    let head = template.trim_start();
    if head.starts_with("wpkh(") || head.starts_with("pkh(") || head.starts_with("sh(wpkh(") {
        ScriptCtx::SingleSig
    } else if is_bare_keypath_tr(head) {
        // M10 (cycle-9): a bare single-key key-path taproot `tr(@i[/path])` is
        // a BIP-86 single-key P2TR whose account xpub is depth 3 (m/86'/0'/0').
        // Classify it SingleSig so the depth gate accepts a depth-3 xpub. A
        // `tr(` WITH a script tree (top-level `,` or `{`) keeps MultiSig so the
        // depth gate stays strict for depth-4 script-path keys.
        ScriptCtx::SingleSig
    } else {
        ScriptCtx::MultiSig
    }
}

/// The `--experimental` parse of `template` (synthetic keys substituted, no sanity or ext
/// check): the descriptor `parse_template_ext` builds before it re-applies the relaxed rules.
/// Any error is `None`. Used by the no-key warning (`crate::keyless_advisory`).
pub(crate) fn relaxed_ms_descriptor(template: &str) -> Option<MsDescriptor<DescriptorPublicKey>> {
    let (substituted, _) = substitute_synthetic(template, ctx_for_template(template)).ok()?;
    let tree = miniscript::expression::Tree::from_str(&substituted).ok()?;
    <MsDescriptor<DescriptorPublicKey> as miniscript::expression::FromTree>::from_tree(tree.root())
        .ok()
}

/// True iff `head` is a bare key-path taproot — `tr( <internal-key> )` with NO
/// script tree: the `tr(...)` argument list contains no `{` and no top-level
/// (depth-0 within the argument list) `,`. A top-level comma in a `tr()`
/// separates the internal key from a script tree or `multi_a` cosigners, and a
/// `{` opens a tap-tree branch — either makes it a script-path taproot
/// (MultiSig depth-4), NOT a bare key-path one. Used ONLY for the SingleSig
/// classification; over-acceptance here would loosen the depth gate, so the
/// scope is deliberately strict.
pub(crate) fn is_bare_keypath_tr(head: &str) -> bool {
    let Some(rest) = head.strip_prefix("tr(") else {
        return false;
    };
    // Scan the argument list of the outer `tr(...)`. Track paren depth relative
    // to the argument list; the matching `)` of `tr(` closes the list at depth
    // 0. A `{` anywhere, or a `,` at depth 0, disqualifies the bare form.
    let mut depth: i32 = 0;
    for c in rest.chars() {
        match c {
            '{' => return false,
            '(' => depth += 1,
            ')' => {
                if depth == 0 {
                    // Reached the matching `)` of the outer `tr(` — argument
                    // list ended with no `{` and no depth-0 `,`: bare key-path.
                    return true;
                }
                depth -= 1;
            }
            ',' if depth == 0 => return false,
            _ => {}
        }
    }
    // Malformed (no closing `)`): be conservative and do NOT classify SingleSig.
    false
}

#[cfg(test)]
mod entry_tests {
    #[test]
    fn origin_advice_uses_accepted_spelling() {
        let err = parse_template("wpkh([73c5da0a/84h/1h/0h]@0/<0;1>/*)", &[], &[]).unwrap_err();
        assert!(err.to_string().contains("@0/84'/1'/0'/"), "{err}");
        let err = parse_template("wpkh([73c5da0a/84H/1H/0H]@0/<0;1>/*)", &[], &[]).unwrap_err();
        assert!(err.to_string().contains("@0/84'/1'/0'/"), "{err}");
    }

    #[test]
    fn nested_type_error_keeps_placeholders() {
        for experimental in [false, true] {
            let err = parse_template_ext(
                "wsh(and_v(pk(@0/<0;1>/*),pk(@1/<0;1>/*)))",
                &[],
                &[],
                experimental,
                crate::parse::reuse::Disposition::Refuse,
            )
            .unwrap_err();
            let text = err.to_string();
            assert!(
                text.contains("@0") && text.contains("@1") && !text.contains("xpub"),
                "{text}"
            );
        }
    }

    #[test]
    fn top_level_type_error_does_not_dump_synthetic_key() {
        let err = parse_template("wsh(v:pk(@0/<0;1>/*))", &[], &[]).unwrap_err();
        let text = err.to_string();
        assert!(text.contains("top level"), "{text}");
        assert!(!text.contains("XPub") && !text.contains("DescriptorXKey"));
    }

    #[test]
    fn experimental_top_level_type_error_does_not_dump_synthetic_key() {
        let err = parse_template_ext(
            "wsh(v:pk(@0/<0;1>/*))",
            &[],
            &[],
            true,
            crate::parse::reuse::Disposition::Refuse,
        )
        .unwrap_err();
        let text = err.to_string();
        assert!(text.contains("top level"), "{text}");
        assert!(!text.contains("XPub") && !text.contains("DescriptorXKey"));
    }

    #[test]
    fn marker_checksum_is_checked_at_parser_entry() {
        let body = "tr(UNSPENDABLE(liana),pk(@0/<0;1>/*))";
        parse_template(&format!("{body}#vexl6448"), &[], &[]).unwrap();
        assert!(parse_template(&format!("{body}#6vcyxrvp"), &[], &[]).is_err());
    }
    use super::*;

    #[test]
    fn end_to_end_wsh_multi_template_only() {
        let d = parse_template("wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*))", &[], &[]).unwrap();
        assert_eq!(d.n, 2);
        assert_eq!(d.tree.tag, Tag::Wsh);
        assert!(d.tlv.pubkeys.is_none());
    }

    #[test]
    fn end_to_end_with_fingerprints() {
        let fps = vec![
            ParsedFingerprint {
                i: 0,
                fp: [0xDE, 0xAD, 0xBE, 0xEF],
            },
            ParsedFingerprint {
                i: 1,
                fp: [0xCA, 0xFE, 0xBA, 0xBE],
            },
        ];
        let d = parse_template("wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*))", &[], &fps).unwrap();
        let v = d.tlv.fingerprints.unwrap();
        assert_eq!(v.len(), 2);
    }

    #[test]
    fn ctx_for_wpkh_is_singlesig() {
        assert_eq!(ctx_for_template("wpkh(@0/<0;1>/*)"), ScriptCtx::SingleSig);
    }

    #[test]
    fn ctx_for_wsh_is_multisig() {
        assert_eq!(ctx_for_template("wsh(multi(2,...))"), ScriptCtx::MultiSig);
    }

    // ─── M10 (cycle-9): bare single-key key-path tr(@0) is BIP-86 SingleSig ──
    // A single-key P2TR account xpub lives at m/86'/0'/0' = depth 3. The
    // classifier previously routed every `tr(` to MultiSig(depth-4), so a
    // depth-3 BIP-86 account xpub was falsely rejected at the depth gate. A
    // bare key-path taproot (`tr(@i[/path])` — exactly one `@i`, no top-level
    // script tree `,` and no `{`) is now classified SingleSig(depth-3). A `tr(`
    // WITH a script tree stays MultiSig(depth-4) so the depth gate stays strict.

    #[test]
    fn ctx_for_bare_keypath_tr_is_singlesig() {
        assert_eq!(ctx_for_template("tr(@0/<0;1>/*)"), ScriptCtx::SingleSig);
    }

    #[test]
    fn ctx_for_bare_tr_at0_is_singlesig() {
        assert_eq!(ctx_for_template("tr(@0)"), ScriptCtx::SingleSig);
        assert_eq!(ctx_for_template("tr(@0/*)"), ScriptCtx::SingleSig);
    }

    #[test]
    fn ctx_for_tr_with_script_tree_stays_multisig() {
        // Over-acceptance guard: a script-path taproot keeps MultiSig(depth-4).
        assert_eq!(
            ctx_for_template("tr(@0,{pk(@1),pk(@2)})"),
            ScriptCtx::MultiSig
        );
        assert_eq!(
            ctx_for_template("tr(NUMS,multi_a(2,@0,@1,@2))"),
            ScriptCtx::MultiSig
        );
        assert_eq!(
            ctx_for_template(&format!(
                "tr({NUMS_H_POINT_X_ONLY_HEX},multi_a(2,@0,@1,@2))"
            )),
            ScriptCtx::MultiSig
        );
        // tr with a single leaf script (has a top-level comma) → MultiSig.
        assert_eq!(
            ctx_for_template("tr(@0/<0;1>/*,pk(@1/<0;1>/*))"),
            ScriptCtx::MultiSig
        );
    }

    #[test]
    fn bare_keypath_tr_accepts_depth3_bip86_xpub() {
        // m/86'/0'/0' BIP-86 single-key P2TR account xpub = depth 3. Build it
        // from the abandon mnemonic; previously rejected ("expected depth 4").
        use crate::parse::keys::parse_key;
        use bitcoin::Network;
        use bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
        use bitcoin::secp256k1::Secp256k1;
        const ABANDON: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let mn = bip39::Mnemonic::parse(ABANDON).unwrap();
        let seed = mn.to_seed("");
        let secp = Secp256k1::new();
        let master = Xpriv::new_master(Network::Bitcoin, &seed).unwrap();
        let dp = DerivationPath::from_str("m/86'/0'/0'").unwrap();
        let xpriv = master.derive_priv(&secp, &dp).unwrap();
        let xpub = Xpub::from_priv(&secp, &xpriv).to_string();

        let ctx = ctx_for_template("tr(@0/<0;1>/*)");
        assert_eq!(ctx, ScriptCtx::SingleSig);
        let parsed = parse_key(&format!("@0={xpub}"), ctx, Network::Bitcoin).unwrap();
        assert_eq!(parsed.i, 0);
    }

    // ─── M5 (cycle-9, FUNDS): parse_template rejects multipath-not-last ──────
    // Today `wpkh(@0/<2;3>/0'/*)` builds a Descriptor whose use_site_path
    // records multipath=[2,3] (from the LEXER) over a `tree` the SUBSTITUTION
    // rendered single-path (the `/0'/*` was left literal) → a DIVERGENT card,
    // exit 0. After the fix the form is REJECTED with a typed TemplateParse.

    #[test]
    fn parse_template_rejects_multipath_not_last_funds() {
        let err = parse_template("wpkh(@0/<2;3>/0'/*)", &[], &[]).unwrap_err();
        assert!(
            matches!(err, CliError::TemplateParse(_)),
            "expected TemplateParse, got {err:?}"
        );
        let msg = format!("{err}");
        assert!(
            msg.contains("multipath") && msg.contains("final"),
            "error must name the multipath-not-final cause; got: {msg}"
        );
    }

    #[test]
    fn parse_template_rejects_h_in_origin_funds() {
        // V-HSPELL (C1): the refusal is now the dedicated h-spelling message,
        // not the M5 residue family — see `v_hspell_*` above for the message
        // content assertions; this test keeps the `parse_template` entry
        // point (rather than `lex_placeholders` directly) covered.
        let err = parse_template("wpkh(@0/48h/0h/0h/<0;1>/*)", &[], &[]).unwrap_err();
        assert!(matches!(err, CliError::TemplateParse(_)), "{err:?}");
        let msg = format!("{err}");
        assert!(msg.contains("requires the `'` spelling"), "got: {msg}");
    }

    #[test]
    fn parse_template_multipath_last_still_builds_and_preserves_multipath() {
        // POSITIVE CONTROL: canonical multipath-last round-trips; the use-site
        // multipath is preserved and the D4 cross-check (lexer alt-count ==
        // substituted DescriptorPublicKey multipath-step count) holds.
        let d = parse_template("wpkh(@0/<0;1>/*)", &[], &[]).unwrap();
        assert_eq!(d.n, 1);
        let alts = d
            .use_site_path
            .multipath
            .as_ref()
            .expect("multipath-last preserves the multipath");
        assert_eq!(alts.len(), 2);

        let d = parse_template("wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*))", &[], &[]).unwrap();
        assert_eq!(d.n, 2);
        assert!(d.use_site_path.multipath.is_some());
    }

    #[test]
    fn parse_template_singlepath_no_multipath_still_builds() {
        // No `<…>` at all → no multipath, no residue → builds fine.
        let d = parse_template("wpkh(@0/*)", &[], &[]).unwrap();
        assert_eq!(d.n, 1);
        assert!(d.use_site_path.multipath.is_none());
    }
}

/// Baseline GAP-B kill: `resolve_placeholders`' consistency check must refuse
/// a repeated `@i` that differs from its first occurrence in ANY ONE of
/// origin path, multipath alternatives or wildcard hardening (a `||` weakened
/// to `&&` only refuses when all three differ).
#[cfg(test)]
mod gapb_resolve_tests {
    use super::*;
    use std::str::FromStr;

    fn occ(alts: &[u32], wildcard_hardened: bool, origin: Option<&str>) -> PlaceholderOccurrence {
        PlaceholderOccurrence {
            i: 0,
            origin_path: origin.map(|p| DerivationPath::from_str(p).unwrap()),
            multipath_alts: alts.to_vec(),
            wildcard_hardened,
        }
    }

    #[test]
    fn resolve_placeholders_refuses_a_repeat_differing_in_one_respect() {
        let base = occ(&[0, 1], false, Some("m/48'/0'/0'/2'"));
        // control: an identical repeat resolves
        assert!(resolve_placeholders(&[base.clone(), base.clone()]).is_ok());
        for (what, other) in [
            ("multipath", occ(&[0, 2], false, Some("m/48'/0'/0'/2'"))),
            ("hardening", occ(&[0, 1], true, Some("m/48'/0'/0'/2'"))),
            ("origin", occ(&[0, 1], false, Some("m/48'/0'/1'/2'"))),
        ] {
            let err = resolve_placeholders(&[base.clone(), other]).unwrap_err();
            assert!(
                format!("{err:?}").contains("inconsistent path/multipath/hardening"),
                "{what}: {err:?}"
            );
        }
    }
}

/// A template refused only by the signature rule (a spend path that needs no
/// key) is a refusal `--experimental` waives: exit 8 (REFUSED), with the
/// message it had as a parse error. Any other miniscript failure is the
/// template's own: exit 2.
fn unsafe_or_parse(msg: String) -> CliError {
    if msg.contains("require a signature") {
        CliError::Refused(format!("template parse error: {msg}"))
    } else {
        CliError::TemplateParse(msg)
    }
}
