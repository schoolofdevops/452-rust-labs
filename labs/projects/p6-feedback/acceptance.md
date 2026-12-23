# Acceptance cases for `feedback`

| Input or action | Expected |
|---|---|
| `comments.txt` with `More labs` and `more Rust labs`, `--top 2` | `total=5 distinct=3`, `labs 2`, `more 2`; status `0` |
| Empty file, or whitespace only | `total=0 distinct=0`, no rows; status `0` |
| `Rust rust RUST!` | `total=3 distinct=2`, `rust 2`, `rust! 1` |
| `go rust` with `--top 1` | `total=2 distinct=2`, `go 1` |
| `CAFÉ café` with `--top 8` | `total=2 distinct=1`, `café 2` |
| `--top 0`, `--top x`, no path | Usage message on standard error; status `2`; no panic |
| Missing file, invalid UTF-8 | Message naming the path on standard error; status `1`; no panic |

Row order is always count descending, then token ascending in Rust's string order. Standard output stays empty when a run fails.
