#[derive(Debug, PartialEq)]
enum Status {
    Available,
    OnLoan(String),
    Maintenance,
}

fn main() {
    let impossible = Status::Available("Priya");
    println!("{:?}", impossible);
    let _ = (Status::OnLoan(String::new()), Status::Maintenance);
}
