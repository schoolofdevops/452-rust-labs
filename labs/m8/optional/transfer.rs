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
    display(&pass);
    correct(&mut pass, "7");
    redeem(pass);
}
