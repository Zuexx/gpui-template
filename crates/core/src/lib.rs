mod greeting;
mod language;

pub use greeting::{GreetError, Greeter, Greeting};
pub use language::{Lang, Text};

#[cfg(test)]
mod greeting_tests;
#[cfg(test)]
mod language_tests;
