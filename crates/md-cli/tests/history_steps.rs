//! The text about a secret in the shell history, held word for word. No step rewrites the main
//! history: a person takes the command out. The same text is that of
//! `mnemonic_io_lib::remedy::history_purge_block`, whose tests run the printed lines in bash, zsh
//! and fish. Published test words only.

use std::process::{Command, Stdio};

mod history_text;

const TOOL: &str = "md";
const BIN: &str = env!("CARGO_BIN_EXE_md");

/// The seed card of the published all-`abandon` entropy.
const CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

/// The block as it is printed for the command `words`, two blanks in from the margin.
fn printed(words: &str) -> String {
    history_text::text(words, std::env::consts::OS)
        .iter()
        .fold(String::new(), |all, l| all + "  " + l + "\n")
}

fn stderr(args: &[&str]) -> String {
    let out = Command::new(BIN)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// The block follows the sentence about who else can read the line, and none of the old steps and
/// sentences is printed.
fn holds(e: &str, words: &str) {
    assert_eq!(e.matches("If your zsh history file").count(), 1);
    let want = format!("treat the secret as seen.\n{}", printed(words));
    assert!(e.contains(&want), "expected:\n{want}\nin:\n{e}");
    for gone in [
        "sed ",
        "clear-session",
        "history -c",
        "fc -",
        ".clean",
        "TO PURGE",
        "Then look at your history",
    ] {
        assert!(!e.contains(gone), "{gone:?} in:\n{e}");
    }
}

#[test]
fn the_history_steps_are_the_printed_text_for_a_verb() {
    holds(&stderr(&["inspect", CARD]), &format!("{TOOL} inspect"));
}

/// A verb that is not one of the tool's is never put into the text.
#[test]
fn the_history_steps_name_the_tool_alone_without_a_verb() {
    holds(&stderr(&[CARD]), TOOL);
}
