use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

use anyhow::{Context as _, Result, bail, ensure};
use serde_json::Value;
use tempfile::TempDir;

use crate::command::{git, output};
use crate::files::{is_copied, renamed};
use crate::names::Names;
use crate::snapshot::Snapshot;

const CRATES_OF_RUST: [&str; 4] = ["alloc", "core", "proc-macro", "std"];
const WORKSPACE_MEMBER: &str = "    \"tools/new-project\",\n";
const FIRST_VERSION: &str = "0.1.0-beta.0";
const BLANK: &str = "tools/new-project/blank";
const BLANK_FILES: [&str; 2] = ["HANDOFF.md", "PLAN.md"];

pub fn create(
    template: &Path,
    project: &Path,
    display: &str,
    identifier: Option<&str>,
    git_options: &[&str],
) -> Result<()> {
    let project = &std::path::absolute(project)?;
    let slug = project.file_name().unwrap_or_default().to_string_lossy();
    let names = Names::new(&slug, display, identifier)?;
    ensure_empty(project)?;
    let snapshot = Snapshot::of_last_commit(template)?;
    ensure_name_is_free(&snapshot, names.slug())?;

    write(&snapshot, project, &names)
        .and_then(|()| finish(&snapshot, project, git_options))
        .with_context(|| format!("只做到一半。修好原因後，刪掉 {} 再重跑", project.display()))
}

fn ensure_empty(project: &Path) -> Result<()> {
    match fs::read_dir(project) {
        Ok(mut entries) => ensure!(
            entries.next().is_none(),
            "{} 已經存在而且不是空的，沒有動到任何檔案",
            project.display()
        ),
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => bail!("{} 不能當專案資料夾：{error}", project.display()),
    }
    Ok(())
}

fn ensure_name_is_free(snapshot: &Snapshot, slug: &str) -> Result<()> {
    let lock = String::from_utf8(snapshot.read("Cargo.lock")?)?;
    let used = |name: &str| {
        lock.lines()
            .any(|line| line == format!("name = \"{name}\""))
    };
    ensure!(
        !used(slug) && !used(&format!("{slug}-core")) && !CRATES_OF_RUST.contains(&slug),
        "已經有叫「{slug}」或「{slug}-core」的套件，專案用同一個名稱會編譯不過。換一個資料夾名稱"
    );
    ensure!(
        !executables(snapshot)?.iter().any(|name| name == slug),
        "範本裡已經有叫「{slug}」的執行檔，兩個會寫到同一個檔案。換一個資料夾名稱"
    );
    let folder = TempDir::new()?;
    output(
        cargo()
            .args(["init", "--quiet", "--vcs", "none", "--name", slug])
            .arg(folder.path()),
    )
    .with_context(|| format!("cargo 不接受「{slug}」當套件名稱。換一個資料夾名稱"))?;
    Ok(())
}

fn executables(snapshot: &Snapshot) -> Result<Vec<String>> {
    let metadata = output(
        cargo()
            .args([
                "metadata",
                "--no-deps",
                "--offline",
                "--format-version",
                "1",
            ])
            .current_dir(snapshot.folder()),
    )?;
    let metadata: Value = serde_json::from_slice(&metadata)?;
    Ok(list(&metadata["packages"])
        .flat_map(|package| list(&package["targets"]))
        .filter(|target| list(&target["kind"]).any(|kind| kind == "bin"))
        .filter_map(|target| target["name"].as_str().map(str::to_owned))
        .collect())
}

fn list(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

fn write(snapshot: &Snapshot, project: &Path, names: &Names) -> Result<()> {
    for file in snapshot.files().iter().filter(|file| is_copied(&file.path)) {
        let content = renamed(content_of(snapshot, &file.path)?, names);
        let target = project.join(&file.path);
        if let Some(folder) = target.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(&target, content).with_context(|| target.display().to_string())?;
        if file.executable {
            make_executable(&target)?;
        }
    }
    Ok(())
}

fn content_of(snapshot: &Snapshot, file: &str) -> Result<Vec<u8>> {
    if BLANK_FILES.contains(&file) {
        return snapshot.read(&format!("{BLANK}/{file}"));
    }
    let content = snapshot.read(file)?;
    if file == "Cargo.toml" {
        return Ok(workspace_of_a_new_project(&String::from_utf8(content)?)?.into_bytes());
    }
    Ok(content)
}

fn workspace_of_a_new_project(template: &str) -> Result<String> {
    let (before, after) = template
        .split_once(WORKSPACE_MEMBER)
        .context("範本的 Cargo.toml 裡找不到 tools/new-project 那一行")?;
    let workspace = format!("{before}{after}");
    let version = workspace
        .lines()
        .find(|line| line.starts_with("version = "))
        .context("範本的 Cargo.toml 裡找不到版號")?;
    Ok(workspace.replacen(version, &format!("version = \"{FIRST_VERSION}\""), 1))
}

fn finish(snapshot: &Snapshot, project: &Path, git_options: &[&str]) -> Result<()> {
    let cargo = |arguments: &[&str]| output(cargo().args(arguments).current_dir(project));
    cargo(&["update", "--workspace"])?;
    cargo(&["fmt", "--all"])?;

    let git = |arguments: &[&str]| output(git(project)?.args(git_options).args(arguments));
    git(&["init", "--quiet", "--initial-branch", "main"])?;
    git(&["add", "--all"])?;
    for file in snapshot.files() {
        if file.executable && is_copied(&file.path) {
            git(&["add", "--chmod=+x", &file.path])?;
        }
    }
    git(&["commit", "--quiet", "--message", "從 gpui-template 建立"])?;
    Ok(())
}

fn cargo() -> Command {
    Command::new(std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo")))
}

#[cfg(unix)]
fn make_executable(file: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    Ok(fs::set_permissions(
        file,
        fs::Permissions::from_mode(0o755),
    )?)
}

#[cfg(not(unix))]
fn make_executable(_file: &Path) -> Result<()> {
    Ok(())
}
