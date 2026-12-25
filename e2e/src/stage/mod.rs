#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

use std::ffi::OsString;
use std::fs::File;
use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

#[cfg(target_os = "macos")]
pub use macos::Stage;
#[cfg(windows)]
pub use windows::Stage;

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

pub struct Watch {
    stop: Sender<()>,
    seen: JoinHandle<Sighting>,
}

impl Watch {
    pub fn start(pid: u32) -> Self {
        let (stop, stopped) = mpsc::channel();
        let seen = thread::spawn(move || {
            let mut seen = Sighting::default();
            loop {
                let now = sighting(pid);
                seen.window_on_user_desktop |= now.window_on_user_desktop;
                seen.foreground |= now.foreground;
                if stopped.recv_timeout(WATCH_INTERVAL) != Err(RecvTimeoutError::Timeout) {
                    return seen;
                }
            }
        });
        Self { stop, seen }
    }

    pub fn finish(self) -> Sighting {
        drop(self.stop);
        match self.seen.join() {
            Ok(seen) => seen,
            Err(panic) => std::panic::resume_unwind(panic),
        }
    }
}
