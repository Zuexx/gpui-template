use std::io::{PipeReader, PipeWriter};
use std::process::{Child, Command};

use anyhow::{Context as _, Result};

use super::{Disturbance, Launch};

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

pub fn disturbance(pid: u32) -> Option<Disturbance> {
    (front_process() == Some(pid)).then_some(Disturbance::Foreground)
}

fn front_process() -> Option<u32> {
    let app = lsappinfo(&["front"])?;
    let info = lsappinfo(&["info", "-only", "pid", app.trim()])?;
    info.trim().strip_prefix("\"pid\"=")?.parse().ok()
}

fn lsappinfo(arguments: &[&str]) -> Option<String> {
    let output = Command::new("/usr/bin/lsappinfo")
        .args(arguments)
        .output()
        .ok()?;
    String::from_utf8(output.stdout).ok()
}
