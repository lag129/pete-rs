pub use crate::error::PeteError;
pub use crate::history::{History, Role};
use crate::llm::{Llm, Message, Reply};
use rusqlite::Connection;
use std::env;
use std::path::PathBuf;
use std::result::Result;

mod error;
mod history;
mod llm;
mod soul;
mod tool;

pub struct Pete {
    conn: Connection,
    llm: Llm,
    soul: String,
}

impl Pete {
    pub fn new(url: &str, model: &str) -> Result<Self, PeteError> {
        let dir = env::var("HOME")
            .map(|home| PathBuf::from(home).join(".config/pete"))
            .map_err(|_| PeteError::Initialization)?;

        let soul = soul::load(&dir).map_err(|_| PeteError::Initialization)?;

        let conn =
            Connection::open(dir.join("history.db")).map_err(|_| PeteError::Initialization)?;
        history::create(&conn).map_err(|_| PeteError::Initialization)?;

        let llm = Llm::new(url, model)?;
        Ok(Self { conn, llm, soul })
    }

    fn build_messages(&self, prompt: &str) -> rusqlite::Result<Vec<Message>> {
        let mut messages = vec![Message::System {
            content: self.soul.clone(),
        }];

        for h in history::get_recent(&self.conn)? {
            messages.push(match h.role {
                Role::User => Message::User { content: h.content },
                Role::Assistant => Message::Assistant(Reply {
                    content: Some(h.content),
                    tool_calls: None,
                }),
            });
        }
        messages.push(Message::User {
            content: prompt.to_string(),
        });
        Ok(messages)
    }

    pub fn chat(&mut self, prompt: &str) -> Result<String, PeteError> {
        let prompt = sanitize(prompt);
        let mut messages = self.build_messages(&prompt)?;

        let mut reply = self.llm.chat(&messages, Some(&tool::definitions()))?;

        if let Some(calls) = &reply.tool_calls {
            let results = calls
                .iter()
                .map(|call| tool::execute(&self.conn, call))
                .collect::<rusqlite::Result<Vec<_>>>()?;

            messages.push(Message::Assistant(reply));
            messages.extend(results);
            reply = self.llm.chat(&messages, None)?;
        }

        let answer = reply.content.unwrap_or_default();
        history::save(&mut self.conn, &prompt, &answer)?;
        Ok(answer)
    }

    pub fn history(&self) -> Result<Vec<History>, PeteError> {
        Ok(history::get_recent(&self.conn)?)
    }
}

fn sanitize(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .collect()
}
