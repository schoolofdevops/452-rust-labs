# Hints for Project 2

**Hint 1.** With a bill of `total` and `people`, every person pays `total / people`. The `total % people` units left over go one each to the first people. Person at position `p` (counting from 0) pays one extra when `p < total % people`.

**Hint 2.** To ask until the answer is good, put the question inside `loop` and leave it with `break value` only for an acceptable answer. Put the zero case before the general number case in the `match`, and make end-of-input `return` from `main` so the status is 0.
