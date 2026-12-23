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

    fn label(&self) -> String {
        format!("#{} {}", self.id, self.name)
    }
}

fn list(items: &[Item]) {
    for item in items {
        println!("{}", item.label());
    }
}

fn main() {
    let mut items = Vec::new();
    items.push(Item::new(1, "Handheld microphone"));
    items.push(Item::new(2, "HDMI adapter"));
    items.push(Item::new(3, "Clip-on microphne"));

    list(&items);
    println!("{} items in the register", items.len());

    items[2].rename("Clip-on microphone");
    println!("after the correction:");
    list(&items);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_joins_id_and_name() {
        let item = Item::new(2, "HDMI adapter");
        assert_eq!(item.label(), "#2 HDMI adapter");
    }

    #[test]
    fn rename_changes_the_item_in_place() {
        let mut item = Item::new(3, "Clip-on microphne");
        item.rename("Clip-on microphone");
        assert_eq!(item.label(), "#3 Clip-on microphone");
    }
}
