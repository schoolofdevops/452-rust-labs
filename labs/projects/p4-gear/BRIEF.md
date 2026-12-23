# Project 4: Equipment register

**Time:** about 2.5 hours of independent practice.

The meetup lends microphones and adapters. Lena wants a register Lena can trust: an item is lent to one person at a time, a second request is refused with a reason, and a return makes the item lendable again. Whatever the program refuses, it must leave exactly as it was.

## What you build

Starting from your finished `gear` program, write down how one item moves between states, then prove it with tests.

1. A **state transition table**: one row for each pair of (current status, action), and what happens.
2. **Tests** for four cases: a valid loan, a duplicate request, a missing ID and a return.
3. A one-paragraph note: which failure is an ordinary search result (`Option`) and which one prevents an operation (`Result`).

## State transition table to complete

The first rows are filled in. Complete the empty cells yourself, then check each row against a test.

| Status before | Action | Result returned | Status after |
|---|---|---|---|
| Available | lend to `Priya` | `Ok(())` | OnLoan(Priya) |
| Available | lend to `   ` (blank) | `Err(EmptyName)` | Available |
| OnLoan(Priya) | lend to `Tomas` | | |
| OnLoan(Priya) | give back | | |
| Available | give back | | |
| Maintenance | lend to `Priya` | | |
| Maintenance | give back | | |
| (no such item) | lend or give back | | (nothing changes) |

## Rules

- `lend` checks in this order: unknown ID, blank borrower name, item not available.
- A rejected call changes nothing, including the original borrower's name.
- Give back on an item that is not on loan is `Unavailable`.
- Use the signatures from the module: `lend(items: &mut [Item], id: u32, borrower: &str) -> Result<(), LoanError>` and `give_back(items: &mut [Item], id: u32) -> Result<(), LoanError>`.

## Done when

`cargo test` passes with at least four tests (valid loan, duplicate request, missing ID, return), every row of your table has a matching test or a sentence saying why not, and no test uses `unwrap` to hide a failure you did not expect.
