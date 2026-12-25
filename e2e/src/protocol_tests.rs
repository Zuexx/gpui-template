use std::path::Path;

use crate::find::Role;
use crate::protocol::{Command, elements, is_reply, parse_reply};

fn typed(text: &str) -> String {
    Command::Type(text).to_line()
}

#[test]
fn text_is_quoted_so_it_stays_one_argument_on_one_line() {
    assert_eq!(typed("小明"), r#"type "小明""#);
    assert_eq!(typed(" a b "), r#"type " a b ""#);
    assert_eq!(typed(r#"say "hi""#), r#"type "say \"hi\"""#);
    assert_eq!(typed(r"C:\new"), r#"type "C:\\new""#);
    assert_eq!(typed("one\ntwo\tthree"), r#"type "one\ntwo\tthree""#);
    assert_eq!(typed("'single'"), r#"type "'single'""#);
}

#[test]
fn a_click_names_the_role_and_the_label() {
    let click = Command::Click {
        role: Role::Nav,
        label: "Save as",
    };
    assert_eq!(click.to_line(), r#"click role:treeitem label:"Save as""#);
}

#[test]
fn a_screenshot_path_keeps_its_backslashes() {
    let line = Command::Screenshot(Path::new(r"C:\my shots\01.png")).to_line();
    assert_eq!(line, r#"screenshot "C:\\my shots\\01.png""#);
}

#[test]
fn only_driver_replies_count() {
    assert!(is_reply(r#"{"ok":true}"#));
    assert!(is_reply(r#"{"ok":false,"error":"no"}"#));
    for noise in ["", "hello", r#"{"level":"info"}"#, r#"log: {"ok":true}"#] {
        assert!(!is_reply(noise), "{noise}");
    }
}

#[test]
fn a_refused_command_is_an_error_with_the_reason() {
    let error = parse_reply(r#"{"ok":false,"error":"it is disabled"}"#).unwrap_err();
    assert_eq!(error.to_string(), "it is disabled");
    assert!(parse_reply(r#"{"ok":tru"#).is_err());
    assert!(parse_reply(r#"{"ok":true}"#).is_ok());
}

#[test]
fn elements_carry_their_text_and_state() {
    let reply = serde_json::json!({"ok": true, "elements": [
        {"label": "Dark", "value": null, "visible": true, "disabled": null, "checked": true},
        {"label": null, "value": "Hello", "visible": true, "disabled": true},
        {"label": "Home", "value": null, "visible": false, "disabled": null, "selected": true},
    ]});
    let found = elements(Role::Button, &reply).unwrap();
    let states: Vec<_> = found
        .iter()
        .map(|e| (e.chosen, e.visible, e.enabled))
        .collect();
    assert_eq!(
        states,
        [
            (true, true, true),
            (false, true, false),
            (true, false, true)
        ]
    );
    assert_eq!(found[0].label.as_deref(), Some("Dark"));
    assert_eq!(found[1].value.as_deref(), Some("Hello"));
    assert!(elements(Role::Button, &serde_json::json!({"ok": true})).is_err());
}
