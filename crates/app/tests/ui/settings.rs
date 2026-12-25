use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{TestAppContext, WindowAppearance};
use gpui_template::Preferences;
use gpui_template_core::{AppearanceChoice, LanguageChoice};

use crate::harness::{Home, Screen};

fn is_dark(screen: &mut Screen) -> bool {
    screen.look(|_, cx| cx.theme().is_dark())
}

fn system_turns(screen: &mut Screen, appearance: WindowAppearance) {
    screen.act(|_, cx| Preferences::system_appearance_changed(appearance, cx));
}

#[gpui_kit::test]
fn the_sidebar_switches_pages(cx: &mut TestAppContext) {
    let home = Home::new();
    let mut screen = Screen::open(&home, cx);
    assert!(screen.is_current_page("nav-greet"));
    assert!(!screen.is_current_page("nav-settings"));

    screen.go_to("nav-settings");
    assert!(!screen.is_current_page("nav-greet"));
    assert!(screen.is_current_page("nav-settings"));
    assert!(!screen.shows("greet"));

    screen.go_to("nav-greet");
    assert!(screen.is_current_page("nav-greet"));
    assert!(screen.shows("greet"));
}

#[gpui_kit::test]
fn english_reaches_every_text_on_screen(cx: &mut TestAppContext) {
    let home = Home::new();
    let mut screen = Screen::open(&home, cx);
    assert_eq!(screen.placeholder("name").as_deref(), Some("輸入名字"));

    screen.go_to("nav-settings");
    screen.click("language-en");
    assert_eq!(screen.link_label("nav-greet").as_deref(), Some("Greet"));
    assert_eq!(
        screen.link_label("nav-settings").as_deref(),
        Some("Settings")
    );
    assert_eq!(screen.label("appearance-dark").as_deref(), Some("Dark"));
    assert!(screen.is_chosen("language-en"));
    assert!(!screen.is_chosen("language-system"));

    screen.go_to("nav-greet");
    assert_eq!(screen.label("greet").as_deref(), Some("Greet"));
    assert_eq!(screen.placeholder("name").as_deref(), Some("Enter a name"));
}

#[gpui_kit::test]
fn a_greeting_already_on_screen_changes_language(cx: &mut TestAppContext) {
    let home = Home::new();
    let mut screen = Screen::open(&home, cx);
    screen.click("name");
    screen.type_text("小明");
    screen.click("greet");
    screen.go_to("nav-settings");
    screen.click("language-en");
    screen.go_to("nav-greet");
    assert_eq!(screen.text("greeting").as_deref(), Some("Hello, 小明!"));
    assert_eq!(
        screen.text("greeting-count").as_deref(),
        Some("Greeted 1 time")
    );
}

#[gpui_kit::test]
fn choices_apply_at_once_and_are_saved(cx: &mut TestAppContext) {
    let home = Home::new();
    let mut screen = Screen::open(&home, cx);
    screen.go_to("nav-settings");
    assert!(!is_dark(&mut screen));

    screen.click("appearance-dark");
    assert!(is_dark(&mut screen));
    assert!(screen.is_chosen("appearance-dark"));
    assert_eq!(home.saved().appearance, AppearanceChoice::Dark);

    screen.click("language-en");
    assert_eq!(home.saved().language, LanguageChoice::En);
    assert_eq!(home.saved().appearance, AppearanceChoice::Dark);

    screen.click("appearance-light");
    assert!(!is_dark(&mut screen));
    assert_eq!(home.saved().appearance, AppearanceChoice::Light);
}

#[gpui_kit::test]
fn choices_are_still_there_after_a_restart(
    before: &mut TestAppContext,
    after: &mut TestAppContext,
) {
    let home = Home::new();
    let mut screen = Screen::open(&home, before);
    screen.go_to("nav-settings");
    screen.click("appearance-dark");
    screen.click("language-en");

    let mut screen = Screen::open(&home, after);
    assert!(is_dark(&mut screen));
    assert_eq!(screen.label("greet").as_deref(), Some("Greet"));
    screen.go_to("nav-settings");
    assert!(screen.is_chosen("appearance-dark"));
    assert!(screen.is_chosen("language-en"));
}

#[gpui_kit::test]
fn the_system_appearance_only_matters_when_following_it(cx: &mut TestAppContext) {
    let home = Home::new();
    let mut screen = Screen::open(&home, cx);
    system_turns(&mut screen, WindowAppearance::Dark);
    assert!(is_dark(&mut screen));

    screen.go_to("nav-settings");
    screen.click("appearance-light");
    system_turns(&mut screen, WindowAppearance::Light);
    system_turns(&mut screen, WindowAppearance::Dark);
    assert!(!is_dark(&mut screen));

    screen.click("appearance-system");
    assert!(is_dark(&mut screen));
}

#[gpui_kit::test]
fn a_failed_save_is_shown_and_the_choice_still_applies(cx: &mut TestAppContext) {
    let home = Home::new();
    home.block_saving();
    let mut screen = Screen::open(&home, cx);
    screen.go_to("nav-settings");
    assert_eq!(screen.text("save-error"), None);

    screen.click("appearance-dark");
    assert!(is_dark(&mut screen));
    assert_eq!(
        screen.text("save-error").as_deref(),
        Some("設定沒有存成功，下次打開會變回原本的選擇")
    );

    home.unblock_saving();
    screen.click("appearance-light");
    assert_eq!(screen.text("save-error"), None);
    assert_eq!(home.saved().appearance, AppearanceChoice::Light);
}
