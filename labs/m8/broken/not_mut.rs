fn correct(ticket: &mut String, addition: &str) {
    ticket.push_str(addition);
}

fn main() {
    let pass = String::from("A1");
    correct(&mut pass, "7");
    println!("{pass}");
}
