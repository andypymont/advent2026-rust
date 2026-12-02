advent_of_code::solution!(2);

const fn position(waypoint: char) -> Option<usize> {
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

fn distance(start: char, finish: char) -> Option<usize> {
    position(start).and_then(|a| position(finish).map(|b| if b <= a { 6 + b - a } else { b - a }))
}

fn total_distance(input: &str) -> usize {
    input
        .chars()
        .fold((0, 'r'), |(dist, start), finish| {
            let step = distance(start, finish).unwrap_or(0);
            (dist + step, finish)
        })
        .0
}

fn waypoint_counts(input: &str) -> [usize; 6] {
    let mut counts = [0; 6];
    for waypoint in input.chars().filter_map(position) {
        counts[waypoint] += 1;
    }
    counts
}

fn total_distance_rearranged(input: &str) -> usize {
    let mut program = waypoint_counts(input);
    let mut distance = 0;
    let mut position = 0;

    loop {
        match (1..=6)
            .rev()
            .map(|step| {
                let candidate = (position + step) % 6;
                (step, candidate, program[candidate])
            })
            .find(|(_, _, count)| *count > 0)
        {
            None => return distance,
            Some((step, waypoint, count)) => {
                program[waypoint] = count - 1;
                distance += step;
                position = waypoint;
            }
        }
    }
}

#[must_use]
pub fn part_one(input: &str) -> Option<usize> {
    Some(total_distance(input))
}

#[must_use]
pub fn part_two(input: &str) -> Option<usize> {
    Some(total_distance_rearranged(input))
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
        assert_eq!(total_distance("rybryb"), 16);
        assert_eq!(total_distance("vbgyor"), 30);
        assert_eq!(total_distance("vvvvvv"), 35);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_waypoint_counts() {
        assert_eq!(waypoint_counts("rybryb"), [2, 0, 2, 0, 2, 0]);
        assert_eq!(waypoint_counts("vrvbvg"), [1, 0, 0, 1, 1, 3]);
        assert_eq!(waypoint_counts("groovyyoyo"), [1, 4, 3, 1, 0, 1]);
        assert_eq!(waypoint_counts("roygbvroygbvroygbv"), [3, 3, 3, 3, 3, 3]);
    }

    #[test]
    fn test_total_distance_rearranged() {
        assert_eq!(total_distance_rearranged("rybryb"), 32);
        assert_eq!(total_distance_rearranged("vrvbvg"), 33);
        assert_eq!(total_distance_rearranged("groovyyoyo"), 55);
        assert_eq!(total_distance_rearranged("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(32));
    }
}
