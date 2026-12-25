use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;

use crate::{AppearanceChoice, Lang, LanguageChoice, Settings, SettingsError, SettingsFile};

struct Home {
    folder: TempDir,
}

impl Home {
    fn new() -> Self {
        Self {
            folder: TempDir::new().unwrap(),
        }
    }

    fn path(&self) -> PathBuf {
        self.folder.path().join("settings.json")
    }

    fn file(&self) -> SettingsFile {
        SettingsFile::new(self.path())
    }
}

const CHOSEN: Settings = Settings {
    language: LanguageChoice::En,
    appearance: AppearanceChoice::Dark,
};

#[test]
fn reads_back_what_was_saved() {
    let home = Home::new();
    home.file().save(&CHOSEN).unwrap();
    let loaded = home.file().load();
    assert_eq!(loaded.settings, CHOSEN);
    assert!(loaded.problem.is_none());
}

#[test]
fn saving_again_replaces_the_old_choices_and_leaves_no_other_file() {
    let home = Home::new();
    home.file().save(&Settings::default()).unwrap();
    home.file().save(&CHOSEN).unwrap();
    assert_eq!(home.file().load().settings, CHOSEN);
    assert_eq!(fs::read_dir(home.folder.path()).unwrap().count(), 1);
}

#[test]
fn a_missing_file_means_defaults_without_a_problem() {
    let loaded = Home::new().file().load();
    assert_eq!(loaded.settings, Settings::default());
    assert!(loaded.problem.is_none());
}

#[test]
fn the_default_follows_the_system() {
    let settings = Settings::default();
    assert_eq!(settings.language, LanguageChoice::System);
    assert_eq!(settings.appearance, AppearanceChoice::System);
}

#[test]
fn a_missing_field_keeps_its_default() {
    let home = Home::new();
    fs::write(home.path(), r#"{"appearance":"dark"}"#).unwrap();
    let loaded = home.file().load();
    assert_eq!(loaded.settings.language, LanguageChoice::System);
    assert_eq!(loaded.settings.appearance, AppearanceChoice::Dark);
    assert!(loaded.problem.is_none());
}

#[test]
fn unusable_content_means_defaults_with_a_problem() {
    for content in ["", "{", "[1]", r#"{"language":"klingon"}"#] {
        let home = Home::new();
        fs::write(home.path(), content).unwrap();
        let loaded = home.file().load();
        assert_eq!(loaded.settings, Settings::default(), "{content:?}");
        assert!(
            matches!(loaded.problem, Some(SettingsError::Parse { .. })),
            "{content:?}"
        );
    }
}

#[test]
fn a_folder_in_the_way_means_defaults_with_a_problem() {
    let home = Home::new();
    fs::create_dir(home.path()).unwrap();
    let loaded = home.file().load();
    assert_eq!(loaded.settings, Settings::default());
    assert!(matches!(loaded.problem, Some(SettingsError::Read { .. })));
}

#[test]
fn saving_creates_the_missing_folders() {
    let home = Home::new();
    let file = SettingsFile::new(home.folder.path().join("a/b/settings.json"));
    file.save(&CHOSEN).unwrap();
    assert_eq!(file.load().settings, CHOSEN);
}

#[test]
fn a_failed_save_reports_it_and_leaves_no_other_file() {
    let home = Home::new();
    fs::create_dir(home.path()).unwrap();
    let error = home.file().save(&CHOSEN).unwrap_err();
    assert!(matches!(error, SettingsError::Write { .. }));
    assert!(error.to_string().contains("settings.json"), "{error}");
    assert_eq!(fs::read_dir(home.folder.path()).unwrap().count(), 1);
}

#[test]
fn a_save_that_cannot_finish_keeps_the_old_choices() {
    let home = Home::new();
    home.file().save(&CHOSEN).unwrap();
    fs::create_dir(home.folder.path().join("settings.json.tmp")).unwrap();
    let error = home.file().save(&Settings::default()).unwrap_err();
    assert!(matches!(error, SettingsError::Write { .. }));
    assert_eq!(home.file().load().settings, CHOSEN);
}

#[test]
fn a_language_choice_only_asks_the_system_when_told_to() {
    assert_eq!(LanguageChoice::System.lang(Some("zh-TW")), Lang::Zh);
    assert_eq!(LanguageChoice::System.lang(Some("en-US")), Lang::En);
    assert_eq!(LanguageChoice::Zh.lang(Some("en-US")), Lang::Zh);
    assert_eq!(LanguageChoice::En.lang(Some("zh-TW")), Lang::En);
}
