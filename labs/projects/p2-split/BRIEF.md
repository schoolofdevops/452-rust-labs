# Project 2 — Split a bill fairly

Lena and friends share a restaurant bill in whole units. Write a program that asks for the bill and the number of people, then says what each person pays. Nobody may pay more than one unit above anybody else, and the shares must add up to the bill exactly.

Allow about 2 hours. Write the arithmetic yourself before you look at the solution.

## What the program does

1. It prints the prompt `Bill: ` and reads a whole number, then prints the prompt `People: ` and reads a whole number. Prompts are flushed before reading.
2. Text, or a blank line, prints `Please enter a whole number.` and asks the same question again.
3. Zero people prints `People must be at least 1.` and asks again.
4. It prints one line per person, counted from 1: `Person 1 pays 26`. The first people pay the extra unit.
5. It then asks for the next bill. End-of-input at any prompt ends the program with status 0.

## Sample

Input (one value per line): `101`, `4`, `2`, `5`.

Expected output:

```text
Bill: People: Person 1 pays 26
Person 2 pays 25
Person 3 pays 25
Person 4 pays 25
Bill: People: Person 1 pays 1
Person 2 pays 1
Person 3 pays 0
Person 4 pays 0
Person 5 pays 0
Bill: 
```

## Show your work

- A `share(total, people, position)` function, with tests for both fairness rules: the shares add up to the bill, and any two shares differ by at most one.
- Run your program with input from a file and compare with the sample.
