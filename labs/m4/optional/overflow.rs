fn main() {
    // The count of command-line arguments is 1 here, but the compiler cannot know that.
    let one: u8 = std::env::args().count() as u8;
    let seats: u8 = 255;
    let next = seats + one;
    println!("next seat number: {next}");
}
