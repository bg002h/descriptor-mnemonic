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

#[cfg(feature = "json")]
#[test]
fn cargo_discovers_only_md_as_a_binary() {
    let result = std::process::Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--offline",
            "--no-deps",
        ])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let data: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    let package = data["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == "md-cli")
        .unwrap();
    let bins: Vec<_> = package["targets"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["kind"][0] == "bin")
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(bins, ["md"]);
}
