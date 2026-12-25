#![cfg(test)]

use std::fs;

use gpui_kit::{TestAppContext, WindowAppearance};
use gpui_template::{Preferences, log_policy, start_logging};
use gpui_template_core::{Places, Settings, SettingsFile};
use tempfile::TempDir;

#[gpui_kit::test]
fn a_broken_settings_file_is_a_warning_in_the_log(cx: &mut TestAppContext) {
    let home = TempDir::new().unwrap();
    let places = Places::under(home.path());
    fs::write(&places.settings, "not json").unwrap();
    start_logging(log_policy(false, &places, false));

    let settings = SettingsFile::new(places.settings);
    cx.update(|cx| {
        gpui_template::start(settings, None, WindowAppearance::Light, cx);
        assert_eq!(Preferences::settings(cx), Settings::default());
    });

    let log = fs::read_to_string(places.logs.join("gpui-template/rCURRENT.log")).unwrap();
    let warnings: Vec<_> = log.lines().filter(|line| line.contains("WARN")).collect();
    assert_eq!(warnings.len(), 1, "{log}");
    assert!(warnings[0].contains("settings.json"), "{log}");
}
