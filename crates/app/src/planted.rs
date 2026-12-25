use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{App, AsyncApp, Hsla, Rgba, Task, WindowOptions, div};

pub fn window_the_driver_cannot_see(view: gpui_kit::Entity<gpui_kit::EmptyView>, cx: &mut App) {
    drop(cx.open_window(WindowOptions::default(), |_, _| view));
}

pub fn window_the_driver_cannot_see_from_a_task(
    view: gpui_kit::Entity<gpui_kit::EmptyView>,
    cx: &AsyncApp,
) {
    drop(cx.open_window(WindowOptions::default(), |_, _| view));
}

pub fn click_without_keyboard() -> impl IntoElement {
    div().id("fake-button").on_click(|_, _, _| ())
}

pub fn color_from_rgb() -> Rgba {
    gpui_kit::rgb(0x2f6fed)
}

pub fn color_from_rgba() -> Rgba {
    gpui_kit::rgba(0x2f6fedff)
}

pub fn color_from_hsla() -> Hsla {
    gpui_kit::hsla(0.6, 0.8, 0.5, 1.)
}

pub fn sleep() {
    std::thread::sleep(Duration::from_millis(1));
}

pub fn lost_error(task: Task<gpui_kit::Result<()>>) {
    task.detach();
}

pub fn wildcard_import() -> impl IntoElement {
    use gpui_kit::*;
    div()
}

pub fn unwrap(text: &str) -> u32 {
    text.parse().unwrap()
}
