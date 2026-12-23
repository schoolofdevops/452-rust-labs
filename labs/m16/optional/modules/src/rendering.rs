use crate::Report;

/// Format a report: one header line, then at most `top` rows.
pub fn render(report: &Report, top: usize) -> String {
    let mut out = format!("total={} distinct={}\n", report.total, report.distinct);
    for (token, count) in report.rows.iter().take(top) {
        out.push_str(&format!("{token} {count}\n"));
    }
    out
}
