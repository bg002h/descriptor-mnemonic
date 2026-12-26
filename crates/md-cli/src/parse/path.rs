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
    network: bitcoin::Network,
) -> Result<Vec<String>, CliError> {
    let mut replaced = Vec::new();
    if let Some(arg) = path {
        let parsed = parse_path(arg, network)?;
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

/// A path typed without quotes loses its `'` marks to the shell, and what is
/// left (`m/48/0/0/2`) reads as a good path of keys that no wallet has. The
/// same rule as `mk encode` (mk-cli `cmd/path_mark.rs`): under a known purpose
/// the steps down to the account (for 48 the script type) are hardened. A path
/// written in the template is in quotes already and stays allowed.
fn refuse_lost_marks(path: &DerivationPath) -> Result<(), CliError> {
    use bitcoin::bip32::ChildNumber::{self, Hardened, Normal};
    let steps: &[ChildNumber] = path.as_ref();
    let Some(Normal { index: purpose } | Hardened { index: purpose }) = steps.first() else {
        return Ok(());
    };
    let hardened = match purpose {
        45 => 1,
        48 => 4,
        44 | 49 | 84 | 86 | 87 => 3,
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
    Err(CliError::Input(format!(
        "the path m{read} has no hardening mark on a step that has one in BIP-{purpose}, so md did \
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
        Some(arg) => Some(to_origin_path(Some(&parse_path(arg, network)?))),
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
pub fn parse_path(arg: &str, network: bitcoin::Network) -> Result<DerivationPath, CliError> {
    if let Some(p) = parse_path_name(arg, network) {
        return Ok(p);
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

/// The verify hint for a card minted before named `--path` forms followed the
/// network (md-cli 0.24.0): `Some(text)` when `arg` is a named form and
/// `network` is not mainnet, naming both paths. Explicit and hex paths never
/// change with the network, so they get no hint.
/// `template_states`: a placeholder of the template states a path, so the
/// hint says where to write the old one instead of naming `--path`.
pub fn named_path_coin_note(
    arg: &str,
    network: bitcoin::Network,
    template_states: bool,
) -> Option<String> {
    if network == bitcoin::Network::Bitcoin {
        return None;
    }
    let current = parse_path_name(arg, network)?;
    let old = parse_path_name(arg, bitcoin::Network::Bitcoin)?;
    let remedy = if template_states {
        format!(
            "take --path off and write m/{old} as the path of each key in the template \
             (@N/{old}/<0;1>/*), in place of any path there"
        )
    } else {
        format!("run the same command with --path \"m/{old}\"")
    };
    Some(format!(
        "note: --path {arg} is m/{current} on {} (coin type 1' off mainnet since md-cli 0.24.0). \
         A card made by an earlier md with --path {arg} records m/{old}: if this card is that old, \
         {remedy}.",
        crate::parse::keys::network_name(network)
    ))
}

fn parse_path_name(s: &str, network: bitcoin::Network) -> Option<DerivationPath> {
    // Only names select a coin. An explicit path remains authoritative,
    // including an older off-mainnet card that recorded coin 0.
    let (purpose, suffix) = match s {
        "bip44" => (44, ""),
        "bip49" => (49, ""),
        "bip84" => (84, ""),
        "bip86" => (86, ""),
        "bip48" => (48, "/2'"),
        _ => return None,
    };
    let coin = u32::from(network != bitcoin::Network::Bitcoin);
    Some(
        DerivationPath::from_str(&format!("m/{purpose}'/{coin}'/0'{suffix}"))
            .expect("fixed named path"),
    )
}

fn parse_path_hex(s: &str) -> Result<Option<DerivationPath>, CliError> {
    let Some(rest) = s.strip_prefix("0x") else {
        return Ok(None);
    };
    let n = u32::from_str_radix(rest, 16)
        .map_err(|_| CliError::Input(format!("--path hex value invalid: {s}")))?;
    // Hex indicator selects a single hardened account-level path m/n'.
    let path = DerivationPath::from_str(&format!("m/{n}'"))
        .map_err(|e| CliError::Input(format!("--path hex {s} → m/{n}': {e}")))?;
    Ok(Some(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_name_bip48() {
        let p = parse_path("bip48", bitcoin::Network::Bitcoin).unwrap();
        assert_eq!(p.to_string(), "48'/0'/0'/2'");
    }

    #[test]
    fn named_coin_follows_network_and_literal_coin_is_preserved() {
        use bitcoin::Network::{Bitcoin, Regtest, Signet, Testnet};
        for (network, coin) in [(Bitcoin, 0), (Testnet, 1), (Signet, 1), (Regtest, 1)] {
            for (name, purpose, tail) in [
                ("bip44", 44, ""),
                ("bip48", 48, "/2'"),
                ("bip49", 49, ""),
                ("bip84", 84, ""),
                ("bip86", 86, ""),
            ] {
                let expected = format!("{purpose}'/{coin}'/0'{tail}");
                assert_eq!(parse_path(name, network).unwrap().to_string(), expected);
            }
            assert_eq!(
                parse_path("m/84'/0'/3'", network).unwrap().to_string(),
                "84'/0'/3'"
            );
        }
    }

    #[test]
    fn parses_hex() {
        let p = parse_path("0x05", bitcoin::Network::Signet).unwrap();
        assert_eq!(p.to_string(), "5'");
    }

    #[test]
    fn parses_literal() {
        let p = parse_path("m/48'/0'/0'/2'", bitcoin::Network::Signet).unwrap();
        assert_eq!(p.to_string(), "48'/0'/0'/2'");
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_path("not-a-path", bitcoin::Network::Signet).is_err());
    }
}
