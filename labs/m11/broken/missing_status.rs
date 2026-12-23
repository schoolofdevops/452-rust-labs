enum Status {
    Available,
    OnLoan(String),
}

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
        }
    }
}

fn main() {
    let item = Item::new(1, "Handheld microphone");
    println!("{} {}", item.id, item.name);
    let _ = item.status;
    let _ = Status::OnLoan(String::new());
    let _ = Status::Available;
}
