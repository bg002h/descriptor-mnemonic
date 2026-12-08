//! md's own words (MDE-W5, architect tools-clap-echo-1208): every word in a
//! string literal of `src/` and of md-codec's `src/` (the workspace
//! sibling), before each file's first `#[cfg(test)]`, written
//! to `$OUT_DIR/md_words.rs` as a sorted, deduplicated `&[&str]`. The error
//! scrub (`src/no_echo.rs`) keeps a single word of its own prose that an
//! argument happens to share; it never keeps a run of several such words.

use std::collections::BTreeSet;
use std::path::Path;

fn scan_dir(dir: &Path, words: &mut BTreeSet<String>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .expect("src/ is readable")
        .map(|e| e.expect("a directory entry").path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            scan_dir(&p, words);
        } else if p.extension().is_some_and(|e| e == "rs") {
            println!("cargo:rerun-if-changed={}", p.display());
            let text = std::fs::read_to_string(&p).expect("a source file is UTF-8");
            let body = text.split("#[cfg(test)]").next().unwrap_or("");
            scan_literals(body, words);
        }
    }
}

fn add_words(lit: &str, words: &mut BTreeSet<String>) {
    for w in lit.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
        if w.len() >= 2 {
            words.insert(w.to_ascii_lowercase());
        }
    }
}

/// The text of each `"…"` and `r#"…"#` literal; comments and char literals
/// are skipped, so a quote inside them opens nothing.
fn scan_literals(src: &str, words: &mut BTreeSet<String>) {
    let b = src.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i += 2;
                while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                    i += 1;
                }
                i += 2;
            }
            b'\'' => {
                if b.get(i + 1) == Some(&b'\\') {
                    i += 2;
                    while i < b.len() && b[i] != b'\'' {
                        i += 1;
                    }
                    i += 1;
                } else if b.get(i + 2) == Some(&b'\'') {
                    i += 3;
                } else {
                    i += 1;
                }
            }
            b'r' if b.get(i + 1) == Some(&b'#') || b.get(i + 1) == Some(&b'"') => {
                let mut j = i + 1;
                let mut hashes = 0;
                while b.get(j) == Some(&b'#') {
                    hashes += 1;
                    j += 1;
                }
                let prev_ident = i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
                if b.get(j) != Some(&b'"') || prev_ident {
                    i += 1;
                    continue;
                }
                let close: Vec<u8> = std::iter::once(b'"')
                    .chain(std::iter::repeat_n(b'#', hashes))
                    .collect();
                let start = j + 1;
                let mut k = start;
                while k + close.len() <= b.len() && b[k..k + close.len()] != close[..] {
                    k += 1;
                }
                add_words(&src[start..k.min(b.len())], words);
                i = k + close.len();
            }
            b'"' => {
                let start = i + 1;
                let mut k = start;
                while k < b.len() && b[k] != b'"' {
                    if b[k] == b'\\' {
                        k += 1;
                    }
                    k += 1;
                }
                add_words(&src[start..k.min(b.len())], words);
                i = k + 1;
            }
            _ => i += 1,
        }
    }
}

fn main() {
    let dir = std::env::var("CARGO_MANIFEST_DIR").expect("set by cargo");
    let mut words = BTreeSet::new();
    // md-codec's errors reach md's error line too (compose, decode). Outside
    // the workspace it is absent, and the scrub hides more, never less.
    for src in [
        Path::new(&dir).join("src"),
        Path::new(&dir).join("../md-codec/src"),
    ] {
        if src.is_dir() {
            println!("cargo:rerun-if-changed={}", src.display());
            scan_dir(&src, &mut words);
        }
    }
    let mut out =
        String::from("/// md's own words (build.rs).\npub(crate) const MD_WORDS: &[&str] = &[\n");
    for w in &words {
        out.push_str(&format!("    {w:?},\n"));
    }
    out.push_str("];\n");
    let dest = Path::new(&std::env::var("OUT_DIR").expect("set by cargo")).join("md_words.rs");
    std::fs::write(dest, out).expect("OUT_DIR is writable");
}
