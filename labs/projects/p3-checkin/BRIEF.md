# Project 3: a check-in program that shows, corrects and admits a guest

Kofi runs the door. A guest has a ticket and a name. Your program must show the ticket, fix a typo in it, print the first name for the badge, and admit the guest exactly once.

## What the program does

1. It holds the ticket text `A1` and the holder name `Zoë Brandt`, each owned by one variable.
2. It shows the ticket, corrects it to `A17` in place, and shows it again.
3. It prints the badge name, the first word of the holder name, for a `String` and for a literal. An empty name gives nothing, and `Zoë` stays whole.
4. It admits the ticket once. After that the ticket is gone.

## What to hand in

Before you write code, draw each variable on paper and mark, at every line, who owns the text and which operations are legal. Then defend, in one sentence each:

- one **move** (where does the owner change, and what can you no longer do);
- one **shared borrow** (who reads, and what must not change meanwhile);
- one **exclusive borrow** (who edits, and who must wait).

The finished program uses `display(&str)`, `correct(&mut String, &str)`, `redeem(String)` and `first_word(&str) -> &str`, has no clone, and passes its tests.
