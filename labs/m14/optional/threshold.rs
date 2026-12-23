fn main() {
    let counts = [("rust", 5u32), ("go", 2), ("python", 4)];
    let threshold = 3;

    // The closure uses `threshold`, which is defined outside it.
    let popular = |count: &u32| *count >= threshold;

    let names: Vec<&str> = counts
        .iter()
        .filter(|(_, count)| popular(count))
        .map(|(name, _)| *name)
        .collect();
    println!("{names:?}");
}
