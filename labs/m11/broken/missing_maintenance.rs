enum Status {
    Available,
    OnLoan(String),
    Maintenance,
}

fn status_text(status: &Status) -> String {
    match status {
        Status::Available => String::from("available"),
        Status::OnLoan(name) => format!("on loan to {name}"),
    }
}

fn main() {
    println!("{}", status_text(&Status::Maintenance));
}
