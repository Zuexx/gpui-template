#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gpui_kit::QuitMode;
use gpui_kit::assets::Assets;
use gpui_kit::prelude::*;
use gpui_template::{Shell, log_policy, start_logging, window_options};
use gpui_template_core::{IDENTIFIER, Places, SettingsFile};

fn main() {
    let known = known_places();
    let places = known
        .clone()
        .unwrap_or_else(|| Places::under(&std::env::temp_dir().join(IDENTIFIER)));
    start_logging(log_policy(
        cfg!(debug_assertions),
        &places,
        cfg!(feature = "driver"),
    ));
    if known.is_none() {
        log::warn!("no user folders on this system, using the temporary folder");
    }
    gpui_kit::application()
        .with_assets(Assets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx| {
            let settings = SettingsFile::new(places.settings);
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

fn known_places() -> Option<Places> {
    #[cfg(feature = "driver")]
    if let Some(home) = std::env::var_os("APP_E2E_HOME") {
        return Some(Places::under(home.as_ref()));
    }
    Places::system()
}
