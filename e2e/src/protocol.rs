use std::path::Path;
use std::time::Duration;

use anyhow::{Result, anyhow};
use serde_json::Value;

use crate::find::{Element, Role};

const REPLY_START: &str = r#"{"ok":"#;

pub enum Command<'a> {
    Find(Role),
    Click { role: Role, label: &'a str },
    Type(&'a str),
    Key(&'static str),
    Wait(Duration),
    Screenshot(&'a Path),
    Quit,
}

impl Command<'_> {
    pub fn to_line(&self) -> String {
        match self {
            Self::Find(role) => format!("find role:{}", role.name()),
            Self::Click { role, label } => {
                format!("click role:{} label:{}", role.name(), quoted(label))
            }
            Self::Type(text) => format!("type {}", quoted(text)),
            Self::Key(key) => format!("key {key}"),
            Self::Wait(time) => format!("wait {}", time.as_millis()),
            Self::Screenshot(path) => {
                format!("screenshot {}", quoted(&path.display().to_string()))
            }
            Self::Quit => "quit".into(),
        }
    }
}

fn quoted(text: &str) -> String {
    let mut quoted = String::from('"');
    for character in text.chars() {
        match character {
            '"' | '\\' => quoted.extend(['\\', character]),
            '\n' => quoted.push_str(r"\n"),
            '\t' => quoted.push_str(r"\t"),
            _ => quoted.push(character),
        }
    }
    quoted.push('"');
    quoted
}

pub fn is_reply(line: &str) -> bool {
    line.starts_with(REPLY_START)
}

pub fn parse_reply(line: &str) -> Result<Value> {
    let reply: Value = serde_json::from_str(line)?;
    if reply["ok"] == true {
        return Ok(reply);
    }
    Err(anyhow!(
        "{}",
        reply["error"]
            .as_str()
            .unwrap_or("the driver gave no reason")
    ))
}

pub fn elements(role: Role, reply: &Value) -> Result<Vec<Element>> {
    let found = reply["elements"]
        .as_array()
        .ok_or_else(|| anyhow!("the driver listed no elements: {reply}"))?;
    let text = |value: &Value| value.as_str().map(str::to_owned);
    Ok(found
        .iter()
        .map(|element| Element {
            role,
            label: text(&element["label"]),
            value: text(&element["value"]),
            chosen: element["checked"] == true || element["selected"] == true,
            visible: element["visible"] == true,
            enabled: element["disabled"] != true,
        })
        .collect())
}
