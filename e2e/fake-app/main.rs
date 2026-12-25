use std::io::BufRead as _;
use std::path::PathBuf;

use anyhow::{Context as _, Result};

fn main() -> Result<()> {
    let home = PathBuf::from(std::env::var_os("APP_E2E_HOME").context("no APP_E2E_HOME")?);
    let settings = std::fs::read_to_string(home.join("settings.json"))?;
    eprintln!("started with {settings}");
    for (name, value) in std::env::vars().filter(|(name, _)| name.starts_with("GPUI_KIT_DRIVER")) {
        eprintln!("{name}={value}");
    }
    #[cfg(windows)]
    eprintln!("on the desktop {}", desktop()?);
    #[cfg(target_os = "macos")]
    eprintln!("open files: {:?}", open_files()?);
    let mut exit_code = 0;
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        if let Some(path) = line.strip_prefix("screenshot ") {
            let path = path.trim_matches('"').replace(r"\\", r"\");
            std::fs::write(path, "a picture")?;
        }
        if let Some(code) = line.strip_prefix(r#"type "exit with "#) {
            exit_code = code.trim_matches('"').parse()?;
        }
        println!(r#"{{"ok":true,"elements":[]}}"#);
        if line == "quit" {
            std::process::exit(exit_code);
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn open_files() -> Result<std::collections::BTreeSet<u32>> {
    std::fs::read_dir("/dev/fd")?
        .map(|file| {
            let name = file?.file_name();
            Ok(name.to_str().context("not a number")?.parse()?)
        })
        .collect()
}

#[cfg(windows)]
fn desktop() -> Result<String> {
    use windows::Win32::System::Threading::{GetStartupInfoW, STARTUPINFOW};

    let mut startup = STARTUPINFOW::default();
    // SAFETY: `startup` outlives the call, and the desktop name it points to lives as long as the process.
    unsafe {
        GetStartupInfoW(&mut startup);
        Ok(startup.lpDesktop.to_string()?)
    }
}
