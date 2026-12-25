#![cfg(test)]

use std::fs;
use std::panic;

use gpui_template::{log_policy, start_logging};
use gpui_template_core::Places;
use tempfile::TempDir;

const MORE_THAN_ONE_FILE: usize = 6_000;

#[test]
fn files_the_user_put_next_to_the_log_do_not_stop_the_app() {
    let home = TempDir::new().unwrap();
    let places = Places::under(home.path());
    let own_folder = places.logs.join("gpui-template");
    fs::create_dir_all(&own_folder).unwrap();
    let kept: Vec<_> = [&places.logs, &own_folder]
        .into_iter()
        .flat_map(|folder| {
            ["gpui-templateé.log", "gpui-templateé.gz", "é.log", "ré.log"]
                .map(|name| folder.join(name))
        })
        .collect();
    for file in &kept {
        fs::write(file, "kept by the user").unwrap();
    }

    start_logging(log_policy(false, &places, false));
    drop(panic::take_hook());
    let long = "x".repeat(1000);
    for _ in 0..MORE_THAN_ONE_FILE {
        log::info!("{long}");
    }
    log::info!("the last line");

    assert!(own_folder.join("r00000.log").exists());
    let log = fs::read_to_string(own_folder.join("rCURRENT.log")).unwrap();
    assert!(log.ends_with("the last line\n"));
    for file in kept {
        assert_eq!(fs::read_to_string(file).unwrap(), "kept by the user");
    }
}
