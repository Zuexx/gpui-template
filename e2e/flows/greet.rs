use anyhow::Result;
use e2e::{App, Flow, button, input};

pub const FLOW: Flow = Flow { name: "greet", run };

fn run(app: &mut App) -> Result<()> {
    app.click(button("打招呼"))?;
    app.wait_for("請先輸入名字")?;
    app.screenshot("no-name")?;

    app.click(input("輸入名字"))?;
    app.type_text("小明")?;
    app.click(button("打招呼"))?;
    app.wait_for("你好，小明！")?;
    app.wait_for("打過 1 次招呼")?;
    app.screenshot("greeted")?;

    app.click(button("打招呼"))?;
    app.wait_for("打過 2 次招呼")?;
    Ok(())
}
