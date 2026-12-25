#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gpui_kit::assets::Assets;
use gpui_kit::component::TitleBar;
use gpui_kit::prelude::*;
use gpui_kit::{App, QuitMode, WindowBounds, WindowOptions, px, size};
use gpui_template::{APP_NAME, Shell};
use gpui_template_core::{IDENTIFIER, Places, SettingsFile};

fn main() {
    gpui_kit::application()
        .with_assets(Assets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            let settings = SettingsFile::new(places().settings);
            gpui_template::start(
                settings,
                sys_locale::get_locale(),
                cx.window_appearance(),
                cx,
            );
            gpui_kit::open_window(window_options(cx), cx, |window, cx| {
                cx.new(|cx| Shell::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}

fn places() -> Places {
    Places::system().unwrap_or_else(|| {
        log::warn!("no user folders on this system, settings go to the temporary folder");
        Places::under(&std::env::temp_dir().join(IDENTIFIER))
    })
}

fn window_options(cx: &App) -> WindowOptions {
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(WindowBounds::centered(None, size(px(960.), px(600.)), cx));
    if let Some(titlebar) = &mut options.titlebar {
        titlebar.title = Some(APP_NAME.into());
    }
    options
}
