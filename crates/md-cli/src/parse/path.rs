// `--path` parsing, shared by `md encode`, `md address` and `md verify`. Accepts named forms
// (`bip44`, `bip48`, `bip49`, `bip84`, `bip86`), hex form (`0xNN`), or
// a literal `m/...` path. Routed through `cmd::encode::run` to override
// `descriptor.path_decl.paths` with a Shared origin path.

use crate::error::CliError;
use crate::origin_notes::path_text;
use crate::parse::template::to_origin_path;
use bitcoin::bip32::DerivationPath;
use md_codec::Descriptor;
use md_codec::origin_path::{OriginPath, PathDeclPaths};
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

/// Whether any placeholder of the template states a path. No advice of md
/// names `--path` then: it puts one path on every key.
pub fn template_states_a_path(template: &str) -> bool {
    crate::parse::template::lex_placeholders(template)
        .is_ok_and(|occ| occ.iter().any(|o| o.origin_path.is_some()))
}

/// Apply a `--path` override to a parsed descriptor, if one was supplied.
/// Returns one warning line for each stated path it replaces by another.
///
/// ONE IMPLEMENTATION, THREE CALLERS. `encode` carried this inline and
/// `address`/`verify` had no `--path` at all, which meant the shapes that
/// REQUIRE an explicit origin -- taproot with a script tree, and non-canonical
/// wrappers generally -- could be encoded but never had an address derived or a
/// backup verified from their template:
///
///     md: codec error: non-canonical wrapper requires explicit origin for @0,
///         but none provided
///
/// Three copies of a rule about how a descriptor's origin is decided is exactly
/// the shape that drifts, and origin drift moves funds to the wrong addresses.
pub fn apply_path_override(
    descriptor: &mut Descriptor,
    path: Option<&str>,
    template: &str,
    network: bitcoin::Network,
) -> Result<Vec<String>, CliError> {
    let mut replaced = Vec::new();
    if let Some(arg) = path {
        let parsed = parse_path(arg, template, network)?;
        refuse_lost_marks(&parsed)?;
        let new = to_origin_path(Some(&parsed));
        for i in 0..descriptor.path_decl.n {
            let old = match &descriptor.path_decl.paths {
                PathDeclPaths::Shared(p) => p,
                PathDeclPaths::Divergent(v) => &v[usize::from(i)],
            };
            if !old.components.is_empty() && *old != new {
                let (new, old) = (path_text(&new), path_text(old));
                replaced.push(format!(
                    "warning: --path put {new} on @{i}, in place of {old}, which the template \
                     states. If @{i} was derived at {old}, a card with {new} is wrong: run again \
                     without --path, with each key's path written after its placeholder."
                ));
            }
        }
        descriptor.path_decl.paths = PathDeclPaths::Shared(new);
    }
    Ok(replaced)
}

/// True for a path that `mk encode` takes only with `--path-exact`: a step that
/// is hardened under its purpose has no mark. The table is that of `mk`
/// (mk-cli `cmd/path_mark.rs`), so a printed `mk encode` line runs.
pub(crate) fn mk_needs_path_exact(path: &DerivationPath) -> bool {
    use bitcoin::bip32::ChildNumber::{Hardened, Normal};
    let steps = path.as_ref();
    let Some(Normal { index: purpose } | Hardened { index: purpose }) = steps.first() else {
        return false;
    };
    let hardened = match purpose {
        45 => 1,
        48 | 352 => 4,
        44 | 49 | 84 | 86 | 87 | 270028 => 3,
        _ => return false,
    };
    steps
        .iter()
        .take(hardened)
        .any(|s| matches!(s, Normal { .. }))
}

/// A path typed without quotes loses its `'` marks to the shell, and what is
/// left (`m/48/0/0/2`) reads as a good path of keys that no wallet has. Under a
/// known purpose the steps down to the account (for 48 the script type, for 352
/// the step after the account, for the four-step 270028 path of `ms derive` the
/// fourth step) are hardened. A path written in the template is in quotes
/// already and stays allowed.
pub(crate) fn refuse_lost_marks(path: &DerivationPath) -> Result<(), CliError> {
    use bitcoin::bip32::ChildNumber::{self, Hardened, Normal};
    let steps: &[ChildNumber] = path.as_ref();
    let Some(Normal { index: purpose } | Hardened { index: purpose }) = steps.first() else {
        return Ok(());
    };
    let hardened = match purpose {
        45 => 1,
        48 | 352 => 4,
        44 | 49 | 84 | 86 | 87 => 3,
        // A seat has three steps; the keys of `ms derive --origin-path bg002h-tr` and
        // `bg002h-wsh` four: m/270028'/coin'/account'/0' or 1'.
        270028 if steps.len() == 4 => 4,
        270028 => 3,
        _ => return Ok(()),
    };
    if !steps
        .iter()
        .take(hardened)
        .any(|s| matches!(s, Normal { .. }))
    {
        return Ok(());
    }
    // `typed` is what md read; `meant` has the marks back.
    let text = |hardened: usize, mark: char| -> String {
        let step = |(i, s): (usize, &ChildNumber)| match s {
            Normal { index } if i >= hardened => format!("/{index}"),
            Normal { index } | Hardened { index } => format!("/{index}{mark}"),
        };
        steps.iter().enumerate().map(step).collect()
    };
    let read = text(0, 'h');
    // A template takes `'` only.
    let inline = text(0, '\'');
    let (quoted, meant) = (text(hardened, '\''), text(hardened, 'h'));
    // A mark lost from a step that no standard hardens leaves no trace.
    let later = if steps[hardened.min(steps.len())..]
        .iter()
        .any(|s| matches!(s, Normal { .. }))
    {
        " The shell may have taken a ' from a later step too, which md cannot see: put back every \
         mark that your wallet shows."
    } else {
        ""
    };
    let whose = match purpose {
        270028 => "a Refugium path".to_string(),
        bip => format!("BIP-{bip}"),
    };
    Err(CliError::Input(format!(
        "the path m{read} has no hardening mark on a step that has one in {whose}, so md did \
         not use it. A shell takes a ' away when the path is not in quotes. The path is probably \
         m{meant}: run the same command with --path \"m{quoted}\" in quotes, or with --path \
         m{meant}, which needs none.{later} If m{read} is right as it stands, leave --path out and \
         write the path after each placeholder of the template, in double quotes \
         (\"...@N{inline}/<0;1>/*...\")."
    )))
}

/// Apply a `--path` override PER SLOT (SPEC P1's per-datum precedence,
/// widened by N3's bracket-as-last-resort-source): an inline template origin
/// WINS for the slots that declared one; `--path` fills in the slots that
/// did not; an origin-notated `--key` bracket path fills in whatever is
/// STILL left — never the whole-descriptor overwrite [`apply_path_override`]
/// above does. "Agreement is not an override" (P1) — a slot with an inline
/// origin keeps it verbatim even when `path` disagrees with it; the caller
/// (`build_descriptor`) is responsible for refusing that disagreement BEFORE
/// this runs, per V-PATHAGREE/V-PATHEFF — this function only decides who
/// WINS, never who is right.
///
/// `inline_declared` names which `@i` slots the TEMPLATE itself gave an
/// origin to. `descriptor.path_decl.paths` alone cannot answer that
/// question once folded to `Shared`/`Divergent` by
/// `template::make_path_decl` — a slot with no inline origin and a slot
/// explicitly declaring the empty/root origin both fold to the same empty
/// `OriginPath` (there is no template syntax for the latter, so this is
/// not a real ambiguity in practice, but the fold has already discarded
/// the distinction). The caller computes the set from
/// `parse::template::lex_placeholders` BEFORE the fold and passes it in.
///
/// `bracket_sourced` names the per-slot paths N3 admits: SPEC N3's
/// precedence is "inline template origin > --path > --key bracket", so by
/// construction `resolve_keys_fingerprints_and_precedence` only ever
/// populates this map for a slot when BOTH the first two sources were
/// silent for it — a slot present here can never also be in
/// `inline_declared`, and whenever `path` is `Some` every entry here has
/// already been checked to AGREE with the shared path (V-PATHEFF), so it is
/// redundant with `shared` rather than in tension with it. `--path` still
/// wins the slot outright in that case; this map only matters when `path`
/// is `None`.
///
/// Used only by `cmd::build::build_descriptor` (`descriptor`/`address`,
/// SPEC P1/N3) — `encode`/`verify`/`vectors` keep [`apply_path_override`]'s
/// existing whole-descriptor-overwrite behaviour, unchanged and out of
/// C1's scope (their templates have no analogous per-slot precedence rule
/// defined yet).
pub fn apply_path_override_per_slot(
    descriptor: &mut Descriptor,
    path: Option<&str>,
    template: &str,
    network: bitcoin::Network,
    inline_declared: &BTreeSet<u8>,
    bracket_sourced: &BTreeMap<u8, DerivationPath>,
) -> Result<(), CliError> {
    if path.is_none() && bracket_sourced.is_empty() {
        // Nothing left to fill in from any of the two sources this function
        // owns; leave path_decl exactly as parse_template built it.
        return Ok(());
    }
    let n = descriptor.path_decl.n;
    if (0..n).all(|i| inline_declared.contains(&i)) {
        // Every slot already has an inline origin, which by construction
        // means bracket_sourced is empty too (see the doc comment above) —
        // neither remaining source has anything left to fill in.
        return Ok(());
    }
    let shared: Option<OriginPath> = match path {
        Some(arg) => Some(to_origin_path(Some(&parse_path(arg, template, network)?))),
        None => None,
    };
    let current = |i: u8| -> OriginPath {
        match &descriptor.path_decl.paths {
            PathDeclPaths::Shared(p) => p.clone(),
            PathDeclPaths::Divergent(v) => v[i as usize].clone(),
        }
    };
    let merged: Vec<OriginPath> = (0..n)
        .map(|i| {
            if inline_declared.contains(&i) {
                current(i)
            } else if let Some(shared) = &shared {
                shared.clone()
            } else if let Some(bracket) = bracket_sourced.get(&i) {
                to_origin_path(Some(bracket))
            } else {
                current(i)
            }
        })
        .collect();
    descriptor.path_decl.paths = if merged.windows(2).all(|w| w[0] == w[1]) {
        PathDeclPaths::Shared(
            merged
                .into_iter()
                .next()
                .unwrap_or(OriginPath { components: vec![] }),
        )
    } else {
        PathDeclPaths::Divergent(merged)
    };
    Ok(())
}

/// Parse a `--path <PATH>` argument: a name, a hex indicator, or a literal path.
/// A name stands for the path that its BIP gives to the script of `template`.
pub fn parse_path(
    arg: &str,
    template: &str,
    network: bitcoin::Network,
) -> Result<DerivationPath, CliError> {
    if let Some(p) = parse_path_name(arg, template, network) {
        return p;
    }
    if let Some(p) = parse_path_hex(arg)? {
        return Ok(p);
    }
    DerivationPath::from_str(arg).map_err(|e| {
        CliError::Input(format!(
            "--path could not parse `{arg}` as name, hex, or literal path: {e}"
        ))
    })
}

/// The verify hint for a card that an earlier md made with a named `--path`:
/// the names follow the network since md-cli 0.24.0, and `bip48` follows the
/// script after 0.28.0 (it wrote `2'` on `sh(wsh(...))`). `Some(text)` when the
/// name stands for another path today. Explicit and hex paths never changed, so
/// they get no hint.
/// `template_states`: a placeholder of the template states a path, so the
/// hint says where to write the old one instead of naming `--path`.
pub fn named_path_note(
    arg: &str,
    template: &str,
    network: bitcoin::Network,
    template_states: bool,
) -> Option<String> {
    let current = parse_path_name(arg, template, network)?.ok()?;
    let mut olds = vec![old_named_path(arg, bitcoin::Network::Bitcoin)?];
    let nested = old_named_path(arg, network)? != current;
    if nested && network != bitcoin::Network::Bitcoin {
        olds.insert(0, old_named_path(arg, network)?);
    }
    olds.retain(|old| *old != current);
    let old = olds.first()?;
    let remedy = if template_states {
        format!(
            "take --path off and write m/{old} as the path of each key in the template \
             (@N/{old}/<0;1>/*), in place of any path there"
        )
    } else {
        format!("run the same command with --path \"m/{old}\"")
    };
    let on = crate::parse::keys::network_name(network);
    if nested {
        let older = olds
            .get(1)
            .map(|p| format!(" (before md-cli 0.24.0 m/{p})"))
            .unwrap_or_default();
        return Some(format!(
            "note: --path {arg} is m/{current} for sh(wsh(...)) on {on}, as BIP-48 has it. A card \
             made by md-cli 0.28.0 or earlier with --path {arg} records \
             m/{old}{older}: if this card is that old, {remedy}. Then look in your wallet where \
             its keys stand: the path on that card may be wrong."
        ));
    }
    Some(format!(
        "note: --path {arg} is m/{current} on {on} (coin type 1' off mainnet since md-cli 0.24.0). \
         A card made by an earlier md with --path {arg} records m/{old}: if this card is that old, \
         {remedy}."
    ))
}

/// What the BIP of a name covers, for a refusal.
fn name_covers(name: &str) -> Option<&'static str> {
    Some(match name {
        "bip44" => "BIP-44 is for pkh(...)",
        "bip49" => "BIP-49 is for sh(wpkh(...))",
        "bip84" => "BIP-84 is for wpkh(...)",
        "bip86" => "BIP-86 is for tr(...) with one key and no script",
        "bip48" => "BIP-48 is for wsh(...) and sh(wsh(...))",
        _ => return None,
    })
}

/// The script of a template in words, and the name, purpose and last steps of
/// the one path that a BIP gives to it.
fn standard_name(template: &str) -> (&'static str, Option<(&'static str, u32, &'static str)>) {
    let head = template.trim_start();
    if crate::parse::template::is_bare_keypath_tr(head) {
        return ("tr(...) with one key", Some(("bip86", 86, "")));
    }
    for (start, script, name) in [
        ("wpkh(", "wpkh(...)", Some(("bip84", 84, ""))),
        ("pkh(", "pkh(...)", Some(("bip44", 44, ""))),
        ("sh(wpkh(", "sh(wpkh(...))", Some(("bip49", 49, ""))),
        ("sh(wsh(", "sh(wsh(...))", Some(("bip48", 48, "/1'"))),
        ("wsh(", "wsh(...)", Some(("bip48", 48, "/2'"))),
        ("sh(", "sh(...)", None),
        ("tr(", "tr(...) with a script", None),
    ] {
        if head.starts_with(start) {
            return (script, name);
        }
    }
    ("this script", None)
}

/// `None`: not a name. A name whose BIP does not cover the script is refused:
/// the path on the card is what an heir follows.
fn parse_path_name(
    s: &str,
    template: &str,
    network: bitcoin::Network,
) -> Option<Result<DerivationPath, CliError>> {
    let name = s.to_ascii_lowercase();
    let covers = name_covers(&name)?;
    // Only names select a coin. An explicit path remains authoritative,
    // including an older off-mainnet card that recorded coin 0.
    let coin = u32::from(network != bitcoin::Network::Bitcoin);
    let (script, standard) = standard_name(template);
    let fits = match standard {
        Some((fit, purpose, last)) if fit == name => Ok(format!("m/{purpose}'/{coin}'/0'{last}")),
        Some((_, purpose, last)) => {
            let path = format!("m/{purpose}h/{coin}h/0h{}", last.replace('\'', "h"));
            Err(format!(
                "The standard path of {script} is {path}: if your wallet shows its keys there, \
                 run the same command with --path {path}, else with --path and the path that your \
                 wallet shows."
            ))
        }
        None => Err(format!(
            "None of the names is for {script}: run the same command with --path and the path at \
             which your wallet shows its keys."
        )),
    };
    Some(match fits {
        Ok(path) => Ok(DerivationPath::from_str(&path).expect("fixed named path")),
        Err(way) => Err(CliError::Input(format!(
            "--path {s} does not fit this script: {covers}, and this is {script}. {way}"
        ))),
    })
}

/// `md verify`: a name that does not fit the script is refused, and the card in
/// hand can be of the time when md took it. Name the path it stood for.
pub fn with_old_name(e: CliError, arg: Option<&str>, network: bitcoin::Network) -> CliError {
    let old = arg.and_then(|a| old_named_path(a, network));
    match (e, old) {
        (CliError::Input(refusal), Some(old)) => CliError::Input(format!(
            "{refusal} An earlier md wrote m/{old} for this name on every script: to check a card \
             of that time, run the same command with --path \"m/{old}\"."
        )),
        (e, _) => e,
    }
}

/// What a name stood for before it followed the script.
pub fn old_named_path(s: &str, network: bitcoin::Network) -> Option<DerivationPath> {
    let (purpose, last) = match s {
        "bip44" => (44, ""),
        "bip49" => (49, ""),
        "bip84" => (84, ""),
        "bip86" => (86, ""),
        "bip48" => (48, "/2'"),
        _ => return None,
    };
    let coin = u32::from(network != bitcoin::Network::Bitcoin);
    let path = format!("m/{purpose}'/{coin}'/0'{last}");
    Some(DerivationPath::from_str(&path).expect("fixed named path"))
}

fn parse_path_hex(s: &str) -> Result<Option<DerivationPath>, CliError> {
    let Some(rest) = s.strip_prefix("0x") else {
        return Ok(None);
    };
    let n = Some(rest)
        .filter(|r| r.bytes().all(|b| b.is_ascii_hexdigit()))
        .and_then(|r| u32::from_str_radix(r, 16).ok())
        .ok_or_else(|| CliError::Input(format!("--path hex value invalid: {s}")))?;
    // Hex indicator selects a single hardened account-level path m/n'.
    let path = DerivationPath::from_str(&format!("m/{n}'"))
        .map_err(|e| CliError::Input(format!("--path hex {s} → m/{n}': {e}")))?;
    Ok(Some(path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bitcoin::Network::{Bitcoin, Regtest, Signet, Testnet};

    const ANY: &str = "wpkh(@0/<0;1>/*)";

    /// Every name on every script: the path of its BIP, or a refusal that names
    /// the standard path of the script. BIP-48: 1' is p2sh-p2wsh, 2' is p2wsh.
    #[test]
    fn a_name_is_the_path_of_its_bip_for_the_script_or_refused() {
        let scripts = [
            ("pkh(@0/<0;1>/*)", "bip44", "44'/C'/0'"),
            ("sh(wpkh(@0/<0;1>/*))", "bip49", "49'/C'/0'"),
            (ANY, "bip84", "84'/C'/0'"),
            ("tr(@0/<0;1>/*)", "bip86", "86'/C'/0'"),
            ("wsh(multi(1,@0/<0;1>/*))", "bip48", "48'/C'/0'/2'"),
            ("sh(wsh(multi(1,@0/<0;1>/*)))", "bip48", "48'/C'/0'/1'"),
            ("sh(multi(1,@0/<0;1>/*))", "", ""),
            ("tr(@0/<0;1>/*,pk(@1/<0;1>/*))", "", ""),
        ];
        for (network, coin) in [
            (Bitcoin, "0"),
            (Testnet, "1"),
            (Signet, "1"),
            (Regtest, "1"),
        ] {
            for (template, fit, path) in scripts {
                let path = path.replace('C', coin);
                for name in ["bip44", "bip49", "bip84", "bip86", "bip48", "BIP48"] {
                    let got = parse_path(name, template, network);
                    if name.eq_ignore_ascii_case(fit) {
                        assert_eq!(got.unwrap().to_string(), path, "{template}");
                        continue;
                    }
                    let e = got.unwrap_err().to_string();
                    assert!(e.contains(&format!("--path {name} does not fit")), "{e}");
                    let way = path.replace('\'', "h");
                    let named = e.contains(&format!("run the same command with --path m/{way},"));
                    assert_eq!(named, !fit.is_empty(), "{template} {name}: {e}");
                }
            }
        }
    }

    #[test]
    fn a_literal_path_keeps_its_coin() {
        for network in [Bitcoin, Testnet, Signet, Regtest] {
            for p in ["84'/0'/3'", "48'/0'/0'/2'"] {
                let got = parse_path(&format!("m/{p}"), ANY, network).unwrap();
                assert_eq!(got.to_string(), p);
            }
        }
    }

    #[test]
    fn parses_hex() {
        let p = parse_path("0x05", ANY, Signet).unwrap();
        assert_eq!(p.to_string(), "5'");
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_path("not-a-path", ANY, Signet).is_err());
    }
}
