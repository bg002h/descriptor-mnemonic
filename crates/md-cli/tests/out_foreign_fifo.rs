#![allow(missing_docs)]
#![cfg(unix)]
//! consumers-old-io-lib-fifo-guard: `--out` naming a FIFO that others could
//! have opened is refused by mnemonic-io-lib 0.1.7 (md locked 0.1.3, which did
//! not ask). A device another user owns needs root to make, so it is not here.

use assert_cmd::Command;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};

#[test]
fn out_refuses_a_fifo_other_users_could_have_opened() {
    let dir = tempfile::tempdir().unwrap();
    let fifo = dir.path().join("card");
    let st = std::process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap();
    assert!(st.success());
    std::fs::set_permissions(&fifo, std::fs::Permissions::from_mode(0o644)).unwrap();
    // Held read+write (Linux never blocks on that), so md's open cannot hang.
    let _held = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&fifo)
        .unwrap();
    let o = Command::cargo_bin("md")
        .unwrap()
        .args(["encode", "wpkh(@0/<0;1>/*)", "--out"])
        .arg(&fifo)
        .timeout(std::time::Duration::from_secs(60))
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(32), "{err}");
    assert!(
        err.contains("a FIFO other users could have opened (mode 644)"),
        "{err}"
    );
    assert!(
        std::fs::symlink_metadata(&fifo)
            .unwrap()
            .file_type()
            .is_fifo(),
        "the FIFO was replaced"
    );
}
