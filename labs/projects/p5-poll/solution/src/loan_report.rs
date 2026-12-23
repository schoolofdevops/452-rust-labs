// Supplied for the lab. A small equipment loan report, standing in for your Part 4 code.
// Each row is an item name and how many times it was lent.
// The rows are already in the course order: count descending, then name ascending.
#![allow(dead_code)]

pub struct LoanReport {
    pub items: Vec<(String, u32)>,
}

impl LoanReport {
    pub fn sample() -> LoanReport {
        let rows = [("adapter", 4), ("clicker", 2), ("mic", 2), ("tripod", 1)];
        LoanReport {
            items: rows.iter().map(|(n, c)| (n.to_string(), *c)).collect(),
        }
    }
}
