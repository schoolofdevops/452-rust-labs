#![allow(dead_code)]
#[derive(Debug, PartialEq)]
enum Status {
    Available,
    OnLoan(String),
    Maintenance,
}

#[derive(Debug, PartialEq)]
enum LoanError {
    UnknownItem(u32),
    EmptyName,
    Unavailable(u32),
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

#[allow(dead_code)]
fn error_text(error: &LoanError) -> String {
    match error {
        LoanError::UnknownItem(id) => format!("no item with ID {id}"),
        LoanError::EmptyName => String::from("a borrower name is required"),
        LoanError::Unavailable(id) => format!("item {id} is not available for this"),
    }
}

#[allow(dead_code)]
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

fn find_mut(items: &mut [Item], id: u32) -> Result<&mut Item, LoanError> {
    for item in items {
        if item.id == id {
            return Ok(item);
        }
    }
    Err(LoanError::UnknownItem(id))
}

fn lend(items: &mut [Item], id: u32, borrower: &str) -> Result<(), LoanError> {
    let item = find_mut(items, id)?;
    if borrower.trim().is_empty() {
        return Err(LoanError::EmptyName);
    }
    if item.status != Status::Available {
        return Err(LoanError::Unavailable(id));
    }
    item.status = Status::OnLoan(borrower.trim().to_string());
    Ok(())
}

fn give_back(items: &mut [Item], id: u32) -> Result<(), LoanError> {
    let item = find_mut(items, id)?;
    match item.status {
        Status::OnLoan(_) => {
            item.status = Status::Available;
            Ok(())
        }
        _ => Err(LoanError::Unavailable(id)),
    }
}

#[allow(dead_code)]
fn show(items: &[Item], id: u32) {
    match find(items, id) {
        Some(item) => println!("{}: {}", item.label(), status_text(&item.status)),
        None => println!("no item with ID {id}"),
    }
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    let mut items = vec![Item::new(1, "Handheld microphone")];

    // Item 9 does not exist, so this lend is always rejected.
    if mode == "unwrap" {
        lend(&mut items, 9, "Priya").unwrap();
    } else if mode == "expect" {
        lend(&mut items, 9, "Priya").expect("the lend for item 9 should work");
    } else {
        match lend(&mut items, 9, "Priya") {
            Ok(()) => println!("lent"),
            Err(error) => println!("refused: {error:?}"),
        }
    }
}
