#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

use std::ffi::OsString;
use std::fmt;
use std::fs::File;
use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use anyhow::{Result, bail, ensure};

#[cfg(target_os = "macos")]
pub use macos::{Process, Stage, disturbance};
#[cfg(windows)]
pub use windows::{Process, Stage, disturbance};

const SHORTEST_PAUSE_BETWEEN_LOOKS: Duration = Duration::from_millis(10);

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

pub type Look = fn(u32) -> Option<Disturbance>;

pub struct Watch {
    looking: Option<(Sender<()>, JoinHandle<Option<Disturbance>>)>,
}

impl Watch {
    pub fn start(pid: u32, look: Look) -> Self {
        let (stop, stopped) = mpsc::channel();
        let looking = thread::spawn(move || {
            loop {
                let seen = look(pid);
                if seen.is_some()
                    || stopped.recv_timeout(SHORTEST_PAUSE_BETWEEN_LOOKS)
                        != Err(RecvTimeoutError::Timeout)
                {
                    return seen;
                }
            }
        });
        Self {
            looking: Some((stop, looking)),
        }
    }

    pub fn end(&mut self) -> Result<()> {
        let Some((stop, looking)) = self.looking.take() else {
            return Ok(());
        };
        drop(stop);
        match looking.join() {
            Ok(None) => Ok(()),
            Ok(Some(disturbance)) => bail!("{disturbance}"),
            Err(_) => bail!("the check that the user is not disturbed crashed"),
        }
    }
}

#[cfg(test)]
#[cfg(target_os = "macos")]
mod macos_tests;
#[cfg(test)]
#[cfg(windows)]
mod windows_tests;
