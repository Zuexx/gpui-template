use crate::Names;

const ONLY_FOR_THE_TEMPLATE: [&str; 5] = [
    "TEMPLATE.md",
    "design/gpui-template-demo.html",
    "docs/plans/",
    "docs/specs/",
    "tools/new-project/",
];

pub fn is_copied(file: &str) -> bool {
    file.ends_with("/.gitkeep")
        || !ONLY_FOR_THE_TEMPLATE.iter().any(|skipped| {
            file == *skipped || (skipped.ends_with('/') && file.starts_with(skipped))
        })
}

pub fn renamed(content: Vec<u8>, names: &Names) -> Vec<u8> {
    match String::from_utf8(content) {
        Ok(text) => names.rename(&text).into_bytes(),
        Err(not_text) => not_text.into_bytes(),
    }
}
