# Hints for Project 5

Try for at least twenty minutes before you open a hint.

## Hint 1: the order of the work

Build in four small steps, and run `cargo test` after each one. First `tally`, which takes text and returns counts. Then a loop that turns the counts into a list of rows and sorts it. Then the same list with `iter`, `filter`, `map`, `collect` and `sort_by`. Last, the `Summary` trait. A sort that compares counts and then names needs `b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0))`: the count is flipped so the larger one comes first, the name is not.

## Hint 2: the tie and the trait

If a tie test passes only sometimes, the sort is missing or the rows are taken straight from the hash map. A map gives its keys in any order, so sort every time before you print. For the trait, ask what two reports must agree on. Each can give a title line and its rows, so those two methods are the whole contract. Everything else, such as how a report counts its own total, stays inside its own `impl` block.
