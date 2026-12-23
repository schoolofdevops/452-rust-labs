fn display(ticket: String) {
    println!("Ticket {ticket}");
}

fn redeem(ticket: String) {
    println!("Admitted {ticket}");
}

fn main() {
    let pass = String::from("A17");
    display(pass);
    redeem(pass);
}
