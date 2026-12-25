use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};

use anyhow::{Context as _, Result, ensure};
use serde_json::Value;

const APP: &str = "gpui-template";

pub fn run(flow: Option<&str>) -> Result<ExitCode> {
    let app = build()?;
    let status = cargo()
        .args(["run", "--quiet", "--package", "e2e", "--locked", "--"])
        .arg(app)
        .args(flow)
        .status()?;
    Ok(if status.success() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn build() -> Result<PathBuf> {
    let output = cargo()
        .args(["build", "--package", APP, "--features", "driver"])
        .args(["--locked", "--message-format=json-render-diagnostics"])
        .stderr(Stdio::inherit())
        .output()?;
    ensure!(output.status.success(), "the app does not build");
    executable(&String::from_utf8(output.stdout)?, APP)
        .with_context(|| format!("cargo did not say where it put {APP}"))
}

pub fn executable(messages: &str, name: &str) -> Option<PathBuf> {
    messages
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|message| message["target"]["name"] == name)
        .find_map(|message| message["executable"].as_str().map(PathBuf::from))
}

fn cargo() -> Command {
    Command::new(std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo")))
}
