struct Item {
    id: u32,
    name: String,
}

fn main() {
    let item = Item {
        id: 1,
        name: String::from("Handheld microphone"),
    };
    println!("{item:?}");
    println!("{} {}", item.id, item.name);
}
