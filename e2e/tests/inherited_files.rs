#![cfg(test)]
#![cfg(target_os = "macos")]

use std::fs;
use std::path::Path;
use std::sync::Barrier;
use std::thread;

use e2e::Flow;
use tempfile::TempDir;

const ROUNDS: usize = 20;
const AT_THE_SAME_TIME: usize = 16;

fn open_files_of_an_app() -> String {
    let out = TempDir::new().unwrap();
    let flow = Flow {
        name: "test",
        run: |app| app.screenshot("any"),
    };
    let program = Path::new(env!("CARGO_BIN_EXE_fake-app"));
    e2e::play(flow, program, out.path(), e2e::disturbance).unwrap();
    let log = fs::read_to_string(out.path().join("app.log")).unwrap();
    let files = log.lines().find(|line| line.starts_with("open files"));
    files.unwrap().to_owned()
}

#[test]
fn an_app_gets_no_files_of_what_starts_at_the_same_time() {
    let alone = open_files_of_an_app();
    let together = Barrier::new(AT_THE_SAME_TIME);
    let open = || {
        together.wait();
        open_files_of_an_app()
    };
    for round in 1..=ROUNDS {
        let seen: Vec<_> = thread::scope(|scope| {
            let apps: Vec<_> = (0..AT_THE_SAME_TIME).map(|_| scope.spawn(open)).collect();
            apps.into_iter().map(|app| app.join().unwrap()).collect()
        });
        assert_eq!(seen, vec![alone.clone(); AT_THE_SAME_TIME], "round {round}");
    }
}
