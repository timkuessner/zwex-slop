use reqwest::Client;
use serde_json::json;

pub struct Ai {
    key: String,
    model: String,
    url: &'static str,
    client: Client,
}

impl Ai {
    pub fn new(key: String, model: String, url: &'static str) -> Self {
        Self {
            key,
            model,
            url,
            client: Client::new(),
        }
    }

    pub async fn ask(&self, question: &str) -> Result<String, Box<dyn std::error::Error>> {
        let response = self
            .client
            .post(self.url)
            .bearer_auth(&self.key)
            .json(&json!({
                "model": self.model,
                "messages": [
                    {
                        "role": "system",
                        "content": "Du bist ein hilfreicher Assistent am KIT."
                    },
                    {
                        "role": "user",
                        "content": question
                    }
                ]
            }))
            .send()
            .await?;

        let status = response.status();
        let body = response.text().await?;

        if !status.is_success() {
            return Err(format!("API request failed ({status}): {body}").into());
        }

        let result: serde_json::Value = serde_json::from_str(&body)?;

        let content = result["choices"][0]["message"]["content"]
            .as_str()
            .ok_or("Missing response content")?;

        Ok(content.trim().to_owned())
    }
}
