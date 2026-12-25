use crate::{Text, tr, trf};

#[derive(Debug, Default)]
pub struct Greeter {
    times: u32,
}

impl Greeter {
    pub fn greet(&mut self, name: &str) -> Result<Greeting, GreetError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(GreetError::EmptyName);
        }
        self.times += 1;
        Ok(Greeting {
            name: name.to_owned(),
            times: self.times,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Greeting {
    name: String,
    times: u32,
}

impl Greeting {
    pub fn message(&self) -> Text {
        trf!("你好，{}！", "Hello, {}!", self.name)
    }

    pub fn count(&self) -> Text {
        match self.times {
            1 => tr!("打過 1 次招呼", "Greeted 1 time"),
            times => trf!("打過 {} 次招呼", "Greeted {} times", times),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GreetError {
    EmptyName,
}

impl GreetError {
    pub fn message(self) -> Text {
        match self {
            Self::EmptyName => tr!("請先輸入名字", "Enter a name first"),
        }
    }
}
