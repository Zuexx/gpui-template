use std::ffi::OsStr;
use std::path::Path;

#[test]
fn git_forgets_which_repository_it_was_started_in_but_not_the_settings_of_the_user() {
    let git = crate::git(Path::new(".")).unwrap();
    let forgotten: Vec<_> = git
        .get_envs()
        .filter(|(_, value)| value.is_none())
        .map(|(name, _)| name)
        .collect();
    for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX"] {
        assert!(forgotten.contains(&OsStr::new(name)), "{name}");
    }
    for name in ["GIT_CONFIG_COUNT", "GIT_CONFIG_PARAMETERS"] {
        assert!(!forgotten.contains(&OsStr::new(name)), "{name}");
    }
}
