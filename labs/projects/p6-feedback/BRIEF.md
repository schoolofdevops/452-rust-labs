# Project brief: a tool that finds the most frequent words in attendee comments

The organiser has a file of comments and wants to know which words appeared most often. Build a local command-line tool called `feedback`. A word count alone cannot tell the organiser whether attendees liked a topic, so say so in your README when you reach M18.

## What the tool does

1. You run it as `feedback FILE [--top N]`. Without `--top`, it shows five rows. If you give `--top`, `N` must be a positive whole number that fits in `usize`. A missing value, an extra argument or an unknown flag is a mistake in how the tool was called, and the tool says so.
2. It reads a small UTF-8 file, splits the text on whitespace and applies Rust's `to_lowercase()` to each token. It keeps punctuation. No other cleaning is needed.
3. It prints the total number of tokens and the number of distinct tokens. Then it prints the rows, most frequent first. When two tokens have the same count, the one that comes first in Rust's string order comes first. It shows at most `N` rows, and the totals still count every token.
4. On success it writes to standard output and ends with status 0. For bad arguments or a file it cannot read, it writes a useful message to standard error and ends with a status that is not 0.

## A complete example

```text
$ feedback comments.txt --top 2
total=5 distinct=3
labs 2
more 2
```

The two lines in `comments.txt` are `More labs` and `more Rust labs`. The word `rust` counts in the totals even though it falls below the cutoff.

## How the three modules fit

- M16 builds the library function that analyses a string, and the function that turns the result into text. This is where you split the work.
- M17 adds argument parsing, exit statuses and tests.
- M18 checks, formats and releases the tool, and adds one new option on your own.

The cases the finished tool must pass are in `acceptance.md`.

## Marking guide

| Criterion | Points | Evidence to look for |
|---|---|---|
| Behaviour | 30 | Correct totals, ordering, ties and limits on unfamiliar input. |
| Rust design | 20 | A clear explanation of what is owned, what is borrowed and where memory allocation is useful. |
| Error handling | 15 | Bad input and file failures lead to useful messages and consistent exit status. |
| Tests | 15 | Unit and integration coverage, including a regression test and a failing case for the new feature. |
| Release | 10 | Usable README, documented limitations, clean checks and a reproducible build. |
| Independent change | 10 | Threshold works alongside the limit. Learner can describe what changed and why. |

**Completion standard.** Award completion at 75 out of 100 with a successful build, correct sample output, graceful handling of a missing file and an explanation of one ownership decision. A targeted resubmission is allowed.

**Instructor prompt.** "Show me a bug your compiler prevented, a bug your tests caught and a decision neither could make for you."

**The independent change.** Add `--min-count M`, a positive whole number. Filter rows before the limit. Totals stay unchanged. For the example above, `--min-count 3` prints the header alone. Write the test before the code.
