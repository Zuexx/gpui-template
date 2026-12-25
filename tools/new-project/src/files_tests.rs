use crate::Names;
use crate::files::{is_copied, renamed};

#[test]
fn what_only_the_template_needs_stays_behind() {
    for file in [
        "TEMPLATE.md",
        "tools/new-project/Cargo.toml",
        "tools/new-project/src/main.rs",
        "design/gpui-template-demo.html",
        "docs/specs/2026-12-25-gpui-template-design.md",
        "docs/plans/2026-12-25-gpui-template.md",
    ] {
        assert!(!is_copied(file), "{file}");
    }
}

#[test]
fn everything_else_is_copied() {
    for file in [
        ".cargo/config.toml",
        ".githooks/pre-commit",
        ".github/workflows/test.yml",
        "Cargo.lock",
        "README.md",
        "crates/app/fonts/NotoSansTC-Bold.otf",
        "design/.gitkeep",
        "docs/plans/.gitkeep",
        "docs/specs/.gitkeep",
        "tools/another/Cargo.toml",
        "xtask/src/main.rs",
    ] {
        assert!(is_copied(file), "{file}");
    }
}

#[test]
fn only_text_is_renamed() {
    let names = Names::new("demo", "Demo", None).unwrap();
    assert_eq!(renamed(b"gpui-template".to_vec(), &names), b"demo");
    let font = b"\xff\xfegpui-template".to_vec();
    assert_eq!(renamed(font.clone(), &names), font);
}
