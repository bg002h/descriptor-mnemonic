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
    Md1Card { network_given: bool, mixed: bool },
}

/// One key to check: its name, its fingerprint if one is known, and its path.
pub type KeyOrigin = (String, Option<[u8; 4]>, DerivationPath);

/// One mismatched key, and the coin type of its path.
pub struct Mismatch {
    who: String,
    fp: Option<[u8; 4]>,
    path: DerivationPath,
    coin: u32,
}

impl Mismatch {
    /// `md verify` found the card right. `md encode` asks before it makes such
    /// a card, so the person hears of it here too.
    pub fn verify_warning(&self, network: bitcoin::Network) -> String {
        format!(
            "warning: the card is as you gave it, but {}'s path {} is a {} path and its key is \
             for {}. A signer or recovery tool that looks only at the paths of that network will \
             not find these coins. Compare the path with the one your wallet shows.",
            self.who,
            spelled(&self.path),
            class(self.coin),
            network_name(network)
        )
    }
}

/// The coin type of `path`: its second step when that is `0h` or `1h` and the
/// first is a purpose that carries one. Any other path has none.
pub(crate) fn coin_type(path: &DerivationPath) -> Option<u32> {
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
    keys: impl IntoIterator<Item = KeyOrigin>,
) -> Vec<Mismatch> {
    let want = u32::from(network != bitcoin::Network::Bitcoin);
    keys.into_iter()
        .filter_map(|(who, fp, path)| {
            let coin = coin_type(&path)?;
            (coin != want).then_some(Mismatch {
                who,
                fp,
                path,
                coin,
            })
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
            let Mismatch {
                who,
                fp,
                path,
                coin,
            } = m;
            let path = spelled(path);
            let c = *coin;
            let key = 1 - c;
            let (path_class, key_class) = (class(c), class(key));
            let head = format!(
                "network mismatch (coin type): {who}'s path {path} is a {path_class} path (coin \
                 type {c}h)"
            );
            match source {
                Source::Md1Card { network_given, mixed } => {
                    let run = if *network_given {
                        format!("--network is {net}")
                    } else {
                        "this run is on mainnet (no --network given)".to_string()
                    };
                    if *mixed {
                        return format!("{head}, but {run}. Nothing was written. This card has both mainnet and test-network paths. Check the intended network and each path. To use this path on {net} as it is, add --accept-coin-type-mismatch: the output is then for {net} and this warning is printed every time.");
                    }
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
                    // Amendment 3, C1 (with its correction): the key is typed,
                    // or comes from an mk1 card that sits beside an md1 card.
                    // Amendment 8, H1: a typed key exported again for the path's
                    // network also needs that `--network`.
                    let rerun_same = if c == 0 {
                        ", and rerun with that key and --network mainnet"
                    } else {
                        ", and rerun with that key and the wallet's --network (testnet, signet or \
                         regtest)"
                    };
                    let (again, remake_same, remake_new) = match source {
                        Source::Mk1Card => (
                            "make both cards again, md1 and mk1, with the key and the path it \
                             shows",
                            ", and make the mk1 card again from that key",
                            "make both cards again, the md1 with that path and the mk1 from that \
                             key",
                        ),
                        _ => (
                            "rerun with the key and the path it shows, without the flag",
                            rerun_same,
                            "rerun with that key and that path",
                        ),
                    };
                    // The fingerprint, not `@<i>`, finds the key in a wallet's
                    // software. Amendment 5, D4: 00000000 counts as not known.
                    let which = fp.filter(|f| *f != [0; 4]).map_or_else(
                        || "this key".to_string(),
                        |f| format!("the key with fingerprint {}", crate::format::text::hex(&f)),
                    );
                    let pfx = if key == 0 { "xpub" } else { "tpub" };
                    let (path_net, pfx2) = if c == 0 {
                        ("mainnet", "an xpub")
                    } else {
                        ("a test network", "a tpub")
                    };
                    format!(
                        "{head}, but {who} is a {key_class} key ({pfx}). Nothing was written. If \
                         this wallet already exists, first look up the path of {which} in the \
                         wallet's own software. If it shows another path, {again}. If it shows \
                         {path} and the wallet is on {net}, change neither key nor path (another \
                         path is another wallet): add --accept-coin-type-mismatch; the output is \
                         then for {net} and this warning is printed every time. If the wallet, old \
                         or new, is for {path_net}, export the key again at {path} with its signer \
                         set to {path_net} ({pfx2}){remake_same}. For a new wallet on {net}, export \
                         the key again from its signer at the {key_class} path (coin type {key}h), \
                         and {remake_new}."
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
fn slot_origins(d: &md_codec::encode::Descriptor) -> Vec<KeyOrigin> {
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
            let fp = d
                .tlv
                .fingerprints
                .as_ref()
                .and_then(|v| v.iter().find(|(idx, _)| *idx == i).map(|(_, f)| *f));
            Some((
                format!("key @{i}"),
                fp,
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
            .filter(|(who, ..)| keyed.contains(who)),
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
    let origins = slot_origins(d);
    let source = if template {
        Source::Key
    } else {
        let mixed = [0, 1]
            .iter()
            .all(|c| origins.iter().any(|(_, _, p)| coin_type(p) == Some(*c)));
        Source::Md1Card {
            network_given,
            mixed,
        }
    };
    gate(&mismatches(network, origins), &source, network, accept)
}
