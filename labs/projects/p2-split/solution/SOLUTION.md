# Solution notes

**One design decision: the zero check lives in the retry loop, not in `share`.** `share` assumes a positive group size and divides by it. The place that knows a zero was typed is the question that asked for it, so that question refuses zero and asks again. `share` is never called with zero people.

The cost of that choice shows when the check is missing: a zero is accepted, the range `0..0` is empty, and the program prints nothing at all for that bill instead of failing loudly. The tests cannot see this, because they call `share` directly. Only a run with a zero in the input shows it, which is why `labs/m6/data/bad-input.in` has one.

Other choices: the supplied `read_number` tells invalid input (ask again) from end-of-input (stop), and end-of-input at any prompt returns from `main`, so the status is 0.
