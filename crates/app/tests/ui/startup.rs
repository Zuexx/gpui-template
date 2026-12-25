use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{TestAppContext, WindowAppearance};
use gpui_template::Speaks as _;
use gpui_template_core::Lang;

use crate::harness::{Home, Screen, System};

const OUR_FONT: &str = "Noto Sans TC";

#[gpui_kit::test]
fn the_first_run_follows_the_system(chinese: &mut TestAppContext, english: &mut TestAppContext) {
    System::CHINESE_LIGHT.start(&Home::new(), chinese);
    chinese.update(|cx| {
        assert_eq!(cx.lang(), Lang::Zh);
        assert!(!cx.theme().is_dark());
    });

    System::ENGLISH_DARK.start(&Home::new(), english);
    english.update(|cx| {
        assert_eq!(cx.lang(), Lang::En);
        assert!(cx.theme().is_dark());
    });
}

#[gpui_kit::test]
fn the_app_follows_the_appearance_its_window_reports(cx: &mut TestAppContext) {
    let mut screen = Screen::open_on(System::ENGLISH_DARK, &Home::new(), cx);
    screen.look(|window, cx| {
        assert_eq!(window.appearance(), WindowAppearance::Light);
        assert!(!cx.theme().is_dark());
    });
}

#[gpui_kit::test]
fn the_app_starts_in_our_colors_and_font(ours: &mut TestAppContext, kit: &mut TestAppContext) {
    kit.update(gpui_kit::init);
    let kit_primary = kit.update(|cx| cx.theme().primary);

    System::CHINESE_LIGHT.start(&Home::new(), ours);
    ours.update(|cx| {
        assert_ne!(cx.theme().primary, kit_primary);
        assert_eq!(cx.theme().font_family, OUR_FONT);
    });
}

#[cfg(windows)]
#[test]
fn the_font_comes_with_the_app() {
    let fonts = gpui_kit::platform::current_platform(false).text_system();
    let installed = |name: &str| fonts.all_font_names().iter().filter(|n| *n == name).count();
    let before = installed(OUR_FONT);

    let mut cx = TestAppContext::build_with_text_system(
        gpui_kit::TestDispatcher::new(0),
        None,
        fonts.clone(),
    );
    System::CHINESE_LIGHT.start(&Home::new(), &mut cx);
    assert_eq!(installed(OUR_FONT), before + 1);
}
