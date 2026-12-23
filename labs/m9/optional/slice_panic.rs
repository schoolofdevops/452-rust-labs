fn main() {
    let word = "café";
    let cut = std::env::args().count() + 3;
    println!("cutting at byte {cut}");
    println!("{}", &word[..cut]);
}
