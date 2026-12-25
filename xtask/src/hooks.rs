use std::path::Path;
use std::process::Command;

use anyhow::{Result, ensure};

const FOLDER: &str = ".githooks";

pub fn install(repo: &Path) -> Result<()> {
    let configured = git(repo, &["--get", "core.hooksPath"]).output()?;
    if configured.stdout.trim_ascii() == FOLDER.as_bytes() {
        return Ok(());
    }
    let set = git(repo, &["core.hooksPath", FOLDER]).output()?;
    ensure!(
        set.status.success(),
        "{}",
        String::from_utf8_lossy(&set.stderr).trim_end()
    );
    Ok(())
}

fn git(repo: &Path, config: &[&str]) -> Command {
    let mut git = Command::new("git");
    git.current_dir(repo)
        .args(["config", "--local"])
        .args(config);
    git
}
