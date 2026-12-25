use crate::{Lang, tr, trf};

#[test]
fn fixed_text_speaks_both_languages() {
    let text = tr!("設定", "Settings");
    assert_eq!(text.clone().to(Lang::Zh), "設定");
    assert_eq!(text.to(Lang::En), "Settings");
}

#[test]
fn formatted_text_puts_the_arguments_in_both_languages() {
    let name = String::from("小明");
    let text = trf!("你好，{}！", "Hello, {}!", name);
    assert_eq!(text.clone().to(Lang::Zh), "你好，小明！");
    assert_eq!(text.to(Lang::En), "Hello, 小明!");
}

#[test]
fn chinese_system_locales_mean_chinese() {
    for locale in ["zh-TW", "zh_CN", "zh-Hant-TW", "zh", "ZH-tw"] {
        assert_eq!(Lang::from_locale(Some(locale)), Lang::Zh, "{locale}");
    }
}

#[test]
fn every_other_system_locale_means_english() {
    for locale in [Some("en-US"), Some("ja-JP"), Some("zha-CN"), Some(""), None] {
        assert_eq!(Lang::from_locale(locale), Lang::En, "{locale:?}");
    }
}
