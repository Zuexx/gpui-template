#![cfg(all(test, unix))]

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

use gpui_template::{log_policy, start_logging};
use gpui_template_core::Places;
use tempfile::TempDir;

#[test]
fn a_log_folder_that_cannot_be_listed_is_replaced_by_the_next_one() {
    let home = TempDir::new().unwrap();
    let places = Places::under(home.path());
    let blocked = places.logs.join("gpui-template");
    fs::create_dir_all(&blocked).unwrap();
    fs::set_permissions(&blocked, Permissions::from_mode(0o300)).unwrap();

    start_logging(log_policy(false, &places, false));
    log::info!("a line from the app");
    fs::set_permissions(&blocked, Permissions::from_mode(0o700)).unwrap();

    let next = places.logs.join("gpui-template-2/rCURRENT.log");
    let log = fs::read_to_string(next).unwrap();
    assert!(log.contains("cannot log to gpui-template: "), "{log}");
    assert!(log.ends_with("a line from the app\n"), "{log}");
}
