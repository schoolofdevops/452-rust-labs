use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let path = std::env::args().nth(1).expect("give a file path");
    let reader = BufReader::new(File::open(&path).expect("cannot open file"));
    let (mut valid, mut unknown) = (0, 0);
    for line in reader.lines() {
        let line = line.expect("cannot read line");
        let entry = line.trim().to_lowercase();
        if entry.is_empty() {
            continue;
        }
        if ["rust", "go", "python"].contains(&entry.as_str()) {
            valid += 1;
        } else {
            unknown += 1;
        }
    }
    println!("valid={valid} unknown={unknown}");
}
