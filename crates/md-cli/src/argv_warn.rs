//! An argument that holds an ms1 string, or a BIP-39 phrase, is public the moment it is typed
//! (`mk-md-argv-ms1-unwarned`). `md` takes neither, so the call runs on as before and stderr gets
//! a warning and the history purge block first. No message holds any part of an argument.

use std::io::Write;

use unicode_normalization::UnicodeNormalization;

const TOOL: &str = "md";
const PHRASE_RUN: usize = 12;

/// The sentence approved for ms, with this tool's name. It stands before the purge steps.
const SEEN: &str = "While a command runs, every user of this machine can read its arguments (`ps`, /proc/$PID/cmdline), and `md` cannot prevent that. Your shell has ALREADY written the line to its history. If other people have accounts here, treat the secret as seen.";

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
    damaged_ms1(groups(raw).map(|w| (0, w))).is_some()
}

/// The first and last position of an ms1 string that was typed with up to four wrong characters:
/// it is as good as the right one to who reads it. Such a string is one word, or groups of one
/// size (the last may be shorter), of 48 or more characters in all, so prose is none.
fn damaged_ms1<'a>(pieces: impl Iterator<Item = (usize, &'a str)>) -> Option<(usize, usize)> {
    const WRONG: usize = 4;
    let pieces: Vec<(usize, &str)> = pieces.collect();
    let opens = |w: &str| w.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("ms1"));
    (0..pieces.len())
        .filter(|&s| opens(pieces[s].1))
        .find_map(|s| {
            let size = pieces[s].1.chars().count();
            // The `1` after `ms` is in no data alphabet.
            let (mut total, mut wrong, mut found) = (0, 0, None);
            for (i, w) in &pieces[s..] {
                let n = w.chars().count();
                total += n;
                wrong += w
                    .chars()
                    .filter(|c| !DATA.contains(c.to_ascii_lowercase()))
                    .count();
                if n > size || wrong > WRONG + 1 {
                    break;
                }
                if total >= 48 {
                    found = Some((pieces[s].0, *i));
                }
                if n < size {
                    break;
                }
            }
            found
        })
}

/// The words of one argument between blanks and the punctuation a label or a plate puts there.
fn groups(raw: &str) -> impl Iterator<Item = &str> {
    raw.split(|c: char| c.is_whitespace() || ",;:=-_./\"'()[]{}<>".contains(c))
        .filter(|w| !w.is_empty())
}

/// The words of one argument, as the lists spell them.
fn words(raw: &str) -> impl Iterator<Item = String> + '_ {
    raw.split(|c: char| {
        c.is_whitespace() || matches!(c, ',' | ';' | ':' | '=' | '-' | '_' | '.' | '/')
    })
    .map(|w| w.trim_matches(|c: char| c.is_ascii_punctuation()))
    // A numbered list is still a phrase: a plain number does not end the run.
    .filter(|w| !w.is_empty() && !w.bytes().all(|b| b.is_ascii_digit()))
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

/// The same over all arguments. A flag stands between two groups as an empty word.
fn damaged_run(argv: &[String]) -> Option<(usize, usize)> {
    damaged_ms1(argv.iter().enumerate().skip(1).flat_map(|(i, arg)| {
        let (breaks, text) = piece(arg);
        breaks
            .then_some((i, ""))
            .into_iter()
            .chain(groups(text).map(move |w| (i, w)))
    }))
}

/// The first and last position of a phrase typed unquoted.
fn phrase_run(argv: &[String], after: usize) -> Option<(usize, usize)> {
    bip39::Language::ALL.iter().find_map(|lang| {
        let (mut run, mut start, mut end) = (0usize, 0usize, 0usize);
        for (i, arg) in argv.iter().enumerate().skip(after) {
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

/// What may stand between the tool and its verb in a history line: blanks, tabs, quotes, a `\`
/// and a line break. No quote character is written out, because the steps quote the pattern with
/// one. A file name such as `md-encode.txt` is not reached.
const BETWEEN: &str = "[^[:alnum:]_./-]+";

/// The steps that take `words` (a regular expression) out of the history, as they are printed.
///
/// One form for the `sed` of GNU, macOS and FreeBSD: no `-i`; the pattern holds POSIX extended
/// expressions only (no `\b`); a label ends its `-e`; and `LC_ALL=C` takes a history file with
/// any bytes, as zsh writes it. The `sed` of `mnemonic_io_lib::remedy::history_purge_block`
/// (0.1.3) is GNU's alone, so the block is here until the library prints this form.
///
/// `sed -i` puts a new file in the place of a history file that is a symbolic link, and the file
/// the link led to keeps the secret. So the cleaned lines go to a file beside it and are copied
/// back THROUGH the name (`>|` for `noclobber`), which keeps the link, the owner and the mode.
/// Nothing is copied back if `sed` fails; the file beside stays if the copy fails. Its name is
/// not `.new`, which zsh uses itself.
///
/// A command is matched whole, not by the line: zsh ends every line of a command but the last
/// with `\`, so those are joined first; bash marks the start of a command only when it writes the
/// times, so the steps have it write them (in a subshell, which leaves the setting alone). Without
/// those marks the whole file is one command, so bash rewrites only after the marks are written.
///
/// HISTFILE is first followed through its links (`:P`, `readlink -f`). zsh puts a new file in the
/// place of a link when it saves, and bash cannot save through a relative link from another folder.
fn purge_block(surface: &str, words: &str) -> String {
    let pattern = format!("(^|[^[:alnum:]_]){words}([^[:alnum:]_]|$)");
    let rewrite = |join: &str| {
        format!(
            "(umask 077; if LC_ALL=C sed -E {join} -e '/{pattern}/d' \"$HISTFILE\" >| \
             \"$HISTFILE.clean\"; then cat \"$HISTFILE.clean\" >| \"$HISTFILE\" && rm -f \
             \"$HISTFILE.clean\"; else rm -f \"$HISTFILE.clean\"; fi)"
        )
    };
    let zsh = format!(
        "HISTFILE=$HISTFILE:P; fc -W; {}; h=$HISTSIZE; HISTSIZE=0; HISTSIZE=$h; fc -R",
        rewrite(r"-e ':a' -e '/\\$/{$!{N;ba' -e '};}'")
    );
    let bash = format!(
        "f=$(readlink -f \"$HISTFILE\") && HISTFILE=$f; if (HISTTIMEFORMAT=; history -w); then \
         {}; history -c; history -r; history -w; else echo 'Nothing was removed: bash could not \
         write its history file.'; fi",
        rewrite("-e '/^#[0-9]+$/!{H;$!d;}' -e 'x;/./!d'")
    );
    format!(
        "TO PURGE WHAT ALREADY LEAKED -- match on the COMMAND, never on the secret, or you type it \
         into history a second time. Run ALL of the steps: your shell is still holding that entry \
         in MEMORY, so editing the history FILE alone changes nothing and the entry is written back \
         when you exit.\n\
         \x20         zsh:    {zsh}\n\
         \x20         bash:   {bash}\n\
         \x20         fish:   history clear-session\n\
         \x20         (The zsh and bash steps take out EVERY command with `{surface}` in it, not \
         just the leaked one. They write the cleaned history to \"$HISTFILE.clean\" and copy it \
         back. If `sed` reports an error, nothing was changed and the secret is still there. If \
         `cat` reports an error, keep \"$HISTFILE.clean\", your history without the secret: make \
         room, close this shell, then copy that file over the history file.)\n\
         \x20         (fish's recipe clears the whole session's history, not just the leaked line \
         -- unrelated commands from this shell go with it, and entries from EARLIER fish sessions \
         are not reached, so run it in the shell that leaked. Every `history delete` spelling has \
         to be handed the secret to match on at a prompt that records it, and --prefix blocks on \
         that prompt without deleting anything.)\n\
         \x20         and `shred -u` any file you pasted it from.\n\
         \x20     (On zsh, `history -d` does NOT delete -- -d prints timestamps. It would report \
         success and purge nothing. Editing the file on its own is the SAME trap, measured on \
         stock zsh 5.9.2 and bash 5: the entry is only in memory, sed exits 0 having changed a \
         file that never held it, and the shell saves it at exit anyway.)"
    )
}

/// What a secret on the command line is.
#[derive(Clone, Copy)]
enum Kind {
    Ms1,
    Phrase,
    PrivateKey,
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
    let describe = |kind: Kind| match kind {
        Kind::PrivateKey => (
            "a PRIVATE key",
            "a public key",
            format!(
                "none on `{surface}`, which takes public keys only: give the xpub or tpub that \
                 your wallet shows for this key"
            ),
        ),
        Kind::Ms1 => (
            "a secret (an ms1 share)",
            "ms1 input",
            format!(
                "none on `{surface}`, which takes no ms1 card; `ms inspect -` and \
                     `ms decode -` read one from stdin"
            ),
        ),
        Kind::Phrase => (
            "a secret (a BIP-39 phrase)",
            "phrase input",
            format!(
                "none on `{surface}`, which takes no phrase; `ms encode --phrase -` reads one \
                     from stdin"
            ),
        ),
    };
    let mut warn = |subject: String, kind: Kind| {
        let (what, reader, channel) = describe(kind);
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
        let kind = if holds_ms1(arg) {
            Kind::Ms1
        } else if crate::parse::keys::holds_private_key(arg) {
            Kind::PrivateKey
        } else if holds_phrase(arg) {
            Kind::Phrase
        } else {
            continue;
        };
        let n = arg.chars().count();
        warn(format!("argument {position} ({n} characters) looks"), kind);
        found = true;
    }
    // Nothing in one argument: a secret typed unquoted is spread over neighbours.
    if !found {
        let run = ms1_run(argv)
            .or_else(|| damaged_run(argv))
            .map(|r| (r, Kind::Ms1))
            // The verb may be a word of a list (`address`): the run starts after it.
            .or_else(|| {
                let after = if surface == TOOL { 1 } else { 2 };
                phrase_run(argv, after).map(|r| (r, Kind::Phrase))
            });
        if let Some(((first, last), kind)) = run {
            warn(format!("arguments {first} through {last} look"), kind);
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
    out.push_str(&format!("  {SEEN}\n"));
    let words = surface.replace(' ', BETWEEN);
    for l in purge_block(&surface, &words).lines() {
        out.push_str(&format!("  {l}\n"));
    }
    out.push_str(
        "  Then look at your history and see that the entry is gone; do not type the secret to \
         search for it.",
    );
    if surface != TOOL {
        out.push_str(&format!(
            " If it is still there, run the steps again with `{TOOL}` in place of `{words}`: that \
             removes every line that names `{TOOL}`."
        ));
    }
    out.push_str(&format!(
        " If it stands in a line without `{TOOL}` (an alias or a variable), run the steps again \
         with a word of that line that is not secret in place of `{words}`."
    ));
    out.push('\n');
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
