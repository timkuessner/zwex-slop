use std::error::Error;
use std::process::ExitCode;

use rustyline::DefaultEditor;
use rustyline::error::ReadlineError;

mod ai;
mod chat;
mod config;

const HELP: &str = "\
Commands:
    chat [model-id]   open a chat (not saved); pick a model from a menu or pass its ID
    setup             enter or replace the API key
    help              show this help
    exit              quit (Ctrl-D and Ctrl-C work too)";

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Box<dyn Error>> {
    let mut rl = DefaultEditor::new()?;

    println!(
        "zwlop {} - type help for commands, exit to quit.\n",
        env!("CARGO_PKG_VERSION")
    );

    loop {
        let line = match rl.readline(">> ") {
            Ok(line) => line,
            Err(ReadlineError::Interrupted | ReadlineError::Eof) => break,
            Err(err) => return Err(err.into()),
        };

        let line = line.trim();
        let mut words = line.split_whitespace();
        let Some(command) = words.next() else {
            continue;
        };
        let args: Vec<&str> = words.collect();
        rl.add_history_entry(line)?;

        let result = match (command, args.as_slice()) {
            ("exit" | "quit", []) => break,
            ("help", []) => {
                println!("{HELP}\n");
                Ok(())
            }
            ("setup", []) => run_setup(&mut rl),
            ("chat", []) => run_chat(&mut rl, None).await,
            ("chat", [model]) => run_chat(&mut rl, Some((*model).to_owned())).await,
            _ => {
                println!("Unknown command: {line}. Type help.\n");
                Ok(())
            }
        };

        if let Err(err) = result {
            eprintln!("error: {err}\n");
        }
    }

    Ok(())
}

async fn run_chat(rl: &mut DefaultEditor, model: Option<String>) -> Result<(), Box<dyn Error>> {
    let config = config::load_or_setup(rl)?;
    chat::run(&config, model).await
}

fn run_setup(rl: &mut DefaultEditor) -> Result<(), Box<dyn Error>> {
    let existing = config::Config::load()?;
    config::setup(rl, existing)?;
    Ok(())
}
