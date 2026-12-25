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
fn each_language_can_order_the_arguments_its_own_way() {
    let (done, total) = (2, 5);
    let text = trf!("共 {1} 個，完成 {0} 個", "{} of {} done", done, total);
    assert_eq!(text.clone().to(Lang::Zh), "共 5 個，完成 2 個");
    assert_eq!(text.to(Lang::En), "2 of 5 done");
}

#[test]
fn formatted_text_works_out_each_argument_once() {
    let mut calls = 0;
    let mut next = || {
        calls += 1;
        calls
    };
    let text = trf!("第 {} 次，共 {} 次", "Time {} of {}", next(), next());
    assert_eq!(text.clone().to(Lang::Zh), "第 1 次，共 2 次");
    assert_eq!(text.to(Lang::En), "Time 1 of 2");
    assert_eq!(calls, 2);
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
