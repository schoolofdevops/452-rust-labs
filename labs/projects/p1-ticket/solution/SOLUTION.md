# Solution notes: ticket

`solution/` is the package from the lab: `Cargo.toml`, `Cargo.lock` and `src/main.rs`. Run it with `cargo run` inside this folder.

## One design decision: the numbers sit at the top, the arithmetic sits below them

```rust
let seats = 4;
let price = 250;
let total = seats * price;
```

Each input has its own `let` line, and `total` is computed from those names. The reason is the second run. To price a different group you change one number on one line, and nothing else. If the program printed `4 seats cost 1000` from a typed-in `1000`, a new group would mean editing the number in two places, and the two could disagree without any error. With a named `total`, they cannot.

The types are left to Rust (`let seats = 4;`, with no `: u32`). Module 4 explains why Rust picks `i32` here, and the program is small enough that nothing is lost. If you want to say it out loud now, write `let seats: u32 = 4;`. The output is the same.

## What the compiler cannot see

The first line of `src/main.rs` is a comment that still says `3 seats cost 750`. The program prints `4 seats cost 1000`. The compiler ignores comments, so it does not notice that the comment and the output disagree. That is one mistake a compiler could not detect. Another is `seats + price`: it builds, runs, prints `4 seats cost 254`, and only a person who checks the sum against paper catches it.

## The two runs

```text
3 seats cost 750
4 seats cost 1000
```
