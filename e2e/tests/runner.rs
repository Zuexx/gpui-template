use std::fs;
use std::path::Path;
use std::sync::{Barrier, Mutex};
use std::thread;

use anyhow::{Result, bail};
use e2e::{App, Flow};
use tempfile::TempDir;

fn play(out: &TempDir, run: fn(&mut App) -> Result<()>) -> Result<()> {
    let flow = Flow { name: "test", run };
    e2e::play(flow, Path::new(env!("CARGO_BIN_EXE_fake-app")), out.path())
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
