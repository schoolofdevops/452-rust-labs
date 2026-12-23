# Project brief: a program that prints what a group of tickets costs

Nadia sells meetup tickets. Before sales open, Nadia wants to be sure the total on the screen is right: seats times price. You have already written this program in two places, first in your browser and then as a Cargo package called `ticket` on your own machine. This project asks you to hand it in with proof.

## What you hand in

1. **The source.** Your `src/main.rs`, the whole file.
2. **Two correct runs.** Two different groups, each shown as the line the program printed. For example `3 seats cost 750` and `4 seats cost 1000`. To get the second run you edit one number and build again. Paste the output of `cargo run` for each, or the output of running the binary directly after a build.
3. **A short explanation, in your own words, of what Cargo did.** Say what `cargo new` made, and what happened between your edit and the new line on the screen. Name the three commands you used (`cargo check`, `cargo build`, `cargo run`) and say what each one leaves on disk.
4. **One mistake a compiler could not detect.** Describe a change that still builds and runs, and still prints a line, but prints the wrong answer or a wrong claim. Say how a person would find it.

## How to know you are done

- Your program builds with no warnings and prints one line.
- Both runs are copied from a real terminal, not typed by hand.
- Your explanation of Cargo mentions the folder `target` and the file `Cargo.toml` by name.
- Your wrong-but-compiles example is something you tried, not something you read.

## Time

About one hour of independent practice. The lab already gave you every command. If you get stuck, `hints.md` has two hints, and `solution/` has a finished package with a note on one decision.

## What this prepares

The next Part starts a new package, `split`. You will use the same commands there, so the steps in this project are the ones you will repeat.
