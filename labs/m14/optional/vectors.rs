fn main() {
    let mut votes = vec![String::from("rust"), String::from("go")];

    for vote in votes.iter() {
        println!("read {vote}");
    }
    for vote in votes.iter_mut() {
        vote.push('!');
    }
    println!("after iter_mut: {votes:?}");

    for vote in votes.into_iter() {
        println!("took {vote}");
    }
}
