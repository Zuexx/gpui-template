use std::collections::BTreeSet;

use gpui_kit::TestAppContext;
use gpui_kit::base::test_support::texts;
use gpui_kit::component::locale;
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};

use crate::harness::{Home, SIDEBAR_ITEM, Screen};

#[path = "ui/harness.rs"]
#[expect(dead_code, reason = "the ui tests use the rest")]
mod harness;

const NAME: &str = "Ming";

fn every_link(screen: &mut Screen) -> Vec<String> {
    screen.look(|window, _| {
        let links = window.find_all(SIDEBAR_ITEM).into_iter();
        links
            .map(|link| link.author_id().unwrap().to_owned())
            .collect()
    })
}

fn every_text(screen: &mut Screen) -> BTreeSet<String> {
    screen.look(|window, _| {
        let mut all: BTreeSet<String> = texts(window)
            .iter()
            .map(|text| text.text().to_owned())
            .collect();
        for element in window.elements() {
            let said = [
                element.label(),
                element.value(),
                element.placeholder(),
                element.description(),
            ];
            all.extend(said.into_iter().flatten().map(str::to_owned));
        }
        all.remove("");
        all
    })
}

fn every_text_on_every_page(screen: &mut Screen) -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    for link in every_link(screen) {
        screen.go_to(&link);
        all.extend(every_text(screen));
    }
    all
}

fn every_text_in(language: &'static str, cx: &mut TestAppContext) -> BTreeSet<String> {
    let home = Home::new();
    home.block_saving();
    let mut screen = Screen::open(&home, cx);
    screen.go_to("nav-settings");
    screen.click(language);
    assert!(screen.shows("save-error"));

    screen.go_to("nav-greet");
    screen.click("greet");
    assert!(screen.shows("greet-error"));
    let mut all = every_text_on_every_page(&mut screen);

    screen.go_to("nav-greet");
    screen.click("name");
    screen.type_text(NAME);
    screen.click("greet");
    assert!(screen.shows("greeting"));
    all.extend(every_text_on_every_page(&mut screen));
    all
}

#[gpui_kit::test]
fn choosing_a_language_changes_every_text(cx: &mut TestAppContext) {
    Screen::open(&Home::new(), cx);
    assert_eq!(&*locale(), "zh-TW");

    let en = every_text_in("language-en", cx);
    assert_eq!(&*locale(), "en");
    let zh = every_text_in("language-zh", cx);
    assert_eq!(&*locale(), "zh-TW");

    let same: Vec<_> = zh.intersection(&en).map(String::as_str).collect();
    assert_eq!(same, ["English", NAME, "中文"]);
}
