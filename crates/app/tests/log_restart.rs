#![cfg(test)]

use std::fs;

use gpui_template::{log_policy, start_logging};
use gpui_template_core::Places;
use tempfile::TempDir;

#[test]
fn opening_the_app_again_continues_the_same_log() {
    let home = TempDir::new().unwrap();
    let places = Places::under(home.path());
    let own_folder = places.logs.join("gpui-template");
    let file = own_folder.join("rCURRENT.log");
    fs::create_dir_all(&own_folder).unwrap();
    fs::write(&file, "from yesterday\n").unwrap();

    start_logging(log_policy(false, &places, false));

    let log = fs::read_to_string(file).unwrap();
    assert!(log.starts_with("from yesterday\n["), "{log}");
    assert!(log.ends_with(" started\n"), "{log}");
    let files = fs::read_dir(own_folder).unwrap().count();
    assert_eq!(files, 1, "only the log of yesterday");
}
