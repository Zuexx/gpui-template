mod fonts;
mod preferences;
mod theme;

pub use preferences::{Preferences, Speaks};

use gpui_kit::App;
use gpui_template_core::SettingsFile;

pub const APP_NAME: &str = "GPUI Template";

pub fn start(settings: SettingsFile, system_locale: Option<String>, cx: &mut App) {
    gpui_kit::init(cx);
    fonts::load(cx);
    theme::register(cx);
    Preferences::install(settings, system_locale, cx);
}

#[cfg(test)]
mod theme_tests;
