fn correct(ticket: &mut String, addition: &str) {
    ticket.push_str(addition);
}

fn main() {
    let mut pass = String::from("A1");
    let first = &mut pass;
    let second = &mut pass;
    correct(first, "7");
    correct(second, "!");
}
