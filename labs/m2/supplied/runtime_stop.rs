fn main() {
    let seats = 4;
    let price: u32 = "two fifty".parse().unwrap();
    let total = seats * price;
    println!("{seats} seats cost {total}");
}
