// The two reports as one enum instead of a trait.
enum Report {
    Poll { valid: u32, unknown: u32, rows: Vec<(String, u32)> },
    Loan { rows: Vec<(String, u32)> },
}

fn render(report: &Report) -> String {
    let (title, rows) = match report {
        Report::Poll { valid, unknown, rows } => (format!("valid={valid} unknown={unknown}"), rows),
        Report::Loan { rows } => {
            let lends: u32 = rows.iter().map(|(_, count)| *count).sum();
            (format!("items={} lends={lends}", rows.len()), rows)
        }
    };
    let mut out = format!("{title}\n");
    for (name, count) in rows {
        out.push_str(&format!("{name} {count}\n"));
    }
    out
}

fn main() {
    let poll = Report::Poll {
        valid: 3,
        unknown: 1,
        rows: vec![("rust".to_string(), 2), ("go".to_string(), 1)],
    };
    let loan = Report::Loan {
        rows: vec![("adapter".to_string(), 4), ("mic".to_string(), 2)],
    };
    print!("{}", render(&poll));
    print!("{}", render(&loan));
}
