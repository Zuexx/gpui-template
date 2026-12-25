use crate::{GreetError, Greeter, Lang};

#[test]
fn greets_by_trimmed_name() {
    let greeting = Greeter::default().greet("  小明\t").unwrap();
    assert_eq!(greeting.message().to(Lang::Zh), "你好，小明！");
    assert_eq!(greeting.message().to(Lang::En), "Hello, 小明!");
}

#[test]
fn counts_every_greeting() {
    let mut greeter = Greeter::default();
    let first = greeter.greet("小明").unwrap();
    assert_eq!(first.count().to(Lang::Zh), "打過 1 次招呼");
    assert_eq!(first.count().to(Lang::En), "Greeted 1 time");
    let second = greeter.greet("小華").unwrap();
    assert_eq!(second.count().to(Lang::Zh), "打過 2 次招呼");
    assert_eq!(second.count().to(Lang::En), "Greeted 2 times");
}

#[test]
fn an_empty_name_is_an_error_and_does_not_count() {
    let mut greeter = Greeter::default();
    for name in ["", "   ", "\u{3000}"] {
        assert_eq!(greeter.greet(name), Err(GreetError::EmptyName), "{name:?}");
    }
    let greeting = greeter.greet("小明").unwrap();
    assert_eq!(greeting.count().to(Lang::Zh), "打過 1 次招呼");
}

#[test]
fn the_error_speaks_both_languages() {
    let error = GreetError::EmptyName;
    assert_eq!(error.message().to(Lang::Zh), "請先輸入名字");
    assert_eq!(error.message().to(Lang::En), "Enter a name first");
}
