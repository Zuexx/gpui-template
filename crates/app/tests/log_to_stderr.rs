#![cfg(test)]

use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use gpui_template::{log_policy, start_logging};
use gpui_template_core::Places;
use tempfile::TempDir;

const HOME: &str = "LOG_TEST_HOME";
const LINE: &str = "a line from the app";

fn home() -> Option<Places> {
    std::env::var_os(HOME).map(|home| Places::under(home.as_ref()))
}

fn run_again(test: &str, home: &Path, stderr: impl Into<Stdio>) -> Output {
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env(HOME, home)
        .stderr(stderr)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("1 passed"), "{stdout}");
    output
}

#[test]
fn development_logs_to_stderr_and_leaves_stdout_to_the_driver() {
    if let Some(places) = home() {
        start_logging(log_policy(true, &places, false));
        log::debug!("{LINE}");
        return;
    }
    let home = TempDir::new().unwrap();
    let test = "development_logs_to_stderr_and_leaves_stdout_to_the_driver";
    let output = run_again(test, home.path(), Stdio::piped());

    let log = String::from_utf8(output.stderr).unwrap();
    let line = log.lines().find(|line| line.contains(LINE)).unwrap();
    assert!(line.starts_with('['), "no time: {line}");
    assert!(line.contains("DEBUG [log_to_stderr]"), "{line}");
    assert!(!String::from_utf8(output.stdout).unwrap().contains(LINE));
    assert_eq!(fs::read_dir(home.path()).unwrap().count(), 0);
}

#[test]
fn without_a_log_folder_the_app_still_starts_and_logs_to_stderr() {
    if let Some(places) = home() {
        start_logging(log_policy(false, &places, false));
        log::info!("{LINE}");
        return;
    }
    let home = TempDir::new().unwrap();
    fs::write(Places::under(home.path()).logs, "not a folder").unwrap();
    let test = "without_a_log_folder_the_app_still_starts_and_logs_to_stderr";
    let output = run_again(test, home.path(), Stdio::piped());

    let log = String::from_utf8(output.stderr).unwrap();
    assert!(log.contains("WARN"), "{log}");
    assert!(log.contains("cannot log to"), "{log}");
    assert!(log.contains(LINE), "{log}");
}

#[test]
fn when_no_log_can_be_opened_the_app_still_starts_and_logs_to_stderr() {
    if let Some(places) = home() {
        start_logging(log_policy(false, &places, false));
        log::info!("{LINE}");
        return;
    }
    let home = TempDir::new().unwrap();
    let logs = Places::under(home.path()).logs;
    fs::create_dir_all(logs.join("gpui-template_rCURRENT.log")).unwrap();
    for number in 2..=9 {
        fs::create_dir(logs.join(format!("gpui-template-{number}_rCURRENT.log"))).unwrap();
    }
    let test = "when_no_log_can_be_opened_the_app_still_starts_and_logs_to_stderr";
    let output = run_again(test, home.path(), Stdio::piped());

    let log = String::from_utf8(output.stderr).unwrap();
    for name in ["gpui-template", "gpui-template-2", "gpui-template-9"] {
        assert!(log.contains(&format!("cannot log to {name}: ")), "{log}");
    }
    assert!(log.contains(LINE), "{log}");
}

#[cfg(unix)]
#[test]
fn a_log_folder_that_cannot_be_listed_does_not_stop_the_app() {
    use std::os::unix::fs::PermissionsExt;

    if let Some(places) = home() {
        start_logging(log_policy(false, &places, false));
        log::info!("{LINE}");
        return;
    }
    let home = TempDir::new().unwrap();
    let logs = Places::under(home.path()).logs;
    fs::create_dir(&logs).unwrap();
    fs::set_permissions(&logs, fs::Permissions::from_mode(0o300)).unwrap();
    let test = "a_log_folder_that_cannot_be_listed_does_not_stop_the_app";
    let output = run_again(test, home.path(), Stdio::piped());
    fs::set_permissions(&logs, fs::Permissions::from_mode(0o700)).unwrap();

    let log = String::from_utf8(output.stderr).unwrap();
    assert!(log.contains("cannot log to"), "{log}");
    assert!(log.contains(LINE), "{log}");
}

#[test]
fn a_closed_stderr_does_not_stop_the_app() {
    if let Some(places) = home() {
        start_logging(log_policy(true, &places, false));
        log::error!("{LINE}");
        return;
    }
    let (reader, stderr) = std::io::pipe().unwrap();
    drop(reader);
    let test = "a_closed_stderr_does_not_stop_the_app";
    run_again(test, TempDir::new().unwrap().path(), stderr);
}
