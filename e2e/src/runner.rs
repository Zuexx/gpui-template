use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;
use std::{fs, io};

use anyhow::{Context as _, Result, ensure};
use gpui_template_core::{AppearanceChoice, LanguageChoice, Settings};

use crate::app::App;
use crate::stage::{self, Look};

const PACKAGE: &str = env!("CARGO_MANIFEST_DIR");
const START: Settings = Settings {
    language: LanguageChoice::Zh,
    appearance: AppearanceChoice::Light,
};

#[derive(Clone, Copy)]
pub struct Flow {
    pub name: &'static str,
    pub run: fn(&mut App) -> Result<()>,
}

pub fn main(flows: &[Flow]) -> ExitCode {
    match run(flows) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("{error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(flows: &[Flow]) -> Result<bool> {
    let mut arguments = std::env::args_os().skip(1);
    let program: PathBuf = arguments
        .next()
        .context("run this through `cargo xtask e2e`")?
        .into();
    let name = arguments.next().map(|name| name.display().to_string());
    let chosen = choose(flows, name.as_deref())?;
    stage::allowed_here()?;
    let mut all_passed = true;
    for flow in chosen {
        let started = Instant::now();
        let out = Path::new(PACKAGE).join("out").join(flow.name);
        let result = play(flow, &program, &out, stage::disturbance);
        let took = started.elapsed().as_secs_f32();
        match result {
            Ok(()) => println!("ok      {} ({took:.1}s)", flow.name),
            Err(error) => {
                all_passed = false;
                println!("FAILED  {} ({took:.1}s): {error:#}", flow.name);
                println!("        see {}", out.display());
            }
        }
    }
    Ok(all_passed)
}

pub fn choose(flows: &[Flow], name: Option<&str>) -> Result<Vec<Flow>> {
    let Some(name) = name else {
        return Ok(flows.to_vec());
    };
    let chosen: Vec<_> = flows.iter().filter(|f| f.name == name).copied().collect();
    let names: Vec<_> = flows.iter().map(|flow| flow.name).collect();
    ensure!(
        !chosen.is_empty(),
        "there is no flow {name:?}; the flows are {}",
        names.join(", ")
    );
    Ok(chosen)
}

pub fn play(flow: Flow, program: &Path, out: &Path, look: Look) -> Result<()> {
    empty(out).with_context(|| format!("cannot empty {}", out.display()))?;
    let mut app = App::open(program, out, &START, look)?;
    if let Err(error) = (flow.run)(&mut app) {
        let error = match app.screenshot_of_failure() {
            Ok(()) => error,
            Err(missing) => error.context(format!("no failed.png: {missing:#}")),
        };
        return Err(match app.check_user_undisturbed() {
            Ok(()) => error,
            Err(disturbed) => error.context(disturbed),
        });
    }
    let screenshots = app.screenshots();
    app.close()?;
    ensure!(screenshots > 0, "the flow took no screenshot");
    Ok(())
}

fn empty(folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => fs::create_dir_all(folder),
    }
}
