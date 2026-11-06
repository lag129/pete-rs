use crate::history;
use crate::llm::{Message, ToolCall};
use rusqlite::{Connection, Result};
use serde::Deserialize;
use serde_json::{Value, json};

mod calc;

pub fn definitions() -> Vec<Value> {
    vec![
        json!({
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
        }),
        json!({
            "type": "function",
            "function": {
                "name": "calculate",
                "description": "Evaluate an arithmetic expression. Use this whenever the answer requires calculation.",
                "parameters": {
                    "type": "object",
                    "required": ["expression"],
                    "properties": {
                        "expression": {
                            "type": "string",
                            "description": "Expression using numbers, + - * / %, and parentheses. e.g. (1.5 + 2) * 3"
                        }
                    }
                }
            }
        }),
    ]
}

pub fn execute(conn: &Connection, call: &ToolCall) -> Result<Message> {
    #[cfg(debug_assertions)]
    dbg!(&call.function);

    let content = match Tool::from_name(&call.function.name) {
        Some(Tool::SearchHistory) => search_history(conn, &call.function.arguments)?,
        Some(Tool::Calculate) => calculate(&call.function.arguments),
        None => "[]".to_string(),
    };

    Ok(Message::Tool {
        content,
        tool_call_id: call.id.clone(),
    })
}

enum Tool {
    SearchHistory,
    Calculate,
}

impl Tool {
    fn from_name(name: &str) -> Option<Self> {
        match name {
            "search_history" => Some(Self::SearchHistory),
            "calculate" => Some(Self::Calculate),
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

#[derive(Deserialize)]
struct CalculateArguments {
    expression: String,
}

fn calculate(args: &str) -> String {
    serde_json::from_str::<CalculateArguments>(args)
        .map_err(|_| "Invalid arguments")
        .and_then(|args| calc::calc(&args.expression))
        .map_or_else(|error| format!("Error: {error}"), |value| value.to_string())
}
