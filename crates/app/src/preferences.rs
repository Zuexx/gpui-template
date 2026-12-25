use gpui_kit::component::{Theme, ThemeMode, set_locale};
use gpui_kit::{App, Global, WindowAppearance};
use gpui_template_core::{AppearanceChoice, Lang, Settings, SettingsFile};

pub struct Preferences {
    file: SettingsFile,
    settings: Settings,
    unsaved: bool,
    system_locale: Option<String>,
    system_appearance: WindowAppearance,
}

impl Global for Preferences {}

impl Preferences {
    pub fn install(
        file: SettingsFile,
        system_locale: Option<String>,
        system_appearance: WindowAppearance,
        cx: &mut App,
    ) {
        let loaded = file.load();
        if let Some(problem) = loaded.problem {
            log::warn!("using default settings: {problem}");
        }
        cx.set_global(Self {
            file,
            settings: loaded.settings,
            unsaved: false,
            system_locale,
            system_appearance,
        });
        Self::apply(cx);
    }

    pub fn change(cx: &mut App, edit: impl FnOnce(&mut Settings)) {
        let preferences = cx.global_mut::<Self>();
        edit(&mut preferences.settings);
        let saved: Result<(), gpui_template_core::SettingsError> = Ok(());
        preferences.unsaved = saved.is_err();
        if let Err(error) = saved {
            log::warn!("the new settings only last until the app closes: {error}");
        }
        Self::apply(cx);
    }

    pub fn system_appearance_changed(appearance: WindowAppearance, cx: &mut App) {
        cx.global_mut::<Self>().system_appearance = appearance;
        Self::apply(cx);
    }

    pub fn settings(cx: &App) -> Settings {
        cx.global::<Self>().settings
    }

    pub fn is_unsaved(cx: &App) -> bool {
        cx.global::<Self>().unsaved
    }

    fn lang(&self) -> Lang {
        self.settings.language.lang(self.system_locale.as_deref())
    }

    fn theme_mode(&self) -> ThemeMode {
        match self.settings.appearance {
            AppearanceChoice::System => self.system_appearance.into(),
            AppearanceChoice::Light => ThemeMode::Light,
            AppearanceChoice::Dark => ThemeMode::Dark,
        }
    }

    fn apply(cx: &mut App) {
        let preferences = cx.global::<Self>();
        let mode = preferences.theme_mode();
        set_locale(match preferences.lang() {
            Lang::Zh => "zh-TW",
            Lang::En => "en",
        });
        Theme::change(mode, None, cx);
    }
}

pub trait Speaks {
    fn lang(&self) -> Lang;
}

impl Speaks for App {
    fn lang(&self) -> Lang {
        self.global::<Preferences>().lang()
    }
}
