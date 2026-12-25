mod cargo;
mod check;
mod deny;
mod e2e;
mod hooks;
mod lint;

use std::path::Path;
use std::process::ExitCode;

use anyhow::{Result, bail};

const USAGE: &str = "\
usage: cargo xtask <command>

  check         everything that must pass before a commit: fmt, lint, clippy, test
  deny          licenses, banned crates and sources of all dependencies
  e2e [flow]    drive the real app without disturbing you, screenshots go to e2e/out/
  lint          find what clippy cannot: comments, untranslated text, silenced lints, palette colors";

fn main() -> ExitCode {
    if let Err(error) = hooks::install(Path::new(cargo::ROOT)) {
        eprintln!("commits will not be checked, git refused our hooks: {error:#}");
    }
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run(&arguments) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(arguments: &[String]) -> Result<ExitCode> {
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match arguments[..] {
        ["check"] => check::run(),
        ["deny"] => deny::run(),
        ["e2e"] => e2e::run(None),
        ["e2e", flow] => e2e::run(Some(flow)),
        ["lint"] => lint::run(),
        _ => bail!("{USAGE}"),
    }
}

#[cfg(test)]
mod check_tests;
#[cfg(test)]
mod e2e_tests;
#[cfg(test)]
mod hooks_tests;
#[cfg(test)]
mod lint_tests;
