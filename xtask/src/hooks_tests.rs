use std::path::Path;
use std::process::Command;

use tempfile::TempDir;

use crate::hooks::install;

fn git(repo: &Path, arguments: &[&str]) -> String {
    let output = Command::new("git")
        .args(arguments)
        .current_dir(repo)
        .output()
        .unwrap();
    assert!(output.status.success(), "{arguments:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn git_uses_our_hooks_after_the_first_command_and_stays_that_way() {
    let repo = TempDir::new().unwrap();
    git(repo.path(), &["init", "--quiet"]);
    git(repo.path(), &["config", "core.hooksPath", "elsewhere"]);
    for _ in 0..2 {
        install(repo.path()).unwrap();
        let all = git(
            repo.path(),
            &["config", "--local", "--get-all", "core.hooksPath"],
        );
        assert_eq!(all, ".githooks\n");
    }
}

#[test]
fn a_folder_without_git_is_an_error() {
    let folder = TempDir::new().unwrap();
    assert!(install(folder.path()).is_err());
}
