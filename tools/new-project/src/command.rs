use std::path::Path;
use std::process::Command;

use anyhow::{Context as _, Result, ensure};

const SETTINGS_FROM_THE_USER: [&str; 2] = ["GIT_CONFIG_COUNT", "GIT_CONFIG_PARAMETERS"];

pub fn git(repo: &Path) -> Result<Command> {
    let inherited = output(Command::new("git").args(["rev-parse", "--local-env-vars"]))?;
    let mut git = Command::new("git");
    git.current_dir(repo);
    for variable in String::from_utf8(inherited)?.lines() {
        if !SETTINGS_FROM_THE_USER.contains(&variable) {
            git.env_remove(variable);
        }
    }
    Ok(git)
}

pub fn output(command: &mut Command) -> Result<Vec<u8>> {
    let output = command
        .output()
        .with_context(|| format!("跑不了 {}", command.get_program().display()))?;
    ensure!(
        output.status.success(),
        "{command:?} 失敗：\n{}",
        String::from_utf8_lossy(&output.stderr).trim_end()
    );
    Ok(output.stdout)
}
