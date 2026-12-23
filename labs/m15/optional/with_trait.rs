// One type, one trait, one generic function. Count what this costs.
trait Label {
    fn label(&self) -> String;
}

struct Topic {
    name: String,
}

impl Label for Topic {
    fn label(&self) -> String {
        format!("topic {}", self.name)
    }
}

fn show<T: Label>(item: &T) -> String {
    item.label()
}

fn main() {
    let topic = Topic {
        name: "rust".to_string(),
    };
    println!("{}", show(&topic));
}
