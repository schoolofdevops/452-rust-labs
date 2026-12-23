fn display(ticket: &str) {
    println!("Ticket {ticket}");
}

fn correct(ticket: &mut String, addition: &str) {
    ticket.push_str(addition);
}

fn redeem(ticket: String) {
    println!("Admitted {ticket}");
}

fn first_word(name: &str) -> &str {
    name.split_whitespace().next().unwrap_or("")
}

fn main() {
    let mut pass = String::from("A1");
    let holder = String::from("Zoë Brandt");
    display(&pass);
    correct(&mut pass, "7");
    display(&pass);
    println!("Badge: {}", first_word(&holder));
    println!("Badge: {}", first_word("Kofi Mensah"));
    let word = "café";
    println!("{word}: {} bytes, {} chars", word.len(), word.chars().count());
    redeem(pass);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correct_appends_in_place() {
        let mut ticket = String::from("A1");
        correct(&mut ticket, "7");
        assert_eq!(ticket, "A17");
    }

    #[test]
    fn correct_with_nothing_changes_nothing() {
        let mut ticket = String::from("A17");
        correct(&mut ticket, "");
        assert_eq!(ticket, "A17");
    }

    #[test]
    fn first_word_of_empty_name_is_empty() {
        assert_eq!(first_word(""), "");
        assert_eq!(first_word("   "), "");
    }

    #[test]
    fn first_word_of_single_word() {
        assert_eq!(first_word("Zoë"), "Zoë");
    }

    #[test]
    fn first_word_of_two_words() {
        assert_eq!(first_word("Kofi Mensah"), "Kofi");
    }

    #[test]
    fn first_word_keeps_multibyte_character() {
        assert_eq!(first_word("Zoë Brandt"), "Zoë");
    }

    #[test]
    fn cafe_has_five_bytes_and_four_chars() {
        assert_eq!("café".len(), 5);
        assert_eq!("café".chars().count(), 4);
    }
}
