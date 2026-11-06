use clap::Parser;
use pete_core::{Pete, PeteError};
use rustyline::{Config, DefaultEditor};
use std::process::ExitCode;

#[derive(Parser)]
struct Cli {
    /// Model to use
    #[arg(long)]
    model: String,

    /// URL of the local LLM
    #[arg(long)]
    url: String,
}

fn message(error: &PeteError) -> &'static str {
    match error {
        PeteError::Connection => "Could not connect to the local LLM.",
        PeteError::ModelNotFound => "Model not found.",
        PeteError::Timeout => "Timeout occurred while waiting for message.",
        PeteError::Database => "Could not access the conversation history.",
        PeteError::Initialization => "Could not start Pete.",
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let mut pete = match Pete::new(&cli.url, &cli.model) {
        Ok(pete) => pete,
        Err(error) => {
            eprintln!("{}", message(&error));
            return ExitCode::FAILURE;
        }
    };

    let mut editor =
        match DefaultEditor::with_config(Config::builder().auto_add_history(true).build()) {
            Ok(editor) => editor,
            Err(_) => {
                eprintln!("{}", message(&PeteError::Initialization));
                return ExitCode::FAILURE;
            }
        };

    while let Ok(line) = editor.readline("> ") {
        let prompt = line.trim();
        if prompt == "/exit" {
            break;
        }

        match pete.chat(prompt) {
            Ok(answer) => println!("{}", answer),
            Err(error) => eprintln!("{}", message(&error)),
        }
    }

    ExitCode::SUCCESS
}
