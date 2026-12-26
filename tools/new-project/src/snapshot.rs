use std::fs;
use std::path::Path;

use anyhow::{Context as _, Result};
use tempfile::TempDir;

use crate::command::{git, output};

pub struct File {
    pub path: String,
    pub executable: bool,
}

pub struct Snapshot {
    folder: TempDir,
    files: Vec<File>,
}

impl Snapshot {
    pub fn of_last_commit(template: &Path) -> Result<Self> {
        let index_folder = TempDir::new()?;
        let index = index_folder.path().join("index");
        let git = |arguments: &[&str]| git_with_index(template, &index, arguments);

        git(&["read-tree", "HEAD"])?;
        let files = String::from_utf8(git(&["ls-files", "--stage", "-z"])?)?
            .split_terminator('\0')
            .map(file)
            .collect::<Result<_>>()?;

        let folder = TempDir::new()?;
        let target = folder
            .path()
            .to_str()
            .context("暫存資料夾的路徑不是 UTF-8")?;
        git(&["checkout-index", "--all", &format!("--prefix={target}/")])?;
        Ok(Self { folder, files })
    }

    pub fn folder(&self) -> &Path {
        self.folder.path()
    }

    pub fn files(&self) -> &[File] {
        &self.files
    }

    pub fn read(&self, file: &str) -> Result<Vec<u8>> {
        fs::read(self.folder.path().join(file)).with_context(|| format!("快照裡讀不到 {file}"))
    }
}

fn file(entry: &str) -> Result<File> {
    let (about, path) = entry
        .split_once('\t')
        .with_context(|| format!("看不懂 git ls-files 的「{entry}」"))?;
    Ok(File {
        path: path.to_owned(),
        executable: about.starts_with("100755"),
    })
}

fn git_with_index(repo: &Path, index: &Path, arguments: &[&str]) -> Result<Vec<u8>> {
    output(
        git(repo)?
            .args(["-c", "core.autocrlf=false"])
            .args(arguments)
            .env("GIT_INDEX_FILE", index),
    )
}
