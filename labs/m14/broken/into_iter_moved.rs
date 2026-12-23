fn main() {
    let votes = vec![String::from("rust"), String::from("go")];
    for vote in votes.into_iter() {
        println!("took {vote}");
    }
    // into_iter() took the whole vector, so this later use is refused.
    println!("{votes:?}");
}
