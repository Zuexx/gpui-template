use std::process::Command;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use super::{Disturbance, disturbance};

const OTHER_APP: &str = "Calculator";
const PATIENCE: Duration = Duration::from_secs(30);

fn process_id(name: &str) -> Option<u32> {
    let output = Command::new("pgrep").args(["-x", name]).output().unwrap();
    String::from_utf8(output.stdout)
        .unwrap()
        .trim()
        .parse()
        .ok()
}

#[test]
#[ignore = "brings another app to the front, so only CI does"]
fn an_app_that_comes_to_the_front_is_noticed() {
    assert_eq!(disturbance(std::process::id()), None);
    let opened = Command::new("open").args(["-a", OTHER_APP]).status();
    assert!(opened.unwrap().success());

    let (_keep, ticks) = mpsc::channel::<()>();
    let deadline = Instant::now() + PATIENCE;
    let mut seen = None;
    while seen.is_none() && Instant::now() < deadline {
        let _ = ticks.recv_timeout(Duration::from_millis(50));
        seen = process_id(OTHER_APP).and_then(disturbance);
    }
    let _ = Command::new("pkill").args(["-x", OTHER_APP]).status();
    assert_eq!(seen, Some(Disturbance::Foreground));
}
