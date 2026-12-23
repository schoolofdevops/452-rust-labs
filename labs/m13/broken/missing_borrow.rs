use std::collections::HashMap;

fn main() {
    let mut counts: HashMap<String, u32> = HashMap::new();
    let word = String::from("rust");
    *counts.entry(word).or_insert(0) += 1;
    // entry() took ownership of `word`, so this later use is refused.
    println!("{word}");
}
