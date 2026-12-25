use std::rc::Rc;

use gpui_kit::App;
use gpui_kit::component::{Theme, ThemeConfig};
use serde::Deserialize;
use serde_json::{Map, Value};

const THEMES: &str = include_str!("theme.json");

#[derive(Deserialize)]
struct Overrides {
    themes: Vec<Map<String, Value>>,
}

pub fn register(cx: &mut App) {
    let theme = Theme::global(cx);
    let configs = match overlay(&theme.light_theme, &theme.dark_theme) {
        Ok(configs) => configs,
        Err(error) => {
            log::error!("cannot use theme.json, keeping the default colors: {error}");
            return;
        }
    };
    Theme::update(cx, |theme| {
        for config in configs {
            if config.mode.is_dark() {
                theme.dark_theme = Rc::new(config);
            } else {
                theme.light_theme = Rc::new(config);
            }
        }
    });
}

pub fn overlay(light: &ThemeConfig, dark: &ThemeConfig) -> serde_json::Result<Vec<ThemeConfig>> {
    let overrides: Overrides = serde_json::from_str(THEMES)?;
    overrides
        .themes
        .into_iter()
        .map(|ours| {
            let is_dark = ours.get("mode").and_then(Value::as_str) == Some("dark");
            let mut merged = serde_json::to_value(if is_dark { dark } else { light })?;
            merge(&mut merged, Value::Object(ours));
            serde_json::from_value(merged)
        })
        .collect()
}

fn merge(base: &mut Value, ours: Value) {
    match (base, ours) {
        (Value::Object(base), Value::Object(ours)) => {
            for (key, value) in ours {
                merge(base.entry(key).or_insert(Value::Null), value);
            }
        }
        (base, ours) => *base = ours,
    }
}
