use std::collections::HashMap;

/// What the tool learned from a text: every token counted, and the rows ranked.
pub struct Report {
    pub total: usize,
    pub distinct: usize,
    pub rows: Vec<(String, usize)>,
}

/// Count the tokens of `text`. Pure: no file, no printing.
pub fn analyze(text: &str) -> Report {
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut total = 0;
    for token in text.split_whitespace() {
        *counts.entry(token.to_lowercase()).or_insert(0) += 1;
        total += 1;
    }
    let distinct = counts.len();
    let mut rows: Vec<(String, usize)> = counts.into_iter().collect();
    // Count descending, then name ascending. HashMap order never reaches the output.
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    Report { total, distinct, rows }
}

/// Turn a report into the text to print: one header line, then at most `top` rows.
pub fn render(report: &Report, top: usize) -> String {
    let mut out = format!("total={} distinct={}\n", report.total, report.distinct);
    for (token, count) in report.rows.iter().take(top) {
        out.push_str(&format!("{token} {count}\n"));
    }
    out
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
    fn totals_count_rows_below_the_limit() {
        let report = analyze("More labs\nmore Rust labs");
        assert_eq!(report.total, 5);
        assert_eq!(report.distinct, 3);
        assert_eq!(report.rows.len(), 3);
    }

    #[test]
    fn empty_and_whitespace_only_give_an_empty_report() {
        for text in ["", "   \n\t \n"] {
            let report = analyze(text);
            assert_eq!(render(&report, 5), "total=0 distinct=0\n");
        }
    }

    #[test]
    fn case_is_folded_and_punctuation_is_kept() {
        let report = analyze("Rust rust RUST!");
        assert_eq!(render(&report, 5), "total=3 distinct=2\nrust 2\nrust! 1\n");
    }

    #[test]
    fn limit_shortens_the_rows_but_not_the_totals() {
        let report = analyze("go rust");
        assert_eq!(render(&report, 1), "total=2 distinct=2\ngo 1\n");
    }

    #[test]
    fn upper_case_non_ascii_letters_fold_too() {
        let report = analyze("CAFÉ café");
        assert_eq!(render(&report, 8), "total=2 distinct=1\ncafé 2\n");
    }

    #[test]
    fn ties_are_listed_in_ascending_name_order() {
        let report = analyze("rust go rust go python");
        assert_eq!(
            report.rows,
            vec![
                ("go".to_string(), 2),
                ("rust".to_string(), 2),
                ("python".to_string(), 1),
            ]
        );
    }

    #[test]
    fn a_limit_larger_than_the_rows_prints_every_row() {
        let report = analyze("a b");
        assert_eq!(render(&report, 100), "total=2 distinct=2\na 1\nb 1\n");
    }
}
