use std::process::{ExitCode, Stdio};

use anyhow::{Result, ensure};

use crate::cargo::cargo;

pub fn run() -> Result<ExitCode> {
    let installed = cargo()
        .args(["deny", "--version"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?
        .success();
    ensure!(
        installed,
        "cargo-deny is not installed, run: cargo install cargo-deny --locked"
    );
    let status = cargo()
        .args(["deny", "check", "licenses", "bans", "sources"])
        .status()?;
    Ok(if status.success() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
