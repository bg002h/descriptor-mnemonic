//! `md repair` is hidden and deprecated (mnemonic-toolkit
//! `design/SPEC_repair_move.md` §6.1). It prints one note on stderr, last,
//! once the verb has parsed. Rows that pin `md repair`'s stderr go through
//! [`strip`], which asserts the note is there exactly once, as the last line,
//! and returns stderr without it.

#![allow(dead_code)]

/// The note, exactly.
pub const NOTE: &str = "note: `md repair` is deprecated and will be removed in a later \
    release; use `mnemonic repair`, which takes the same md1 strings and exits the same way.";

/// `stderr` without the note; panics unless the note is its last line and
/// appears once.
pub fn strip(stderr: &str) -> String {
    assert_eq!(
        stderr.matches(NOTE).count(),
        1,
        "the deprecation note appears exactly once:\n{stderr}"
    );
    let body = stderr.strip_suffix('\n').unwrap_or(stderr);
    let rest = body
        .strip_suffix(NOTE)
        .unwrap_or_else(|| panic!("the deprecation note is the last line:\n{stderr}"));
    rest.to_string()
}
