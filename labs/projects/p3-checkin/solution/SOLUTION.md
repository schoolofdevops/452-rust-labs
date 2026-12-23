# Design decision

`first_word` takes `&str`, not `&String`, and returns `&str` borrowed from its input. One signature accepts a literal and a borrowed `String`, allocates nothing, and the returned view cannot outlive the name it came from. The holder name stays a separate `String` so the ticket and the name each have one owner, and `redeem` is the only function that takes ownership.
