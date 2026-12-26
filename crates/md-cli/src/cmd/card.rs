//! From the md1 strings a person gives to one card, for every reading verb.

use crate::error::CliError;
use md_codec::Descriptor;
use md_codec::bitstream::BitReader;
use md_codec::chunk::{ChunkHeader, reassemble_with_opts};
use md_codec::decode::{DecodeOpts, decode_md1_string_with_opts};
use md_codec::encode::strip_display_separators;

/// The md1 strings in one argument or line, without display separators. A
/// whole card can stand in one quoted argument (`"$(cat card.txt)"`): each word
/// that begins with `md1` begins a string, and every other word belongs to the
/// string before it, as the groups of a grouped string do.
pub(crate) fn strings_in(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let word = strip_display_separators(word);
        let begins = word.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("md1"));
        match out.last_mut() {
            Some(last) if !begins => last.push_str(&word),
            _ => out.push(word),
        }
    }
    out.retain(|s| !s.is_empty());
    out
}

/// The md1 strings of the positional arguments. `flag` is the way this verb
/// reads a file: `--in`, or `- <` for a verb that has only standard input.
pub(crate) fn strings_of_args(args: &[String], flag: &str) -> Result<Vec<String>, CliError> {
    let mut out = Vec::new();
    for (n, arg) in args.iter().enumerate() {
        let strings = strings_in(arg);
        let is_md1 = |s: &String| s.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("md1"));
        if !strings.iter().any(is_md1) && std::path::Path::new(arg).is_file() {
            let how = if flag == "--in" {
                "give the file with --in FILE"
            } else {
                "put `-` in its place and give the file on standard input: - < FILE"
            };
            return Err(CliError::Input(format!(
                "the {} argument is the name of a file, not an md1 string. To read the md1 \
                 strings in it, {how}.",
                crate::cmd::ordinal(n + 1)
            )));
        }
        // An empty argument stays one, for the refusal that names it.
        if strings.is_empty() {
            out.push(String::new());
        }
        out.extend(strings);
    }
    Ok(out)
}

/// Decode a card, and say which string of a set is missing or there twice.
pub(crate) fn read(strings: &[String], opts: DecodeOpts) -> Result<Descriptor, CliError> {
    let refs: Vec<&str> = strings.iter().map(String::as_str).collect();
    match refs.as_slice() {
        [one] => decode_md1_string_with_opts(one, opts),
        many => reassemble_with_opts(many, opts),
    }
    .map_err(|e| match &e {
        md_codec::Error::ChunkSetIncomplete { .. } | md_codec::Error::ChunkIndexGap { .. } => {
            match places(&refs) {
                Some(places) => CliError::Input(format!("codec error: {e}. {places}")),
                None => e.into(),
            }
        }
        _ => e.into(),
    })
}

/// `String 3 of 4 is missing.` The numbers are the order in which `md encode`
/// printed the strings.
fn places(strings: &[&str]) -> Option<String> {
    let headers = strings
        .iter()
        .map(|s| {
            let (bytes, bits) = md_codec::codex32::unwrap_string(s).ok()?;
            ChunkHeader::read(&mut BitReader::with_bit_limit(&bytes, bits)).ok()
        })
        .collect::<Option<Vec<_>>>()?;
    let count = headers.first()?.count;
    let times = |i: u8| headers.iter().filter(|h| h.index == i).count();
    let list = |which: &dyn Fn(usize) -> bool| -> Vec<String> {
        (0..count)
            .filter(|&i| which(times(i)))
            .map(|i| (i + 1).to_string())
            .collect()
    };
    let say = |numbers: Vec<String>, one: &str, more: &str| match numbers.len() {
        0 => None,
        1 => Some(format!("String {} of {count} {one}.", numbers[0])),
        _ => Some(format!("Strings {} of {count} {more}.", numbers.join(", "))),
    };
    let said: Vec<String> = [
        say(list(&|n| n == 0), "is missing", "are missing"),
        say(
            list(&|n| n > 1),
            "is there more than once: give it once",
            "are there more than once: give each once",
        ),
    ]
    .into_iter()
    .flatten()
    .collect();
    (!said.is_empty()).then(|| {
        format!(
            "{} The numbers are the order in which the strings of the card were printed.",
            said.join(" ")
        )
    })
}

#[cfg(test)]
mod tests {
    use super::strings_in;

    #[test]
    fn a_word_that_begins_with_md1_begins_a_string() {
        for (text, want) in [
            (
                "md1pq tvyy-y4qq\nmd1pz abcd",
                vec!["md1pqtvyyy4qq", "md1pzabcd"],
            ),
            ("MD1PQ\r\nMD1PZ", vec!["MD1PQ", "MD1PZ"]),
            // Groups of two, and a string that a line break cuts.
            ("md 1p qt", vec!["md1pqt"]),
            ("md1pq\ntvyy", vec!["md1pqtvyy"]),
            (" \n", vec![]),
        ] {
            assert_eq!(strings_in(text), want, "{text:?}");
        }
    }
}
