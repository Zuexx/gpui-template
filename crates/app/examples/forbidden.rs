use std::time::Duration;

use gpui_kit::component::{self, button::Button};
use gpui_kit::prelude::*;
use gpui_kit::{App, AsyncApp, Hsla, Rgba, Task, WindowOptions, div};

fn main() {
    let _ = (
        window_the_driver_cannot_see,
        window_the_driver_cannot_see_from_a_task,
        click_without_keyboard,
        color_from_rgb,
        color_from_rgba,
        color_from_hsla,
        black,
        white,
        red,
        blue,
        green,
        yellow,
        grey,
        black_from_the_type,
        white_from_the_type,
        red_from_the_type,
        blue_from_the_type,
        green_from_the_type,
        black_from_the_components,
        white_from_the_components,
        color_from_hsl,
        color_from_oklch,
        sleep,
        lost_error,
        wildcard_import,
        unwrap,
        allowed,
    );
}

fn window_the_driver_cannot_see(view: gpui_kit::Entity<gpui_kit::EmptyView>, cx: &mut App) {
    drop(cx.open_window(WindowOptions::default(), |_, _| view));
}

fn window_the_driver_cannot_see_from_a_task(
    view: gpui_kit::Entity<gpui_kit::EmptyView>,
    cx: &AsyncApp,
) {
    drop(cx.open_window(WindowOptions::default(), |_, _| view));
}

fn click_without_keyboard() -> impl IntoElement {
    div().id("fake-button").on_click(|_, _, _| ())
}

fn color_from_rgb() -> Rgba {
    gpui_kit::rgb(0x2f6fed)
}

fn color_from_rgba() -> Rgba {
    gpui_kit::rgba(0x2f6fedff)
}

fn color_from_hsla() -> Hsla {
    gpui_kit::hsla(0.6, 0.8, 0.5, 1.)
}

fn black() -> Hsla {
    gpui_kit::black()
}

fn white() -> Hsla {
    gpui_kit::white()
}

fn red() -> Hsla {
    gpui_kit::red()
}

fn blue() -> Hsla {
    gpui_kit::blue()
}

fn green() -> Hsla {
    gpui_kit::green()
}

fn yellow() -> Hsla {
    gpui_kit::yellow()
}

fn grey() -> Hsla {
    gpui_kit::opaque_grey(0.5, 1.)
}

fn black_from_the_type() -> Hsla {
    Hsla::black()
}

fn white_from_the_type() -> Hsla {
    Hsla::white()
}

fn red_from_the_type() -> Hsla {
    Hsla::red()
}

fn blue_from_the_type() -> Hsla {
    Hsla::blue()
}

fn green_from_the_type() -> Hsla {
    Hsla::green()
}

fn black_from_the_components() -> Hsla {
    component::black()
}

fn white_from_the_components() -> Hsla {
    component::white()
}

fn color_from_hsl() -> Hsla {
    component::hsl(220., 80., 50.)
}

fn color_from_oklch() -> Hsla {
    component::oklch(0.6, 0.2, 260.)
}

fn sleep() {
    std::thread::sleep(Duration::from_millis(1));
}

fn lost_error(task: Task<gpui_kit::Result<()>>) {
    task.detach();
}

fn wildcard_import() -> impl IntoElement {
    use gpui_kit::*;
    div()
}

fn unwrap(text: &str) -> u32 {
    text.parse().unwrap()
}

fn allowed(task: Task<gpui_kit::Result<()>>, cx: &mut App) -> impl IntoElement {
    task.detach_and_log_err(cx);
    Button::new("real-button")
        .bg(gpui_kit::transparent_black())
        .on_click(|_, _, _| ())
}
