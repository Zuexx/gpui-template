use std::path::Path;

use crate::{IDENTIFIER, Places};

#[test]
fn everything_stays_inside_a_given_home() {
    let home = Path::new("some-home");
    let places = Places::under(home);
    assert_eq!(places.settings, home.join("settings.json"));
    assert_eq!(places.logs, home.join("logs"));
}

#[test]
fn the_system_places_belong_to_this_app() {
    let places = Places::system().unwrap();
    assert!(
        places
            .settings
            .ends_with(Path::new(IDENTIFIER).join("settings.json"))
    );
    let logs = if cfg!(target_os = "macos") {
        Path::new("Library/Logs").join(IDENTIFIER)
    } else {
        Path::new(IDENTIFIER).join("logs")
    };
    assert!(places.logs.ends_with(logs), "{:?}", places.logs);
}
