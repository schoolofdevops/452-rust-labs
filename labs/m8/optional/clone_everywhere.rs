fn display(ticket: String) {
    println!("Ticket {ticket}");
}

fn correct(mut ticket: String, addition: &str) -> String {
    ticket.push_str(addition);
    ticket
}

fn redeem(ticket: String) {
    println!("Admitted {ticket}");
}

fn main() {
    let pass = String::from("A1");
    display(pass.clone());
    let pass = correct(pass.clone(), "7");
    display(pass.clone());
    redeem(pass.clone());
    redeem(pass.clone());
}
