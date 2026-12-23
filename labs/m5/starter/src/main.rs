fn main() {
    let total: u32 = 101;
    let people: u32 = 4;

    let base: u32 = total / people;
    let remainder: u32 = total % people;

    let split: (u32, u32) = (base, remainder);
    let (base_share, left_over) = split;

    println!("base share {base_share}, left over {left_over}");
}
