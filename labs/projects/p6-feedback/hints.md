# Hints for the feedback tool

Read one hint, try again, and only then read the next.

## Hint 1

Split the work into three small pieces, and test each one on its own: counting tokens (a pure function that takes text and returns numbers), reading the arguments (a pure function that takes a list of strings and returns a result), and printing (a function that turns a report into one string). The `main` function only joins them and chooses the exit status: 0 for a report, 1 when the file cannot be read, 2 when the command was called wrongly.

## Hint 2

Ties and the limit are where wrong answers hide. Sort by count descending, then by token ascending, in one `sort_by` with `then_with`. Never print in `HashMap` order. Count the totals before you cut the list at `N`, so that the totals stay the same whatever `--top` says. For the release, run `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test` and fix what they report before you build with `--release`.
