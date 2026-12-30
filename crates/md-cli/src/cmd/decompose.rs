//! `md decompose` — CLI surface for the D row (SPEC P3; plan §3 C3).
//!
//! stdout is the machine contract; notes and advisories go to stderr, the
//! convention every other verb here follows.

use crate::decompose::{Decomposition, decompose};
use crate::error::CliError;

/// What to print. The default prints the three artifacts SPEC P3 names —
/// template, key lines, fingerprint flags — under `#` headers; the single-
/// section forms exist so each can be redirected straight into the file the
/// next command wants (`--emit keys > keys.txt` is a `mk encode --keys` file).
#[derive(Copy, Clone, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Emit {
    /// Template, key lines and fingerprint flags, under `#` headers. Like `template`, this default refuses fixed paths.
    All,
    /// The keyless BIP-388 template alone, one line, no checksum. REFUSES when a key's use-site is one an md1 card cannot hold (a fixed step such as `/0/*`, or none).
    Template,
    /// The origin-notated key records alone — an `mk encode --keys` file.
    Keys,
    /// The `--fingerprint @i=HEX` flags alone.
    Fingerprints,
    /// The canonicalised concrete descriptor with a recomputed checksum.
    Descriptor,
    /// Runnable `md encode` / `mk encode` command lines for each mint route proven to reproduce the descriptor
    Commands,
}

pub struct DecomposeArgs<'a> {
    pub descriptors: &'a [String],
    pub in_file: Option<&'a std::path::Path>,
    pub emit: Emit,
    pub network: bitcoin::Network,
    pub accept_coin_type_mismatch: bool,
}

pub fn run(a: DecomposeArgs<'_>) -> Result<u8, CliError> {
    // D2 (§6j J2): two or more `-` positionals are refused before anything is
    // read; `D -` (one `-` beside a descriptor) is unchanged.
    if a.in_file.is_none() {
        crate::cmd::refuse_two_dashes(a.descriptors)?;
    }
    let raw = match a.in_file {
        Some(p) => crate::decompose::read_descriptor_file(p)?,
        // R7 -- `-` on the positional reads stdin, the convention every
        // other reading verb already has (`cmd/mod.rs:20-33`). Checked only
        // when it is the SOLE positional value: `clap`'s own `num_args =
        // 1..` lets `-` sit alongside other values, and only a lone `-`
        // unambiguously means "read the descriptor from stdin" rather than
        // being a (nonsensical) descriptor string of its own.
        None if a.descriptors.len() == 1 && a.descriptors[0] == "-" => {
            crate::decompose::read_descriptor_stdin()?
        }
        None => a.descriptors.to_vec(),
    };
    let d = decompose(&raw, a.network)?;

    // 2.0: no emission prints a template an md1 card cannot hold.
    if matches!(a.emit, Emit::Template | Emit::All) {
        if let Some(m) = &d.template_refusal {
            return Err(CliError::Decompose(m.clone()));
        }
    }

    // `commands` has refusals of its own; they come before the coin type's.
    let command_lines = match a.emit {
        Emit::Commands => commands(&d, a.network)?,
        _ => Vec::new(),
    };
    let mismatched = crate::coin_type::mismatches(
        a.network,
        d.occurrences.iter().enumerate().filter_map(|(i, o)| {
            let (fp, path) = o.origin.as_ref()?;
            Some((format!("key @{i}"), Some(fp.to_bytes()), path.clone()))
        }),
    );
    crate::coin_type::gate(
        &mismatched,
        &crate::coin_type::Source::Key,
        a.network,
        a.accept_coin_type_mismatch,
    )?;
    // Past the gate with a mismatch: the flag was given, and every printed
    // line that checks carries it on, since it would refuse without it.
    let command_lines: Vec<String> = command_lines
        .into_iter()
        .map(|block| {
            if mismatched.is_empty() {
                block
            } else if block.starts_with("md encode ") && block.contains("--key ") {
                format!("{block} \\\n  --accept-coin-type-mismatch")
            } else if block.starts_with("mk encode ") {
                format!("{block} --accept-coin-type-mismatch")
            } else {
                block
            }
        })
        .collect();

    match a.emit {
        Emit::Template => println!("{}", d.template),
        Emit::Descriptor => println!("{}", d.descriptor),
        Emit::Keys => {
            for line in key_block(&d) {
                println!("{line}");
            }
        }
        Emit::Fingerprints => {
            for f in d.fingerprint_flags() {
                println!("{f}");
            }
        }
        Emit::All => {
            println!("# template — `md encode <TEMPLATE>` / `md descriptor --template`");
            println!("{}", d.template);
            println!("# keys — BIP-380 origin notation, one record per line (`mk encode --keys`)");
            for line in key_block(&d) {
                println!("{line}");
            }
            println!("# fingerprints — per-slot flags for `md encode` / `md descriptor`");
            for f in d.fingerprint_flags() {
                println!("{f}");
            }
        }
        Emit::Commands => {
            for line in &command_lines {
                println!("{line}");
            }
            // On stderr: stdout is the script.
            if command_lines.iter().any(|l| l.starts_with("mk encode ")) {
                eprintln!("note: the `mk encode` line needs mk 0.24.0 or later (--tie).");
            }
        }
    }

    for n in &d.notes {
        eprintln!("note: {n}");
    }
    Ok(0)
}

/// The key records, with an origin-less one preceded by a `#` comment saying
/// it cannot be minted. mk's own reader skips `#` lines and blank lines, so
/// the comment costs the file nothing — and mk refuses the bare record itself
/// ("expected BIP-380 origin notation `[fingerprint/path]xpub`", measured),
/// which is exactly the truth the comment states in advance.
fn key_block(d: &Decomposition) -> Vec<String> {
    let mut out = Vec::new();
    for (i, o) in d.occurrences.iter().enumerate() {
        if o.origin.is_none() {
            out.push(format!(
                "# @{i} states no origin — NOT mk-mintable; `mk encode --keys` refuses this record."
            ));
        }
        out.push(o.record.clone());
    }
    out
}

/// POSIX single-quote a value so the emitted line is genuinely RUNNABLE.
///
/// Not cosmetic: every md template carries `'` as its hardened marker (SPEC
/// "Canonicalisation" — 44 apostrophes in the composed pathological
/// descriptor), and a naive `'{template}'` closes the quote at the first
/// hardened step. The `'\''` idiom — close, escaped quote, reopen — is the
/// portable way out, and `emit_commands_route1_line_actually_runs` executes
/// the result rather than eyeballing it.
pub(crate) fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

/// **SPEC P3 "Origin-less keys":** `--emit commands` refuses when any key
/// lacks an origin, naming the keys and the reason. The template, keys and
/// descriptor emissions still work — only the MINT instructions are withheld,
/// because they are the ones that would not run.
pub(crate) fn commands(
    d: &Decomposition,
    network: bitcoin::Network,
) -> Result<Vec<String>, CliError> {
    let missing = d.origin_less();
    if !missing.is_empty() {
        let named = missing
            .iter()
            .map(|i| {
                let r = &d.occurrences[*i].record;
                format!("@{i} ({}…)", &r[..16.min(r.len())])
            })
            .collect::<Vec<_>>()
            .join(", ");
        return Err(CliError::Decompose(format!(
            "--emit commands cannot be produced: {} key(s) state no origin in this descriptor \
             — {named}. An mk1 key card binds a key to the origin it was derived at BY DESIGN, \
             so a card cannot be minted for an origin the input never stated, and \
             `mk encode --keys` refuses such a record (\"expected BIP-380 origin notation \
             `[fingerprint/path]xpub`\"). The emissions that mint nothing still work: \
             {}. To mint, add the origin \
             to the descriptor — the wallet that produced it knows the derivation path.",
            missing.len(),
            if d.template_refusal.is_some() {
                "`--emit keys`, `--emit descriptor`"
            } else {
                "`--emit template`, `--emit keys`, `--emit descriptor`"
            }
        )));
    }
    if let Some(m) = &d.template_refusal {
        return Err(CliError::Decompose(m.clone()));
    }

    let fps: Vec<String> = d
        .occurrences
        .iter()
        .enumerate()
        .filter_map(|(i, o)| {
            o.fingerprint()
                .map(|f| format!("--fingerprint {}", sh_quote(&format!("@{i}={f}"))))
        })
        .collect();

    let key_args: Vec<String> = d
        .occurrences
        .iter()
        .enumerate()
        .map(|(i, o)| format!("@{i}={}", o.xpub))
        .collect();
    let fp_args: Vec<String> = d
        .occurrences
        .iter()
        .enumerate()
        .filter_map(|(i, o)| o.fingerprint().map(|f| format!("@{i}={f}")))
        .collect();
    let mut route1: Vec<String> = Vec::new();
    route1
        .push("# ── route 1: the KEYED card — one md1 artifact carrying template + keys ──".into());
    let keys: Vec<String> = d
        .occurrences
        .iter()
        .enumerate()
        .map(|(i, o)| {
            // The key AS PARSED — SPEC P3 "Key emission is round-trip-grade".
            format!("--key {}", sh_quote(&format!("@{i}={}", o.xpub)))
        })
        .collect();
    // F-548: EMIT THE FLAG THE NOTE ALREADY DESCRIBES. This block says "ready to
    // run" and, for a keyless path, printed commands that are not: `md encode`
    // refuses with "All spend paths must require a signature". The emitter
    // already KNEW -- it appends a note saying the template may not be accepted
    // -- and still printed the command without the flag that accepts it.
    //
    // Scoped to the signature rule specifically. A template md rejects for some
    // OTHER reason must not be handed `--experimental`, which would only move
    // the failure and imply the flag was the answer.
    let experimental = crate::parse::template::parse_template(&d.template, &[], &[])
        .err()
        .is_some_and(|e| e.to_string().contains("require a signature"));
    let xflag = if experimental {
        " \\\n  --experimental"
    } else {
        ""
    };
    // F-672: route 1 carries the KEYS, and `md encode` checks their version
    // bytes against its own `--network` (default mainnet). Decompose has
    // already required every key to match `network` (`check_network`), so a
    // test-network recipe must say so or md refuses it ("expected mainnet
    // xpub version 0488B21E, got 043587CF"). Mainnet stays flag-free, byte
    // for byte what it printed before. Route 2 carries no keys, so no flag.
    let nflag = match network {
        bitcoin::Network::Bitcoin => "",
        bitcoin::Network::Testnet => " \\\n  --network testnet",
        bitcoin::Network::Signet => " \\\n  --network signet",
        bitcoin::Network::Regtest => " \\\n  --network regtest",
        // `bitcoin::Network` is non-exhaustive; md's `--network` offers only
        // the four above (`CliNetwork`), so nothing else reaches here.
        _ => "",
    };
    route1.push(format!(
        "md encode {} \\\n  {} \\\n  {}{}{}",
        sh_quote(&d.template),
        keys.join(" \\\n  "),
        fps.join(" \\\n  "),
        xflag,
        nflag
    ));
    let mut route2: Vec<String> = Vec::new();
    route2.push(
        "# ── route 2: the SPLIT set — a keyless policy card + one mk1 card per key ──".into(),
    );
    route2.push(format!(
        "md encode {} \\\n  {}{} \\\n  --out policy.md1",
        sh_quote(&d.template),
        fps.join(" \\\n  "),
        xflag
    ));
    // `printf`, not a here-document, which fish does not have.
    let records: Vec<String> = d.occurrences.iter().map(|o| sh_quote(&o.record)).collect();
    route2.push(format!(
        "printf '%s\\n' \\\n  {} \\\n  > keys.txt",
        records.join(" \\\n  ")
    ));

    // 2.2 / 2.3: print a route only after proving it.
    let p1 = crate::decompose::prove::prove_route1(d, &key_args, &fp_args, experimental, network);
    // The policy card of route 2 holds no key, and `mk` takes the wallet's name
    // only from a card that holds every key or from `--tie`. All keys are here,
    // so the line carries the tie.
    let p2 = crate::decompose::prove::prove_route2(d, &fp_args, experimental, network).map(|tie| {
        // `mk encode` refuses a path with a step that lost its mark. The descriptor states the
        // path, so the line carries `mk`'s own way out.
        let exact = d
            .occurrences
            .iter()
            .filter_map(|o| o.origin.as_ref())
            .any(|(_, path)| crate::parse::path::mk_needs_path_exact(path));
        let exact = if exact { " --path-exact" } else { "" };
        route2.push(format!("mk encode --keys keys.txt --tie {tie}{exact}"));
    });
    let withheld = |n: u8, reason: &str| {
        format!("# ── route {n} withheld: {reason}; see `md decompose --emit template` ──")
    };
    let mut out = Vec::new();
    match (p1, p2) {
        (Ok(()), Ok(())) => {
            out.extend(route1);
            out.push(String::new());
            out.extend(route2);
        }
        (Err(r1), Ok(())) => {
            out.push(withheld(1, &r1));
            out.push(String::new());
            out.extend(route2);
        }
        (Ok(()), Err(r2)) => {
            out.extend(route1);
            out.push(String::new());
            out.push(withheld(2, &r2));
        }
        (Err(r1), Err(r2)) => {
            let r1 = r1.trim_end_matches('.');
            let r2 = r2.trim_end_matches('.');
            return Err(CliError::Decompose(format!(
                "--emit commands cannot be produced: no mint route reproduces this descriptor. \
                 route 1: {r1}. route 2: {r2}. The emissions that mint nothing still work: \
                 `--emit template`, `--emit keys`, `--emit descriptor`."
            )));
        }
    }
    Ok(out)
}
