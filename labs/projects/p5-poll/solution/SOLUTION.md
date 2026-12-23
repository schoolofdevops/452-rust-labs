# Solution notes

## One design decision: the trait stops at the title and the rows

`Summary` has two methods, `title` and `rows`, and nothing else. The generic function `render` adds the one thing both reports share, which is the layout: the title on its own line, then one `<name> <count>` row per line.

I kept the sorting out of the trait. Each report promises that its rows arrive already in the course order, count from high to low and then name from A to Z. The poll report gets that from `ranked`. The loan report is supplied in that order. If `render` sorted again, a report that wanted a different order could not have it, and a bug in one report's order would be hidden by a second sort.

What this costs: nothing stops a new report from returning unsorted rows. The tests for `render` check the text of both reports, so a report that breaks the promise fails a test and not the reader.

I also kept `ranked_loop` next to `ranked`, with a test that compares them on five ballot sets. It is dead code outside the tests, and that is the point: it is the plain version the pipeline has to match.
