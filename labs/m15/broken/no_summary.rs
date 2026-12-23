trait Summary {
    fn title(&self) -> String;
    fn rows(&self) -> Vec<(String, u32)>;
}

fn render<T: Summary>(report: &T) -> String {
    format!("{}\n{}", report.title(), report.rows().len())
}

struct Dice {
    sides: u32,
}

fn main() {
    let dice = Dice { sides: 6 };
    println!("{}", dice.sides);
    // Dice never signed the Summary contract, so this call is refused.
    println!("{}", render(&dice));
}
