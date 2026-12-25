#![cfg(test)]

use std::collections::BTreeMap;
use std::process::Command;

use serde_json::Value;

const FIXTURE: &str = include_str!("../../crates/app/examples/forbidden.rs");
const METHOD: &str = "clippy::disallowed_methods";

const EXPECTED: [(&str, &str, &str); 26] = [
    (
        "window_the_driver_cannot_see",
        METHOD,
        "gpui_kit::open_window",
    ),
    (
        "window_the_driver_cannot_see_from_a_task",
        METHOD,
        "gpui_kit::open_window",
    ),
    ("click_without_keyboard", METHOD, "Button"),
    ("color_from_rgb", METHOD, "cx.theme()"),
    ("color_from_rgba", METHOD, "cx.theme()"),
    ("color_from_hsla", METHOD, "cx.theme()"),
    ("black", METHOD, "cx.theme()"),
    ("white", METHOD, "cx.theme()"),
    ("red", METHOD, "cx.theme()"),
    ("blue", METHOD, "cx.theme()"),
    ("green", METHOD, "cx.theme()"),
    ("yellow", METHOD, "cx.theme()"),
    ("grey", METHOD, "cx.theme()"),
    ("black_from_the_type", METHOD, "cx.theme()"),
    ("white_from_the_type", METHOD, "cx.theme()"),
    ("red_from_the_type", METHOD, "cx.theme()"),
    ("blue_from_the_type", METHOD, "cx.theme()"),
    ("green_from_the_type", METHOD, "cx.theme()"),
    ("black_from_the_components", METHOD, "cx.theme()"),
    ("white_from_the_components", METHOD, "cx.theme()"),
    ("color_from_hsl", METHOD, "cx.theme()"),
    ("color_from_oklch", METHOD, "cx.theme()"),
    ("sleep", METHOD, "background_executor().timer"),
    ("lost_error", METHOD, "detach_and_log_err"),
    ("wildcard_import", "clippy::wildcard_imports", ""),
    ("unwrap", "clippy::unwrap_used", ""),
];

fn clippy_errors() -> Vec<Value> {
    let output = Command::new(env!("CARGO"))
        .args(["clippy", "--package", "gpui-template", "--locked"])
        .args(["--example", "forbidden", "--features", "forbidden-fixture"])
        .arg("--message-format=json")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    let errors: Vec<Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .map(|mut line| line["message"].take())
        .filter(|message| message["level"] == "error" && !message["code"].is_null())
        .collect();
    assert!(
        !errors.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    errors
}

fn function_around(line: u64) -> &'static str {
    let before = FIXTURE.lines().take(line.try_into().unwrap());
    let signature = before.filter_map(|line| line.strip_prefix("fn ")).last();
    signature.unwrap().split('(').next().unwrap()
}

#[test]
fn every_forbidden_way_is_an_error_that_names_the_right_way() {
    let mut found = BTreeMap::new();
    for error in clippy_errors() {
        let function = function_around(error["spans"][0]["line_start"].as_u64().unwrap());
        let code = error["code"]["code"].as_str().unwrap().to_owned();
        let text = error["rendered"].as_str().unwrap().to_owned();
        let earlier = found.insert(function, (code, text));
        assert!(earlier.is_none(), "{function} has more than one error");
    }

    for (function, code, advice) in EXPECTED {
        let Some((found_code, text)) = found.remove(function) else {
            panic!("clippy accepts {function}, is its rule still in clippy.toml or Cargo.toml?");
        };
        assert_eq!(found_code, code, "{function}");
        assert!(
            text.contains(advice),
            "{function} is not told {advice}: {text}"
        );
    }
    assert!(found.is_empty(), "clippy also refuses {found:#?}");
}
