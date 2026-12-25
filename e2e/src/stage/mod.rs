#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

use std::ffi::OsString;
use std::fs::File;
use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use anyhow::{Result, ensure};

#[cfg(target_os = "macos")]
pub use macos::{Process, Stage};
#[cfg(windows)]
pub use windows::{Process, Stage};

#[cfg(target_os = "macos")]
use macos::sighting;
#[cfg(windows)]
use windows::sighting;

const WATCH_INTERVAL: Duration = Duration::from_millis(5);

pub struct Launch {
    pub program: PathBuf,
    pub set: Vec<(&'static str, OsString)>,
    pub unset: Vec<&'static str>,
    pub log: File,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sighting {
    pub window_on_user_desktop: bool,
    pub foreground: bool,
}

impl Sighting {
    pub fn check(self) -> Result<()> {
        ensure!(
            !self.window_on_user_desktop,
            "a window of the app appeared on the user's desktop"
        );
        ensure!(
            !self.foreground,
            "the app took the foreground from the user"
        );
        Ok(())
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
    seen: Arc<Mutex<Sighting>>,
    _stop: Sender<()>,
}

impl Watch {
    pub fn start(pid: u32) -> Self {
        let seen = Arc::new(Mutex::new(Sighting::default()));
        let (stop, stopped) = mpsc::channel();
        let shared = seen.clone();
        thread::spawn(move || {
            while stopped.recv_timeout(WATCH_INTERVAL) == Err(RecvTimeoutError::Timeout) {
                let now = sighting(pid);
                let mut seen = shared.lock().unwrap_or_else(PoisonError::into_inner);
                seen.window_on_user_desktop |= now.window_on_user_desktop;
                seen.foreground |= now.foreground;
            }
        });
        Self { seen, _stop: stop }
    }

    pub fn seen(&self) -> Sighting {
        *self.seen.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(all(test, windows))]
mod windows_tests;
