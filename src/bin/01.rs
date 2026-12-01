advent_of_code::solution!(1);

fn parse_counts(input: &str) -> [usize; 1000] {
    let mut counts = [0; 1000];

    for line in input.lines() {
        let Ok(id) = line.parse::<usize>() else {
            continue;
        };
        counts[id] += 1;
    }

    counts
}

#[must_use]
pub fn part_one(input: &str) -> Option<usize> {
    let counts = parse_counts(input);

    let mut one = (None, 0);
    let mut two = (None, 0);
    let mut three = (None, 0);

    for (ix, count) in counts.iter().enumerate() {
        if *count > one.1 {
            three = two;
            two = one;
            one = (Some(ix), *count);
            continue;
        }

        if *count > two.1 {
            three = two;
            two = (Some(ix), *count);
            continue;
        }

        if *count > three.1 {
            three = (Some(ix), *count);
        }
    }

    let one = one.0?;
    let two = two.0?;
    let three = three.0?;

    Some(one * two * three)
}

#[must_use]
pub fn part_two(input: &str) -> Option<usize> {
    let counts = parse_counts(input);

    let mut one = (None, usize::MAX);
    let mut two = (None, usize::MAX);
    let mut three = (None, usize::MAX);

    for (ix, count) in counts.iter().enumerate() {
        if *count == 0 {
            continue;
        }

        if *count < one.1 {
            three = two;
            two = one;
            one = (Some(ix), *count);
            continue;
        }

        if *count < two.1 {
            three = two;
            two = (Some(ix), *count);
            continue;
        }

        if *count < three.1 {
            three = (Some(ix), *count);
        }
    }

    let one = one.0?;
    let two = two.0?;
    let three = three.0?;

    Some(one * two * three)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example_counts() -> [usize; 1000] {
        let mut counts = [0; 1000];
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
