#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

use std::ffi::OsString;
use std::fmt;
use std::fs::File;
use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::Duration;

use anyhow::{Result, bail, ensure};

#[cfg(target_os = "macos")]
pub use macos::{Process, Stage};
#[cfg(windows)]
pub use windows::{Process, Stage};

#[cfg(target_os = "macos")]
use macos::disturbance;
#[cfg(windows)]
use windows::disturbance;

const WATCH_INTERVAL: Duration = Duration::from_millis(5);

pub struct Launch {
    pub program: PathBuf,
    pub set: Vec<(&'static str, OsString)>,
    pub unset: Vec<&'static str>,
    pub log: File,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disturbance {
    #[cfg(windows)]
    WindowOnUserDesktop,
    Foreground,
}

impl fmt::Display for Disturbance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            #[cfg(windows)]
            Self::WindowOnUserDesktop => "a window of the app appeared on the user's desktop",
            Self::Foreground => "the app took the foreground from the user",
        })
    }
}

pub fn allowed_here() -> Result<()> {
    ensure!(
        cfg!(windows) || std::env::var_os("CI").is_some(),
        "on macOS the app would show up on your screen, so the flows only run in CI"
    );
    Ok(())
}

pub struct Watch {
    seen: Arc<OnceLock<Disturbance>>,
    _stop: Sender<()>,
}

impl Watch {
    pub fn start(pid: u32) -> Self {
        let seen = Arc::new(OnceLock::new());
        let (stop, stopped) = mpsc::channel();
        let shared = seen.clone();
        thread::spawn(move || {
            while stopped.recv_timeout(WATCH_INTERVAL) == Err(RecvTimeoutError::Timeout) {
                if let Some(disturbance) = disturbance(pid) {
                    shared.get_or_init(|| disturbance);
                    return;
                }
            }
        });
        Self { seen, _stop: stop }
    }

    pub fn check(&self) -> Result<()> {
        match self.seen.get() {
            Some(disturbance) => bail!("{disturbance}"),
            None => Ok(()),
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod macos_tests;
#[cfg(all(test, windows))]
mod windows_tests;
