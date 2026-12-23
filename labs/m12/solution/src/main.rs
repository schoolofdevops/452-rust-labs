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

fn error_text(error: &LoanError) -> String {
    match error {
        LoanError::UnknownItem(id) => format!("no item with ID {id}"),
        LoanError::EmptyName => String::from("a borrower name is required"),
        LoanError::Unavailable(id) => format!("item {id} is not available for this"),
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

fn show(items: &[Item], id: u32) {
    match find(items, id) {
        Some(item) => println!("{}: {}", item.label(), status_text(&item.status)),
        None => println!("no item with ID {id}"),
    }
}

fn report(what: &str, result: Result<(), LoanError>) {
    match result {
        Ok(()) => println!("{what}: done"),
        Err(error) => println!("{what}: refused, {}", error_text(&error)),
    }
}

fn main() {
    let mut items = Vec::new();
    items.push(Item::new(1, "Handheld microphone"));
    items.push(Item::new(2, "HDMI adapter"));
    items.push(Item::new(3, "Clip-on microphne"));

    items[2].rename("Clip-on microphone");
    items[0].status = Status::Maintenance;

    report("lend 2 to Priya", lend(&mut items, 2, "Priya"));
    report("lend 2 to Tomas", lend(&mut items, 2, "Tomas"));
    report("lend 9 to Priya", lend(&mut items, 9, "Priya"));
    report("lend 3 to nobody", lend(&mut items, 3, "   "));
    report("lend 1 to Priya", lend(&mut items, 1, "Priya"));
    report("return 2", give_back(&mut items, 2));
    report("lend 2 to Tomas", lend(&mut items, 2, "Tomas"));

    list(&items);
    show(&items, 2);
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

    fn on_loan_to(items: &[Item], id: u32) -> String {
        match find(items, id) {
            Some(item) => status_text(&item.status),
            None => String::from("missing"),
        }
    }

    #[test]
    fn a_valid_loan_marks_the_item_on_loan() {
        let mut items = sample();
        assert_eq!(lend(&mut items, 2, "Priya"), Ok(()));
        assert_eq!(on_loan_to(&items, 2), "on loan to Priya");
    }

    #[test]
    fn a_second_loan_is_rejected_and_the_first_borrower_stays() {
        let mut items = sample();
        assert_eq!(lend(&mut items, 2, "Priya"), Ok(()));
        assert_eq!(lend(&mut items, 2, "Tomas"), Err(LoanError::Unavailable(2)));
        assert_eq!(on_loan_to(&items, 2), "on loan to Priya");
    }

    #[test]
    fn a_missing_id_is_rejected() {
        let mut items = sample();
        assert_eq!(lend(&mut items, 9, "Priya"), Err(LoanError::UnknownItem(9)));
    }

    #[test]
    fn an_empty_name_is_rejected_and_the_item_stays_available() {
        let mut items = sample();
        assert_eq!(lend(&mut items, 1, "   "), Err(LoanError::EmptyName));
        assert_eq!(on_loan_to(&items, 1), "available");
    }

    #[test]
    fn a_return_makes_the_item_lendable_again() {
        let mut items = sample();
        assert_eq!(lend(&mut items, 2, "Priya"), Ok(()));
        assert_eq!(give_back(&mut items, 2), Ok(()));
        assert_eq!(lend(&mut items, 2, "Tomas"), Ok(()));
        assert_eq!(on_loan_to(&items, 2), "on loan to Tomas");
    }

    #[test]
    fn returning_an_item_that_is_not_on_loan_is_rejected() {
        let mut items = sample();
        assert_eq!(give_back(&mut items, 3), Err(LoanError::Unavailable(3)));
        assert_eq!(give_back(&mut items, 9), Err(LoanError::UnknownItem(9)));
    }
}
