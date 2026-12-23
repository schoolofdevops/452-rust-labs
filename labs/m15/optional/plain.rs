// The same output with a plain function. Nothing else is needed.
fn label(name: &str) -> String {
    format!("topic {name}")
}

fn main() {
    println!("{}", label("rust"));
}
