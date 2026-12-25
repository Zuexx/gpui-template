use anyhow::Result;
use e2e::{App, Flow, choice, nav};

pub const FLOW: Flow = Flow {
    name: "restart",
    run,
};

fn run(app: &mut App) -> Result<()> {
    app.click(nav("設定"))?;
    app.click(choice("深色"))?;
    app.click(choice("English"))?;
    app.wait_for(choice("English").chosen())?;

    app.restart()?;

    app.click(nav("Settings"))?;
    app.wait_for(choice("English").chosen())?;
    app.wait_for(choice("Dark").chosen())?;
    app.screenshot("still-english-and-dark")?;
    Ok(())
}
