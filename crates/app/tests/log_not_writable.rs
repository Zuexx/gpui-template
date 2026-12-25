#![cfg(test)]

use std::fs;

use gpui_template::{log_policy, start_logging};
use gpui_template_core::Places;
use tempfile::TempDir;

#[test]
fn a_log_that_cannot_be_opened_is_replaced_by_the_next_one() {
    let home = TempDir::new().unwrap();
    let places = Places::under(home.path());
    let blocked = places.logs.join("gpui-template/rCURRENT.log");
    fs::create_dir_all(&blocked).unwrap();

    start_logging(log_policy(false, &places, false));
    log::info!("a line from the app");

    let next = places.logs.join("gpui-template-2/rCURRENT.log");
    let log = fs::read_to_string(next).unwrap();
    let warning = log.lines().next().unwrap();
    assert!(warning.contains("WARN"), "{log}");
    assert!(warning.contains("cannot log to gpui-template: "), "{log}");
    assert!(log.ends_with("a line from the app\n"), "{log}");
}
