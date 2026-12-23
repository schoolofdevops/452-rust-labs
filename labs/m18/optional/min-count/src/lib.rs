use std::collections::HashMap;

/// What the tool learned from a text: every token counted, and the rows ranked.
pub struct Report {
    pub total: usize,
    pub distinct: usize,
    pub rows: Vec<(String, usize)>,
}

/// Count the tokens of `text`. Pure: no file, no printing.
///
/// Tokens are split on whitespace and lowercased; punctuation stays.
/// Totals count every token, and `rows` is fully sorted: count descending,
/// then token ascending.
///
/// ```
/// let report = feedback::analyze("More labs\nmore Rust labs");
/// assert_eq!(report.total, 5);
/// assert_eq!(report.distinct, 3);
/// assert_eq!(report.rows[0], (String::from("labs"), 2));
/// ```
pub fn analyze(text: &str) -> Report {
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut total = 0;
    for token in text.split_whitespace() {
        *counts.entry(token.to_lowercase()).or_insert(0) += 1;
        total += 1;
    }
    let distinct = counts.len();
    let mut rows: Vec<(String, usize)> = counts.into_iter().collect();
    rank(&mut rows);
    Report {
        total,
        distinct,
        rows,
    }
}

/// Order rows: count descending, then name ascending. HashMap order never reaches the output.
fn rank(rows: &mut [(String, usize)]) {
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
}

/// What the command line asked for.
pub struct Config {
    pub path: String,
    pub top: usize,
    pub min_count: usize,
}

/// Read a positive whole number for `flag`, or say what was wrong.
fn positive(flag: &str, value: Option<&String>) -> Result<usize, String> {
    let value = value.ok_or_else(|| format!("{flag} needs a value"))?;
    match value.parse::<usize>() {
        Ok(n) if n > 0 => Ok(n),
        _ => Err(format!("{flag} needs a positive whole number, got {value}")),
    }
}

/// Read the arguments after the program name: `FILE [--top N] [--min-count M]`.
pub fn parse_args(args: &[String]) -> Result<Config, String> {
    let mut args = args.iter();
    let path = match args.next() {
        None => return Err(String::from("missing file path")),
        Some(first) if first.starts_with("--") => {
            return Err(format!("expected a file path first, found {first}"));
        }
        Some(first) => first.clone(),
    };
    let mut top = 5;
    let mut min_count = 1;
    let mut seen_top = false;
    let mut seen_min = false;
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--top" if !seen_top => {
                top = positive("--top", args.next())?;
                seen_top = true;
            }
            "--min-count" if !seen_min => {
                min_count = positive("--min-count", args.next())?;
                seen_min = true;
            }
            other => return Err(format!("unexpected argument {other}")),
        }
    }
    Ok(Config {
        path,
        top,
        min_count,
    })
}

/// Turn a report into the text to print: one header line, then at most `top` rows.
pub fn render(report: &Report, top: usize) -> String {
    render_min(report, top, 1)
}

/// Like `render`, but only rows seen at least `min_count` times. Totals are unchanged.
pub fn render_min(report: &Report, top: usize, min_count: usize) -> String {
    let mut out = format!("total={} distinct={}\n", report.total, report.distinct);
    let kept = report.rows.iter().filter(|(_, count)| *count >= min_count);
    for (token, count) in kept.take(top) {
        out.push_str(&format!("{token} {count}\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One analyze case: text, total, distinct, expected rows.
    type CountCase<'a> = (&'a str, usize, usize, &'a [(&'a str, usize)]);
    /// One parse_args case: arguments, expected (path, top) or a refusal.
    type ArgCase<'a> = (&'a [&'a str], Option<(&'a str, usize)>);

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
    fn rank_puts_tied_rows_in_ascending_name_order() {
        let mut rows = vec![(String::from("rust"), 2), (String::from("go"), 2)];
        rank(&mut rows);
        assert_eq!(rows[0].0, "go");
        assert_eq!(rows[1].0, "rust");
    }

    #[test]
    fn a_limit_larger_than_the_rows_prints_every_row() {
        let report = analyze("a b");
        assert_eq!(render(&report, 100), "total=2 distinct=2\na 1\nb 1\n");
    }

    #[test]
    fn normalisation_and_counts_table() {
        let cases: [CountCase; 5] = [
            ("", 0, 0, &[]),
            ("Rust rust RUST!", 3, 2, &[("rust", 2), ("rust!", 1)]),
            ("CAFÉ café", 2, 1, &[("café", 2)]),
            ("go rust", 2, 2, &[("go", 1), ("rust", 1)]),
            ("b a b", 3, 2, &[("b", 2), ("a", 1)]),
        ];
        for (text, total, distinct, rows) in cases {
            let report = analyze(text);
            assert_eq!(report.total, total, "total for {text:?}");
            assert_eq!(report.distinct, distinct, "distinct for {text:?}");
            let want: Vec<(String, usize)> =
                rows.iter().map(|(t, n)| (t.to_string(), *n)).collect();
            assert_eq!(report.rows, want, "rows for {text:?}");
        }
    }

    #[test]
    fn parse_args_table() {
        let cases: [ArgCase; 12] = [
            (&["comments.txt"], Some(("comments.txt", 5))),
            (&["comments.txt", "--top", "2"], Some(("comments.txt", 2))),
            (&[], None),
            (&["comments.txt", "--top"], None),
            (&["comments.txt", "--top", "0"], None),
            (&["comments.txt", "--top", "x"], None),
            (&["comments.txt", "--top", "2", "extra"], None),
            (&["comments.txt", "--verbose"], None),
            (&["--top", "2", "comments.txt"], None),
            (
                &["comments.txt", "--min-count", "3"],
                Some(("comments.txt", 5)),
            ),
            (&["comments.txt", "--min-count", "0"], None),
            (&["comments.txt", "--top", "2", "--top", "3"], None),
        ];
        for (args, want) in cases {
            let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
            let got = parse_args(&args).ok().map(|c| (c.path, c.top));
            let want = want.map(|(p, n)| (p.to_string(), n));
            assert_eq!(got, want, "args: {args:?}");
        }
    }
}
