use std::io::{BufRead as _, BufReader, Write as _};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::driver::{Driver, Patience};
use crate::find::{Find, button, choice, label};

const SOON: Duration = Duration::from_millis(300);
const LONG: Duration = Duration::from_secs(20);
const PATIENT: Patience = Patience {
    start: LONG,
    answer: LONG,
    wait: LONG,
    quit: LONG,
};
const GIVES_UP_SOON: Patience = Patience {
    wait: SOON,
    quit: SOON,
    ..PATIENT
};

fn fake(
    patience: Patience,
    mut answer: impl FnMut(&str) -> Option<String> + Send + 'static,
) -> Driver {
    let (app_in, to_app) = std::io::pipe().unwrap();
    let (from_app, mut app_out) = std::io::pipe().unwrap();
    thread::spawn(move || {
        for line in BufReader::new(app_in).lines().map_while(Result::ok) {
            let quit = line == "quit";
            if let Some(answer) = answer(&line) {
                let _ = writeln!(app_out, "{answer}");
            }
            if quit {
                return;
            }
        }
    });
    Driver::new(to_app, from_app, patience)
}

fn showing(
    patience: Patience,
    mut screen: impl FnMut(&str) -> Vec<Value> + Send + 'static,
) -> Driver {
    fake(patience, move |line| {
        let elements = line.strip_prefix("find role:").map(&mut screen);
        Some(ok(&json!(elements)))
    })
}

fn ok(elements: &Value) -> String {
    format!(r#"{{"ok":true,"elements":{elements}}}"#)
}

fn on(role: &str, element: Value) -> impl FnMut(&str) -> Vec<Value> + Send + 'static {
    let role = role.to_owned();
    move |asked| {
        let shown = (asked == role).then(|| element.clone());
        shown.into_iter().collect()
    }
}

fn error(result: anyhow::Result<impl Sized>) -> String {
    match result {
        Ok(_) => panic!("it should have failed"),
        Err(error) => format!("{error:#}"),
    }
}

#[test]
fn waiting_ends_when_the_text_appears() {
    let mut looks = 0;
    let mut driver = showing(PATIENT, move |role| {
        looks += usize::from(role == "label");
        let shown = role == "label" && looks > 3;
        shown
            .then(|| json!({"value": "你好，小明！", "visible": true}))
            .into_iter()
            .collect()
    });
    let element = driver.wait_for(&"你好，小明！".into()).unwrap();
    assert_eq!(element.value.as_deref(), Some("你好，小明！"));
}

#[test]
fn text_is_found_in_the_label_and_in_the_value() {
    let mut driver = showing(
        PATIENT,
        on(
            "button",
            json!({"label": "Save", "value": "draft", "visible": true}),
        ),
    );
    for text in ["Save", "draft"] {
        assert!(driver.wait_for(&text.into()).is_ok(), "{text}");
    }
}

#[test]
fn several_matches_fail_at_once_and_name_the_roles() {
    let mut driver = showing(PATIENT, |role| match role {
        "button" | "treeitem" => vec![json!({"label": "Greet", "visible": true})],
        _ => Vec::new(),
    });
    let message = error(driver.wait_for(&"Greet".into()));
    assert!(message.contains(r#"button(["Greet"])"#), "{message}");
    assert!(message.contains(r#"nav(["Greet"])"#), "{message}");
    assert!(driver.wait_for(&button("Greet")).is_ok());
}

#[test]
fn text_outside_the_window_has_not_appeared() {
    let hidden = json!({"value": "Hello", "visible": false});
    let message = error(showing(GIVES_UP_SOON, on("label", hidden)).wait_for(&"Hello".into()));
    assert!(message.contains("not as expected"), "{message}");
    assert!(message.contains("visible: false"), "{message}");
}

#[test]
fn a_disabled_element_can_be_waited_for() {
    let disabled = json!({"label": "Save", "visible": true, "disabled": true});
    let mut driver = showing(PATIENT, on("button", disabled));
    assert!(driver.wait_for(&button("Save")).is_ok());
}

#[test]
fn giving_up_lists_what_is_on_screen() {
    let mut driver = showing(
        GIVES_UP_SOON,
        on("label", json!({"value": "Something else"})),
    );
    let started = Instant::now();
    let message = error(driver.wait_for(&button("Save")));
    assert!(started.elapsed() >= SOON);
    assert!(message.contains(r#"button("Save") did not"#), "{message}");
    assert!(message.contains("Something else"), "{message}");
}

#[test]
fn a_choice_counts_only_once_it_is_chosen() {
    let option = |checked: bool| json!({"label": "Dark", "visible": true, "checked": checked});
    let mut driver = showing(GIVES_UP_SOON, on("button", option(false)));
    assert!(driver.wait_for(&choice("Dark")).is_ok());
    let message = error(driver.wait_for(&choice("Dark").chosen()));
    assert!(message.contains("not as expected"), "{message}");

    let mut driver = showing(PATIENT, on("button", option(true)));
    assert!(driver.wait_for(&choice("Dark").chosen()).is_ok());
}

#[test]
fn a_click_waits_until_the_element_can_be_pressed() {
    let mut looks = 0;
    let mut driver = fake(PATIENT, move |line| {
        Some(if line.starts_with("click") {
            let pressed = looks > 2 && line == r#"click role:button label:"Save""#;
            format!(r#"{{"ok":{pressed},"error":"clicked too early"}}"#)
        } else {
            looks += usize::from(line.starts_with("find"));
            let save = json!({"label": "Save", "visible": looks > 1, "disabled": looks == 2});
            ok(&json!([save]))
        })
    });
    driver.click(&button("Save")).unwrap();
}

#[test]
fn text_without_a_label_cannot_be_clicked() {
    let mut driver = showing(
        PATIENT,
        on("label", json!({"value": "Hello", "visible": true})),
    );
    let message = error(driver.click(&label("Hello")));
    assert!(message.contains("no accessible label"), "{message}");
}

#[test]
fn other_output_of_the_app_is_skipped() {
    let mut driver = fake(PATIENT, |_| Some("starting…\n{\"ok\":true}\n".into()));
    driver.type_text("a").unwrap();
    driver.type_text("b").unwrap();
}

#[test]
fn a_refused_command_says_which_one_and_why() {
    let mut driver = fake(PATIENT, |_| {
        Some(r#"{"ok":false,"error":"no window is open"}"#.into())
    });
    let message = error(driver.press("enter"));
    assert_eq!(message, "key enter: no window is open");
}

#[test]
fn a_silent_app_and_a_closed_app_are_told_apart() {
    let impatient = Patience {
        start: SOON,
        ..PATIENT
    };
    let message = error(fake(impatient, |_| None).press("enter"));
    assert!(message.contains("did not answer"), "{message}");

    let mut driver = showing(PATIENT, |_| Vec::new());
    driver.quit().unwrap();
    let message = error(driver.wait_for(&Find::from("anything")));
    assert!(message.contains("the app closed"), "{message}");
}

#[test]
fn a_late_answer_does_not_count_for_the_next_command() {
    let impatient = Patience {
        start: SOON,
        ..PATIENT
    };
    let mut driver = fake(impatient, |line| {
        let late = r#"{"ok":true}"#;
        let refused = r#"{"ok":false,"error":"the disk is full"}"#;
        (line != "key enter").then(|| format!("{late}\n{refused}"))
    });
    let message = error(driver.press("enter"));
    assert!(message.contains("did not answer"), "{message}");
    let message = error(driver.screenshot(Path::new("failed.png")));
    assert!(message.contains("the disk is full"), "{message}");
}

#[test]
fn an_app_that_stays_open_after_quit_is_an_error() {
    let (app_in, to_app) = std::io::pipe().unwrap();
    let (from_app, mut app_out) = std::io::pipe().unwrap();
    writeln!(app_out, r#"{{"ok":true}}"#).unwrap();
    let mut driver = Driver::new(to_app, from_app, GIVES_UP_SOON);
    let message = error(driver.quit());
    assert!(message.contains("still open"), "{message}");
    drop((app_in, app_out));
}
