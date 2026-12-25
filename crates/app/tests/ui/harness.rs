use std::fs;
use std::path::PathBuf;

use gpui_kit::base::Root;
use gpui_kit::test::{ElementSnapshot, TestWindowExt as _};
use gpui_kit::{
    App, AppContext as _, TestAppContext, Window, WindowAppearance, WindowHandle, px, size,
};
use gpui_template::Shell;
use gpui_template_core::{Places, Settings, SettingsFile};
use tempfile::TempDir;

pub struct Home {
    folder: TempDir,
}

impl Home {
    pub fn new() -> Self {
        Self {
            folder: TempDir::new().unwrap(),
        }
    }

    pub fn settings_path(&self) -> PathBuf {
        Places::under(self.folder.path()).settings
    }

    pub fn saved(&self) -> Settings {
        assert!(self.settings_path().is_file(), "nothing was saved");
        self.file().load().settings
    }

    pub fn block_saving(&self) {
        fs::create_dir(self.settings_path()).unwrap();
    }

    pub fn unblock_saving(&self) {
        fs::remove_dir(self.settings_path()).unwrap();
    }

    pub fn file(&self) -> SettingsFile {
        SettingsFile::new(self.settings_path())
    }
}

pub struct System {
    pub locale: &'static str,
    pub appearance: WindowAppearance,
}

impl System {
    pub const CHINESE_LIGHT: Self = Self {
        locale: "zh-TW",
        appearance: WindowAppearance::Light,
    };
    pub const ENGLISH_DARK: Self = Self {
        locale: "en-US",
        appearance: WindowAppearance::Dark,
    };

    pub fn start(self, home: &Home, cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_template::start(home.file(), Some(self.locale.into()), self.appearance, cx);
        });
    }
}

pub struct Screen<'a> {
    window: WindowHandle<Root>,
    cx: &'a mut TestAppContext,
}

impl<'a> Screen<'a> {
    pub fn open(home: &Home, cx: &'a mut TestAppContext) -> Self {
        Self::open_on(System::CHINESE_LIGHT, home, cx)
    }

    pub fn open_on(system: System, home: &Home, cx: &'a mut TestAppContext) -> Self {
        system.start(home, cx);
        let window = cx.open_window(size(px(960.), px(600.)), |window, cx| {
            let shell = cx.new(|cx| Shell::new(window, cx));
            Root::new(shell, window, cx)
        });
        let mut screen = Self { window, cx };
        screen.look(|_, _| ());
        screen
    }

    pub fn act<R>(&mut self, act: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        let result = self
            .cx
            .update_window(self.window.into(), |_, window, cx| act(window, cx))
            .unwrap();
        self.cx.run_until_parked();
        result
    }

    pub fn look<R>(&mut self, look: impl FnOnce(&Window, &App) -> R) -> R {
        self.act(|window, cx| {
            window.render_frame(cx);
            look(window, cx)
        })
    }

    pub fn click(&mut self, id: &'static str) {
        self.act(|window, cx| window.click(id, cx));
    }

    pub fn type_text(&mut self, text: &str) {
        self.act(|window, cx| window.input(text, cx));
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

    pub fn placeholder(&mut self, id: &'static str) -> Option<String> {
        self.look(|window, _| window.find(id).placeholder().map(str::to_owned))
    }

    pub fn shows(&mut self, id: &'static str) -> bool {
        self.look(|window, _| window.try_find(id).is_some())
    }

    pub fn is_chosen(&mut self, id: &'static str) -> bool {
        self.look(|window, _| window.find(id).checked() == Some(true))
    }

    pub fn go_to(&mut self, link: &str) {
        self.act(|window, cx| {
            let row = sidebar_link(window, link)
                .path()
                .iter()
                .rev()
                .nth(1)
                .cloned();
            window.within(row.unwrap()).click(SIDEBAR_ITEM, cx);
        });
    }

    pub fn link_label(&mut self, link: &str) -> Option<String> {
        self.look(|window, _| sidebar_link(window, link).label().map(str::to_owned))
    }

    pub fn is_current_page(&mut self, link: &str) -> bool {
        self.look(|window, _| sidebar_link(window, link).selected() == Some(true))
    }
}

const SIDEBAR_ITEM: &str = "sidebar-item";

fn sidebar_link(window: &Window, link: &str) -> ElementSnapshot {
    window
        .find_all(SIDEBAR_ITEM)
        .into_iter()
        .find(|item| item.author_id() == Some(link))
        .unwrap_or_else(|| panic!("no sidebar link {link}"))
}
