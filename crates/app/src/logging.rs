use std::backtrace::Backtrace;
use std::panic;
use std::path::{Path, PathBuf};

use flexi_logger::{
    Cleanup, Criterion, FileSpec, FlexiLoggerError, Logger, LoggerHandle, Naming, detailed_format,
};
use gpui_template_core::Places;
use log::LevelFilter;

use crate::APP_NAME;

pub(crate) const MAX_FILE_BYTES: u64 = 5_000_000;
pub(crate) const KEEP_OLD_FILES: usize = 2;

#[derive(Debug, PartialEq, Eq)]
pub struct LogPolicy {
    pub(crate) level: LevelFilter,
    pub(crate) sink: Sink,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Sink {
    Stderr,
    Folder(PathBuf),
}

pub fn log_policy(debug: bool, places: &Places, e2e: bool) -> LogPolicy {
    if debug || e2e {
        LogPolicy {
            level: LevelFilter::Debug,
            sink: Sink::Stderr,
        }
    } else {
        LogPolicy {
            level: LevelFilter::Info,
            sink: Sink::Folder(places.logs.clone()),
        }
    }
}

pub fn start_logging(policy: LogPolicy) {
    let logger = || {
        Logger::with(policy.level)
            .format(detailed_format)
            .panic_if_error_channel_is_broken(false)
    };
    let started = match &policy.sink {
        Sink::Stderr => logger().log_to_stderr().start(),
        Sink::Folder(folder) => to_files(logger(), folder).start().or_else(|error| {
            let started = logger().log_to_stderr().start();
            log::warn!("cannot log to {}: {error}", folder.display());
            started
        }),
    };
    keep_until_the_app_ends(started);
    log_panics();
    log::info!("{APP_NAME} {} started", env!("CARGO_PKG_VERSION"));
}

fn log_panics() {
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        log::error!("{info}\n{}", Backtrace::force_capture());
        log::logger().flush();
        previous(info);
    }));
}

fn to_files(logger: Logger, folder: &Path) -> Logger {
    let name = FileSpec::default()
        .directory(folder)
        .basename(env!("CARGO_PKG_NAME"))
        .suppress_timestamp();
    logger
        .log_to_file(name)
        .append()
        .rotate(
            Criterion::Size(MAX_FILE_BYTES),
            Naming::Numbers,
            Cleanup::KeepLogFiles(KEEP_OLD_FILES),
        )
        .cleanup_in_background_thread(false)
}

fn keep_until_the_app_ends(started: Result<LoggerHandle, FlexiLoggerError>) {
    match started {
        Ok(handle) => std::mem::forget(handle),
        Err(error) => log::error!("there already is a logger: {error}"),
    }
}
