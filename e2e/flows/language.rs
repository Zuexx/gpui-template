use anyhow::Result;
use e2e::{App, Flow, button, choice, nav};

pub const FLOW: Flow = Flow {
    name: "language",
    run,
};

fn run(app: &mut App) -> Result<()> {
    app.click(nav("設定"))?;
    app.wait_for(choice("中文").chosen())?;
    app.screenshot("chinese")?;

    app.click(choice("English"))?;
    app.wait_for(choice("English").chosen())?;
    app.wait_for(nav("Settings").chosen())?;
    app.screenshot("english")?;

    app.click(nav("Greet"))?;
    app.wait_for(button("Greet"))?;

    app.click(nav("Settings"))?;
    app.click(choice("中文"))?;
    app.wait_for(nav("設定").chosen())?;
    Ok(())
}
