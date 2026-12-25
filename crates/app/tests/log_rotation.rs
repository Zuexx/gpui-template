#![cfg(test)]

use std::fs;

use gpui_template::{log_policy, start_logging};
use gpui_template_core::Places;
use tempfile::TempDir;

const LIMIT: u64 = 5_000_000;

#[test]
fn a_release_keeps_the_newest_log_and_two_full_ones() {
    let home = TempDir::new().unwrap();
    let places = Places::under(home.path());
    start_logging(log_policy(false, &places, false));

    let long = "x".repeat(1000);
    let mut written = 0;
    let mut number = 0;
    while written < 26_000_000 {
        log::info!("{number} {long}");
        number += 1;
        written += long.len();
    }
    log::debug!("too much detail for a release");
    log::info!("the last line");

    let mut files: Vec<_> = fs::read_dir(&places.logs)
        .unwrap()
        .map(|file| file.unwrap().path())
        .filter(|file| file.extension().is_some_and(|kind| kind == "log"))
        .collect();
    files.sort();
    let names: Vec<_> = files
        .iter()
        .map(|file| file.file_name().unwrap().to_str().unwrap())
        .collect();
    assert_eq!(names.len(), 3, "{names:?}");
    assert_eq!(names[2], "gpui-template_rCURRENT.log");

    let logs: Vec<_> = files
        .iter()
        .map(|file| fs::read_to_string(file).unwrap())
        .collect();
    for (name, log) in names.iter().zip(&logs) {
        let longest_line = log.lines().map(str::len).max().unwrap() + 1;
        assert!(log.len() as u64 <= LIMIT + longest_line as u64, "{name}");
        assert!(!log.contains("DEBUG"), "{name}");
    }
    for (name, log) in names.iter().zip(&logs).take(2) {
        assert!(log.len() as u64 >= LIMIT, "{name}");
    }
    assert!(logs[2].ends_with("the last line\n"));

    let numbers: Vec<usize> = logs
        .concat()
        .lines()
        .filter_map(|line| line.strip_suffix(&long)?.trim_end().rsplit(' ').next())
        .map(|number| number.parse().unwrap())
        .collect();
    let kept: Vec<usize> = (number - numbers.len()..number).collect();
    assert!(numbers == kept, "a line is missing between the files");
}
