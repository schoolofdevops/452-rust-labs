# Solution notes: Project 4

The finished program is the `gear` package from the end of the module (`cargo test` shows 11 passing tests).

## One design decision: all checks first, one change last

`lend` runs its three checks in a fixed order (unknown ID, blank name, item not available) and only after all of them pass does it write `item.status`. Because the single write is the last line before `Ok(())`, a rejected call cannot have changed anything, and no "undo" code is needed. The tests read the status back after every rejection to prove it.

A second choice: `find` returns `Option` (a missing item is an ordinary answer for a search), while `find_mut` returns `Result` (a missing item stops a lend or a return). The `?` in `lend` and `give_back` passes that error straight to the caller, and only `main` decides what to print.

## Transition table

| Status before | Action | Result returned | Status after |
|---|---|---|---|
| Available | lend to Priya | `Ok(())` | OnLoan(Priya) |
| Available | lend to blank | `Err(EmptyName)` | Available |
| OnLoan(Priya) | lend to Tomas | `Err(Unavailable(id))` | OnLoan(Priya) |
| OnLoan(Priya) | give back | `Ok(())` | Available |
| Available | give back | `Err(Unavailable(id))` | Available |
| Maintenance | lend to Priya | `Err(Unavailable(id))` | Maintenance |
| Maintenance | give back | `Err(Unavailable(id))` | Maintenance |
| (no such item) | lend or give back | `Err(UnknownItem(id))` | nothing changes |
