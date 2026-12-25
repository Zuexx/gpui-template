use std::sync::mpsc;
use std::thread;

use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_POPUP, WS_VISIBLE,
};
use windows::core::w;

use super::{Sighting, Stage, sighting};

fn sighting_with_a_window_open(stage: fn() -> Option<Stage>) -> Sighting {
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
    let seen = sighting(std::process::id());
    drop(close);
    window.join().unwrap();
    seen
}

#[test]
fn a_window_on_the_hidden_desktop_does_not_disturb_the_user() {
    let seen = sighting_with_a_window_open(|| Some(Stage::new().unwrap()));
    assert_eq!(seen, Sighting::default());
    assert!(seen.check().is_ok());
}

#[test]
#[ignore = "opens a window on the desktop of whoever runs it, so only CI does"]
fn a_window_on_the_user_desktop_is_noticed() {
    let seen = sighting_with_a_window_open(|| None);
    assert!(seen.window_on_user_desktop);
    let error = seen.check().unwrap_err().to_string();
    assert!(error.contains("the user's desktop"), "{error}");
}
