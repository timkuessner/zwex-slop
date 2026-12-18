use std::error::Error;

use reqwest::Client;
use serde::Serialize;

use crate::config::Provider;

const SYSTEM_PROMPT: &str = "You are a helpful assistant at KIT.";

#[derive(Serialize, Clone)]
struct Message {
    role: String,
    content: String,
}

impl Message {
    fn new(role: &str, content: &str) -> Self {
        Self {
            role: role.to_owned(),
            content: content.to_owned(),
        }
    }
}

pub struct Ai {
    key: String,
    model: String,
    url: String,
    client: Client,
    messages: Vec<Message>,
}

impl Ai {
    pub fn new(provider: &Provider, model: String) -> Self {
        Self {
            key: provider.api_key.clone(),
            model,
            url: provider.url.clone(),
            client: Client::new(),
            messages: vec![Message::new("system", SYSTEM_PROMPT)],
        }
    }

    pub fn set_model(&mut self, model: String) {
        self.model = model;
    }

    pub fn clear(&mut self) {
        self.messages.truncate(1);
    }

    pub async fn ask(&mut self, question: &str) -> Result<String, Box<dyn Error>> {
        self.messages.push(Message::new("user", question));

        let result = self.request().await;
        match &result {
            Ok(answer) => self.messages.push(Message::new("assistant", answer)),
            Err(_) => {
                self.messages.pop();
            }
        }
        result
    }

    async fn request(&self) -> Result<String, Box<dyn Error>> {
        let response = self
            .client
            .post(&self.url)
            .bearer_auth(&self.key)
            .json(&serde_json::json!({
                "model": self.model,
                "messages": self.messages,
            }))
            .send()
            .await?;

        let status = response.status();
        let body = response.text().await?;

        if !status.is_success() {
            let hint = if status.as_u16() == 401 {
                "\nhint: the API key was rejected, type `setup` at the >> prompt to enter a new one."
            } else {
                ""
            };
            return Err(format!("API request failed ({status}): {body}{hint}").into());
        }

        let result: serde_json::Value = serde_json::from_str(&body)?;

        let content = result["choices"][0]["message"]["content"]
            .as_str()
            .ok_or("Missing response content")?
            .trim()
            .to_owned();

        Ok(content)
    }
}
