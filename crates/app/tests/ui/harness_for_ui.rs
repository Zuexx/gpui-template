use std::fs;

use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Pixels, Size, TestAppContext, WindowAppearance};
use gpui_template_core::Settings;

use crate::harness::{Home, Screen, System, sidebar_link};

impl Home {
    pub fn saved(&self) -> Settings {
        assert!(self.settings_path().is_file(), "nothing was saved");
        self.file().load().settings
    }

    pub fn unblock_saving(&self) {
        fs::remove_dir(self.settings_path()).unwrap();
    }
}

impl System {
    pub const ENGLISH_DARK: Self = Self {
        locale: "en-US",
        appearance: WindowAppearance::Dark,
    };
}

impl<'a> Screen<'a> {
    pub fn open_at(size: Size<Pixels>, home: &Home, cx: &'a mut TestAppContext) -> Self {
        System::CHINESE_LIGHT.start(home, cx);
        Self::open_window(size, cx)
    }

    pub fn press(&mut self, key: &str) {
        self.act(|window, cx| window.press(key, cx));
    }

    pub fn text(&mut self, id: &'static str) -> Option<String> {
        self.look(|window, _| {
            let element = window.try_find(id)?;
            element.value().map(str::to_owned)
        })
    }

    pub fn label(&mut self, id: &'static str) -> Option<String> {
        self.look(|window, _| window.find(id).label().map(str::to_owned))
    }

    pub fn assert_fits(&mut self, id: &'static str) {
        self.look(|window, _| {
            let element = window.find(id);
            let bounds = element.bounds();
            let window = window.viewport_size();
            assert!(element.visible(), "{id} is not visible");
            assert!(
                bounds.right() <= window.width && bounds.bottom() <= window.height,
                "{id} at {bounds:?} leaves the window, which is {window:?}"
            );
        });
    }

    pub fn is_chosen(&mut self, id: &'static str) -> bool {
        self.look(|window, _| window.find(id).checked() == Some(true))
    }

    pub fn is_current_page(&mut self, link: &str) -> bool {
        self.look(|window, _| sidebar_link(window, link).selected() == Some(true))
    }
}
