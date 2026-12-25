mod greeting;
mod language;
mod places;
mod settings;

pub use greeting::{GreetError, Greeter, Greeting};
pub use language::{Lang, Text};
pub use places::{IDENTIFIER, Places};
pub use settings::{
    AppearanceChoice, LanguageChoice, Loaded, Settings, SettingsError, SettingsFile,
};

#[cfg(test)]
mod greeting_tests;
#[cfg(test)]
mod language_tests;
#[cfg(test)]
mod places_tests;
#[cfg(test)]
mod settings_tests;
