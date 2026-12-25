#![cfg(test)]

use std::fs;
use std::panic::{self, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};

use gpui_template::{log_policy, start_logging};
use gpui_template_core::Places;
use tempfile::TempDir;

#[test]
fn a_panic_is_in_the_log_before_the_previous_hook_runs() {
    static LOGGED_FIRST: AtomicBool = AtomicBool::new(false);

    let home = TempDir::new().unwrap();
    let places = Places::under(home.path());
    let file = places.logs.join("gpui-template_rCURRENT.log");
    let seen_by_previous_hook = file.clone();
    panic::set_hook(Box::new(move |_| {
        let log = fs::read_to_string(&seen_by_previous_hook).unwrap_or_default();
        LOGGED_FIRST.store(log.contains("the reason"), Ordering::Relaxed);
    }));
    start_logging(log_policy(false, &places, false));

    let unwound = catch_unwind(|| panic!("the reason"));
    drop(panic::take_hook());

    assert!(unwound.is_err());
    let log = fs::read_to_string(file).unwrap_or_default();
    assert!(log.contains("ERROR"), "{log}");
    assert!(log.contains("the reason"), "{log}");
    assert!(log.contains("panic_log.rs"), "no place: {log}");
    assert!(log.contains("catch_unwind"), "no backtrace: {log}");
    assert!(
        LOGGED_FIRST.load(Ordering::Relaxed),
        "the previous hook ran before the log was written, or not at all"
    );
}
