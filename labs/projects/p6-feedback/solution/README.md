# feedback

Counts the most frequent words in a text file of comments.

## Usage

```text
feedback FILE [--top N]
```

- `FILE` is the first argument: a UTF-8 text file.
- `--top N` limits the rows shown. `N` is a positive whole number that fits in `usize`. The default is 5.

Example, with the sample file in this folder:

```text
$ feedback comments.txt --top 2
total=5 distinct=3
labs 2
more 2
```

The first line gives the total number of tokens and the number of distinct tokens. Then come at most `N` rows of `<token> <count>`, most frequent first. Tokens with the same count are in ascending string order.

## Build and run

```text
cargo build --release
./target/release/feedback comments.txt --top 2
```

On Windows PowerShell, run `.\target\release\feedback.exe comments.txt --top 2`.

## What counts as a token

- The text is split on whitespace.
- Each token goes through Rust's `to_lowercase()`.
- Punctuation stays: `rust` and `rust!` are two tokens.
- Nothing else is cleaned: no stemming, no stop-word list.

## Input limits

- The file must be valid UTF-8. Anything else ends the run with status 1.
- The whole file is read into memory, so a very large file needs that much memory.
- The tool counts words. It cannot say whether the attendees liked a topic.

## Exit status

| Status | Meaning |
|---|---|
| 0 | A report was printed (an empty file gives `total=0 distinct=0`) |
| 1 | The file is missing or is not valid UTF-8; the message names the path |
| 2 | The command line was wrong: no file, `--top 0`, `--top x`, a missing value, an extra argument, an unknown flag |

## Tests

`cargo test` runs the unit tests, the integration tests and the documentation example.
