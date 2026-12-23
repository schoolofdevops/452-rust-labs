use std::collections::HashMap;
use std::process::ExitCode;

mod loan_report;
use loan_report::LoanReport;

// The three topics a vote may name, in the fixed order the report prints them.
const TOPICS: [&str; 3] = ["rust", "go", "python"];

struct Tally {
    counts: HashMap<String, u32>,
    unknown: u32,
}

// Pure: text in, counts out. No file access here.
fn tally(text: &str) -> Tally {
    let mut counts: HashMap<String, u32> = HashMap::new();
    let mut unknown = 0;
    for line in text.lines() {
        let entry = line.trim().to_lowercase();
        if entry.is_empty() {
            continue;
        }
        if TOPICS.contains(&entry.as_str()) {
            *counts.entry(entry).or_insert(0) += 1;
        } else {
            unknown += 1;
        }
    }
    Tally { counts, unknown }
}

// The loop version, written first. Walk the map, keep topics that have votes, sort.
// Only the tests call it, so the compiler would warn that it is unused.
#[allow(dead_code)]
fn ranked_loop(tally: &Tally) -> Vec<(String, u32)> {
    let mut rows = Vec::new();
    for (topic, count) in &tally.counts {
        if *count > 0 {
            rows.push((topic.clone(), *count));
        }
    }
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    rows
}

// The same result as a pipeline: filter, map, collect, then sort.
fn ranked(tally: &Tally) -> Vec<(String, u32)> {
    let mut rows: Vec<(String, u32)> = tally
        .counts
        .iter()
        .filter(|(_, count)| **count > 0)
        .map(|(topic, count)| (topic.clone(), *count))
        .collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    rows
}

// The contract both reports sign: a one-line title and rows in the course order.
trait Summary {
    fn title(&self) -> String;
    fn rows(&self) -> Vec<(String, u32)>;
}

impl Summary for Tally {
    fn title(&self) -> String {
        let valid: u32 = self.counts.values().sum();
        format!("valid={valid} unknown={}", self.unknown)
    }

    fn rows(&self) -> Vec<(String, u32)> {
        ranked(self)
    }
}

impl Summary for LoanReport {
    fn title(&self) -> String {
        let lends: u32 = self.items.iter().map(|(_, count)| *count).sum();
        format!("items={} lends={lends}", self.items.len())
    }

    fn rows(&self) -> Vec<(String, u32)> {
        self.items.clone()
    }
}

// One header-and-rows function for every report that keeps the contract.
fn render<T: Summary>(report: &T) -> String {
    let mut out = format!("{}\n", report.title());
    for (name, count) in report.rows() {
        out.push_str(&format!("{name} {count}\n"));
    }
    out
}

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("poll: no file given");
        eprintln!("usage: poll FILE");
        return ExitCode::from(2);
    };
    if path == "--loans" {
        print!("{}", render(&LoanReport::sample()));
        return ExitCode::SUCCESS;
    }
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            print!("{}", render(&tally(&text)));
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("poll: cannot read {path}: {error}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_the_ballot_file_example() {
        let t = tally("Rust\nGO\nRust\n\npythn\n");
        assert_eq!(t.counts.get("rust"), Some(&2));
        assert_eq!(t.counts.get("go"), Some(&1));
        assert_eq!(t.unknown, 1);
    }

    #[test]
    fn empty_text_has_no_votes() {
        let t = tally("");
        assert!(t.counts.is_empty());
        assert_eq!(t.unknown, 0);
    }

    #[test]
    fn blank_lines_are_skipped_not_unknown() {
        let t = tally("\n   \n\t\n");
        assert!(t.counts.is_empty());
        assert_eq!(t.unknown, 0);
    }

    #[test]
    fn spaces_and_capitals_are_ignored() {
        let t = tally("  Python  \nPYTHON\n");
        assert_eq!(t.counts.get("python"), Some(&2));
    }

    #[test]
    fn unknown_words_are_counted_but_not_stored() {
        let t = tally("java\nrust\nrusty\n");
        assert_eq!(t.unknown, 2);
        assert_eq!(t.counts.len(), 1);
    }

    #[test]
    fn report_uses_a_fixed_order() {
        let t = tally("python\ngo\nrust\nrust\nnope\n");
        assert_eq!(render(&t), "valid=4 unknown=1\nrust 2\ngo 1\npython 1\n");
    }

    #[test]
    fn report_for_no_votes_has_only_the_header() {
        assert_eq!(render(&tally("")), "valid=0 unknown=0\n");
    }

    #[test]
    fn render_poll_report() {
        assert_eq!(render(&tally(BALLOTS)), "valid=3 unknown=1\nrust 2\ngo 1\n");
    }

    #[test]
    fn render_loan_report() {
        assert_eq!(
            render(&LoanReport::sample()),
            "items=4 lends=9\nadapter 4\nclicker 2\nmic 2\ntripod 1\n"
        );
    }

    const BALLOTS: &str = "Rust\nGO\nRust\n\npythn\n";
    const TIE: &str = "go\nrust\nGo\nrust\n";

    fn row(topic: &str, count: u32) -> (String, u32) {
        (topic.to_string(), count)
    }

    #[test]
    fn loop_ranks_by_count() {
        assert_eq!(
            ranked_loop(&tally(BALLOTS)),
            vec![row("rust", 2), row("go", 1)]
        );
    }

    #[test]
    fn loop_breaks_a_tie_by_topic() {
        assert_eq!(ranked_loop(&tally(TIE)), vec![row("go", 2), row("rust", 2)]);
    }

    #[test]
    fn loop_of_no_votes_is_empty() {
        assert!(ranked_loop(&tally("")).is_empty());
    }

    #[test]
    fn pipeline_breaks_a_tie_by_topic() {
        assert_eq!(ranked(&tally(TIE)), vec![row("go", 2), row("rust", 2)]);
    }

    #[test]
    fn pipeline_matches_loop_on_every_ballot_set() {
        let sets = [
            BALLOTS,
            TIE,
            "",
            "python\ngo\nrust\nrust\nnope\n",
            "python\ngo\nrust\n",
        ];
        for text in sets {
            let t = tally(text);
            assert_eq!(
                ranked(&t),
                ranked_loop(&t),
                "different results for {text:?}"
            );
        }
    }

    #[test]
    fn report_breaks_a_tie_by_topic() {
        assert_eq!(render(&tally(TIE)), "valid=4 unknown=0\ngo 2\nrust 2\n");
    }
}
