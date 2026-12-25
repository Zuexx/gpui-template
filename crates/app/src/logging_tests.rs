use std::path::Path;

use gpui_template_core::Places;
use log::LevelFilter;

use crate::logging::{KEEP_OLD_FILES, LogPolicy, MAX_FILE_BYTES, Sink, log_policy};

fn places() -> Places {
    Places::under(Path::new("some-home"))
}

#[test]
fn development_logs_debug_to_the_terminal() {
    assert_eq!(
        log_policy(true, &places(), false),
        LogPolicy {
            level: LevelFilter::Debug,
            sink: Sink::Stderr,
        }
    );
}

#[test]
fn a_release_logs_info_to_the_log_folder() {
    assert_eq!(
        log_policy(false, &places(), false),
        LogPolicy {
            level: LevelFilter::Info,
            sink: Sink::Folder(places().logs),
        }
    );
}

#[test]
fn e2e_logs_debug_to_where_the_runner_can_read_it() {
    for debug in [true, false] {
        assert_eq!(
            log_policy(debug, &places(), true),
            LogPolicy {
                level: LevelFilter::Debug,
                sink: Sink::Stderr,
            }
        );
    }
}

#[test]
fn log_files_stop_at_5_mb_and_keep_2_old_files() {
    assert_eq!((MAX_FILE_BYTES, KEEP_OLD_FILES), (5_000_000, 2));
}
