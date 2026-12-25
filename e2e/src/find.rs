use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Button,
    Input,
    Label,
    Nav,
}

impl Role {
    pub const ALL: [Self; 4] = [Self::Button, Self::Input, Self::Label, Self::Nav];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Input => "textinput",
            Self::Label => "label",
            Self::Nav => "treeitem",
        }
    }

    fn finder(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Input => "input",
            Self::Label => "label",
            Self::Nav => "nav",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Element {
    pub role: Role,
    pub label: Option<String>,
    pub value: Option<String>,
    pub chosen: bool,
    pub visible: bool,
    pub enabled: bool,
}

impl fmt::Display for Element {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let texts = [&self.label, &self.value].into_iter().flatten();
        let texts: Vec<_> = texts.filter(|text| !text.is_empty()).collect();
        write!(f, "{}({texts:?})", self.role.finder())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Find {
    role: Option<Role>,
    text: String,
    chosen: bool,
}

pub fn button(text: &str) -> Find {
    Find::with_role(Role::Button, text)
}

pub fn choice(text: &str) -> Find {
    Find::with_role(Role::Button, text)
}

pub fn input(text: &str) -> Find {
    Find::with_role(Role::Input, text)
}

pub fn label(text: &str) -> Find {
    Find::with_role(Role::Label, text)
}

pub fn nav(text: &str) -> Find {
    Find::with_role(Role::Nav, text)
}

impl Find {
    fn with_role(role: Role, text: &str) -> Self {
        Self {
            role: Some(role),
            ..text.into()
        }
    }

    pub fn chosen(self) -> Self {
        Self {
            chosen: true,
            ..self
        }
    }

    pub(crate) fn roles(&self) -> Vec<Role> {
        self.role.map_or(Role::ALL.to_vec(), |role| vec![role])
    }

    pub(crate) fn matches(&self, element: &Element) -> bool {
        self.role.is_none_or(|role| role == element.role)
            && [&element.label, &element.value]
                .into_iter()
                .any(|text| text.as_deref() == Some(&self.text))
    }

    pub(crate) fn accepts(&self, element: &Element) -> bool {
        element.chosen || !self.chosen
    }
}

impl From<&str> for Find {
    fn from(text: &str) -> Self {
        Self {
            role: None,
            text: text.into(),
            chosen: false,
        }
    }
}

impl fmt::Display for Find {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.role {
            Some(role) => write!(f, "{}({:?})", role.finder(), self.text)?,
            None => write!(f, "{:?}", self.text)?,
        }
        if self.chosen {
            f.write_str(".chosen()")?;
        }
        Ok(())
    }
}
