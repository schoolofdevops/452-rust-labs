fn base_and_remainder(total: u32, people: u32) -> (u32, u32) {
    (total / people, total % people)
}

fn share(total: u32, people: u32, position: u32) -> u32 {
    let (base, remainder) = base_and_remainder(total, people);
    if position < remainder { base + 1 } else { base }
}

fn main() {
    let bills: [u32; 3] = [101, 2, 100];
    let people: u32 = 4;

    for bill in bills {
        println!("Bill {bill}:");
        for position in 0..people {
            println!("  Person {} pays {}", position + 1, share(bill, people, position));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_person_pays_the_extra_unit() {
        assert_eq!(share(101, 4, 0), 26);
    }

    #[test]
    fn last_person_pays_the_base_share() {
        assert_eq!(share(101, 4, 3), 25);
    }

    #[test]
    fn shares_add_up_to_the_bill() {
        let sum = share(101, 4, 0) + share(101, 4, 1) + share(101, 4, 2) + share(101, 4, 3);
        assert_eq!(sum, 101);
    }

    #[test]
    fn shares_differ_by_at_most_one() {
        let first = share(101, 4, 0);
        let last = share(101, 4, 3);
        assert!(first - last <= 1);
    }
}
