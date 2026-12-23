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

fn base_and_remainder(total: u32, people: u32) -> (u32, u32) {
    (total / people, total % people)
}

fn share(total: u32, people: u32, position: u32) -> u32 {
    let (base, remainder) = base_and_remainder(total, people);
    if position < remainder { base + 1 } else { base }
}

fn main() {
    loop {
        let total = loop {
            match read_number("Bill: ") {
                Reading::Number(number) => break number,
                Reading::Invalid => println!("Please enter a whole number."),
                Reading::End => return,
            }
        };

        let mut people = 0;
        while people == 0 {
            match read_number("People: ") {
                Reading::Number(0) => println!("People must be at least 1."),
                Reading::Number(number) => people = number,
                Reading::Invalid => println!("Please enter a whole number."),
                Reading::End => return,
            }
        }

        for position in 0..people {
            println!("Person {} pays {}", position + 1, share(total, people, position));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_person_pays_the_extra_unit() {
        assert_eq!(share(101, 4, 0), 26);
    }

    #[test]
    fn last_person_pays_the_base_share() {
        assert_eq!(share(101, 4, 3), 25);
    }

    #[test]
    fn shares_add_up_to_the_bill() {
        let sum = share(101, 4, 0) + share(101, 4, 1) + share(101, 4, 2) + share(101, 4, 3);
        assert_eq!(sum, 101);
    }

    #[test]
    fn shares_differ_by_at_most_one() {
        let first = share(101, 4, 0);
        let last = share(101, 4, 3);
        assert!(first - last <= 1);
    }
}
