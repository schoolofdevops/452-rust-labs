fn base_and_remainder(total: u32, people: u32) -> (u32, u32) {
    (total / people, total % people)
}

fn share(total: u32, people: u32, position: u32) -> u32 {
    let (base, remainder) = base_and_remainder(total, people);
    if position < remainder { base + 1 } else { base }
}

fn main() {
    let total: u32 = 101;
    let people: u32 = 4;

    if people == 0 {
        println!("People must be at least 1.");
        return;
    }

    println!("Person 1 pays {}", share(total, people, 0));
    println!("Person 2 pays {}", share(total, people, 1));
    println!("Person 3 pays {}", share(total, people, 2));
    println!("Person 4 pays {}", share(total, people, 3));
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

    #[test]
    fn two_units_among_five_people() {
        assert_eq!(share(2, 5, 0), 1);
        assert_eq!(share(2, 5, 1), 1);
        assert_eq!(share(2, 5, 2), 0);
        assert_eq!(share(2, 5, 4), 0);
    }

    #[test]
    fn exact_split_has_no_extra_unit() {
        assert_eq!(share(100, 4, 0), 25);
        assert_eq!(share(100, 4, 3), 25);
    }
}
