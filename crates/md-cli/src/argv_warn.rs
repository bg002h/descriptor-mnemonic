//! An argument that holds an ms1 string, or a BIP-39 phrase, is public the moment it is typed
//! (`mk-md-argv-ms1-unwarned`). `md` takes neither, so the call runs on as before and stderr gets
//! a warning and the history purge block first. No message holds any part of an argument.

use std::io::Write;

use unicode_normalization::UnicodeNormalization;

const TOOL: &str = "md";
const PHRASE_RUN: usize = 12;

const LINE_BREAK: &str = "A line break was typed inside that argument: bash and zsh keep such an \
entry on more than one history line, and the `sed` in the purge steps removes only the line that names the \
command. In those steps, in place of the `sed`, open the file \"$HISTFILE\" in an editor, delete every line \
of that entry, and save.";

const DATA: &str = "qpzry9x8gf2tvdw0s3jn54khce6mua7l";

/// The characters of one argument that a plate or a card shows between its groups.
fn separator(c: char) -> bool {
    c.is_whitespace() || c == '-' || c == ','
}

/// `ms1`, then data-alphabet characters, 48 or more in all, anywhere in the argument, with
/// display separators dropped and in either case (`ms`'s rule).
fn holds_ms1(raw: &str) -> bool {
    let (mut back2, mut back1, mut run) = ('\0', '\0', 0usize);
    for c in raw.chars().filter(|&c| !separator(c)) {
        let c = c.to_ascii_lowercase();
        if (back2, back1, c) == ('m', 's', '1') {
            run = 3;
        } else if run > 0 {
            run = if DATA.contains(c) { run + 1 } else { 0 };
        }
        if run >= 48 {
            return true;
        }
        (back2, back1) = (back1, c);
    }
    false
}

/// The words of one argument, as the lists spell them.
fn words(raw: &str) -> impl Iterator<Item = String> + '_ {
    raw.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | ':' | '='))
        .map(|w| w.trim_matches(|c: char| c.is_ascii_punctuation()))
        .filter(|w| !w.is_empty())
        .map(|w| w.nfkd().collect::<String>().to_lowercase())
}

/// [`PHRASE_RUN`] or more words of one BIP-39 list in a row, anywhere in the argument.
fn holds_phrase(raw: &str) -> bool {
    let words: Vec<String> = words(raw).collect();
    words.len() >= PHRASE_RUN
        && bip39::Language::ALL.iter().any(|lang| {
            let mut run = 0;
            words.iter().any(|w| {
                run = if lang.find_word(w).is_some() {
                    run + 1
                } else {
                    0
                };
                run >= PHRASE_RUN
            })
        })
}

/// What an argument adds to a run that crosses arguments, and whether it breaks the run first:
/// a flag does, and only the value after its `=` counts.
fn piece(arg: &str) -> (bool, &str) {
    if arg.starts_with('-') {
        (true, arg.split_once('=').map_or("", |(_, v)| v))
    } else {
        (false, arg)
    }
}

/// The first and last position of an ms1 string typed unquoted, in groups.
fn ms1_run(argv: &[String]) -> Option<(usize, usize)> {
    let (mut back2, mut back1) = (('\0', 0), ('\0', 0));
    let (mut run, mut start) = (0usize, 0usize);
    for (i, arg) in argv.iter().enumerate().skip(1) {
        let (breaks, text) = piece(arg);
        if breaks {
            (back2, back1, run) = (('\0', 0), ('\0', 0), 0);
        }
        for c in text.chars().filter(|&c| !separator(c)) {
            let c = c.to_ascii_lowercase();
            if (back2.0, back1.0, c) == ('m', 's', '1') {
                (run, start) = (3, back2.1);
            } else if run > 0 {
                run = if DATA.contains(c) { run + 1 } else { 0 };
            }
            if run >= 48 {
                // The groups that follow belong to the same string.
                let more = argv[i + 1..].iter().take_while(|a| {
                    !a.starts_with('-')
                        && a.chars()
                            .all(|c| separator(c) || DATA.contains(c.to_ascii_lowercase()))
                });
                return Some((start, i + more.count()));
            }
            (back2, back1) = (back1, (c, i));
        }
    }
    None
}

/// The first and last position of a phrase typed unquoted.
fn phrase_run(argv: &[String]) -> Option<(usize, usize)> {
    bip39::Language::ALL.iter().find_map(|lang| {
        let (mut run, mut start, mut end) = (0usize, 0usize, 0usize);
        for (i, arg) in argv.iter().enumerate().skip(1) {
            let (breaks, text) = piece(arg);
            if breaks {
                if run >= PHRASE_RUN {
                    break;
                }
                run = 0;
            }
            for word in words(text) {
                if lang.find_word(&word).is_some() {
                    if run == 0 {
                        start = i;
                    }
                    (run, end) = (run + 1, i);
                } else if run >= PHRASE_RUN {
                    return Some((start, end));
                } else {
                    run = 0;
                }
            }
        }
        (run >= PHRASE_RUN).then_some((start, end))
    })
}

/// The warning block for this command line (`argv[0]` is the tool), or `None`. `verbs` are the
/// tool's own: only one of them is ever written into the purge pattern.
fn block(argv: &[String], verbs: &[String]) -> Option<String> {
    let surface = match argv.get(1) {
        Some(v) if verbs.contains(v) => format!("{TOOL} {v}"),
        _ => TOOL.to_string(),
    };
    let mut out = String::new();
    let mut channels: Vec<String> = Vec::new();
    let mut broken = false;
    let describe = |ms1: bool| {
        if ms1 {
            (
                "a secret (an ms1 share)",
                "ms1 input",
                format!(
                    "none on `{surface}`, which takes no ms1 card; `ms inspect -` and \
                     `ms decode -` read one from stdin"
                ),
            )
        } else {
            (
                "a secret (a BIP-39 phrase)",
                "phrase input",
                format!(
                    "none on `{surface}`, which takes no phrase; `ms encode --phrase -` reads one \
                     from stdin"
                ),
            )
        }
    };
    let mut warn = |subject: String, ms1: bool| {
        let (what, reader, channel) = describe(ms1);
        out.push_str(&format!(
            "warning: {subject} like {what}; it is now in your shell history. It was not taken as \
             {reader}; the channel below names what reads it.\n"
        ));
        if !channels.contains(&channel) {
            channels.push(channel);
        }
    };
    let mut found = false;
    for (position, arg) in argv.iter().enumerate().skip(1) {
        let ms1 = holds_ms1(arg);
        if ms1 || holds_phrase(arg) {
            let n = arg.chars().count();
            warn(format!("argument {position} ({n} characters) looks"), ms1);
            broken |= arg.contains('\n');
            found = true;
        }
    }
    // Nothing in one argument: a secret typed unquoted is spread over neighbours.
    if !found {
        let run = ms1_run(argv)
            .map(|r| (r, true))
            .or_else(|| phrase_run(argv).map(|r| (r, false)));
        if let Some(((first, last), ms1)) = run {
            warn(format!("arguments {first} through {last} look"), ms1);
            broken |= argv[first..=last].iter().any(|a| a.contains('\n'));
        }
    }
    if out.is_empty() {
        return None;
    }
    out.push_str("  Use a private channel next time:\n");
    for c in channels {
        out.push_str(&format!("        {c}\n"));
    }
    out.push('\n');
    if broken {
        out.push_str(&format!("  {LINE_BREAK}\n"));
    }
    for l in mnemonic_io_lib::remedy::history_purge_block(&surface).lines() {
        out.push_str(&format!("  {l}\n"));
    }
    Some(out)
}

/// Print the warning, if this call needs one. A stderr that cannot be written adds nothing.
pub fn announce(command: &clap::Command) {
    let argv: Vec<String> = std::env::args_os()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let verbs: Vec<String> = command
        .get_subcommands()
        .map(|s| s.get_name().to_string())
        .collect();
    if let Some(b) = block(&argv, &verbs) {
        let _ = std::io::stderr().write_all(b.as_bytes());
    }
}
