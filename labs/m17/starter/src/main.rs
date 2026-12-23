use feedback::{analyze, render};
use std::process::ExitCode;

fn main() -> ExitCode {
    // First call: a string literal. No file, no disk.
    let sample = "More labs\nmore Rust labs";
    println!("literal:");
    print!("{}", render(&analyze(sample), 5));

    // Second call: the contents of a file. Reading is the edge; analysis is the same function.
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("comments.txt"));
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            println!("file:");
            print!("{}", render(&analyze(&text), 5));
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("feedback: {path}: {err}");
            ExitCode::from(1)
        }
    }
}
