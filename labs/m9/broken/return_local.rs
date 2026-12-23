fn badge_name() -> &'static str {
    let name = String::from("Zoë Brandt");
    &name
}

fn main() {
    println!("{}", badge_name());
}
