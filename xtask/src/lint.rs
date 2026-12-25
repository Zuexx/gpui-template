mod comments;
mod palette;
mod silenced;
mod source;
mod text;

use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::{Command, ExitCode};

use anyhow::{Context as _, Result, ensure};

use crate::cargo::ROOT;
use source::Source;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    Comment,
    ExternalWithoutUrl,
    UntranslatedText,
    SilencedLint,
    PaletteColor,
}

impl Rule {
    fn message(self) -> &'static str {
        match self {
            Self::Comment => {
                "這裡不寫註解。說明「做什麼」→ 改函式或變數名稱；說明「為什麼必須這樣」或行為規則 → 寫成測試，讓測試名稱講出那條規則；架構決策 → docs/。unsafe 區塊用 // SAFETY: 說明為什麼安全；第三方 bug 繞道才寫 // EXTERNAL(<issue 網址>): …。"
            }
            Self::ExternalWithoutUrl => {
                "EXTERNAL 註解要寫成 // EXTERNAL(<issue 網址>): 說明，附上第三方 bug 的連結。沒有連結就不是第三方繞道：改名稱或寫成測試。"
            }
            Self::UntranslatedText => {
                "只有中文，切換成英文時不會變。寫成 tr!(\"中文\", \"English\") 或 trf!(…)，畫面再 .to(cx.lang())。log 用英文寫。測試用的字串搬到 foo_tests.rs，再用 #[cfg(test)] mod foo_tests; 引入。"
            }
            Self::SilencedLint => {
                "不能在程式裡關掉規則。照那條規則的錯誤訊息改程式；用不到的程式就刪掉。規則本身錯了，才改 Cargo.toml 的 [workspace.lints] 或 clippy.toml，讓整個 repo 一起改。"
            }
            Self::PaletteColor => {
                "寫死的顏色在切換主題時不會變。改用 cx.theme() 的顏色，要新的顏色就加在 crates/app/src/theme.json。"
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Violation {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub rule: Rule,
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            file,
            line,
            column,
            rule,
        } = self;
        write!(f, "{file}:{line}:{column} {}", rule.message())
    }
}

pub fn run() -> Result<ExitCode> {
    Ok(if passes()? {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

pub fn passes() -> Result<bool> {
    let violations = violations_in(Path::new(ROOT))?;
    for violation in &violations {
        eprintln!("{violation}");
    }
    Ok(violations.is_empty())
}

pub fn violations_in(root: &Path) -> Result<Vec<Violation>> {
    let mut violations = Vec::new();
    for file in rust_files(root)? {
        match fs::read_to_string(root.join(&file)) {
            Ok(text) => violations.extend(violations_of(&file, &text)),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error).context(file),
        }
    }
    Ok(violations)
}

pub fn violations_of(file: &str, text: &str) -> Vec<Violation> {
    let source = Source::new(text);
    let mut found = comments::check(&source);
    found.extend(silenced::check(&source));
    found.extend(palette::check(&source));

    if text::is_shown_to_the_user(file) {
        found.extend(text::check(&source));
    }
    found.sort_by_key(|(offset, _)| *offset);
    found
        .into_iter()
        .map(|(offset, rule)| {
            let (line, column) = source.position(offset);
            Violation {
                file: file.to_owned(),
                line,
                column,
                rule,
            }
        })
        .collect()
}

fn rust_files(root: &Path) -> Result<Vec<String>> {
    let output = Command::new("git")
        .args(["ls-files", "-z", "--cached", "--others"])
        .args(["--exclude-standard", "--deduplicate", "--", "*.rs"])
        .current_dir(root)
        .output()
        .context("cannot run git")?;
    ensure!(
        output.status.success(),
        "git cannot list the files: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let files = String::from_utf8(output.stdout)?;
    Ok(files.split_terminator('\0').map(str::to_owned).collect())
}
