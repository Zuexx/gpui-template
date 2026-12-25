#![cfg(test)]

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use gpui_template::{log_policy, start_logging};
use gpui_template_core::Places;
use tempfile::TempDir;

const HOME: &str = "LOG_TEST_HOME";
const READY: &str = "the other app is open";

#[test]
fn a_busy_app_does_not_delete_the_log_of_another_open_app() {
    if let Some(home) = std::env::var_os(HOME) {
        be_the_other_app(home.as_ref());
        return;
    }
    let home = TempDir::new().unwrap();
    let mut other = Command::new(std::env::current_exe().unwrap())
        .args(["--nocapture"])
        .env(HOME, home.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut said = BufReader::new(other.stdout.take().unwrap()).lines();
    assert!(said.any(|line| line.unwrap().contains(READY)));

    let places = Places::under(home.path());
    start_logging(log_policy(false, &places, false));
    let long = "x".repeat(1000);
    for _ in 0..17_000 {
        log::info!("{long}");
    }
    log::info!("the last line of the busy app");
    other.stdin.take().unwrap().write_all(b"\n").unwrap();
    said.for_each(drop);
    assert!(other.wait().unwrap().success());

    let logs: Vec<_> = ["gpui-template", "gpui-template-2"]
        .into_iter()
        .flat_map(|name| fs::read_dir(places.logs.join(name)).unwrap())
        .map(|file| file.unwrap().path())
        .map(|file| fs::read_to_string(file).unwrap())
        .collect();
    for line in [
        "the other app before",
        "the other app after",
        "the last line of the busy app",
    ] {
        let found = logs.iter().filter(|log| log.contains(line)).count();
        assert_eq!(found, 1, "{line}");
    }
    assert_eq!(logs.len(), 4, "3 of the busy app and 1 of the other");
}

fn be_the_other_app(home: &Path) {
    start_logging(log_policy(false, &Places::under(home), false));
    log::info!("the other app before");
    println!("{READY}");
    std::io::stdin().read_line(&mut String::new()).unwrap();
    log::info!("the other app after");
}
