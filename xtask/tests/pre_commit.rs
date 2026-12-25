#![cfg(test)]

use std::fs;
use std::path::Path;
use std::process::Command;

use tempfile::TempDir;

const HOOKS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../.githooks");

struct Ran {
    passed: bool,
    arguments: String,
    variables: String,
}

fn commit_with_cargo_that_exits(code: u8) -> Ran {
    let folder = TempDir::new().unwrap();
    let repo = folder.path().join("repo");
    let bin = folder.path().join("bin");
    fs::create_dir_all(&repo).unwrap();
    fs::create_dir_all(&bin).unwrap();
    let cargo = "#!/bin/sh\nhere=$(dirname \"$0\")\necho \"$*\" > \"$here/arguments\"\nenv > \"$here/variables\"\nexit ";
    fs::write(bin.join("cargo"), format!("{cargo}{code}\n")).unwrap();
    make_executable(&bin.join("cargo"));

    let mut path = vec![bin.clone()];
    path.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
    let git = |arguments: &[&str]| {
        let output = Command::new("git")
            .args(arguments)
            .current_dir(&repo)
            .env("PATH", std::env::join_paths(&path).unwrap())
            .env("GIT_DIR", repo.join(".git"))
            .env("GIT_WORK_TREE", &repo)
            .output();
        output.unwrap()
    };
    assert!(git(&["init", "--quiet"]).status.success());
    let hooks = format!("core.hooksPath={HOOKS}");
    let author = ["-c", "user.name=test", "-c", "user.email=test@localhost"];
    let commit = ["commit", "--quiet", "--allow-empty", "--message", "any"];
    let committed = git(&[&author[..], &["-c", &hooks], &commit].concat());
    let read = |file: &str| {
        fs::read_to_string(bin.join(file))
            .unwrap_or_else(|_| panic!("the hook did not run cargo: {committed:?}"))
    };
    Ran {
        passed: committed.status.success(),
        arguments: read("arguments"),
        variables: read("variables"),
    }
}

#[cfg(unix)]
fn make_executable(file: &Path) {
    use std::os::unix::fs::PermissionsExt as _;
    fs::set_permissions(file, fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(windows)]
fn make_executable(_: &Path) {}

#[test]
fn a_commit_goes_through_only_when_the_check_passes() {
    let good = commit_with_cargo_that_exits(0);
    assert!(good.passed);
    assert_eq!(good.arguments.trim_end(), "xtask check");
    assert!(!commit_with_cargo_that_exits(1).passed);
}

#[test]
fn git_in_the_tests_does_not_end_up_in_the_repo_being_committed() {
    let variables = commit_with_cargo_that_exits(0).variables;
    assert!(variables.contains("PATH="), "{variables}");
    for name in ["GIT_DIR=", "GIT_WORK_TREE=", "GIT_INDEX_FILE="] {
        let leaked = variables.lines().find(|line| line.starts_with(name));
        assert_eq!(leaked, None);
    }
}
