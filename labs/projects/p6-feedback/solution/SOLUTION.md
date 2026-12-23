# Solution notes: one design decision

**Decision: the library counts and ranks, `main` only reads the file and chooses the exit status.**

`analyze` takes `&str` and returns a `Report` that owns its rows, already fully sorted. `render` borrows the report and a limit and returns a `String`. Neither touches a file or prints, so every acceptance case is a unit test with a string in and a string out, and the binary needs only three integration tests for the parts a function cannot see: standard error, exit status and the file system.

The cost is memory. `analyze` builds a `HashMap<String, usize>` with one owned `String` per distinct token, then moves the entries into a `Vec` to sort them. Borrowing `&str` keys from the input would avoid the copies, but `to_lowercase()` creates a new `String` for each token anyway, so owning is the honest choice. The one remaining `clone` is `first.clone()` in `parse_args`: `Config` must own its path after the arguments are gone, and the cost is one small allocation per run.

The other choice was sorting inside `render`, but then the limit and the order would be tangled and the tie rule could not be tested alone. A private `rank` function holds the rule and has its own test.
