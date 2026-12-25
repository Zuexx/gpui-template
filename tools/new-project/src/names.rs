use anyhow::{Result, ensure};

#[derive(Debug)]
pub struct Names {
    slug: String,
    display: String,
    identifier: String,
}

impl Names {
    pub fn new(slug: &str, display: &str, identifier: Option<&str>) -> Result<Self> {
        ensure!(
            is_slug(slug),
            "資料夾名稱「{slug}」會拿來當套件名稱：要全部小寫、開頭是字母，只能用 a-z、0-9，中間用一個 - 隔開"
        );
        ensure!(
            is_plain_text(display),
            "顯示名稱「{display}」會直接寫進程式和 JSON：不能是空的，前後不能有空白，也不能有 \"、\\ 和換行"
        );
        let identifier = match identifier {
            Some(given) => given.to_owned(),
            None => format!("dev.zuexx.{}", slug.replace('-', "")),
        };
        ensure!(
            is_identifier(&identifier),
            "identifier「{identifier}」會拿來當資料夾名稱：要像 com.example.app，每一段只能用 a-z、A-Z、0-9 和 -"
        );
        Ok(Self {
            slug: slug.to_owned(),
            display: display.to_owned(),
            identifier,
        })
    }

    pub fn slug(&self) -> &str {
        &self.slug
    }

    pub fn display(&self) -> &str {
        &self.display
    }

    pub fn identifier(&self) -> &str {
        &self.identifier
    }

    pub fn rename(&self, text: &str) -> String {
        text.replace("dev.zuexx.gpuitemplate", &self.identifier)
            .replace("gpui_template", &self.slug.replace('-', "_"))
            .replace("GPUI Template", &self.display)
            .replace("gpui-template", &self.slug)
    }
}

fn is_slug(text: &str) -> bool {
    let is_word = |word: &str| {
        !word.is_empty()
            && word
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    };
    text.starts_with(|c: char| c.is_ascii_lowercase()) && text.split('-').all(is_word)
}

fn is_identifier(text: &str) -> bool {
    let is_segment = |segment: &str| {
        !segment.is_empty()
            && segment
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-')
    };
    text.contains('.') && text.split('.').all(is_segment)
}

fn is_plain_text(text: &str) -> bool {
    !text.is_empty()
        && text.trim() == text
        && !text.contains(|c: char| c == '"' || c == '\\' || c.is_control())
}
