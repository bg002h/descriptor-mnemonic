//! `md gen-man --out <DIR>` — emit roff man pages for the whole `md` CLI tree.
//!
//! Generates one `*.1` page per (sub)command directly from the compiled clap
//! `Command` tree via `clap_mangen::generate_to`. The pages are
//! binary-faithful by construction: clap_mangen renders from the same
//! `clap::Command` the binary parses, so a page cannot drift from the actual
//! flag surface (no content-fidelity gate is needed — SPEC §1 non-goals).
//!
//! **Naive call — NO pre-`.build()` (SPEC §2, C-1).** `clap_mangen::generate_to`
//! builds the tree internally *after* `disable_help_subcommand(true)`. An
//! external `root.build()` would run first and materialize the `help`
//! pseudo-subcommand shadow tree as real entries, poisoning the output with
//! spurious `*-help*.1` pages. The bare call below is clean.

use crate::error::CliError;
use clap::CommandFactory;
use std::fs;
use std::path::PathBuf;

use crate::Cli;

pub fn run(out: PathBuf) -> Result<u8, CliError> {
    fs::create_dir_all(&out)
        .map_err(|e| CliError::Io(format!("cannot create the --out directory: {e}")))?;
    // Naive call: Cli::command() is UNBUILT; generate_to builds internally and
    // suppresses the auto `help` subcommand (C-1). Do NOT pre-`.build()`.
    clap_mangen::generate_to(Cli::command(), &out).map_err(|e| {
        CliError::Io(format!(
            "cannot write the man pages into the --out directory: {e}"
        ))
    })?;
    Ok(0)
}

// Keep test-only filesystem reads out of the production source tree.
#[cfg(test)]
#[path = "../../tests/support/gen_man.rs"]
mod tests;
