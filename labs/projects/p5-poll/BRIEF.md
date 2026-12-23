# Project 5: Session poll

Attendees vote for a session by typing a topic on each line of a text file. The organiser needs totals they can trust and a rule for ties that gives the same answer every time.

Build `poll`, a small program that reads one ballot file and prints a report. Allow about 3.5 hours of independent practice.

## What the program must do

- `poll FILE` reads the file and prints a report: a header line, then one row per topic that has votes.
- The valid topics are `rust`, `go` and `python`. A line is trimmed and lowercased before it is checked. A blank line is skipped. Any other line adds one to the unknown count.
- The header is `valid=<votes> unknown=<unknown lines>`. Each row is `<topic> <count>`.
- Rows go in this order: count from high to low, then topic name from A to Z. The order never depends on how a hash map happens to store its keys.
- A missing file prints a message that names the path on standard error and ends with status `1`. A call with no file ends with status `2`. A file with no votes prints only the header and ends with status `0`.

## What you hand in

1. **The tally.** A pure function from text to counts, with no file access in it.
2. **A tie test.** A test where two topics have the same count. It shows the topic that comes first in the alphabet is listed first.
3. **An unknown-topic count.** A test where a misspelled topic and a blank line are handled differently: the first is counted as unknown, the second is skipped.
4. **Matching loop and iterator results.** Write the ranking once as a loop and once as an iterator pipeline. A test feeds both the same ballots and compares the complete ordered results.
5. **A shared report.** The report is rendered by one generic function that works for any type that keeps a small `Summary` contract: a title line and a list of rows. A second report type, supplied for you, uses the same function.

## Check yourself

- `cargo test` passes, and you can name the test that would fail if you removed the sort.
- For the ballots `Rust`, `GO`, `Rust`, an empty line and `pythn`, the report is `valid=3 unknown=1`, `rust 2`, `go 1`.
- For the ballots `go`, `rust`, `Go`, `rust`, the rows are `go 2` then `rust 2`.
- Run the program ten times on the tie file. The ten outputs are the same.

Reference data is in `data/`. A finished program is in `solution/`. Try the brief first.
