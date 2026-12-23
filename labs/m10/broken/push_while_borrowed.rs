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

    fn label(&self) -> String {
        format!("#{} {}", self.id, self.name)
    }
}

fn main() {
    let mut items = Vec::new();
    items.push(Item::new(1, "Handheld microphone"));
    items.push(Item::new(2, "HDMI adapter"));
    items.push(Item::new(3, "Clip-on microphone"));

    let first = &items[0];
    items.push(Item::new(4, "Cable reel"));
    println!("first item: {}", first.label());
}
