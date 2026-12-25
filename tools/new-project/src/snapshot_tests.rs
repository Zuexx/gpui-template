use std::fs;
use std::path::Path;
use std::process::Command;

use tempfile::TempDir;

use crate::snapshot::Snapshot;

fn git(repo: &Path, arguments: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=test", "-c", "user.email=test@localhost"])
        .args(arguments)
        .current_dir(repo)
        .output()
        .unwrap();
    assert!(output.status.success(), "{arguments:?} {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn only_what_is_committed_is_in_the_snapshot() {
    let repo = TempDir::new().unwrap();
    let repo = repo.path();
    fs::create_dir(repo.join("docs")).unwrap();
    fs::write(repo.join("PLAN.md"), "committed").unwrap();
    fs::write(repo.join("docs/小 樣.md"), "committed too").unwrap();
    fs::write(repo.join("run.sh"), "#!/bin/sh\n").unwrap();
    git(repo, &["init", "--quiet"]);
    git(repo, &["add", "--all"]);
    git(repo, &["add", "--chmod=+x", "run.sh"]);
    git(repo, &["commit", "--quiet", "--message", "any"]);
    fs::write(repo.join("PLAN.md"), "edited").unwrap();
    fs::write(repo.join("staged.md"), "staged").unwrap();
    git(repo, &["add", "staged.md"]);
    fs::write(repo.join("untracked.md"), "untracked").unwrap();

    let snapshot = Snapshot::of_last_commit(repo).unwrap();

    let files: Vec<_> = snapshot
        .files()
        .iter()
        .map(|file| {
            let content = snapshot.read(&file.path).unwrap();
            let content = String::from_utf8(content).unwrap();
            (file.path.as_str(), file.executable, content)
        })
        .collect();
    let expected = [
        ("PLAN.md", false, "committed"),
        ("docs/小 樣.md", false, "committed too"),
        ("run.sh", true, "#!/bin/sh\n"),
    ];
    assert_eq!(
        files,
        expected.map(|(path, x, text)| (path, x, text.to_owned()))
    );
}

#[test]
fn what_is_staged_in_the_template_stays_staged() {
    let repo = TempDir::new().unwrap();
    let repo = repo.path();
    git(repo, &["init", "--quiet"]);
    git(
        repo,
        &["commit", "--quiet", "--allow-empty", "--message", "any"],
    );
    fs::write(repo.join("staged.md"), "staged").unwrap();
    git(repo, &["add", "staged.md"]);

    Snapshot::of_last_commit(repo).unwrap();

    assert_eq!(git(repo, &["status", "--porcelain"]), "A  staged.md\n");
}

#[test]
fn a_template_without_git_is_an_error() {
    let folder = TempDir::new().unwrap();
    let error = Snapshot::of_last_commit(folder.path()).err().unwrap();
    assert!(error.to_string().contains("git"), "{error:#}");
}
