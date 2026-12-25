use anyhow::{Result, ensure};
use e2e::{App, Flow, button};

pub const FLOW: Flow = Flow { name: "log", run };

fn run(app: &mut App) -> Result<()> {
    app.wait_for(button("打招呼"))?;
    app.screenshot("opened")?;
    let log = app.log()?;
    let started = |line: &str| line.contains("GPUI Template") && line.ends_with("started");
    ensure!(log.lines().any(started), "no start in the log: {log}");
    Ok(())
}
