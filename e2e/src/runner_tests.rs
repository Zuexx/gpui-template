use crate::runner::{Flow, choose};

fn flow(name: &'static str) -> Flow {
    Flow {
        name,
        run: |_| Ok(()),
    }
}

fn names(name: Option<&str>) -> anyhow::Result<Vec<&'static str>> {
    let chosen = choose(&[flow("greet"), flow("language")], name)?;
    Ok(chosen.iter().map(|flow| flow.name).collect())
}

#[test]
fn every_flow_runs_unless_one_is_named() {
    assert_eq!(names(None).unwrap(), ["greet", "language"]);
    assert_eq!(names(Some("language")).unwrap(), ["language"]);
}

#[test]
fn an_unknown_flow_is_an_error_that_lists_the_flows() {
    let message = names(Some("gret")).unwrap_err().to_string();
    assert!(message.contains("\"gret\""), "{message}");
    assert!(message.contains("greet, language"), "{message}");
}
