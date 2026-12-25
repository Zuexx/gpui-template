use std::io::Read as _;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_POPUP, WS_VISIBLE,
};
use windows::core::w;

use super::{Disturbance, Launch, Stage, disturbance};

fn disturbance_with_a_window_open(stage: fn() -> Option<Stage>) -> Option<Disturbance> {
    let (opened, wait_for_window) = mpsc::channel();
    let (close, wait_to_close) = mpsc::channel::<()>();
    let window = thread::spawn(move || {
        let stage = stage();
        if let Some(stage) = &stage {
            stage.enter().unwrap();
        }
        let style = WS_POPUP | WS_VISIBLE;
        // SAFETY: STATIC is a class of the system, and every optional handle is null.
        let window = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("e2e test"),
                style,
                0,
                0,
                40,
                40,
                None,
                None,
                None,
                None,
            )
        }
        .unwrap();
        opened.send(()).unwrap();
        let _ = wait_to_close.recv();
        // SAFETY: this thread created the window.
        unsafe { DestroyWindow(window) }.unwrap();
    });
    wait_for_window.recv().unwrap();
    let seen = disturbance(std::process::id());
    drop(close);
    window.join().unwrap();
    seen
}

#[test]
fn a_window_on_the_hidden_desktop_does_not_disturb_the_user() {
    let seen = disturbance_with_a_window_open(|| Some(Stage::new().unwrap()));
    assert_eq!(seen, None);
}

#[test]
fn the_app_ends_when_the_runner_lets_go_of_it() {
    let windows = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
    let waits_for_input = Launch {
        program: windows.join(r"System32\sort.exe"),
        set: Vec::new(),
        unset: Vec::new(),
        log: tempfile::tempfile().unwrap(),
    };
    let stage = Stage::new().unwrap();
    let (process, _still_open, mut from_app) = stage.launch(waits_for_input).unwrap();
    drop(process);
    let (ended, wait_for_end) = mpsc::channel();
    thread::spawn(move || {
        let _ = from_app.read_to_end(&mut Vec::new());
        let _ = ended.send(());
    });
    let ended = wait_for_end.recv_timeout(Duration::from_secs(10));
    assert_eq!(ended, Ok(()), "the app is still running");
}

#[test]
#[ignore = "opens a window on the desktop of whoever runs it, so only CI does"]
fn a_window_on_the_user_desktop_is_noticed() {
    let seen = disturbance_with_a_window_open(|| None);
    assert_eq!(seen, Some(Disturbance::WindowOnUserDesktop));
}
