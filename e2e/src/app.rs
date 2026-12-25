use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context as _, Result, ensure};
use gpui_template_core::{Places, Settings, SettingsFile};
use tempfile::TempDir;

use crate::driver::{Driver, Patience};
use crate::find::{Element, Find};
use crate::stage::{Launch, Look, Process, Stage, Watch};

const PATIENCE: Patience = Patience {
    start: Duration::from_secs(30),
    answer: Duration::from_secs(10),
    wait: Duration::from_secs(10),
    quit: Duration::from_secs(5),
};
const WINDOW_SIZE: &str = "960x600";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Enter,
    Tab,
    Escape,
    Backspace,
    SelectAll,
}

impl Key {
    fn name(self) -> &'static str {
        match self {
            Self::Enter => "enter",
            Self::Tab => "tab",
            Self::Escape => "escape",
            Self::Backspace => "backspace",
            Self::SelectAll => "secondary-a",
        }
    }
}

pub struct App {
    running: Running,
    place: Place,
    screenshots: usize,
}

struct Place {
    program: PathBuf,
    home: TempDir,
    out: PathBuf,
    stage: Stage,
    look: Look,
}

struct Running {
    driver: Driver,
    watch: Watch,
    process: Process,
}

impl App {
    pub(crate) fn open(
        program: &Path,
        out: &Path,
        settings: &Settings,
        look: Look,
    ) -> Result<Self> {
        let place = Place {
            program: program.to_owned(),
            home: TempDir::new()?,
            out: out.to_owned(),
            stage: Stage::new()?,
            look,
        };
        SettingsFile::new(Places::under(place.home.path()).settings).save(settings)?;
        Ok(Self {
            running: place.start()?,
            place,
            screenshots: 0,
        })
    }

    pub fn click(&mut self, what: impl Into<Find>) -> Result<()> {
        self.running.driver.click(&what.into())
    }

    pub fn type_text(&mut self, text: &str) -> Result<()> {
        self.running.driver.type_text(text)
    }

    pub fn press(&mut self, key: Key) -> Result<()> {
        self.running.driver.press(key.name())
    }

    pub fn wait_for(&mut self, what: impl Into<Find>) -> Result<Element> {
        self.running.driver.wait_for(&what.into())
    }

    pub fn screenshot(&mut self, name: &str) -> Result<()> {
        self.screenshots += 1;
        let file = format!("{:02}-{name}.png", self.screenshots);
        self.running.driver.screenshot(&self.place.out.join(file))
    }

    pub fn restart(&mut self) -> Result<()> {
        self.running.stop()?;
        self.running = self.place.start()?;
        Ok(())
    }

    pub fn log(&self) -> Result<String> {
        fs::read_to_string(self.place.log_path()).context("cannot read the log of the app")
    }

    pub(crate) fn screenshots(&self) -> usize {
        self.screenshots
    }

    pub(crate) fn screenshot_of_failure(&mut self) -> Result<()> {
        let path = self.place.out.join("failed.png");
        self.running.driver.screenshot(&path)
    }

    pub(crate) fn check_user_undisturbed(&mut self) -> Result<()> {
        self.running.watch.end()
    }

    pub(crate) fn close(mut self) -> Result<()> {
        self.running.stop()
    }
}

impl Place {
    fn log_path(&self) -> PathBuf {
        self.out.join("app.log")
    }

    fn start(&self) -> Result<Running> {
        let log = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.log_path())?;
        let (process, to_app, from_app) = self.stage.launch(Launch {
            program: self.program.clone(),
            set: vec![
                ("GPUI_KIT_DRIVER", "stdin".into()),
                ("GPUI_KIT_DRIVER_SIZE", WINDOW_SIZE.into()),
                ("APP_E2E_HOME", self.home.path().into()),
            ],
            unset: vec!["GPUI_KIT_DRIVER_FOREGROUND"],
            log,
        })?;
        Ok(Running {
            driver: Driver::new(to_app, from_app, PATIENCE),
            watch: Watch::start(process.id(), self.look),
            process,
        })
    }
}

impl Running {
    fn stop(&mut self) -> Result<()> {
        self.driver.quit()?;
        let code = self.process.wait()?;
        ensure!(code == 0, "the app ended with exit code {code}");
        self.watch.end()
    }
}
