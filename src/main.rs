use std::env;

use crate::ai::Ai;

mod ai;

const API_URL: &str = "https://ki-toolbox.scc.kit.edu/api/v1/chat/completions";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let api_key = env::var("KIT_API_KEY")?;
    let model = env::var("KIT_MODEL")?;

    let mut ai = Ai::new(api_key, model, API_URL);

    let mut rl = rustyline::DefaultEditor::new()?;

    loop {
        let line = match rl.readline(">> ") {
            Ok(line) => line,
            Err(rustyline::error::ReadlineError::Interrupted)
            | Err(rustyline::error::ReadlineError::Eof) => break,
            Err(err) => return Err(err.into()),
        };

        if line.trim() == "/exit" {
            break;
        }

        if line.trim().is_empty() {
            continue;
        }

        rl.add_history_entry(line.as_str())?;

        match ai.ask(&line).await {
            Ok(response) => println!("\n{response}\n"),
            Err(err) => eprintln!("Error: {err}"),
        }
    }

    Ok(())
}
