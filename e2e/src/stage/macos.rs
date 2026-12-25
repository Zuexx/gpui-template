use std::io::{PipeReader, PipeWriter};
use std::process::{Child, Command};

use anyhow::{Context as _, Result};
use objc2_app_kit::NSWorkspace;
use objc2_core_foundation::{CFDictionary, CFNumber, CFRetained, CFString};
use objc2_core_graphics::{
    CGWindowListCopyWindowInfo, CGWindowListOption, kCGNullWindowID, kCGWindowOwnerPID,
};

use super::{Launch, Sighting};

pub struct Stage;

pub struct Process {
    child: Child,
}

impl Stage {
    pub fn new() -> Result<Self> {
        Ok(Self)
    }

    pub fn launch(&self, launch: Launch) -> Result<(Process, PipeWriter, PipeReader)> {
        let (app_in, to_app) = std::io::pipe()?;
        let (from_app, app_out) = std::io::pipe()?;
        let mut command = Command::new(&launch.program);
        command
            .envs(launch.set)
            .stdin(app_in)
            .stdout(app_out)
            .stderr(launch.log);
        for name in launch.unset {
            command.env_remove(name);
        }
        let child = command
            .spawn()
            .with_context(|| format!("cannot start {}", launch.program.display()))?;
        Ok((Process { child }, to_app, from_app))
    }
}

impl Process {
    pub fn id(&self) -> u32 {
        self.child.id()
    }

    pub fn wait(&mut self) -> Result<i32> {
        Ok(self.child.wait()?.code().unwrap_or(-1))
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub fn sighting(pid: u32) -> Sighting {
    let front = NSWorkspace::sharedWorkspace().frontmostApplication();
    Sighting {
        window_on_user_desktop: has_window_on_screen(pid),
        foreground: front.is_some_and(|app| u32::try_from(app.processIdentifier()) == Ok(pid)),
    }
}

fn has_window_on_screen(pid: u32) -> bool {
    let options =
        CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements;
    let Some(windows) = CGWindowListCopyWindowInfo(options, kCGNullWindowID) else {
        return false;
    };
    // SAFETY: CGWindowListCopyWindowInfo returns an array of dictionaries keyed by CFString.
    let windows = unsafe {
        CFRetained::cast_unchecked::<
            objc2_core_foundation::CFArray<CFDictionary<CFString, objc2_core_foundation::CFType>>,
        >(windows)
    };
    // SAFETY: kCGWindowOwnerPID is a constant that CoreGraphics initializes when it loads.
    let owner = unsafe { kCGWindowOwnerPID };
    windows.iter().any(|window| {
        window
            .get(owner)
            .and_then(|pid| pid.downcast::<CFNumber>().ok())
            .and_then(|pid| pid.as_i64())
            == Some(i64::from(pid))
    })
}
