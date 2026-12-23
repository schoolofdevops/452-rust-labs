#[derive(Debug, PartialEq)]
enum Status {
    Available,
    OnLoan(String),
    Maintenance,
}

#[derive(Debug)]
struct Item {
    id: u32,
    name: String,
    status: Status,
}

impl Item {
    fn new(id: u32, name: &str) -> Item {
        Item {
            id,
            name: name.to_string(),
            status: Status::Available,
        }
    }

    fn rename(&mut self, name: &str) {
        self.name = name.to_string();
    }

    fn label(&self) -> String {
        format!("#{} {}", self.id, self.name)
    }
}

fn status_text(status: &Status) -> String {
    match status {
        Status::Available => String::from("available"),
        Status::OnLoan(name) => format!("on loan to {name}"),
        Status::Maintenance => String::from("in maintenance"),
    }
}

fn list(items: &[Item]) {
    for item in items {
        println!("{}: {}", item.label(), status_text(&item.status));
    }
}

fn find(items: &[Item], id: u32) -> Option<&Item> {
    for item in items {
        if item.id == id {
            return Some(item);
        }
    }
    None
}

fn show(items: &[Item], id: u32) {
    match find(items, id) {
        Some(item) => println!("{}: {}", item.label(), status_text(&item.status)),
        None => println!("no item with ID {id}"),
    }
}

fn main() {
    let mut items = Vec::new();
    items.push(Item::new(1, "Handheld microphone"));
    items.push(Item::new(2, "HDMI adapter"));
    items.push(Item::new(3, "Clip-on microphne"));

    items[2].rename("Clip-on microphone");
    items[1].status = Status::OnLoan(String::from("Priya"));
    items[0].status = Status::Maintenance;

    list(&items);
    println!("{} items in the register", items.len());
    show(&items, 2);
    show(&items, 9);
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

    fn sample() -> Vec<Item> {
        vec![
            Item::new(1, "Handheld microphone"),
            Item::new(2, "HDMI adapter"),
            Item::new(3, "Clip-on microphone"),
        ]
    }

    #[test]
    fn find_returns_the_item_with_that_id() {
        let items = sample();
        match find(&items, 2) {
            Some(item) => assert_eq!(item.label(), "#2 HDMI adapter"),
            None => panic!("item 2 should be found"),
        }
    }

    #[test]
    fn find_returns_none_for_an_unknown_id() {
        let items = sample();
        assert!(find(&items, 9).is_none());
    }

    #[test]
    fn status_text_for_each_variant() {
        assert_eq!(status_text(&Status::Available), "available");
        assert_eq!(
            status_text(&Status::OnLoan(String::from("Priya"))),
            "on loan to Priya"
        );
        assert_eq!(status_text(&Status::Maintenance), "in maintenance");
    }
}
