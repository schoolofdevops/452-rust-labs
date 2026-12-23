fn display(ticket: String) {
    println!("Ticket {ticket}");
}

fn redeem(ticket: String) {
    println!("Admitted {ticket}");
}

fn main() {
    let pass = String::from("A17");
    display(pass.clone());
    redeem(pass);

    let seat = 12;
    let next_seat = seat;
    println!("seat {seat}, next {next_seat}");
}
