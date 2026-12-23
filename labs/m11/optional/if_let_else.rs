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

fn borrower_of(item: &Item) -> String {
    if let Status::OnLoan(name) = &item.status {
        format!("{name} has it")
    } else {
        String::from("nobody has it")
    }
}

fn show(items: &[Item], id: u32) {
    let Some(item) = find(items, id) else {
        println!("no item with ID {id}");
        return;
    };
    println!("{}: {}", item.label(), borrower_of(item));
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

