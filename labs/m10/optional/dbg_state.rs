#[derive(Debug)]
struct Item {
    id: u32,
    name: String,
}

impl Item {
    fn new(id: u32, name: &str) -> Item {
        Item {
            id,
            name: name.to_string(),
        }
    }

    fn rename(&mut self, name: &str) {
        self.name = name.to_string();
    }
}

fn main() {
    let mut item = Item::new(3, "Clip-on microphne");
    dbg!(&item);
    item.rename("Clip-on microphone");
    dbg!(&item);
}
