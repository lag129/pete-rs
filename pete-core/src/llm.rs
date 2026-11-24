use crate::error::PeteError;
use reqwest::blocking::Client;
use reqwest::redirect::Policy;
use reqwest::{Result, Url};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;

#[derive(Debug, Serialize)]
#[serde(tag = "role", rename_all = "lowercase")]
pub enum Message {
    System {
        content: String,
    },
    User {
        content: String,
    },
    Assistant(Reply),
    Tool {
        content: String,
        tool_call_id: String,
    },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Reply {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,

    #[serde(rename = "type")]
    pub kind: String,

    pub function: FunctionCall,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: String,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: &'a [Message],

    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<&'a [Value]>,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: [Choice; 1],
}

#[derive(Deserialize)]
struct Choice {
    message: Reply,
}

pub struct Llm {
    client: Client,
    url: String,
    model: String,
}

impl Llm {
    pub fn new(url: &str, model: &str) -> std::result::Result<Self, PeteError> {
        if !Self::is_local(url) {
            return Err(PeteError::Initialization);
        }

        let client = Client::builder()
            .timeout(Duration::from_secs(300))
            .redirect(Policy::none())
            .no_proxy()
            .build()
            .map_err(|_| PeteError::Initialization)?;

        Ok(Self {
            client,
            url: url.to_string(),
            model: model.to_string(),
        })
    }

    pub fn chat(&self, messages: &[Message], tools: Option<&[Value]>) -> Result<Reply> {
        let request = ChatRequest {
            model: &self.model,
            messages,
            tools,
        };

        let response: ChatResponse = self
            .client
            .post(format!("{}/v1/chat/completions", self.url))
            .json(&request)
            .send()?
            .error_for_status()?
            .json()?;

        let [choice] = response.choices;
        Ok(choice.message)
    }

    fn is_local(url: &str) -> bool {
        Url::parse(url)
            .is_ok_and(|url| matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "[::1]")))
    }
}
