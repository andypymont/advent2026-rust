use std::cmp::Ordering;

advent_of_code::solution!(1);

const MAX_ID: usize = 999;
type Counts = [usize; MAX_ID + 1];

fn parse_counts(input: &str) -> Counts {
    let mut counts = [0; MAX_ID + 1];

    for line in input.lines() {
        let Ok(id) = line.parse::<usize>() else {
            continue;
        };
        counts[id] += 1;
    }

    counts
}

fn product_of_best_three(counts: &Counts, comparison: Ordering) -> Option<usize> {
    let init = match comparison {
        Ordering::Less => usize::MAX,
        _ => 0,
    };

    let ((one, _), (two, _), (three, _)) = counts.iter().enumerate().fold(
        ((None, init), (None, init), (None, init)),
        |(one, two, three), (ix, count)| {
            let new = (Some(ix), *count);

            if *count == 0 {
                (one, two, three)
            } else if count.cmp(&one.1) == comparison {
                (new, one, two)
            } else if count.cmp(&two.1) == comparison {
                (one, new, two)
            } else if count.cmp(&three.1) == comparison {
                (one, two, new)
            } else {
                (one, two, three)
            }
        },
    );

    one.and_then(|a| two.and_then(|b| three.map(|c| a * b * c)))
}

#[must_use]
pub fn part_one(input: &str) -> Option<usize> {
    product_of_best_three(&parse_counts(input), Ordering::Greater)
}

#[must_use]
pub fn part_two(input: &str) -> Option<usize> {
    product_of_best_three(&parse_counts(input), Ordering::Less)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example_counts() -> Counts {
        let mut counts = [0; MAX_ID + 1];
        counts[43] = 5;
        counts[45] = 2;
        counts[55] = 1;
        counts[57] = 6;
        counts[76] = 4;
        counts[78] = 3;
        counts
    }

    #[test]
    fn test_counts() {
        assert_eq!(
            parse_counts(&advent_of_code::template::read_file("examples", DAY)),
            example_counts(),
        );
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
