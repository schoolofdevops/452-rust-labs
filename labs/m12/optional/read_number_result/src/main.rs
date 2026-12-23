use std::io::{self, Write};

// The two ways asking for a number can go wrong.
#[derive(Debug, PartialEq)]
enum InputError {
    Invalid, // a line came in, but it is not a whole number
    End,     // no more input at all
}

fn parse_whole(text: &str) -> Result<u32, InputError> {
    match text.trim().parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(InputError::Invalid),
    }
}

fn read_number(prompt: &str) -> Result<u32, InputError> {
    print!("{prompt}");
    io::stdout().flush().unwrap();

    let mut line = String::new();
    let bytes = io::stdin().read_line(&mut line).unwrap();
    if bytes == 0 {
        return Err(InputError::End);
    }
    parse_whole(&line)
}

fn main() {
    loop {
        match read_number("Number: ") {
            Ok(number) => println!("Got {number}"),
            Err(InputError::Invalid) => println!("Please enter a whole number."),
            Err(InputError::End) => break,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_whole_number_parses() {
        assert_eq!(parse_whole(" 42\n"), Ok(42));
    }

    #[test]
    fn text_is_invalid() {
        assert_eq!(parse_whole("abc"), Err(InputError::Invalid));
    }

    #[test]
    fn an_empty_line_is_invalid() {
        assert_eq!(parse_whole("\n"), Err(InputError::Invalid));
    }
}
