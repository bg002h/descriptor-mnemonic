#![allow(missing_docs)]
//! `cargo install md-cli` installs only `md`: the `gen_ap2_grind` maintainer
//! tool is an example, not a second binary, and the package has no `anyhow`
//! dependency it never used (dead-code sweep md-3, md-12).

fn manifest() -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .unwrap()
        // A Windows checkout is CRLF.
        .replace("\r\n", "\n")
}

#[test]
fn md_is_the_only_installed_binary() {
    let m = manifest();
    assert!(
        m.contains("autobins = false"),
        "src/bin/* must not be auto-discovered"
    );
    assert_eq!(m.matches("[[bin]]").count(), 1, "exactly one [[bin]]");
    assert!(
        m.contains("[[example]]\nname = \"gen_ap2_grind\""),
        "gen_ap2_grind is declared as an example"
    );
}

#[test]
fn anyhow_is_not_a_dependency() {
    assert!(!manifest().contains("anyhow"));
}
