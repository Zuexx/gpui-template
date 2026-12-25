#![cfg(test)]

use std::fs;

use gpui_template::{log_policy, start_logging};
use gpui_template_core::Places;
use tempfile::TempDir;

#[test]
fn opening_the_app_again_continues_the_same_log() {
    let home = TempDir::new().unwrap();
    let places = Places::under(home.path());
    let file = places.logs.join("gpui-template_rCURRENT.log");
    fs::create_dir(&places.logs).unwrap();
    fs::write(&file, "from yesterday\n").unwrap();

    start_logging(log_policy(false, &places, false));

    let log = fs::read_to_string(file).unwrap();
    assert!(log.starts_with("from yesterday\n["), "{log}");
    assert!(log.ends_with(" started\n"), "{log}");
    let mut names: Vec<_> = fs::read_dir(&places.logs)
        .unwrap()
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["gpui-template.lock", "gpui-template_rCURRENT.log"]);
}
