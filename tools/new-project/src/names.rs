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
            "顯示名稱「{display}」會直接寫進程式和 JSON：不能是空的，前後不能有空白，也不能有 \"、\\、換行和看不見的字元"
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
        let with_underscores = self.slug.replace('-', "_");
        let names = [
            ("dev.zuexx.gpuitemplate", &self.identifier),
            ("gpui_template", &with_underscores),
            ("GPUI Template", &self.display),
            ("gpui-template", &self.slug),
        ];
        let mut renamed = String::new();
        let mut rest = text;
        while let Some((start, old, new)) = names
            .iter()
            .filter_map(|(old, new)| Some((rest.find(old)?, old, new)))
            .min_by_key(|(start, ..)| *start)
        {
            renamed.push_str(&rest[..start]);
            renamed.push_str(new);
            rest = &rest[start + old.len()..];
        }
        renamed + rest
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
        && !text.contains(|c: char| c == '"' || c == '\\' || c.is_control() || is_invisible(c))
}

fn is_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{ad}'
            | '\u{61c}'
            | '\u{200b}'
            | '\u{200e}'
            | '\u{200f}'
            | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{feff}'
    )
}
