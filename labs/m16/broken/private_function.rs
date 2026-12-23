// A function without `pub` is private to its module. Calling it from outside fails with E0603.
mod api {
    fn analyze(text: &str) -> usize {
        text.split_whitespace().count()
    }
}

fn main() {
    println!("{}", api::analyze("More labs"));
}
