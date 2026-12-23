use std::collections::HashMap;

struct Tally {
    counts: HashMap<String, u32>,
    unknown: u32,
}

// TODO Part B: count the valid votes and the unknown entries.
fn tally(_text: &str) -> Tally {
    todo!("write tally")
}

// TODO Part C: header line, then one row per topic that has votes.
fn report(_tally: &Tally) -> String {
    todo!("write report")
}

fn main() {
    // TODO Part D: read the file named on the command line and print the report.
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
