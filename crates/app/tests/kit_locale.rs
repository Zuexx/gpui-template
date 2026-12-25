use gpui_kit::base::Root;
use gpui_kit::component::locale;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, TestAppContext, WindowAppearance, px, size};
use gpui_template::Shell;
use gpui_template_core::{Places, SettingsFile};
use tempfile::TempDir;

#[gpui_kit::test]
fn the_kit_speaks_the_chosen_language_too(cx: &mut TestAppContext) {
    let home = TempDir::new().unwrap();
    let settings = SettingsFile::new(Places::under(home.path()).settings);
    let light = WindowAppearance::Light;
    cx.update(|cx| gpui_template::start(settings, Some("zh-TW".into()), light, cx));
    assert_eq!(&*locale(), "zh-TW");

    let window = cx.open_window(size(px(960.), px(600.)), |window, cx| {
        let shell = cx.new(|cx| Shell::new(window, cx));
        Root::new(shell, window, cx)
    });
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        let settings_link = window.find_all("sidebar-item").pop().unwrap();
        assert_eq!(settings_link.author_id(), Some("nav-settings"));
        let row = settings_link.path().iter().rev().nth(1).cloned().unwrap();
        window.within(row).click("sidebar-item", cx);

        window.click("language-en", cx);
        assert_eq!(&*locale(), "en");
        window.click("language-zh", cx);
        assert_eq!(&*locale(), "zh-TW");
    })
    .unwrap();
}
