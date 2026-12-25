#[cfg(all(feature = "driver", not(debug_assertions)))]
compile_error!("the driver must never be in a release build");

mod fonts;
mod greet_page;
mod logging;
mod page;
mod preferences;
mod settings_page;
mod shell;
mod theme;
mod window;

pub use logging::{LogPolicy, log_policy, start_logging};
pub use preferences::{Preferences, Speaks};
pub use shell::Shell;
pub use window::{WINDOW_MIN_SIZE, WINDOW_SIZE, window_options};

use gpui_kit::{App, WindowAppearance};
use gpui_template_core::SettingsFile;

pub const APP_NAME: &str = "GPUI Template";

pub fn start(
    settings: SettingsFile,
    system_locale: Option<String>,
    system_appearance: WindowAppearance,
    cx: &mut App,
) {
    gpui_kit::init(cx);
    fonts::load(cx);
    theme::register(cx);
    Preferences::install(settings, system_locale, system_appearance, cx);
}

#[cfg(test)]
mod logging_tests;
#[cfg(test)]
mod theme_tests;
