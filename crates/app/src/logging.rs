use std::backtrace::Backtrace;
use std::fs::{self, File, TryLockError};
use std::io::{self, Write as _};
use std::panic;
use std::path::{Path, PathBuf};

use flexi_logger::writers::{ArcFileLogWriter, FileLogWriter, LogWriter};
use flexi_logger::{
    Cleanup, Criterion, DeferredNow, FileSpec, FlexiLoggerError, Logger, LoggerHandle, Naming,
    detailed_format,
};
use gpui_template_core::Places;
use log::{LevelFilter, Record};

use crate::APP_NAME;

pub(crate) const MAX_FILE_BYTES: u64 = 5_000_000;
pub(crate) const KEEP_OLD_FILES: usize = 2;
const LOG_NAMES: usize = 9;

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
    let logger = Logger::with(policy.level)
        .format(detailed_format)
        .panic_if_error_channel_is_broken(false);
    let mut problems = Vec::new();
    let file = match &policy.sink {
        Sink::Stderr => None,
        Sink::Folder(folder) => first_free_log(folder, &mut problems),
    };
    keep_until_the_app_ends(match file {
        Some(file) => logger.log_to_writer(Box::new(file)).start(),
        None => logger.log_to_stderr().start(),
    });
    for problem in problems {
        log::warn!("cannot log to {problem}");
    }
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

struct LogFile {
    writer: ArcFileLogWriter,
    _claim: File,
}

impl LogFile {
    fn open(folder: &Path, name: &str) -> io::Result<Self> {
        let own_folder = folder.join(name);
        fs::create_dir_all(&own_folder)?;
        fs::read_dir(&own_folder)?;
        let claim = claim(&folder.join(format!("{name}.lock")))?;
        let (mut writer, _) = FileLogWriter::builder(only_rotation_names_in(own_folder))
            .format(detailed_format)
            .append()
            .rotate(
                Criterion::Size(MAX_FILE_BYTES),
                Naming::Numbers,
                Cleanup::KeepLogFiles(KEEP_OLD_FILES),
            )
            .cleanup_in_background_thread(false)
            .try_build_with_handle()
            .map_err(io::Error::other)?;
        open_the_file_now(&mut writer)?;
        Ok(Self {
            writer,
            _claim: claim,
        })
    }
}

impl LogWriter for LogFile {
    fn write(&self, now: &mut DeferredNow, record: &Record) -> io::Result<()> {
        LogWriter::write(&*self.writer, now, record)
    }

    fn flush(&self) -> io::Result<()> {
        LogWriter::flush(&*self.writer)
    }
}

fn first_free_log(folder: &Path, problems: &mut Vec<String>) -> Option<LogFile> {
    if let Err(error) = fs::create_dir_all(folder) {
        problems.push(format!("{}: {error}", folder.display()));
        return None;
    }
    (1..=LOG_NAMES).find_map(|number| {
        let name = log_name(number);
        LogFile::open(folder, &name)
            .map_err(|error| problems.push(format!("{name}: {error}")))
            .ok()
    })
}

fn only_rotation_names_in(folder: PathBuf) -> FileSpec {
    FileSpec::default().directory(folder).suppress_basename()
}

fn open_the_file_now(writer: &mut ArcFileLogWriter) -> io::Result<usize> {
    writer.write(&[])
}

fn log_name(number: usize) -> String {
    match number {
        1 => env!("CARGO_PKG_NAME").to_string(),
        _ => format!("{}-{number}", env!("CARGO_PKG_NAME")),
    }
}

fn claim(path: &Path) -> io::Result<File> {
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(io::Error::other("another open app is using it")),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

fn keep_until_the_app_ends(started: Result<LoggerHandle, FlexiLoggerError>) {
    match started {
        Ok(handle) => std::mem::forget(handle),
        Err(error) => log::error!("there already is a logger: {error}"),
    }
}
