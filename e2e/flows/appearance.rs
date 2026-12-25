use anyhow::Result;
use e2e::{App, Flow, choice, nav};

pub const FLOW: Flow = Flow {
    name: "appearance",
    run,
};

fn run(app: &mut App) -> Result<()> {
    app.click(nav("設定"))?;
    app.click(choice("深色"))?;
    app.wait_for(choice("深色").chosen())?;
    app.screenshot("dark")?;

    app.click(choice("淺色"))?;
    app.wait_for(choice("淺色").chosen())?;
    app.screenshot("light")?;
    Ok(())
}
