mod stage;

use std::fs::File;
use std::io::{BufRead as _, BufReader, Write as _};
use std::path::PathBuf;

use anyhow::{Context as _, Result};
use stage::{Launch, Stage, Watch};

fn main() -> Result<()> {
    let mut arguments = std::env::args_os().skip(1).map(PathBuf::from);
    let program = arguments.next().context("which app?")?;
    let out = arguments.next().context("which output folder?")?;
    std::fs::create_dir_all(&out)?;
    let out = std::path::absolute(out)?;

    let stage = Stage::new()?;
    let (mut process, mut to_app, from_app) = stage.launch(Launch {
        program,
        set: vec![
            ("GPUI_KIT_DRIVER", "stdin".into()),
            ("GPUI_KIT_DRIVER_SIZE", "960x600".into()),
        ],
        unset: vec!["GPUI_KIT_DRIVER_FOREGROUND"],
        log: File::create(out.join("app.log"))?,
    })?;
    let watch = Watch::start(process.id());
    let shot = |name: &str| format!("screenshot {:?}", out.join(name).display().to_string());
    let commands = [
        "windows".into(),
        shot("01-start.png"),
        "click role:textinput".into(),
        "type 小明".into(),
        "click id:greet".into(),
        "find role:label".into(),
        shot("02-greeting.png"),
        "appearance dark".into(),
        shot("03-dark.png"),
        "wait 500".into(),
        "windows".into(),
        "quit".into(),
    ];
    let mut replies = BufReader::new(from_app).lines();
    for command in commands {
        writeln!(to_app, "{command}")?;
        let reply = replies.next().context("the app closed")??;
        println!("{command}\n  {reply}");
    }
    println!("exit code {}", process.wait()?);
    println!("{:?}", watch.finish());
    Ok(())
}
