fn main() {
    let topics = ["rust", "go", "python"];
    let lengths = topics.iter().map(|topic| {
        println!("measuring {topic}");
        topic.len()
    });
    println!("pipeline built");
    let all: Vec<usize> = lengths.collect();
    println!("collected {all:?}");
}
