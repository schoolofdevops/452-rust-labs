# Hints

1. Ask of each function: does it only look, does it change, or does it take? Look is `&`, change is `&mut`, take is the plain type. Only `redeem` takes.
2. `first_word` must return a view into its input. Let `split_whitespace` find the word edges and never count bytes yourself.
