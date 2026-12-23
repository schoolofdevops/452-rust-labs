use std::io::{self, Write};

// The three things that can happen when we ask for a number.
enum Reading {
    Number(u32), // a whole number was typed
    Invalid,     // a line came in, but it is not a whole number
    End,         // no more input at all (end-of-input)
}

// Print the prompt, read one line, and say which of the three happened.
fn read_number(prompt: &str) -> Reading {
    print!("{prompt}");
    io::stdout().flush().unwrap();

    let mut line = String::new();
    let bytes = io::stdin().read_line(&mut line).unwrap();
    if bytes == 0 {
        return Reading::End;
    }

    match line.trim().parse::<u32>() {
        Ok(number) => Reading::Number(number),
        Err(_) => Reading::Invalid,
    }
}
