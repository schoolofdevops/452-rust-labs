# Hints for the ticket project

Open one hint at a time. Try again before you open the next.

## Hint 1: getting the second run

You do not need a second program. Open `src/main.rs`, change the number after `let seats =`, save the file, and run `cargo run`. If the old line comes back, you ran the binary directly and forgot to build. `cargo run` builds first, then runs.

## Hint 2: a mistake the compiler cannot find

The compiler checks that the code is valid Rust. It does not check that the code does what you meant. Think of a line you could change that stays valid. Two that work well here: write `seats + price` where you meant `seats * price`, or leave a comment above `main` that says something different from what the program prints. Run each one, read the line it prints, and say who would notice.
