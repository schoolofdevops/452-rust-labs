fn base_and_remainder(total: u32, people: u32) -> (u32, u32) {
    (total / people, total % people)
}

fn share(total: u32, people: u32, position: u32) -> u32 {
    let (base, remainder) = base_and_remainder(total, people);
    if position < remainder { base + 1 } else { base }
}

fn shares(total: u32, people: u32) -> Vec<u32> {
    if people == 0 {
        return Vec::new();
    }
    (0..people).map(|p| share(total, people, p)).collect()
}

fn main() {
    println!("{:?}", shares(101, 4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_and_remainder_of_101_among_4() {
        assert_eq!(base_and_remainder(101, 4), (25, 1));
    }

    #[test]
    fn shares_add_up_to_the_total() {
        assert_eq!(shares(101, 4).iter().sum::<u32>(), 101);
    }

    #[test]
    fn shares_differ_by_at_most_one() {
        let s = shares(101, 4);
        let most = s.iter().max().unwrap();
        let least = s.iter().min().unwrap();
        assert!(most - least <= 1);
        assert_eq!(s, vec![26, 25, 25, 25]);
    }

    #[test]
    fn zero_people_gives_no_shares() {
        assert!(shares(101, 0).is_empty());
    }
}
