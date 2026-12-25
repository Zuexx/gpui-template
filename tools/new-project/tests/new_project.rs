#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use new_project::create;
use tempfile::TempDir;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const AUTHOR: [&str; 4] = ["-c", "user.name=test", "-c", "user.email=test@localhost"];

fn run(program: &str, folder: &Path, arguments: &[&str]) -> Output {
    Command::new(program)
        .args(arguments)
        .current_dir(folder)
        .output()
        .unwrap()
}

fn git(repo: &Path, arguments: &[&str]) -> String {
    let output = run("git", repo, arguments);
    assert!(output.status.success(), "{arguments:?} {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn template_with_what_is_about_to_be_committed(folder: &Path) -> PathBuf {
    let template = folder.join("template");
    let list = ["ls-files", "-z", "--cached", "--others"];
    let files = git(
        Path::new(ROOT),
        &[&list[..], &["--exclude-standard", "--deduplicate"]].concat(),
    );
    for file in files.split_terminator('\0') {
        let from = Path::new(ROOT).join(file);
        let to = template.join(file);
        if from.exists() {
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::copy(from, to).unwrap();
        }
    }
    git(&template, &["init", "--quiet"]);
    git(&template, &["add", "--all"]);
    git(&template, &["add", "--chmod=+x", ".githooks/pre-commit"]);
    let commit = ["commit", "--quiet", "--message", "any"];
    git(&template, &[&AUTHOR[..], &commit].concat());
    template
}

#[test]
fn a_new_project_is_ready_to_work_on() {
    let folder = TempDir::new().unwrap();
    let template = template_with_what_is_about_to_be_committed(folder.path());
    let project = folder.path().join("zebra-app");

    create(&template, &project, "小 Zebra", None, &AUTHOR).unwrap();

    let old_names = [
        "dev.zuexx.gpuitemplate",
        "gpui_template",
        "GPUI Template",
        "gpui-template",
        "new-project",
        "TEMPLATE.md",
    ];
    let patterns = old_names.iter().flat_map(|name| ["-e", name]);
    let search: Vec<&str> = ["grep", "--line-number", "--fixed-strings"]
        .into_iter()
        .chain(patterns)
        .collect();
    let left = run("git", &project, &search);
    assert_eq!(String::from_utf8_lossy(&left.stdout), "");
    assert_eq!(left.status.code(), Some(1), "{left:?}");
    let files = git(&project, &["ls-files"]);
    assert!(
        !old_names.iter().any(|name| files.contains(name)),
        "{files}"
    );

    let read = |file: &str| fs::read_to_string(project.join(file)).unwrap();
    assert!(read("crates/app/src/lib.rs").contains("APP_NAME: &str = \"小 Zebra\""));
    assert!(read("crates/core/src/places.rs").contains("\"dev.zuexx.zebraapp\""));
    assert!(read("Cargo.toml").contains("\nversion = \"0.1.0-beta.0\"\n"));
    assert!(read("PLAN.md").starts_with("# 小 Zebra\n"));
    assert!(read("HANDOFF.md").starts_with("# 小 Zebra 交接\n"));
    assert!(read("HANDOFF.md").contains("- 目標：新專案，還沒開始。"));

    let cargo = env!("CARGO");
    let metadata = ["metadata", "--locked", "--format-version", "1"];
    let locked = run(cargo, &project, &metadata);
    assert!(
        locked.status.success(),
        "{}",
        String::from_utf8_lossy(&locked.stderr)
    );
    let formatted = run(cargo, &project, &["fmt", "--all", "--check"]);
    assert!(formatted.status.success(), "{formatted:?}");

    assert_eq!(git(&project, &["status", "--porcelain"]), "");
    assert_eq!(git(&project, &["branch", "--show-current"]), "main\n");
    assert_eq!(git(&project, &["rev-list", "--count", "HEAD"]), "1\n");
    let hook = git(&project, &["ls-files", "--stage", ".githooks/pre-commit"]);
    assert!(hook.starts_with("100755 "), "{hook}");
}

#[test]
fn a_name_that_would_not_compile_is_refused_before_anything_is_written() {
    let folder = TempDir::new().unwrap();
    let template = template_with_what_is_about_to_be_committed(folder.path());
    for slug in ["serde", "xtask", "core", "match"] {
        let project = folder.path().join(slug);
        let error = create(&template, &project, "Demo", None, &AUTHOR).unwrap_err();
        assert!(format!("{error:#}").contains(slug), "{error:#}");
        assert!(!project.exists(), "{slug}");
    }
}

fn new_project(arguments: &[&str]) -> (bool, String) {
    let output = run(
        env!("CARGO_BIN_EXE_new-project"),
        Path::new(ROOT),
        arguments,
    );
    let said = String::from_utf8(output.stderr).unwrap();
    (output.status.success(), said)
}

#[test]
fn a_folder_that_is_not_empty_is_left_alone() {
    let folder = TempDir::new().unwrap();
    let project = folder.path().join("demo");
    fs::create_dir(&project).unwrap();
    fs::write(project.join("mine.txt"), "mine").unwrap();

    let (succeeded, said) = new_project(&[project.to_str().unwrap(), "--name", "Demo"]);

    assert!(!succeeded);
    assert!(said.contains("不是空的"), "{said}");
    let files: Vec<_> = fs::read_dir(&project)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(files, ["mine.txt"]);
    assert_eq!(
        fs::read_to_string(project.join("mine.txt")).unwrap(),
        "mine"
    );
}

#[test]
fn without_a_folder_and_a_name_it_says_how_to_use_it() {
    for arguments in [
        &[][..],
        &["../demo"],
        &["--name", "Demo"],
        &["../demo", "--name"],
        &["../demo", "--name", "Demo", "--id"],
        &["../demo", "../other", "--name", "Demo"],
        &["../demo", "--name", "Demo", "--other"],
    ] {
        let (succeeded, said) = new_project(arguments);
        assert!(!succeeded, "{arguments:?}");
        assert!(
            said.contains("--name \"<顯示名稱>\""),
            "{arguments:?} {said}"
        );
    }
}
