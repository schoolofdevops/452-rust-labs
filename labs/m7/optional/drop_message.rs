struct Pass {
    id: String,
}

impl Drop for Pass {
    fn drop(&mut self) {
        println!("dropping {}", self.id);
    }
}

fn redeem(pass: Pass) {
    println!("Admitted {}", pass.id);
}

fn main() {
    let a = Pass { id: String::from("A17") };
    let b = Pass { id: String::from("B02") };
    println!("start");
    redeem(a);
    println!("back in main");
    let _ = &b;
}
