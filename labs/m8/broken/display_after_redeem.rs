fn display(ticket: &str) {
    println!("Ticket {ticket}");
}

fn redeem(ticket: String) {
    println!("Admitted {ticket}");
}

fn main() {
    let pass = String::from("A17");
    redeem(pass);
    display(&pass);
}
