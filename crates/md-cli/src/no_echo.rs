//! `md` never prints back the text of an argument in an error (MDE-W5,
//! architect tools-clap-echo-1208).
//!
//! md's inputs are expressions (templates, descriptors, paths, compose
//! specs) and their diagnostics come from md's own parsers and from
//! miniscript's, which quote the fragment they could not read: an
//! `unrecognized name 'abandon'` prints a typed phrase back. Naming each such
//! site cannot close the class, since a parser added or upgraded later quotes
//! again, so the error line itself is scrubbed where it is printed: every
//! maximal run of four or more characters that the line shares with an
//! argument, widened to whole words, is replaced by "(not echoed)", unless its
//! words are only md's own vocabulary (its declared names, miniscript's
//! fragment names, the compose words), public keys (an xpub, an md1 or mk1
//! string, a fingerprint) and short lists of numbers (a path, an age, an
//! index, a chunk-set id: never long enough to hold a secret's indices, dice
//! rolls or hex), plus at most one word of md's own prose. Public keys in an
//! argument are masked before matching: md shows keys by design.

use std::collections::{BTreeMap, BTreeSet};

/// Shorter common runs carry no information about an argument.
const MIN_RUN: usize = 4;

/// Words md and miniscript print in their own text, besides the grammar's.
const WORDS: &[&str] = &[
    "pk",
    "pkh",
    "wpkh",
    "wsh",
    "sh",
    "tr",
    "multi",
    "sortedmulti",
    "multi_a",
    "sortedmulti_a",
    "thresh",
    "and_v",
    "and_b",
    "and_n",
    "andor",
    "or_b",
    "or_c",
    "or_d",
    "or_i",
    "older",
    "after",
    "sha256",
    "hash256",
    "ripemd160",
    "hash160",
    "pk_k",
    "pk_h",
    "raw_pkh",
    "addr",
    "raw",
    "rawtr",
    "combo",
    "true",
    "false",
    "nums",
    "liana",
    "keyless",
    "of",
    "kofn",
    "plain",
    "multisig",
    "simple",
    "timelocked",
    "inheritance",
    "recovery",
    "tiered",
    "hashlock",
    "gated",
    "decaying",
    "xpub",
    "tpub",
    "xpubs",
    "tpubs",
    "xprv",
    "tprv",
    "md1",
    "mk1",
    "h",
];

/// Every word a scrubbed run may hold and still be printed.
fn vocabulary() -> BTreeSet<String> {
    let mut v: BTreeSet<String> = WORDS.iter().map(|w| (*w).to_string()).collect();
    for name in crate::clap_text::grammar(&<crate::Cli as clap::CommandFactory>::command()) {
        for w in name.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if !w.is_empty() {
                v.insert(w.to_ascii_lowercase());
            }
        }
    }
    v
}

/// A letter or digit of any script, or `_`: a word of a non-English BIP-39
/// list (accented, kana, a single CJK character) is a word too.
fn word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// `c` in lower case when that is one character (every script's simple
/// case pair), else `c`: matching ignores case without changing lengths.
fn fold(c: char) -> char {
    let mut l = c.to_lowercase();
    match (l.next(), l.next()) {
        (Some(x), None) => x,
        _ => c,
    }
}

/// A public key md prints back by design: an xpub or tpub that parses, an md1
/// or mk1 string whose checksum verifies (a phrase glued to the prefix has
/// neither), a compressed public key (66 hex digits from 02 or 03) or an
/// 8-digit hex fingerprint. 64 hex digits (an x-only
/// key, a hash) are also the shape of 256 bits of entropy, so they are not
/// printed back.
fn public_key(w: &str) -> bool {
    let lw = w.to_ascii_lowercase();
    const BECH32: &str = "qpzry9x8gf2tvdw0s3jn54khce6mua7l";
    let hex = |n: usize| w.len() == n && w.chars().all(|c| c.is_ascii_hexdigit());
    ((lw.starts_with("xpub") || lw.starts_with("tpub"))
        && <bitcoin::bip32::Xpub as std::str::FromStr>::from_str(w).is_ok())
        || (lw.starts_with("md1") && md_codec::codex32::unwrap_string(w).is_ok())
        || (lw.starts_with("mk1")
            && lw[3..]
                .chars()
                .map(|c| BECH32.find(c).map(|i| i as u8))
                .collect::<Option<Vec<u8>>>()
                .is_some_and(|d| {
                    mk_codec::string_layer::bch::bch_verify_regular("mk", &d)
                        || mk_codec::string_layer::bch::bch_verify_long("mk", &d)
                }))
        || hex(8)
        || (hex(66) && (lw.starts_with("02") || lw.starts_with("03")))
}

/// A word of a number's shape (R4 step 6): a single ASCII character, a
/// decimal number of at most ten digits (alone, with a one-letter unit, or
/// as `<k>of<n>`), or a fingerprint or chunk-set id (8 or 5 hex digits).
/// Word indices, dice rolls and grouped hex or binary entropy are made of
/// these, so a long list of them is not plain.
fn number_word(w: &str) -> bool {
    let number = |n: &str| !n.is_empty() && n.len() <= 10 && n.chars().all(|c| c.is_ascii_digit());
    (w.chars().count() <= 1 && w.is_ascii())
        || number(w)
        || w.char_indices()
            .last()
            .is_some_and(|(i, c)| c.is_ascii_alphabetic() && number(&w[..i]))
        || w.split_once("of")
            .is_some_and(|(k, n)| number(k) && number(n))
        || ((w.len() == 8 || w.len() == 5) && w.chars().all(|c| c.is_ascii_hexdigit()))
}

/// The most a list of number words may weigh and still be printed: a
/// fingerprint and a 4-step path (76-77), or `m` and 6 steps (78), stay; any
/// whole secret (128 bits or more) weighs more.
const MAX_LIST_WEIGHT: usize = 80;

/// What a number word can carry, in bits, under any encoding: 11 (a BIP-39
/// word index) or 4 per character (a hex digit), whichever is larger.
fn weight(w: &str) -> usize {
    // Two digits and a suffix can carry more than twelve bits.
    if w.len() == 3
        && w.as_bytes()[..2].iter().all(u8::is_ascii_digit)
        && w.as_bytes()[2].is_ascii_alphabetic()
    {
        return 13;
    }
    (4 * w.chars().count()).max(11)
}

include!(concat!(env!("OUT_DIR"), "/md_words.rs"));

/// `arg` in lower case, with each public key in it (an xpub, an md1 string)
/// masked: md prints keys back by design, and a key's letters match md's
/// prose by chance.
fn masked(arg: &str) -> Vec<char> {
    let c: Vec<char> = arg.chars().collect();
    let mut t: Vec<char> = c.iter().copied().map(fold).collect();
    let mut k = 0;
    while k < c.len() {
        if !word_char(c[k]) {
            k += 1;
            continue;
        }
        let start = k;
        while k < c.len() && word_char(c[k]) {
            k += 1;
        }
        let w: String = c[start..k].iter().collect();
        if public_key(&w) && w.len() > 8 {
            t[start..k].iter_mut().for_each(|x| *x = '\0');
        }
    }
    t
}

/// A word that can carry little: vocabulary, a public key, or a number word
/// (see [`number_word`]; [`plain_words`] withdraws it when its list is
/// heavy).
fn plain(w: &str, vocab: &BTreeSet<String>) -> bool {
    number_word(w) || vocab.contains(&w.to_ascii_lowercase()) || public_key(w)
}

/// The words of `m[a..b]` (a group of spans, see [`scrub`]), each with
/// whether it is plain. Every number word of the group outside a key's
/// origin is in ONE LIST, the group's, whatever lies between them (md's own
/// words, `<`, `>`, `*`, `@`, any punctuation, a public key): neither a
/// holder's separators nor a key typed among a secret's numbers split them
/// into light pieces. Each number word is also in one PIECE: each key and
/// the end of its derivation steps cut the message ([`key_cuts`]), so a
/// key's origin weighs with the numbers before it and its steps are a piece
/// of their own. A number word is not plain when its piece, or the group's
/// list (when it is in it), weighs more than [`MAX_LIST_WEIGHT`]: word
/// indices, dice rolls and grouped hex or binary entropy are hidden, in any
/// grouping and with any separator. Two kinds of number word weigh nothing
/// and a wrapper letter weighs 4 ([`list_weight`]). A word of 4 or more hex
/// digits inside a longer all-hex word of a source (`long`) is not plain
/// either, unless it is itself a word of a source as given (`given`): it is
/// a slice of a number the holder typed, such as a phrase's indices joined
/// by a parser.
fn plain_words(
    m: &[char],
    a: usize,
    b: usize,
    vocab: &BTreeSet<String>,
    long: &[String],
    given: &BTreeSet<String>,
) -> Vec<(usize, usize, bool)> {
    let mut words: Vec<(usize, usize, bool)> = Vec::new();
    let mut k = a;
    while k < b {
        if !word_char(m[k]) {
            k += 1;
            continue;
        }
        let s = k;
        while k < b && word_char(m[k]) {
            k += 1;
        }
        let w: String = m[s..k].iter().collect();
        let lw = w.to_ascii_lowercase();
        let slice = lw.len() >= MIN_RUN
            && !given.contains(&lw)
            && lw.chars().all(|c| c.is_ascii_hexdigit())
            && long
                .iter()
                .any(|l| l.len() > lw.len() && l.contains(lw.as_str()));
        words.push((s, k, plain(&w, vocab) && !slice));
    }
    let (cuts, origins) = key_cuts(m);
    let piece = |s: usize| cuts.iter().filter(|&&p| p <= s).count();
    let in_origin = |s: usize| origins.iter().any(|&(oa, ob)| oa <= s && s < ob);
    let mut total: BTreeMap<usize, usize> = BTreeMap::new();
    let mut placeholders: BTreeMap<usize, BTreeSet<String>> = BTreeMap::new();
    let (mut group_total, mut group_placeholders) = (0, BTreeSet::new());
    for &(s, e, _) in &words {
        let w: String = m[s..e].iter().collect();
        if number_word(&w) {
            let seen = placeholders.entry(piece(s)).or_default();
            *total.entry(piece(s)).or_default() += list_weight(m, s, e, seen);
            if !in_origin(s) {
                group_total += list_weight(m, s, e, &mut group_placeholders);
            }
        }
    }
    for w in words.iter_mut() {
        let heavy = total.get(&piece(w.0)).is_some_and(|t| *t > MAX_LIST_WEIGHT)
            || (!in_origin(w.0) && group_total > MAX_LIST_WEIGHT);
        if heavy && number_word(&m[w.0..w.1].iter().collect::<String>()) {
            w.2 = false;
        }
    }
    words
}

/// A public key long enough to be masked in every source ([`masked`]): an
/// xpub or tpub, an md1 or mk1 string, 66 hex digits. It never ends a group
/// of spans (see [`scrub`]).
fn key_word(w: &str) -> bool {
    w.len() > 8 && !number_word(w) && public_key(w)
}

/// An origin's text between `[` and `]`: 8 hex digits (the fingerprint),
/// then any number of `/` and a decimal step of at most 10 digits with an
/// optional `h`, `H` or `'` (`73c5da0a/48h/0h/0h/2h`).
fn origin_text(t: &[char]) -> bool {
    let t: String = t.iter().collect();
    let mut parts = t.split('/');
    let fp = parts.next().unwrap_or("");
    fp.len() == 8
        && fp.chars().all(|c| c.is_ascii_hexdigit())
        && parts.all(|p| {
            let d = p.strip_suffix(['h', 'H', '\'']).unwrap_or(p);
            !d.is_empty() && d.len() <= 10 && d.chars().all(|c| c.is_ascii_digit())
        })
}

/// Where the key words of `m` cut it into pieces (each key's start, and the
/// end of the run of `/`, `<`, `;`, `>`, `*`, `'`, `h`, `H` and digits right
/// after it: `/<0;1>/*`, `/0/*`), and the inside of each origin written right
/// before a key (`[73c5da0a/48h/0h/0h/2h]xpub…`, between `[` and `]`). md
/// prints a descriptor's keys with their origins and steps; each origin
/// weighs up to 77 and stays out of the group's list, so a descriptor with
/// several keys stays printed.
fn key_cuts(m: &[char]) -> (Vec<usize>, Vec<(usize, usize)>) {
    let (mut cuts, mut origins) = (Vec::new(), Vec::new());
    let mut k = 0;
    while k < m.len() {
        if !word_char(m[k]) {
            k += 1;
            continue;
        }
        let s = k;
        while k < m.len() && word_char(m[k]) {
            k += 1;
        }
        let w: String = m[s..k].iter().collect();
        if !key_word(&w) {
            continue;
        }
        if s > 1 && m[s - 1] == ']' {
            let b = s - 1;
            let mut a = b;
            while a > 0 && (m[a - 1].is_ascii_alphanumeric() || "/'".contains(m[a - 1])) {
                a -= 1;
            }
            if a > 0 && m[a - 1] == '[' && origin_text(&m[a..b]) {
                origins.push((a, b));
            }
        }
        cuts.push(s);
        while k < m.len() && (m[k].is_ascii_digit() || "/<;>*'hH".contains(m[k])) {
            k += 1;
        }
        cuts.push(k);
    }
    (cuts, origins)
}

/// The letters of miniscript's wrappers (`a:`, `s:`, `c:`, `t:`, `d:`,
/// `v:`, `j:`, `n:`, `l:`, `u:`).
const WRAPPERS: [char; 10] = ['a', 's', 'c', 't', 'd', 'v', 'j', 'n', 'l', 'u'];

/// What a wrapper letter right before `:` can carry: one of 10 letters,
/// under 4 bits.
const WRAPPER_WEIGHT: usize = 4;

/// The weight of the number word `m[s..e]` in its list: [`weight`], except
/// for two kinds that weigh 0, as they carry nothing a holder chose (the
/// next placeholder, a number right after `@` equal to the count of
/// different numbers after `@` before it in the list, `seen`: `@0`, then
/// `@1`, while a repeated `@0` weighs as usual; and the `0` and the `1` of
/// the multipath `<0;1>`), and a miniscript wrapper letter right before `:`
/// (`v:`, `s:`), which weighs [`WRAPPER_WEIGHT`]. Any other letter before
/// `:` weighs 11, so letters joined by `:` are weighed like any list.
fn list_weight(m: &[char], s: usize, e: usize, seen: &mut BTreeSet<String>) -> usize {
    let at = |i: usize, t: &str| t.chars().enumerate().all(|(j, c)| m.get(i + j) == Some(&c));
    let w: String = m[s..e].iter().collect();
    if s > 0 && m[s - 1] == '@' {
        let next = seen.len().to_string() == w;
        seen.insert(w.clone());
        return if next { 0 } else { weight(&w) };
    }
    if (s > 0 && at(s - 1, "<0;1>")) || (s > 2 && at(s - 3, "<0;1>")) {
        0
    } else if e == s + 1 && WRAPPERS.contains(&m[s]) && at(e, ":") {
        WRAPPER_WEIGHT
    } else {
        weight(&w)
    }
}

/// A span is harmless when each of its words is plain, or all but one are
/// and that one is a word of md's own prose (`MD_WORDS`, built from md's
/// string literals): one English word md prints itself is not an argument's
/// text, and a phrase is several words.
fn harmless(m: &[char], pw: &[(usize, usize, bool)]) -> bool {
    let mut odd = pw
        .iter()
        .filter(|w| !w.2)
        .map(|&(s, e, _)| m[s..e].iter().collect::<String>());
    match (odd.next(), odd.next()) {
        (None, _) => true,
        (Some(w), None) => MD_WORDS
            .binary_search(&w.to_ascii_lowercase().as_str())
            .is_ok(),
        _ => false,
    }
}

/// `msg` with every maximal run of at least [`MIN_RUN`] characters it shares
/// with an argument of `argv` (0 is `md`), ignoring case, widened to the
/// whole words it touches and replaced by "(not echoed)" unless those words
/// are harmless.
pub(crate) fn scrub(msg: &str, argv: &[String]) -> String {
    let vocab = vocabulary();
    let m: Vec<char> = msg.chars().collect();
    let low: Vec<char> = m.iter().copied().map(fold).collect();
    // Step 1: every character of the message inside a maximal run of
    // MIN_RUN+ characters shared with any source, widened to whole words.
    let mut cover = vec![false; m.len()];
    // Step 2: every word of every source, whatever its length.
    let mut words: BTreeSet<String> = BTreeSet::new();
    let mut given: BTreeSet<String> = BTreeSet::new();
    // Each source as given and JOINED (every character that is not
    // alphanumeric removed, `_` too, after masking): a parser that drops
    // separators (mk-codec's HRP, md-codec's data part) quotes the joined
    // text (C1: a phrase of one-character words).
    let mut forms: Vec<(Vec<char>, bool)> = Vec::new();
    for arg in argv.iter().skip(1) {
        let t = masked(arg);
        let j: Vec<char> = t
            .iter()
            .copied()
            .filter(|c| c.is_alphanumeric() || *c == '\0')
            .collect();
        if j != t {
            forms.push((j, false));
        }
        forms.push((t, true));
    }
    for (t, as_given) in forms {
        let tw: String = t.iter().collect();
        for w in tw.split(|c: char| !word_char(c)) {
            if !w.is_empty() {
                if as_given {
                    given.insert(w.to_string());
                }
                words.insert(w.to_string());
            }
        }
        if t.len() < MIN_RUN {
            continue;
        }
        let mut prev = vec![0usize; t.len() + 1];
        for i in 0..low.len() {
            let mut cur = vec![0usize; t.len() + 1];
            for j in 0..t.len() {
                if low[i] == t[j] {
                    cur[j + 1] = prev[j] + 1;
                }
            }
            for j in 0..t.len() {
                let l = cur[j + 1];
                if l < MIN_RUN || (i + 1 < low.len() && j + 1 < t.len() && low[i + 1] == t[j + 1]) {
                    continue;
                }
                // A run counts only when MIN_RUN+ of its characters are word
                // characters: "on a" (shared by "convention as" and "abandon
                // abandon") is punctuation-light glue, not a quoted fragment.
                if m[i + 1 - l..=i].iter().filter(|c| word_char(**c)).count() < MIN_RUN {
                    continue;
                }
                let (mut a, mut b) = (i + 1 - l, i + 1);
                while a > 0 && word_char(m[a - 1]) && word_char(m[a]) {
                    a -= 1;
                }
                while b < m.len() && word_char(m[b]) && word_char(m[b - 1]) {
                    b += 1;
                }
                cover[a..b].iter_mut().for_each(|h| *h = true);
            }
            prev = cur;
        }
    }
    // Step 3: the message's words, each sourced when a character of it is
    // covered or it is a word of a source; step 4: each maximal sequence of
    // sourced words with only non-word characters between them is ONE span,
    // judged whole, whichever sources its words came from.
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut k = 0;
    let mut open: Option<(usize, usize)> = None;
    while k < m.len() {
        if !word_char(m[k]) {
            k += 1;
            continue;
        }
        let start = k;
        while k < m.len() && word_char(m[k]) {
            k += 1;
        }
        let w: String = low[start..k].iter().collect();
        let sourced = cover[start..k].iter().any(|c| *c) || words.contains(&w);
        match (sourced, open) {
            (true, Some((a, _))) => open = Some((a, k)),
            (true, None) => open = Some((start, k)),
            (false, Some(sp)) => {
                spans.push(sp);
                open = None;
            }
            (false, None) => {}
        }
    }
    if let Some(sp) = open {
        spans.push(sp);
    }
    // Every source word of 11 or more hex digits (too long to be a number word).
    let long: Vec<String> = words
        .iter()
        .filter(|w| w.len() > 10 && w.chars().all(|c| c.is_ascii_hexdigit()))
        .cloned()
        .collect();
    // Spans with only key words between them (a key is masked in every
    // source, so it is never sourced and ends the span it sits in) are one
    // GROUP: their number words are weighed together (see [`plain_words`]),
    // so a key typed among a secret's numbers does not split them into
    // light pieces. Each span is still trimmed and hidden on its own.
    let mut groups: Vec<(usize, usize)> = Vec::new();
    for (i, &(a, b)) in spans.iter().enumerate() {
        let joined = i > 0 && {
            let gap: String = m[spans[i - 1].1..a].iter().collect();
            gap.split(|c: char| !word_char(c))
                .all(|w| w.is_empty() || key_word(w))
        };
        match groups.last_mut() {
            Some(g) if joined => g.1 = b,
            _ => groups.push((a, b)),
        }
    }
    let mut hide = vec![false; m.len()];
    for (a, b) in spans {
        let &(ga, gb) = groups
            .iter()
            .find(|g| g.0 <= a && b <= g.1)
            .expect("every span is in a group");
        let pw: Vec<(usize, usize, bool)> = plain_words(&m, ga, gb, &vocab, &long, &given)
            .into_iter()
            .filter(|w| a <= w.0 && w.1 <= b)
            .collect();
        if harmless(&m, &pw) {
            continue;
        }
        // Step 5: a span that is not harmless is hidden from its first word
        // that is not plain or is a number word to its last; other plain
        // words at its edges carry nothing and stay. A number word never
        // stays next to the hidden part: a list cut short there could carry
        // the rest of a grouped secret.
        let kept = |&(s, e, p): &(usize, usize, bool)| {
            p && !number_word(&m[s..e].iter().collect::<String>())
        };
        let Some(first) = pw.iter().find(|w| !kept(w)) else {
            continue;
        };
        let last = pw.iter().rev().find(|w| !kept(w)).unwrap_or(first);
        let (mut a, mut b) = (first.0, last.1);
        // Step 6: the hidden span widens over the shared runs it touches, so
        // a separator, a digit or a fragment inside the run is hidden too.
        while a > 0 && cover[a - 1] {
            a -= 1;
        }
        while b < m.len() && cover[b] {
            b += 1;
        }
        hide[a..b].iter_mut().for_each(|h| *h = true);
    }
    let mut out = String::with_capacity(msg.len());
    let mut i = 0;
    while i < m.len() {
        if hide[i] {
            out.push_str("(not echoed)");
            while i < m.len() && hide[i] {
                i += 1;
            }
        } else {
            out.push(m[i]);
            i += 1;
        }
    }
    out
}

/// Every line of text md has read from a file or standard input
/// (md-file-content-echo): scrubbed like an argument.
static READ: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn remember(text: &str) {
    READ.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .extend(text.lines().map(String::from));
}

/// Remove one leading U+FEFF from `text`, in place (§6j J4): no second copy of
/// the text is made. A second BOM is kept.
fn strip_leading_bom(text: &mut String) {
    if text.starts_with('\u{feff}') {
        text.drain(..'\u{feff}'.len_utf8());
    }
}

/// Read a file the holder named, remove one leading BOM, and remember its text
/// for [`shown`].
pub(crate) fn read_path(path: &std::path::Path) -> std::io::Result<String> {
    let mut text = std::fs::read_to_string(path)?;
    strip_leading_bom(&mut text);
    remember(&text);
    Ok(text)
}

/// Read standard input, remove one leading BOM, and remember its text for
/// [`shown`]. When stdin is a terminal, first print the §6j J3 line on stderr
/// (FIX_stdio_contract D6): `what` names what is read and `flag` the flag that
/// takes a file instead. The line holds no input, so it does not go through
/// [`shown`]; the terminal is left as it is, so what is typed stays visible.
pub(crate) fn read_stdin(what: &str, flag: &str) -> std::io::Result<String> {
    use std::io::IsTerminal;
    if std::io::stdin().is_terminal() {
        eprintln!(
            "md: reading {what} from stdin — end with Ctrl-D. (Or give it with {flag} FILE.)"
        );
    }
    let mut text = String::new();
    std::io::Read::read_to_string(&mut std::io::stdin(), &mut text)?;
    strip_leading_bom(&mut text);
    remember(&text);
    Ok(text)
}

/// [`scrub`] against this process's own command line and every line it read.
pub(crate) fn shown(msg: &str) -> String {
    let mut argv: Vec<String> = std::env::args_os()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    argv.extend(
        READ.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .cloned(),
    );
    scrub(msg, &argv)
}

#[cfg(test)]
mod tests {
    use super::{scrub, strip_leading_bom};

    #[test]
    fn bom_removed_once() {
        for (input, want) in [
            ("\u{feff}x", "x"),
            ("\u{feff}\u{feff}x", "\u{feff}x"),
            ("x", "x"),
        ] {
            let mut t = input.to_string();
            strip_leading_bom(&mut t);
            assert_eq!(t, want, "{input:?}");
        }
    }

    fn argv(a: &[&str]) -> Vec<String> {
        std::iter::once("md")
            .chain(a.iter().copied())
            .map(String::from)
            .collect()
    }

    #[test]
    fn a_quoted_fragment_is_not_echoed_and_vocabulary_is_kept() {
        let a = argv(&["encode", "wsh(pk(@0/<0;1>/*),zqhunter2abandon)"]);
        assert_eq!(
            scrub(
                "template parse error: miniscript parse failed: unrecognized name 'zqhunter2abandon'",
                &a
            ),
            "template parse error: miniscript parse failed: unrecognized name '(not echoed)'"
        );
        let a = argv(&["encode", "wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*))"]);
        let m = "@0 origin path `48'/0'/0'/2'` in wsh(multi(2,@0/<0;1>/*";
        assert_eq!(scrub(m, &a), m);
    }

    /// A phrase typed one word per argument (BIP-39 public vectors), quoted
    /// joined: each word alone is short or one word of md's prose, but the
    /// span is several words drawn from the arguments.
    #[test]
    fn a_phrase_split_across_arguments_is_not_echoed() {
        for p in [
            "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo wrong",
            "legal winner thank year wave sausage worth useful legal winner thank yellow",
        ] {
            let words: Vec<&str> = p.split(' ').collect();
            let a = argv(&[&["decompose"], &words[..]].concat());
            let m = format!("decompose: unrecognized name '{p}'");
            assert_eq!(
                scrub(&m, &a),
                "decompose: unrecognized name '(not echoed)'",
                "{p}"
            );
        }
    }

    /// Separators, digits and fragments inside a shared run are hidden with
    /// it; words of any script are words (BIP-39 Japanese, Spanish and
    /// Chinese lists, entropy 0x00 x 16, the public vector's entropy).
    #[test]
    fn separators_and_non_english_phrases_are_not_echoed() {
        for p in [
            "abandon.abandon.abandon.7.7.7",
            "-.-abandon-abandon-about-.-",
            "あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あおぞら",
            "ábaco ábaco ábaco ábaco ábaco ábaco ábaco ábaco ábaco ábaco ábaco abierto",
            "ÁBACO ÁBACO ÁBACO ÁBACO ÁBACO ÁBACO ÁBACO ÁBACO ÁBACO ÁBACO ÁBACO ABIERTO",
            "的 的 的 的 的 的 的 的 的 的 的 在",
        ] {
            let a = argv(&["compose", "--wrapper", "wsh", "--spend-path", p]);
            let m = format!("path `{p}`: expected <k>of<n> or keyless");
            assert_eq!(
                scrub(&m, &a),
                "path `(not echoed)`: expected <k>of<n> or keyless",
                "{p}"
            );
        }
        let words: Vec<&str> = "的 的 的 的 的 的 的 的 的 的 的 在".split(' ').collect();
        let a = argv(&[&["decompose"], &words[..]].concat());
        let m = "unrecognized name '的 的 的 的 的 的 的 的 的 的 的 在'";
        assert_eq!(scrub(m, &a), "unrecognized name '(not echoed)'");
    }

    /// A phrase written as numbers (BIP-39 entropy 0x00 x 16 as word indices
    /// 0-based and 1-based, zero-padded, numbered; dice rolls; the public
    /// vector's entropy 0c1e24e5917779d297e14d45f14e1a1a as hex in several
    /// groupings, and as binary) is hidden whole, whatever the separator,
    /// also when md's own words or grammar characters split it.
    #[test]
    fn numeric_phrases_are_not_echoed() {
        let hex = "0c1e24e5917779d297e14d45f14e1a1a";
        let group = |n: usize, sep: &str| {
            hex.as_bytes()
                .chunks(n)
                .map(|c| std::str::from_utf8(c).unwrap())
                .collect::<Vec<_>>()
                .join(sep)
        };
        let bits: String = hex
            .chars()
            .flat_map(|c| {
                let d = c.to_digit(16).unwrap();
                (0..4)
                    .rev()
                    .map(move |i| if (d >> i) & 1 == 1 { '1' } else { '0' })
            })
            .collect();
        let binary = bits
            .as_bytes()
            .chunks(8)
            .map(|c| std::str::from_utf8(c).unwrap())
            .collect::<Vec<_>>()
            .join(" ");
        let dice = "16235416623145263124526314253612435162341526341256312";
        let dice_groups = |n: usize| {
            dice.as_bytes()
                .chunks(n)
                .map(|c| std::str::from_utf8(c).unwrap())
                .collect::<Vec<_>>()
                .join(" ")
        };
        let mut forms = vec![
            "0 0 0 0 0 0 0 0 0 0 0 3".to_string(),
            "1 1 1 1 1 1 1 1 1 1 1 4".to_string(),
            "0001,0001,0001,0001,0001,0001,0001,0001,0001,0001,0001,0004".to_string(),
            "1234-0567-1890-0012-0345-0678-0901-1234-1567-1890-0023-0456".to_string(),
            "1) 1 2) 1 3) 1 4) 1 5) 1 6) 1 7) 1 8) 1 9) 1 10) 1 11) 1 12) 4".to_string(),
            "[1] 0001 [2] 0001 [3] 0001 [4] 0001 [5] 0001 [6] 0001".to_string(),
            dice_groups(1),
            dice_groups(5),
            dice_groups(10),
            group(8, " "),
            group(8, "-"),
            group(4, " "),
            group(1, " "),
            group(1, ":"),
            format!("{} {}", group(8, " ")[..17].to_string(), &hex[16..]),
            binary,
            // Split by anything a holder may write between the numbers: a
            // word of V or of MD_WORDS, `<`, `>`, `*` (each of the three
            // alone leaves pieces of 80 or less), bullets, quote marks, `@`
            // and `@`-numbers that repeat.
            "0c1e24e5 917779d2 older 97e14d45 f14e1a1a".to_string(),
            "0c1e24e5 917779d2 about 97e14d45 f14e1a1a".to_string(),
            "1840 0456*1203<0017>1999 0024*0012<0321>1450 0099*1777 0033".to_string(),
            "* 1840 0456 1203 0017\n* 1999 0024 0012 0321\n* 1450 0099 1777 0033".to_string(),
            "> 1840 0456 1203 0017\n> 1999 0024 0012 0321\n> 1450 0099 1777 0033".to_string(),
            "1840 0456 1203 0017/<0;1>/*1999 0024 0012 0321/<0;1>/*1450 0099 1777 0033".to_string(),
            "@0c1e24e5 @917779d2 @97e14d45 @f14e1a1a".to_string(),
            format!(
                "@{}",
                bits.chars()
                    .map(String::from)
                    .collect::<Vec<_>>()
                    .join(" @")
            ),
            // Letters joined by `:`: a letter that is not a wrapper weighs 11
            // and a wrapper letter 4, however many there are.
            "q:w:e:r:t:y:u:i:o:p:a:s:d:f:g:h:j:k:l:z:x:c:v:b:n:m".to_string(),
            "b:e:f:g:h:i:k:m:o:p:q:r:w:x:y:z:b:e:f:g:".to_string(),
            "v:s:a:d:c:t:j:n:l:u:v:s:a:d:c:t:j:n:l:u:v:s:a:d:c:t:".to_string(),
        ];
        forms.push(forms[0].replace(' ', "/"));
        for p in &forms {
            let a = argv(&["compose", "--wrapper", "wsh", "--spend-path", p]);
            let m = format!("path `{p}`: expected <k>of<n> or keyless");
            assert_eq!(
                scrub(&m, &a),
                "path `(not echoed)`: expected <k>of<n> or keyless",
                "{p}"
            );
        }
        // Hex in groups of 8, 8 and 16 as separate arguments: no 8-digit
        // group stays next to the hidden 16 (R4 step 7).
        let a = argv(&["compose", "0c1e24e5", "917779d2", "97e14d45f14e1a1a"]);
        assert_eq!(
            scrub("path `0c1e24e5 917779d2 97e14d45f14e1a1a`: bad", &a),
            "path `(not echoed)`: bad"
        );
    }

    /// A public key typed among a secret's numbers (an xpub, an md1 and an
    /// mk1 card whose checksums verify, 66 hex digits from 02), bare, with
    /// derivation steps, with an origin, on its own line or next to them,
    /// does not split them: no group of the public vector's entropy
    /// 0c1e24e5917779d297e14d45f14e1a1a or of 12 word indices prints.
    #[test]
    fn a_key_among_a_secrets_numbers_does_not_split_them() {
        let keys = [
            "xpub6Den8YwXbKQvkwukmx7Uukicw4qDgMEPuuUkhMp3Rn557YSN2uVQnCMQNSfgDtennU9nES3Wbbmz1LAPBydhNpED8NU4mf1SFF41hM7vFrc",
            "md1pqztvyyy4qqxpzsdllwl0fk9k6rx",
            "mk1ppd8cwpqpcq4kj90x4eutks2q5zg3vs7rnefw94m5rru59s2su80aw2q4wgdpapgfl4pkhsdyytkwl5z8lphut2hvvpp50yl4ladtp5aly9d",
            "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798",
        ];
        let hex = ["0c1e24e5", "917779d2", "97e14d45", "f14e1a1a"];
        let idx = "1840 0456 1203 0017 1999 0024 0012 0321 1450 0099 1777 0033";
        let idx: Vec<&str> = idx.split(' ').collect();
        for k in keys {
            let h = |sep: &str| hex.join(sep);
            for (p, groups) in [
                (format!("{} {k} {}", &h(" ")[..17], &h(" ")[18..]), &hex[..]),
                (h(&format!(",{k},")), &hex[..]),
                (h(&format!("\n{k}\n")), &hex[..]),
                (h(&format!(" {k}/<0;1>/* ")), &hex[..]),
                (h(&format!(" ({k}/0/*) ")), &hex[..]),
                (
                    h(&format!(" [73c5da0a/48h/0h/0h/2h]{k}/<0;1>/* ")),
                    &hex[..],
                ),
                (format!("{k} {}", h(" ")), &hex[..]),
                (format!("{} {k}", h(" ")), &hex[..]),
                (
                    format!(
                        "{} {k} {} {k} {}",
                        idx[..4].join(" "),
                        idx[4..8].join(" "),
                        idx[8..].join(" ")
                    ),
                    &idx[..],
                ),
            ] {
                let a = argv(&["compose", "--wrapper", "wsh", "--spend-path", &p]);
                let o = scrub(&format!("path `{p}`: expected <k>of<n> or keyless"), &a);
                for g in groups {
                    assert!(!o.contains(g), "{g} printed: {o}");
                }
            }
        }
    }

    /// The public numbers md's errors quote stay: a fingerprint, a path, an
    /// age, a height, an index, a chunk-set id and a template's `@N` and
    /// `<0;1>`, also next to an xpub (its origin joined is a long hex word),
    /// and the origins and derivation steps of a descriptor's keys.
    #[test]
    fn public_numbers_are_kept() {
        for (args, m) in [
            (
                vec!["encode", "wsh(pk(@0/<0;1>/*))", "--path", "m/48h/0h/0h/2h"],
                "--path m/48h/0h/0h/2h: bad",
            ),
            (
                vec!["descriptor", "--key", "@0=[aabbccdd/48h/0h/0h/2h]xpub"],
                "--key @0=[aabbccdd/48h/0h/0h/2h]xpub: path is empty after `/`",
            ),
            (
                vec![
                    "decompose",
                    "wsh(sortedmulti(2,[73c5da0a/48'/0'/0'/2']xpub/<0;1>/*,[73c5da0a/48'/0'/9'/2']xpub/<0;1>/*))",
                ],
                "used at 2 positions:\n  [73c5da0a/48'/0'/0'/2'] at /<0;1>/*\n  [73c5da0a/48'/0'/9'/2'] at /<0;1>/*",
            ),
            (
                vec!["encode", "wsh(sortedmulti(2,@0,@1,@2,@3,@4,@5,@6,@7))"],
                "in sortedmulti(2,@0,@1,@2,@3,@4,@5,@6,@7)",
            ),
            (
                vec![
                    "descriptor",
                    "--key",
                    "@0=[c0ffee11/48'/0'/0'/2']xpub6Den8YwXbKQvkwukmx7Uukicw4qDgMEPuuUkhMp3Rn557YSN2uVQnCMQNSfgDtennU9nES3Wbbmz1LAPBydhNpED8NU4mf1SFF41hM7vFrc",
                ],
                "the key expression `[c0ffee11/48'/0'/0'/2']xpub6Den8YwXbKQvkwukmx7Uukicw4qDgMEPuuUkhMp3Rn557YSN2uVQnCMQNSfgDtennU9nES3Wbbmz1LAPBydhNpED8NU4mf1SFF41hM7vFrc` is bad",
            ),
            (
                vec![
                    "compose",
                    "--wrapper",
                    "wsh",
                    "--spend-path",
                    "2of3,older=52560,after=1893456000t",
                ],
                "path `2of3,older=52560,after=1893456000t`: at most one lock per path",
            ),
            (
                vec!["descriptor", "--seat", "@0=69f0e#1"],
                "--seat @0: chunk-set 69f0e#1 is not part of a collision. Use `69f0e` alone.",
            ),
            (
                vec![
                    "encode",
                    "wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*,@3/<0;1>/*,@4/<0;1>/*,@5/<0;1>/*,@6/<0;1>/*,@7/<0;1>/*))",
                ],
                "in wsh(multi(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*,@3/<0;1>/*,@4/<0;1>/*,@5/<0;1>/*,@6/<0;1>/*,@7/<0;1>/*))",
            ),
        ] {
            assert_eq!(scrub(m, &argv(&args)), m);
        }
        // Two keys with origins: the first key's `/0/*` is its own list, so
        // the second origin (76) and the wrapper `v:` (4) stay: 80.
        let x = "xpub6Den8YwXbKQvkwukmx7Uukicw4qDgMEPuuUkhMp3Rn557YSN2uVQnCMQNSfgDtennU9nES3Wbbmz1LAPBydhNpED8NU4mf1SFF41hM7vFrc";
        let d = format!(
            "wsh(or_i(pkh([73c5da0a/48'/0'/0'/2']{x}/0/*),and_v(v:pkh([3f635a63/48'/0'/0'/2']{x}/0/*),older(52560))))"
        );
        let m = format!("shape-key: the reconstruction does not round-trip: got {d}");
        assert_eq!(scrub(&m, &argv(&["shape-key", "--descriptor", &d])), m);
    }

    /// A parser that drops separators quotes the joined text (mk-codec's HRP
    /// check): BIP-39 Chinese 0x00 x 16, 3-letter English words, dice rolls,
    /// a slice of joined word indices.
    #[test]
    fn a_joined_quote_is_not_echoed() {
        for (p, q) in [
            (
                "的 的 的 的 的 的 的 的 的 的 的 在",
                "的的的的的的的的的的的在",
            ),
            (
                "的　的　的　的　的　的　的　的　的　的　的　在",
                "的的的的的的的的的的的在",
            ),
            (
                "act add age aim air all any arm art ask bag box",
                "actaddageaimairallanyarmartaskbagbox",
            ),
            (
                "1 6 2 3 5 4 1 6 6 2 3 1 4 5 2 6 3 1 2 4",
                "16235416623145263",
            ),
            ("1 1 1 1 1 1 1 1 1 1 1 4", "1111111111"),
            (
                "的_的_的_的_的_的_的_的_的_的_的_在",
                "的的的的的的的的的的的在",
            ),
            ("1_1_1_1_1_1_1_1_1_1_1_4", "111111111114"),
        ] {
            let a = argv(&[
                "descriptor",
                "md1pqztvyyy4qqxpzsdllwl0fk9k6rx",
                "--from-mk1",
                p,
            ]);
            let m = format!("--from-mk1 string 1 is not a decodable mk1 string: invalid HRP: {q}");
            assert_eq!(
                scrub(&m, &a),
                "--from-mk1 string 1 is not a decodable mk1 string: invalid HRP: (not echoed)",
                "{p}"
            );
        }
    }

    /// A phrase glued to `md1` or `mk1` is not a key unless its checksum
    /// verifies; a real card stays.
    #[test]
    fn a_glued_key_prefix_is_not_a_key() {
        for w in [
            "md1actaddadultageagentallalleyanklealtercactusexactguardsalt",
            "mk1actaddadultageagentallalleyanklealtercactusexactguardsalt",
            "md1qqqqqqqqqqqqqqqqqqqqqqqqqqq",
        ] {
            let a = argv(&["decompose", w]);
            let m = format!("unrecognized name '{w}'");
            assert_eq!(scrub(&m, &a), "unrecognized name '(not echoed)'", "{w}");
        }
        for w in [
            "md1pqztvyyy4qqxpzsdllwl0fk9k6rx",
            "MD1PQZTVYYY4QQXPZSDLLWL0FK9K6RX",
            "mk1ppd8cwpqpcq4kj90x4eutks2q5zg3vs7rnefw94m5rru59s2su80aw2q4wgdpapgfl4pkhsdyytkwl5z8lphut2hvvpp50yl4ladtp5aly9d",
        ] {
            let a = argv(&["decompose", w]);
            let m = format!("unrecognized name '{w}'");
            assert_eq!(scrub(&m, &a), m, "{w}");
        }
    }

    #[test]
    fn a_phrase_in_any_case_is_not_echoed() {
        let p = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        let a = argv(&["decompose", p]);
        let m = format!("decompose: unrecognized name '{}'", p.to_uppercase());
        assert_eq!(scrub(&m, &a), "decompose: unrecognized name '(not echoed)'");
    }
}

#[test]
fn digit_pair_with_letter_needs_thirteen_bits() {
    assert!(weight("99z") >= 13);
}
