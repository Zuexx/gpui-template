use gpui_kit::TestAppContext;

use crate::harness::{Home, Screen};

#[gpui_kit::test]
fn greets_by_name_and_counts(cx: &mut TestAppContext) {
    let home = Home::new();
    let mut screen = Screen::open(&home, cx);
    assert_eq!(screen.text("greeting"), None);

    screen.click("name");
    screen.type_text("小明");
    screen.click("greet");
    assert_eq!(screen.text("greeting").as_deref(), Some("你好，小明！"));
    assert_eq!(
        screen.text("greeting-count").as_deref(),
        Some("打過 1 次招呼")
    );

    screen.click("greet");
    assert_eq!(
        screen.text("greeting-count").as_deref(),
        Some("打過 2 次招呼")
    );
}

#[gpui_kit::test]
fn enter_in_the_name_field_greets(cx: &mut TestAppContext) {
    let home = Home::new();
    let mut screen = Screen::open(&home, cx);
    screen.click("name");
    screen.type_text("小明");
    screen.press("enter");
    assert_eq!(screen.text("greeting").as_deref(), Some("你好，小明！"));
}

#[gpui_kit::test]
fn an_empty_name_shows_the_error_instead_of_a_greeting(cx: &mut TestAppContext) {
    let home = Home::new();
    let mut screen = Screen::open(&home, cx);
    screen.click("greet");
    assert_eq!(screen.text("greet-error").as_deref(), Some("請先輸入名字"));
    assert_eq!(screen.text("greeting"), None);

    screen.click("name");
    screen.type_text("小明");
    screen.click("greet");
    assert_eq!(screen.text("greet-error"), None);
    assert_eq!(
        screen.text("greeting-count").as_deref(),
        Some("打過 1 次招呼")
    );
}

#[gpui_kit::test]
fn the_name_can_be_cut_and_pasted(cx: &mut TestAppContext) {
    let home = Home::new();
    let mut screen = Screen::open(&home, cx);
    let shortcut = |key: &str| {
        let modifier = if cfg!(target_os = "macos") {
            "cmd"
        } else {
            "ctrl"
        };
        format!("{modifier}-{key}")
    };
    let clipboard = |screen: &mut Screen| {
        screen.look(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
    };

    screen.click("name");
    screen.type_text("小明");
    screen.press(&shortcut("a"));
    screen.press(&shortcut("x"));
    assert_eq!(clipboard(&mut screen).as_deref(), Some("小明"));
    assert_eq!(screen.text("name").unwrap_or_default(), "");

    screen.press(&shortcut("v"));
    screen.press(&shortcut("v"));
    assert_eq!(screen.text("name").as_deref(), Some("小明小明"));
}
