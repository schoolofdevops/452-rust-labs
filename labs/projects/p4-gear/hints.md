# Hints for Project 4

## Hint 1: when a rejection changes the data

Read the order of the checks in `lend` once more. If any line that changes `item.status` runs before the last `return Err(...)`, a rejected call can leave a trace. Make all three checks first, change the status last, then return `Ok(())`. A test that lends twice and then reads the first borrower's name catches this.

## Hint 2: filling the table

Do not guess a cell. Write the test for the row first, run `cargo test`, and copy what the test proves into the table. For the `Maintenance` rows ask: is the item `Available`, and is it `OnLoan`? Neither, so both actions return `Unavailable`.
