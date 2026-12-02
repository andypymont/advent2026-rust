advent_of_code::solution!(2);

const fn position(waypoint: char) -> Option<u64> {
    match waypoint {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

fn distance(start: char, finish: char) -> Option<u64> {
    position(start).and_then(|a| position(finish).map(|b| if b <= a { 6 + b - a } else { b - a }))
}

fn total_distance(input: &str) -> u64 {
    input
        .chars()
        .fold((0, 'r'), |(dist, start), finish| {
            let step = distance(start, finish).unwrap_or(0);
            (dist + step, finish)
        })
        .0
}

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    Some(total_distance(input))
}

#[must_use]
pub const fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance() {
        assert_eq!(distance('r', 'v'), Some(5));
        assert_eq!(distance('r', 'o'), Some(1));
        assert_eq!(distance('r', 'q'), None);
        assert_eq!(distance('z', 'b'), None);
        assert_eq!(distance('o', 'b'), Some(3));
        assert_eq!(distance('b', 'b'), Some(6));
        assert_eq!(distance('b', 'v'), Some(1));
        assert_eq!(distance('v', 'b'), Some(5));
    }

    #[test]
    fn test_total_distance() {
        assert_eq!(total_distance("roygbv"), 11);
        assert_eq!(total_distance("vbgyor"), 30);
        assert_eq!(total_distance("vvvvvv"), 35);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
