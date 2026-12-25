mod e2e;

use std::process::ExitCode;

use anyhow::{Result, bail};

const USAGE: &str = "\
usage: cargo xtask <command>

  e2e [flow]    drive the real app without disturbing you, screenshots go to e2e/out/";

fn main() -> ExitCode {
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
        ["e2e"] => e2e::run(None),
        ["e2e", flow] => e2e::run(Some(flow)),
        _ => bail!("{USAGE}"),
    }
}

#[cfg(test)]
mod e2e_tests;
