#![cfg(all(test, windows))]

use std::fs::{self, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;

use gpui_template::{log_policy, start_logging};
use gpui_template_core::Places;
use tempfile::TempDir;

const SHARE_READ_AND_WRITE_BUT_NOT_DELETE: u32 = 0x1 | 0x2;

#[test]
fn an_old_log_that_cannot_be_deleted_does_not_stop_the_new_one() {
    let home = TempDir::new().unwrap();
    let places = Places::under(home.path());
    let own_folder = places.logs.join("gpui-template");
    fs::create_dir_all(&own_folder).unwrap();
    for name in ["r00000", "r00001", "r00002", "rCURRENT"] {
        let file = own_folder.join(format!("{name}.log"));
        fs::write(file, "from yesterday\n").unwrap();
    }
    let _in_use = OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ_AND_WRITE_BUT_NOT_DELETE)
        .open(own_folder.join("r00000.log"))
        .unwrap();

    start_logging(log_policy(false, &places, false));
    log::info!("a line from the app");

    let next = places.logs.join("gpui-template-2/rCURRENT.log");
    let log = fs::read_to_string(next).unwrap();
    assert!(log.ends_with("a line from the app\n"), "{log}");
}
