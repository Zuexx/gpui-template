#![cfg(test)]

use std::process::Command;

use tempfile::TempDir;

#[test]
fn without_cargo_deny_it_says_how_to_install_it() {
    let nothing_installed = TempDir::new().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("deny")
        .env("CARGO", env!("CARGO"))
        .env("CARGO_HOME", nothing_installed.path())
        .env("PATH", nothing_installed.path())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(said.contains("cargo install cargo-deny --locked"), "{said}");
}
