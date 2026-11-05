use crate::history;
use crate::llm::{Message, ToolCall};
use rusqlite::{Connection, Result};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn definitions() -> Vec<Value> {
    vec![json!({
        "type": "function",
        "function": {
            "name": "search_history",
            "description": "Search past conversations for messages containing any of the keywords. Use this when the user refers to something discussed before.",
            "parameters": {
                "type": "object",
                "required": ["keywords"],
                "properties": {
                    "keywords": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Keywords to search. It is also possible to include synonyms and related terms."
                    }
                }
            }
        }
    })]
}

pub fn execute(conn: &Connection, call: &ToolCall) -> Result<Message> {
    let content = match Tool::from_name(&call.function.name) {
        Some(Tool::SearchHistory) => search_history(conn, &call.function.arguments)?,
        None => "[]".to_string(),
    };

    Ok(Message {
        role: "tool".to_string(),
        content: Some(content),
        tool_calls: None,
        tool_call_id: Some(call.id.clone()),
    })
}

enum Tool {
    SearchHistory,
}

impl Tool {
    fn from_name(name: &str) -> Option<Self> {
        match name {
            "search_history" => Some(Self::SearchHistory),
            _ => None,
        }
    }
}

#[derive(Deserialize)]
struct Arguments {
    keywords: Vec<String>,
}

fn search_history(conn: &Connection, args: &str) -> Result<String> {
    let keywords = serde_json::from_str::<Arguments>(args)
        .map(|args| args.keywords)
        .unwrap_or_default();

    let mut histories = Vec::new();
    for keyword in &keywords {
        histories.extend(history::search_by_keyword(conn, keyword)?);
    }

    histories.sort_by(|a, b| b.id.cmp(&a.id));
    histories.dedup_by_key(|h| h.id);
    histories.truncate(history::SEARCH_LIMIT);

    Ok(serde_json::to_string(&histories).unwrap_or_else(|_| "[]".to_string()))
}
