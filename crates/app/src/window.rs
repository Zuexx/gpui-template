use gpui_kit::component::TitleBar;
use gpui_kit::{App, Pixels, Size, WindowBounds, WindowOptions, px, size};

use crate::APP_NAME;

pub const WINDOW_SIZE: Size<Pixels> = size(px(960.), px(600.));
pub const WINDOW_MIN_SIZE: Size<Pixels> = size(px(800.), px(400.));

pub fn window_options(cx: &App) -> WindowOptions {
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(WindowBounds::centered(None, WINDOW_SIZE, cx));
    options.window_min_size = Some(WINDOW_MIN_SIZE);
    if let Some(titlebar) = &mut options.titlebar {
        titlebar.title = Some(APP_NAME.into());
    }
    options
}
