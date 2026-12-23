mod counting;
mod parsing;
mod rendering;

pub use rendering::render;

pub struct Report {
    pub total: usize,
    pub distinct: usize,
    pub rows: Vec<(String, usize)>,
}

pub fn analyze(text: &str) -> Report {
    let tokens = parsing::tokens(text);
    let rows = counting::ranked(&tokens);
    Report {
        total: tokens.len(),
        distinct: rows.len(),
        rows,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outline_example_with_limit_two() {
        let report = analyze("More labs\nmore Rust labs");
        assert_eq!(render(&report, 2), "total=5 distinct=3\nlabs 2\nmore 2\n");
    }

    #[test]
    fn ties_are_listed_in_ascending_name_order() {
        let report = analyze("rust go rust go python");
        assert_eq!(report.rows[0].0, "go");
        assert_eq!(report.rows[1].0, "rust");
    }
}
