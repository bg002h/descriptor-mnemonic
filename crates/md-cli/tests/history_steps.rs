//! The steps for taking a typed secret out of the shell history, held word for word. No step
//! rewrites a history: a person takes the line out in an editor. The same text is that of
//! `mnemonic_io_lib::remedy::history_purge_block`, whose tests run the printed lines in bash, zsh
//! and fish. Published test words only.

use std::process::{Command, Stdio};

const TOOL: &str = "md";
const BIN: &str = env!("CARGO_BIN_EXE_md");

/// The seed card of the published all-`abandon` entropy.
const CARD: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

/// The block as it is printed for the command `words`, two blanks in from the margin.
fn printed(words: &str) -> String {
    [
        "YOUR SHELL MAY KEEP THIS COMMAND, WITH THE SECRET, IN ITS HISTORY. To take it out:".to_string(),
        "  1. Close every open terminal. A shell can write its history when it closes.".to_string(),
        "  2. Open one new terminal and type the line for your shell:".to_string(),
        "       bash or zsh:  f=$HISTFILE; unset HISTFILE; nano \"$f\"".to_string(),
        format!("       fish:         history delete --contains \"{words}\""),
        "     If fish answers with an error, you have an alias or function called `history`: type `env XDG_CONFIG_HOME=/dev/null fish` first.".to_string(),
        "     In Terminal on macOS each window has a history file of its own, and copies stay behind. There, type this line in place of the one above, and do step 3 in each file (Ctrl+X goes on to the next one):".to_string(),
        "       zsh:   unset HISTFILE; nano ~/.zsh_history ~/.zsh_sessions/*.history".to_string(),
        "       bash:  unset HISTFILE; nano ~/.bash_history ~/.bash_sessions/*.history".to_string(),
        "     If zsh says `no matches found`, leave out the second name.".to_string(),
        format!("  3. bash or zsh: find each line with `{words}` (Ctrl+W), delete it whole (Ctrl+K), save (Ctrl+O, Enter) and leave (Ctrl+X). A command typed on several lines: delete all of them."),
        "     fish: type the number of each command that holds the secret, then Enter.".to_string(),
        "     If nothing is found (two blanks, an alias or a line break can hide the command), search for a shorter part of it, or in nano read the newest lines, at the end of the file (Alt+/).".to_string(),
        "     zsh can put a plain file in the place of a history file that is a link, and the file that the link led to keeps the command: edit that file too.".to_string(),
        "  4. Close that terminal, open a new one, and look in the history again.".to_string(),
        "Search for the command, never for the secret: typing the secret would put it there again. Any other editor will do. If the editor shows an empty file, your shell keeps no history file (on macOS, see step 2).".to_string(),
        "and `shred -u` any file you pasted it from.".to_string(),
    ]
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
