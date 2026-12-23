fn display(ticket: &str) {
    println!("Ticket {ticket}");
}

fn correct(ticket: &mut String, addition: &str) {
    ticket.push_str(addition);
}

fn main() {
    let mut pass = String::from("A1");
    let view = &pass;
    correct(&mut pass, "7");
    display(view);
}
