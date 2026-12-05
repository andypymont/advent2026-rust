advent_of_code::solution!(4);

fn shortest_matching_pattern(barcode: &str) -> usize {
    (1..=barcode.len())
        .find(|length| {
            let mut pattern = vec!['?'; *length];
            barcode.chars().enumerate().all(|(pos, ch)| {
                if ch == '?' {
                    true
                } else if pattern[pos % length] == '?' {
                    pattern[pos % length] = ch;
                    true
                } else {
                    pattern[pos % length] == ch
                }
            })
        })
        .unwrap_or(0)
}

#[must_use]
pub fn part_one(input: &str) -> Option<usize> {
    Some(input.lines().map(shortest_matching_pattern).sum())
}

#[must_use]
pub fn part_two(input: &str) -> Option<usize> {
    Some(shortest_matching_pattern(&input.replace('\n', "")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shortest_matching_pattern() {
        assert_eq!(shortest_matching_pattern("rgbrgbrgbr"), 3);
        assert_eq!(shortest_matching_pattern("?rv"), 2);
        assert_eq!(shortest_matching_pattern("o??v???y"), 5);
        assert_eq!(shortest_matching_pattern("??bg?v??"), 4);
        assert_eq!(shortest_matching_pattern("??b?????"), 1);
        assert_eq!(shortest_matching_pattern("???"), 1);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(29));
    }
}
