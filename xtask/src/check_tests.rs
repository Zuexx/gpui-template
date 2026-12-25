use anyhow::bail;

use crate::check::{STEPS, Step, first_failure};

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
