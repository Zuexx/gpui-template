#![cfg(test)]

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::{Barrier, Mutex};
use std::thread;

use anyhow::{Result, bail};
use e2e::{App, Disturbance, Flow, Look};
use tempfile::TempDir;

fn play(out: &TempDir, run: fn(&mut App) -> Result<()>) -> Result<()> {
    play_watched(out, run, e2e::disturbance)
}

fn play_watched(out: &TempDir, run: fn(&mut App) -> Result<()>, look: Look) -> Result<()> {
    let flow = Flow { name: "test", run };
    let program = Path::new(env!("CARGO_BIN_EXE_fake-app"));
    e2e::play(flow, program, out.path(), look)
}

fn read(out: &TempDir, file: &str) -> String {
    fs::read_to_string(out.path().join(file)).unwrap()
}

#[test]
fn screenshots_are_numbered_in_the_order_they_are_taken() {
    let out = TempDir::new().unwrap();
    play(&out, |app| {
        app.screenshot("before")?;
        app.screenshot("after")
    })
    .unwrap();
    assert_eq!(read(&out, "01-before.png"), "a picture");
    assert_eq!(read(&out, "02-after.png"), "a picture");
    assert!(!out.path().join("failed.png").exists());
}

#[test]
fn a_flow_without_a_screenshot_fails() {
    let error = play(&TempDir::new().unwrap(), |_| Ok(())).unwrap_err();
    assert_eq!(error.to_string(), "the flow took no screenshot");
}

#[test]
fn a_failed_flow_leaves_a_picture_and_the_log() {
    let out = TempDir::new().unwrap();
    let error = play(&out, |_| bail!("not what we expected")).unwrap_err();
    assert_eq!(error.to_string(), "not what we expected");
    assert_eq!(read(&out, "failed.png"), "a picture");
    assert!(read(&out, "app.log").contains("started with"));
}

#[test]
fn a_flow_can_read_what_the_app_logged() {
    let out = TempDir::new().unwrap();
    play(&out, |app| {
        app.screenshot("any")?;
        assert!(app.log()?.contains("started with"));
        Ok(())
    })
    .unwrap();
}

#[test]
fn the_app_starts_in_chinese_and_light_and_keeps_its_folder_after_a_restart() {
    let out = TempDir::new().unwrap();
    play(&out, |app| {
        app.restart()?;
        app.screenshot("any")
    })
    .unwrap();
    let log = read(&out, "app.log");
    assert_eq!(log.matches("started with").count(), 2, "{log}");
    assert_eq!(log.matches(r#""language": "zh""#).count(), 2, "{log}");
    assert_eq!(log.matches(r#""appearance": "light""#).count(), 2, "{log}");
}

#[test]
fn files_of_the_previous_run_are_gone() {
    let out = TempDir::new().unwrap();
    fs::write(out.path().join("failed.png"), "old").unwrap();
    play(&out, |app| app.screenshot("any")).unwrap();
    assert!(!out.path().join("failed.png").exists());
}

#[test]
fn an_app_can_close_while_others_opened_at_the_same_time_stay_open() {
    const EACH: usize = 8;
    static TOGETHER: Barrier = Barrier::new(2 * EACH);
    static STAY_OPEN: Mutex<()> = Mutex::new(());

    let open = |run| {
        thread::spawn(move || {
            let out = TempDir::new().unwrap();
            TOGETHER.wait();
            play(&out, run).map_err(|error| format!("{error:#}"))
        })
    };
    let hold = STAY_OPEN.lock().unwrap();
    let staying: Vec<_> = (0..EACH)
        .map(|_| {
            open(|app| {
                app.screenshot("open")?;
                drop(STAY_OPEN.lock().unwrap());
                Ok(())
            })
        })
        .collect();
    let closing: Vec<_> = (0..EACH)
        .map(|_| open(|app| app.screenshot("open")))
        .collect();
    let closed: Vec<_> = closing.into_iter().map(|t| t.join().unwrap()).collect();
    drop(hold);
    let stayed: Vec<_> = staying.into_iter().map(|t| t.join().unwrap()).collect();
    assert_eq!(closed, vec![Ok(()); EACH]);
    assert_eq!(stayed, vec![Ok(()); EACH]);
}

#[test]
fn a_flow_that_disturbs_the_user_fails() {
    let out = TempDir::new().unwrap();
    let disturbed: Look = |_| Some(Disturbance::Foreground);
    let error = play_watched(&out, |app| app.screenshot("any"), disturbed).unwrap_err();
    assert_eq!(error.to_string(), Disturbance::Foreground.to_string());

    let restart = |app: &mut App| {
        app.screenshot("any")?;
        app.restart()
    };
    let error = play_watched(&out, restart, disturbed).unwrap_err();
    let message = format!("{error:#}");
    assert!(message.contains("took the foreground"), "{message}");
}

#[test]
fn a_failed_flow_also_says_that_it_disturbed_the_user() {
    let out = TempDir::new().unwrap();
    let disturbed: Look = |_| Some(Disturbance::Foreground);
    let error = play_watched(&out, |_| bail!("not what we expected"), disturbed).unwrap_err();
    let message = format!("{error:#}");
    assert!(message.contains("took the foreground"), "{message}");
    assert!(message.contains("not what we expected"), "{message}");
}

#[test]
fn an_app_that_ends_with_an_error_fails_the_flow() {
    let out = TempDir::new().unwrap();
    let error = play(&out, |app| {
        app.screenshot("any")?;
        app.type_text("exit with 3")
    })
    .unwrap_err();
    assert_eq!(error.to_string(), "the app ended with exit code 3");
}

#[test]
fn the_app_stays_in_the_background_even_if_the_user_set_foreground() {
    const FOREGROUND: &str = "GPUI_KIT_DRIVER_FOREGROUND";
    if std::env::var_os(FOREGROUND).is_none() {
        let this_test = "the_app_stays_in_the_background_even_if_the_user_set_foreground";
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", this_test])
            .env(FOREGROUND, "1")
            .output()
            .unwrap();
        let output = String::from_utf8_lossy(&output.stdout);
        assert!(output.contains("1 passed"), "{output}");
        return;
    }
    let out = TempDir::new().unwrap();
    play(&out, |app| app.screenshot("any")).unwrap();
    let log = read(&out, "app.log");
    assert!(log.contains("GPUI_KIT_DRIVER=stdin"), "{log}");
    assert!(!log.contains(FOREGROUND), "{log}");
}

#[test]
#[cfg(windows)]
fn the_app_opens_on_a_hidden_desktop() {
    let out = TempDir::new().unwrap();
    play(&out, |app| app.screenshot("any")).unwrap();
    let log = read(&out, "app.log");
    assert!(log.contains("on the desktop e2e-"), "{log}");
}
