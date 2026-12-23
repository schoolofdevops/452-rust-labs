use feedback::{analyze, parse_args, render};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let config = match parse_args(&args) {
        Ok(config) => config,
        Err(message) => {
            eprintln!("feedback: {message}");
            eprintln!("usage: feedback FILE [--top N]");
            return ExitCode::from(2);
        }
    };
    let text = match std::fs::read_to_string(&config.path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("feedback: {}: {err}", config.path);
            return ExitCode::from(1);
        }
    };
    print!("{}", render(&analyze(&text), config.top));
    ExitCode::SUCCESS
}
