use std::collections::HashMap;
use std::process::ExitCode;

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

// Rows come from the TOPICS list, not from the map, so the order never changes.
// Proper ranking by count is the next module's job.
fn report(tally: &Tally) -> String {
    let valid: u32 = tally.counts.values().sum();
    let mut out = format!("valid={valid} unknown={}\n", tally.unknown);
    for topic in TOPICS {
        if let Some(count) = tally.counts.get(topic) {
            out.push_str(&format!("{topic} {count}\n"));
        }
    }
    out
}

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("poll: no file given");
        eprintln!("usage: poll FILE");
        return ExitCode::from(2);
    };
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            print!("{}", report(&tally(&text)));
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
        assert_eq!(report(&t), "valid=4 unknown=1\nrust 2\ngo 1\npython 1\n");
    }

    #[test]
    fn report_for_no_votes_has_only_the_header() {
        assert_eq!(report(&tally("")), "valid=0 unknown=0\n");
    }
}
