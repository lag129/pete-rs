use crate::error::PeteError;
use reqwest::blocking::Client;
use reqwest::redirect::Policy;
use reqwest::{Result, Url};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize)]
pub struct Message {
    pub role: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

impl Message {
    pub fn new(role: &str, content: &str) -> Self {
        Self {
            role: role.to_string(),
            content: Some(content.to_string()),
            tool_calls: None,
            tool_call_id: None,
        }
    }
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
    message: Message,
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
            .build()
            .map_err(|_| PeteError::Initialization)?;

        Ok(Self {
            client,
            url: url.to_string(),
            model: model.to_string(),
        })
    }

    pub fn chat(&self, messages: &[Message], tools: Option<&[Value]>) -> Result<Message> {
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
