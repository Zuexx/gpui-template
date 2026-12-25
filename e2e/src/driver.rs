use std::io::{BufRead as _, BufReader, Read, Write};
use std::path::Path;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, bail};
use serde_json::Value;

use crate::find::{Element, Find, Role};
use crate::protocol::{Command, elements, is_reply, parse_reply};

const BETWEEN_LOOKS: Duration = Duration::from_millis(50);

#[derive(Clone, Copy)]
pub struct Patience {
    pub start: Duration,
    pub answer: Duration,
    pub wait: Duration,
    pub quit: Duration,
}

pub struct Driver {
    to_app: Box<dyn Write>,
    from_app: Receiver<String>,
    patience: Patience,
    answered: bool,
    awaited_replies: usize,
}

impl Driver {
    pub fn new(
        to_app: impl Write + 'static,
        from_app: impl Read + Send + 'static,
        patience: Patience,
    ) -> Self {
        let (lines, replies) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(from_app).lines().map_while(Result::ok) {
                if is_reply(&line) && lines.send(line).is_err() {
                    return;
                }
            }
        });
        Self {
            to_app: Box::new(to_app),
            from_app: replies,
            patience,
            answered: false,
            awaited_replies: 0,
        }
    }

    pub fn click(&mut self, what: &Find) -> Result<()> {
        let element = self.wait_until(what, |element| element.visible && element.enabled)?;
        let Some(label) = &element.label else {
            bail!("{element} cannot be clicked: it has no accessible label");
        };
        let role = element.role;
        self.ask(&Command::Click { role, label })?;
        Ok(())
    }

    pub fn type_text(&mut self, text: &str) -> Result<()> {
        self.ask(&Command::Type(text))?;
        Ok(())
    }

    pub fn press(&mut self, key: &'static str) -> Result<()> {
        self.ask(&Command::Key(key))?;
        Ok(())
    }

    pub fn wait_for(&mut self, what: &Find) -> Result<Element> {
        self.wait_until(what, |element| element.visible)
    }

    pub fn screenshot(&mut self, path: &Path) -> Result<()> {
        self.ask(&Command::Screenshot(path))?;
        Ok(())
    }

    pub fn quit(&mut self) -> Result<()> {
        self.ask(&Command::Quit)?;
        let deadline = Instant::now() + self.patience.quit;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.from_app.recv_timeout(left) {
                Ok(_) => {}
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
                Err(RecvTimeoutError::Timeout) => {
                    bail!("the app is still open {:?} after quit", self.patience.quit)
                }
            }
        }
    }

    fn wait_until(&mut self, what: &Find, ready: impl Fn(&Element) -> bool) -> Result<Element> {
        let deadline = Instant::now() + self.patience.wait;
        loop {
            let seen = self.look(&what.roles())?;
            let mut found: Vec<_> = seen.into_iter().filter(|e| what.matches(e)).collect();
            if found.len() > 1 {
                bail!("{what} matches {}; name one of them", listed(&found));
            }
            let found = found.pop();
            if let Some(element) = &found
                && what.accepts(element)
                && ready(element)
            {
                return Ok(element.clone());
            }
            if Instant::now() >= deadline {
                let waited = self.patience.wait;
                match found {
                    Some(element) => {
                        bail!("{what} is there after {waited:?}, but not as expected: {element:?}")
                    }
                    None => {
                        let seen = self.look(&Role::ALL)?;
                        bail!(
                            "{what} did not appear within {waited:?}; on screen: {}",
                            listed(&seen)
                        )
                    }
                }
            }
            self.ask(&Command::Wait(BETWEEN_LOOKS))?;
        }
    }

    fn look(&mut self, roles: &[Role]) -> Result<Vec<Element>> {
        let mut seen = Vec::new();
        for role in roles {
            seen.extend(elements(*role, &self.ask(&Command::Find(*role))?)?);
        }
        Ok(seen)
    }

    fn ask(&mut self, command: &Command) -> Result<Value> {
        let line = command.to_line();
        self.exchange(&line).with_context(|| line)
    }

    fn exchange(&mut self, line: &str) -> Result<Value> {
        let patience = if self.answered {
            self.patience.answer
        } else {
            self.patience.start
        };
        writeln!(self.to_app, "{line}").context("the app closed")?;
        self.awaited_replies += 1;
        let deadline = Instant::now() + patience;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.from_app.recv_timeout(left) {
                Ok(reply) => {
                    self.answered = true;
                    self.awaited_replies -= 1;
                    if self.awaited_replies == 0 {
                        return parse_reply(&reply);
                    }
                }
                Err(RecvTimeoutError::Disconnected) => bail!("the app closed"),
                Err(RecvTimeoutError::Timeout) => {
                    bail!("the app did not answer within {patience:?}")
                }
            }
        }
    }
}

fn listed(elements: &[Element]) -> String {
    if elements.is_empty() {
        return "nothing".into();
    }
    let listed: Vec<_> = elements.iter().map(ToString::to_string).collect();
    listed.join(", ")
}
