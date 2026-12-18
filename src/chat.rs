use std::error::Error;

use rustyline::DefaultEditor;
use rustyline::error::ReadlineError;

use crate::ai::Ai;
use crate::config::{Config, Model};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const HELP: &str = "\
Commands:
  /model   switch to another model (the conversation is kept)
  /clear   forget the conversation so far
  /help    show this help
  /exit    leave the chat and go back to the >> prompt (Ctrl-D and Ctrl-C work too)";

  pub async fn run(config: &Config, model_arg: Option<String>) -> Result<()> {
    let provider = config.provider()?;
    if provider.models.is_empty() {
        return Err("no models configured for this provider".into());
    }

    let mut rl = DefaultEditor::new()?;

    let model = match model_arg {
        Some(id) => provider
            .models
            .iter()
            .find(|model| model.id == id)
            .cloned()
            .unwrap_or_else(|| Model {
                name: id.clone(),
                id,
                description: String::new(),
            }),
        None => match select_model(&mut rl, &provider.models)? {
            Some(model) => model,
            None => return Ok(()),
        },
    };

    let mut ai = Ai::new(provider, model.id.clone());
    println!("\nChatting with {} ({}).", model.name, model.id);
    println!("Type /help for commands, /exit to leave the chat. This chat is not saved.\n");

    loop {
        let line = match rl.readline("chat >> ") {
            Ok(line) => line,
            Err(ReadlineError::Interrupted | ReadlineError::Eof) => break,
            Err(err) => return Err(err.into()),
        };

        let input = line.trim();
        if input.is_empty() {
            continue;
        }

        if input.starts_with('/') && !input.contains(char::is_whitespace) {
            match input {
                "/exit" | "/quit" => break,
                "/help" => println!("{HELP}\n"),
                "/clear" => {
                    ai.clear();
                    println!("Conversation cleared.\n");
                }
                "/model" => match select_model(&mut rl, &provider.models)? {
                    Some(model) => {
                        ai.set_model(model.id.clone());
                        println!("\nNow using {} ({}).\n", model.name, model.id);
                    }
                    None => println!("Model unchanged.\n"),
                },
                other => println!("Unknown command {other}. Type /help.\n"),
            }
            continue;
        }

        rl.add_history_entry(input)?;

        match ai.ask(input).await {
            Ok(response) => println!("\n{response}\n"),
            Err(err) => eprintln!("Error: {err}\n"),
        }
    }

    Ok(())
}

fn select_model(rl: &mut DefaultEditor, models: &[Model]) -> Result<Option<Model>> {
    println!("Select a model:\n");
    for (index, model) in models.iter().enumerate() {
        println!(
            "  {:>2}) {:<22} {:<18} {}",
            index + 1,
            model.id,
            model.name,
            model.description
        );
    }
    println!("\nLocal models run only at KIT and are safe for personal data.");
    println!("External models count against your monthly budget.\n");

    loop {
        let line = match rl.readline("Model (number or ID)> ") {
            Ok(line) => line,
            Err(ReadlineError::Interrupted | ReadlineError::Eof) => return Ok(None),
            Err(err) => return Err(err.into()),
        };

        let input = line.trim();
        if input.is_empty() {
            continue;
        }

        let by_number = input
            .parse::<usize>()
            .ok()
            .and_then(|number| number.checked_sub(1))
            .and_then(|index| models.get(index));
        let by_id = models.iter().find(|model| model.id == input);

        if let Some(model) = by_number.or(by_id) {
            return Ok(Some(model.clone()));
        }

        println!("Enter a number from 1 to {} or a model ID.", models.len());
    }
}
