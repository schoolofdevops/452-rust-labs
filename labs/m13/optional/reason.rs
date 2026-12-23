use std::io::ErrorKind;
use std::process::ExitCode;

fn main() -> ExitCode {
    let path = std::env::args().nth(1).unwrap_or_default();
    match std::fs::read_to_string(&path) {
        Ok(text) if text.trim().is_empty() => {
            println!("{path} has no votes");
            ExitCode::SUCCESS
        }
        Ok(text) => {
            println!("{path} has {} lines", text.lines().count());
            ExitCode::SUCCESS
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {
            eprintln!("poll: {path} does not exist");
            ExitCode::from(1)
        }
        Err(e) => {
            eprintln!("poll: cannot read {path}: {e}");
            ExitCode::from(1)
        }
    }
}
