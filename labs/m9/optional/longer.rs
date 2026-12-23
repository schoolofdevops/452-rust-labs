fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let first = String::from("Zoë Brandt");
    let second = String::from("Kofi");
    println!("{}", longer(&first, &second));
}
