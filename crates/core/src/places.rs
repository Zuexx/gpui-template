use std::path::{Path, PathBuf};

pub const IDENTIFIER: &str = "dev.zuexx.gpuitemplate";

const SETTINGS_FILE: &str = "settings.json";
const LOGS_FOLDER: &str = "logs";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Places {
    pub settings: PathBuf,
    pub logs: PathBuf,
}

impl Places {
    pub fn system() -> Option<Self> {
        let settings = dirs::config_dir()?.join(IDENTIFIER).join(SETTINGS_FILE);
        let logs = if cfg!(target_os = "macos") {
            dirs::home_dir()?.join("Library/Logs").join(IDENTIFIER)
        } else {
            dirs::data_local_dir()?.join(IDENTIFIER).join(LOGS_FOLDER)
        };
        Some(Self { settings, logs })
    }

    pub fn under(home: &Path) -> Self {
        Self {
            settings: home.join(SETTINGS_FILE),
            logs: home.join(LOGS_FOLDER),
        }
    }
}
