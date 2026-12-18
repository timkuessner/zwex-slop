use reqwest::Client;
use serde_json::json;
use std::env;

const API_URL: &str = "https://ki-toolbox.scc.kit.edu/api/v1/chat/completions";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let api_key = env::var("KIT_API_KEY")?;
    let model = env::var("KIT_MODEL")?;

    let client = Client::new();

    let response = client
        .post(API_URL)
        .bearer_auth(api_key)
        .json(&json!({
            "model": model,
            "messages": [
                {
                    "role": "system",
                    "content": "Du bist ein hilfreicher Assistent am KIT."
                },
                {
                    "role": "user",
                    "content": "Erkläre das Prinzip der Rayleigh-Streuung in drei Sätzen."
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

    println!("{content}");

    Ok(())
}
