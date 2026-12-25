use gpui_kit::TestAppContext;
use gpui_template::{WINDOW_MIN_SIZE, WINDOW_SIZE, window_options};

use crate::harness::{Home, Screen};

#[gpui_kit::test]
fn the_window_cannot_get_smaller_than_the_minimum(cx: &mut TestAppContext) {
    let options = cx.update(|cx| window_options(cx));
    assert_eq!(options.window_min_size, Some(WINDOW_MIN_SIZE));
}

#[gpui_kit::test]
fn everything_can_be_reached_in_the_smallest_window(cx: &mut TestAppContext) {
    let home = Home::new();
    home.block_saving();
    let mut screen = Screen::open_at(WINDOW_MIN_SIZE, &home, cx);
    screen.assert_fits("name");
    screen.assert_fits("greet");

    screen.go_to("nav-settings");
    for language in ["language-zh", "language-en"] {
        screen.click(language);
        for option in [
            "language-system",
            "language-zh",
            "language-en",
            "appearance-system",
            "appearance-light",
            "appearance-dark",
            "save-error",
        ] {
            screen.assert_fits(option);
        }
    }
}

#[gpui_kit::test]
fn a_long_name_wraps_instead_of_leaving_the_window(cx: &mut TestAppContext) {
    let home = Home::new();
    for (name, size) in [
        ("名".repeat(80), WINDOW_SIZE),
        ("name ".repeat(32), WINDOW_SIZE),
        ("w".repeat(160), WINDOW_SIZE),
        ("w".repeat(160), WINDOW_MIN_SIZE),
    ] {
        let mut screen = Screen::open_at(size, &home, cx);
        screen.click("name");
        screen.type_text(&name);
        screen.click("greet");
        screen.assert_fits("greeting");
    }
}
