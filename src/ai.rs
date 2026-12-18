use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
struct Message {
    role: String,
    content: String,
}

pub struct Ai {
    key: String,
    model: String,
    url: &'static str,
    client: Client,
    messages: Vec<Message>,
}

impl Ai {
    pub fn new(key: String, model: String, url: &'static str) -> Self {
        Self {
            key,
            model,
            url,
            client: Client::new(),
            messages: vec![Message {
                role: "system".to_owned(),
                content: "Du bist ein hilfreicher Assistent am KIT.".to_owned(),
            }],
        }
    }

    pub async fn ask(&mut self, question: &str) -> Result<String, Box<dyn std::error::Error>> {
        self.messages.push(Message {
            role: "user".to_owned(),
            content: question.to_owned(),
        });

        let response = self
            .client
            .post(self.url)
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
            self.messages.pop();
            return Err(format!("API request failed ({status}): {body}").into());
        }

        let result: serde_json::Value = serde_json::from_str(&body)?;

        let content = result["choices"][0]["message"]["content"]
            .as_str()
            .ok_or("Missing response content")?
            .trim()
            .to_owned();

        self.messages.push(Message {
            role: "assistant".to_owned(),
            content: content.clone(),
        });

        Ok(content)
    }
}
