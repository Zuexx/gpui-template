use std::process::Command;

use anyhow::{Context as _, Result, ensure};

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
