fn display(ticket: &str) {
    println!("Ticket {ticket}");
}

fn correct(ticket: &mut String, addition: &str) {
    ticket.push_str(addition);
}

fn redeem(ticket: String) {
    println!("Admitted {ticket}");
}

fn main() {
    let mut pass = String::from("A1");
    display(&pass);
    correct(&mut pass, "7");
    display(&pass);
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
}
