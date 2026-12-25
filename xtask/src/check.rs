use std::process::ExitCode;

use anyhow::{Context as _, Result};

use crate::cargo::cargo;
use crate::lint;

pub struct Step {
    pub name: &'static str,
    pub passes: fn() -> Result<bool>,
}

pub const CLIPPY: [&[&str]; 2] = [
    &["--workspace"],
    &["--package", "gpui-template", "--features", "driver"],
];

pub const STEPS: [Step; 4] = [
    Step {
        name: "fmt",
        passes: || runs(&["fmt", "--all", "--check"]),
    },
    Step {
        name: "lint",
        passes: lint::passes,
    },
    Step {
        name: "clippy",
        passes: clippy_passes,
    },
    Step {
        name: "test",
        passes: || runs(&["test", "--workspace", "--locked"]),
    },
];

pub fn run() -> Result<ExitCode> {
    Ok(match first_failure(&STEPS)? {
        None => ExitCode::SUCCESS,
        Some(name) => {
            eprintln!("check: {name} failed");
            ExitCode::FAILURE
        }
    })
}

pub fn first_failure(steps: &[Step]) -> Result<Option<&'static str>> {
    for step in steps {
        eprintln!("check: {}", step.name);
        if !(step.passes)().context(step.name)? {
            return Ok(Some(step.name));
        }
    }
    Ok(None)
}

fn runs(arguments: &[&str]) -> Result<bool> {
    Ok(cargo().args(arguments).status()?.success())
}

fn clippy_passes() -> Result<bool> {
    for packages in CLIPPY {
        let rest = ["--all-targets", "--locked", "--", "-D", "warnings"];
        if !runs(&[&["clippy"], packages, &rest].concat())? {
            return Ok(false);
        }
    }
    Ok(true)
}
