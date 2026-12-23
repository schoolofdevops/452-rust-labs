fn main() {
    let soup: f64 = 1.10;
    let main_course: f64 = 2.20;
    let bill = soup + main_course;
    println!("bill {bill}");
    println!("equals 3.30? {}", bill == 3.30);

    let mut tenths: f64 = 0.0;
    for _ in 0..10 {
        tenths += 0.1;
    }
    println!("ten tenths {tenths}");
    println!("equals 1.0? {}", tenths == 1.0);
}
