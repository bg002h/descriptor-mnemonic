//! The network rule, soft half (SPEC_network_rule_rest_v0_1 §1, §2, §3.2): a
//! path's coin type that disagrees with its key, or with the run's network for
//! a card (an md1 card records no network), is refused unless
//! `--accept-coin-type-mismatch` is given. The hard half — a key's version
//! against `--network` — has already run wherever this is called, so a key's
//! class is the run's.

use crate::error::CliError;
use crate::parse::keys::network_name;
use bitcoin::bip32::{ChildNumber, DerivationPath};
use md_codec::origin_path::PathDeclPaths;
use std::fmt::Write as _;

/// Who a path belongs to, which picks the sentence.
pub enum Source {
    /// A key with a version: `key @<i>`.
    Key,
    /// An mk1 key card.
    Mk1Card,
    /// A slot of a keyed md1 card, compared with `--network`.
    Md1Card { network_given: bool },
}

/// One mismatched key: its name, its path, and the path's coin type.
pub struct Mismatch {
    who: String,
    path: DerivationPath,
    coin: u32,
}

/// The coin type of `path`: its second step when that is `0h` or `1h` and the
/// first is a purpose that carries one. Any other path has none.
fn coin_type(path: &DerivationPath) -> Option<u32> {
    let mut steps = path.into_iter();
    match (steps.next()?, steps.next()?) {
        (
            ChildNumber::Hardened {
                index: 44 | 48 | 49 | 84 | 86 | 87 | 352 | 270028,
            },
            ChildNumber::Hardened { index: c @ (0 | 1) },
        ) => Some(*c),
        _ => None,
    }
}

/// The keys of `keys` (in slot or card order) whose path says the other
/// network than `network`.
pub fn mismatches(
    network: bitcoin::Network,
    keys: impl IntoIterator<Item = (String, DerivationPath)>,
) -> Vec<Mismatch> {
    let want = u32::from(network != bitcoin::Network::Bitcoin);
    keys.into_iter()
        .filter_map(|(who, path)| {
            let coin = coin_type(&path)?;
            (coin != want).then_some(Mismatch { who, path, coin })
        })
        .collect()
}

fn class(coin: u32) -> &'static str {
    if coin == 0 { "mainnet" } else { "test-network" }
}

fn spelled(path: &DerivationPath) -> String {
    let mut s = String::from("m");
    for step in path {
        match step {
            ChildNumber::Hardened { index } => write!(s, "/{index}h"),
            ChildNumber::Normal { index } => write!(s, "/{index}"),
        }
        .expect("writing to a String");
    }
    s
}

/// Without `accept`: the refusal, one line per key. With it: the warnings on
/// stderr. Nothing to accept: nothing, either way.
pub fn gate(
    found: &[Mismatch],
    source: &Source,
    network: bitcoin::Network,
    accept: bool,
) -> Result<(), CliError> {
    if found.is_empty() {
        return Ok(());
    }
    let net = network_name(network);
    if accept {
        for m in found {
            let at = if network == bitcoin::Network::Bitcoin {
                "mainnet"
            } else {
                "test-network"
            };
            eprintln!(
                "warning: network mismatch (coin type) accepted with --accept-coin-type-mismatch: \
                 {}'s path {} is a {} path; the output is for {net}. A signer or recovery tool that \
                 looks only at {at} paths will not find coins sent here.",
                m.who,
                spelled(&m.path),
                class(m.coin)
            );
        }
        return Ok(());
    }
    let lines: Vec<String> = found
        .iter()
        .map(|m| {
            let Mismatch { who, path, coin } = m;
            let path = spelled(path);
            let c = *coin;
            let key = 1 - c;
            let (path_class, key_class) = (class(c), class(key));
            let head = format!(
                "network mismatch (coin type): {who}'s path {path} is a {path_class} path (coin \
                 type {c}h)"
            );
            match source {
                Source::Md1Card { network_given } => {
                    let run = if *network_given {
                        format!("--network is {net}")
                    } else {
                        "this run is on mainnet (no --network given)".to_string()
                    };
                    let remedy = if c == 0 {
                        "--network mainnet"
                    } else {
                        "--network signet, --network testnet or --network regtest"
                    };
                    format!(
                        "{head}, but {run}. Nothing was written. An md1 card does not say which \
                         network its keys are for. For a {path_class} wallet, rerun with {remedy}. \
                         To use this path on {net} as it is, add --accept-coin-type-mismatch: the \
                         output is then for {net} and this warning is printed every time."
                    )
                }
                Source::Key | Source::Mk1Card => {
                    let pfx = if key == 0 { "xpub" } else { "tpub" };
                    let card = if matches!(source, Source::Mk1Card) {
                        ", and make the mk1 card again from that key"
                    } else {
                        ""
                    };
                    format!(
                        "{head}, but {who} is a {key_class} key ({pfx}). Nothing was written. If \
                         this wallet already exists, change neither key nor path (another path is \
                         another wallet): add --accept-coin-type-mismatch; the output is then for \
                         {net} and this warning is printed every time. Only for a new wallet whose \
                         path is a mistake: export the key again from its signer at the {key_class} \
                         path (coin type {key}h){card}."
                    )
                }
            }
        })
        .collect();
    // main() puts `md: ` on the first line.
    Err(CliError::Network(lines.join("\nmd: ")))
}

/// The written origin of each slot of `d` (`key @<i>`): its own override, else
/// the path declaration. A slot with none comes out empty, which has no coin
/// type. Unlike `md_codec`'s `expand_per_at_n` this refuses nothing: a missing
/// origin is for the verb's own checks to name.
fn slot_origins(d: &md_codec::encode::Descriptor) -> Vec<(String, DerivationPath)> {
    (0..d.n)
        .filter_map(|i| {
            let own = d
                .tlv
                .origin_path_overrides
                .as_ref()
                .and_then(|v| v.iter().find(|(idx, _)| *idx == i).map(|(_, p)| p));
            let path = match (own, &d.path_decl.paths) {
                (Some(p), _) => p,
                (None, PathDeclPaths::Shared(p)) => p,
                (None, PathDeclPaths::Divergent(v)) => v.get(usize::from(i))?,
            };
            Some((
                format!("key @{i}"),
                crate::seat::satisfy::origin_path_to_derivation(path),
            ))
        })
        .collect()
}

/// `md encode --key`: the path the card will carry for each slot that has a
/// key — the one written in the template, or `--path`, which `encode` puts
/// over it. Read before the canonical origins are filled in: a path md infers
/// is no source.
pub fn keyed_slot_mismatches(
    d: &md_codec::encode::Descriptor,
    keyed: &[u8],
    network: bitcoin::Network,
) -> Vec<Mismatch> {
    let keyed: Vec<String> = keyed.iter().map(|i| format!("key @{i}")).collect();
    mismatches(
        network,
        slot_origins(d)
            .into_iter()
            .filter(|(who, _)| keyed.contains(who)),
    )
}

/// `md address` and `md descriptor`: the seating's card mismatches when cards
/// were seated; else each written origin of `--template` keys; else each path
/// of the keyed md1 card against the run's network.
pub fn gate_wallet(
    d: &md_codec::encode::Descriptor,
    seated: Option<&[Mismatch]>,
    template: bool,
    network: bitcoin::Network,
    network_given: bool,
    accept: bool,
) -> Result<(), CliError> {
    if let Some(found) = seated {
        return gate(found, &Source::Mk1Card, network, accept);
    }
    let source = if template {
        Source::Key
    } else {
        Source::Md1Card { network_given }
    };
    gate(
        &mismatches(network, slot_origins(d)),
        &source,
        network,
        accept,
    )
}
