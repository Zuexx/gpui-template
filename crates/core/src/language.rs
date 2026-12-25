use std::borrow::Cow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

impl Lang {
    pub fn from_locale(locale: Option<&str>) -> Self {
        let language = locale.and_then(|locale| locale.split(['-', '_']).next());
        match language {
            Some(language) if language.eq_ignore_ascii_case("zh") => Self::Zh,
            _ => Self::En,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    zh: Cow<'static, str>,
    en: Cow<'static, str>,
}

impl Text {
    pub const fn fixed(zh: &'static str, en: &'static str) -> Self {
        Self {
            zh: Cow::Borrowed(zh),
            en: Cow::Borrowed(en),
        }
    }

    pub const fn formatted(zh: String, en: String) -> Self {
        Self {
            zh: Cow::Owned(zh),
            en: Cow::Owned(en),
        }
    }

    pub fn to(self, lang: Lang) -> Cow<'static, str> {
        match lang {
            Lang::Zh => self.zh,
            Lang::En => self.en,
        }
    }
}

#[macro_export]
macro_rules! tr {
    ($zh:literal, $en:literal $(,)?) => {
        $crate::Text::fixed($zh, $en)
    };
}

#[macro_export]
macro_rules! trf {
    ($zh:literal, $en:literal, $($argument:expr),+ $(,)?) => {
        $crate::trf!(@once $zh, $en, [] $($argument),+)
    };
    (@once $zh:literal, $en:literal, [$($known:ident)*] $next:expr $(, $rest:expr)*) => {
        match &$next {
            argument => $crate::trf!(@once $zh, $en, [$($known)* argument] $($rest),*),
        }
    };
    (@once $zh:literal, $en:literal, [$($known:ident)+]) => {
        $crate::Text::formatted(
            ::std::format!($zh, $($known),+),
            ::std::format!($en, $($known),+),
        )
    };
}
