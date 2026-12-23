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

fn on_loan(name: &str) -> Option<Status> {
    if name.trim().is_empty() {
        None
    } else {
        Some(Status::OnLoan(name.to_string()))
    }
}

fn main() {
    let sloppy = Status::OnLoan(String::new());
    println!("{}", status_text(&sloppy));
    println!("{:?}", on_loan(""));
    println!("{:?}", on_loan("Priya"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_or_blank_name_is_refused() {
        assert_eq!(on_loan(""), None);
        assert_eq!(on_loan("   "), None);
    }

    #[test]
    fn a_real_name_gives_an_on_loan_status() {
        assert_eq!(on_loan("Priya"), Some(Status::OnLoan(String::from("Priya"))));
    }
}
