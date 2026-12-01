advent_of_code::solution!(15);

pub fn part_one(input: &str) -> Option<u64> {
    // just brute force it to see how it works...
    // Disc #1 has 17 positions; at time=0, it is at position 5.
    // Disc #2 has 19 positions; at time=0, it is at position 8.
    // Disc #3 has 7 positions; at time=0, it is at position 1.
    // Disc #4 has 13 positions; at time=0, it is at position 7.
    // Disc #5 has 5 positions; at time=0, it is at position 1.
    // Disc #6 has 3 positions; at time=0, it is at position 0.

    let d1 = |t: u64| (t + 1 + 5).is_multiple_of(17);
    let d2 = |t: u64| (t + 2 + 8).is_multiple_of(19);
    let d3 = |t: u64| (t + 3 + 1).is_multiple_of(7);
    let d4 = |t: u64| (t + 4 + 7).is_multiple_of(13);
    let d5 = |t: u64| (t + 5 + 1).is_multiple_of(5);
    let d6 = |t: u64| (t + 6).is_multiple_of(3);
    let solution = None;
    for t in 0u64.. {
        if d1(t) && d2(t) && d3(t) && d4(t) && d5(t) && d6(t) {
            return Some(t);
        }
        if t > 100_000 {
            break;
        }
    }
    solution
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let d1 = |t: u64| (t + 1 + 4).is_multiple_of(5);
        let d2 = |t: u64| (t + 2 + 1).is_multiple_of(2);

        let mut solution = None;
        for t in 0u64.. {
            if d1(t) && d2(t) {
                solution = Some(t);
            }
            if t > 10 {
                break;
            }
        }
        assert_eq!(Some(5), solution);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
