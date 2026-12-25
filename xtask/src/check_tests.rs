use std::fs;

use anyhow::bail;
use serde_json::Value;

use crate::cargo::cargo;
use crate::check::{CLIPPY, STEPS, Step, first_failure};

const PASSES: Step = Step {
    name: "passes",
    passes: || Ok(true),
};
const FAILS: Step = Step {
    name: "fails",
    passes: || Ok(false),
};
const CANNOT_RUN: Step = Step {
    name: "cannot run",
    passes: || bail!("no such program"),
};

#[test]
fn the_quick_checks_come_first() {
    assert_eq!(
        STEPS.map(|step| step.name),
        ["fmt", "lint", "clippy", "test"]
    );
}

#[test]
fn it_stops_at_the_first_failure_and_names_it() {
    assert_eq!(first_failure(&[PASSES, PASSES]).unwrap(), None);
    let failure = first_failure(&[PASSES, FAILS, CANNOT_RUN]).unwrap();
    assert_eq!(failure, Some("fails"));
}

#[test]
fn a_step_that_cannot_run_is_an_error_that_names_it() {
    let error = first_failure(&[CANNOT_RUN, PASSES]).unwrap_err();
    assert_eq!(format!("{error:#}"), "cannot run: no such program");
}

fn workspace_members() -> Vec<Value> {
    let output = cargo()
        .args(["metadata", "--no-deps", "--format-version=1", "--locked"])
        .output()
        .unwrap();
    let mut metadata: Value = serde_json::from_slice(&output.stdout).unwrap();
    let Value::Array(members) = metadata["packages"].take() else {
        panic!("{}", String::from_utf8_lossy(&output.stderr));
    };
    assert!(members.iter().any(|member| member["name"] == "xtask"));
    members
}

#[test]
fn every_member_follows_the_rules_of_the_workspace() {
    for member in workspace_members() {
        let manifest = member["manifest_path"].as_str().unwrap();
        let text = fs::read_to_string(manifest).unwrap();
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        assert!(
            lines
                .windows(2)
                .any(|pair| pair == ["[lints]", "workspace = true"]),
            "clippy checks almost nothing in this crate, add to {manifest}:\n[lints]\nworkspace = true"
        );
    }
}

#[test]
fn clippy_sees_the_code_behind_every_feature_and_the_code_without_it() {
    assert_eq!(CLIPPY[0], ["--workspace"]);
    for member in workspace_members() {
        let package = member["name"].as_str().unwrap();
        let features = member["features"].as_object().unwrap().keys();
        for feature in features.filter(|feature| *feature != "forbidden-fixture") {
            let run = ["--package", package, "--features", feature];
            assert!(
                CLIPPY.iter().any(|checked| *checked == run),
                "clippy never sees the code behind {feature}, add {run:?} to CLIPPY in check.rs"
            );
        }
    }
}
