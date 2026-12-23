struct Card {
    available: bool,
    borrower: String,
}

fn main() {
    let good = Card {
        available: false,
        borrower: String::from("Priya"),
    };
    let both = Card {
        available: true,
        borrower: String::from("Priya"),
    };
    let neither = Card {
        available: false,
        borrower: String::new(),
    };
    for card in [good, both, neither] {
        println!("available={} borrower={:?}", card.available, card.borrower);
    }
}
