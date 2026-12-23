struct Item {
    id: u32,
    name: String,
}

impl Item {
    fn rename(&mut self, name: &str) {
        self.name = name.to_string();
    }
}

fn main() {
    let item = Item {
        id: 3,
        name: String::from("Clip-on microphne"),
    };
    item.rename("Clip-on microphone");
    println!("{} {}", item.id, item.name);
}
