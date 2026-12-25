#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gpui_kit::QuitMode;
use gpui_kit::assets::Assets;
use gpui_kit::prelude::*;
use gpui_template::{Shell, window_options};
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
    #[cfg(feature = "driver")]
    if let Some(home) = std::env::var_os("APP_E2E_HOME") {
        return Places::under(home.as_ref());
    }
    Places::system().unwrap_or_else(|| {
        log::warn!("no user folders on this system, settings go to the temporary folder");
        Places::under(&std::env::temp_dir().join(IDENTIFIER))
    })
}
