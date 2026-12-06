use std::collections::BTreeSet;
use std::str::FromStr;

advent_of_code::solution!(6);

const MAX_ID: usize = if cfg!(test) { 9 } else { 2026 };
const CONNECTIONS_SIZE: usize = MAX_ID + 1;

#[derive(Debug, PartialEq)]
struct System {
    connections: Vec<bool>,
}

impl System {
    fn connected_to(&self, light: usize) -> impl Iterator<Item = usize> {
        (1..=MAX_ID).filter(move |other| self.connections[(light * CONNECTIONS_SIZE) + other])
    }

    fn corners(&self) -> impl Iterator<Item = usize> {
        (1..=MAX_ID).filter(|light| self.connected_to(*light).count() == 2)
    }

    fn find_centre(&self) -> Option<usize> {
        let mut distances = Vec::new();
        distances.resize_with(CONNECTIONS_SIZE, BTreeSet::new);

        for corner in self.corners() {
            let mut visited = [false; CONNECTIONS_SIZE];
            let mut queue = BTreeSet::new();
            queue.insert((0, corner));

            while let Some((dist, pos)) = queue.pop_first() {
                distances[pos].insert(dist);
                visited[pos] = true;

                for connected in self.connected_to(pos).filter(|l| !visited[*l]) {
                    queue.insert((dist + 1, connected));
                }
            }
        }

        distances
            .iter()
            .enumerate()
            .find_map(|(pos, corner_dists)| {
                if corner_dists.len() == 1 {
                    Some(pos)
                } else {
                    None
                }
            })
    }
}

#[derive(Debug, PartialEq)]
struct ParseSystemError;

impl FromStr for System {
    type Err = ParseSystemError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut connections = vec![false; CONNECTIONS_SIZE * CONNECTIONS_SIZE];

        for line in input.lines() {
            let Some((light, connected)) = line.split_once('-') else {
                return Err(ParseSystemError);
            };
            let light = usize::from_str(light).map_err(|_| ParseSystemError)?;

            for connected in connected.split(',') {
                let connected = usize::from_str(connected).map_err(|_| ParseSystemError)?;
                connections[(light * CONNECTIONS_SIZE) + connected] = true;
                connections[(connected * CONNECTIONS_SIZE) + light] = true;
            }
        }

        Ok(Self { connections })
    }
}

#[must_use]
pub fn part_one(input: &str) -> Option<usize> {
    System::from_str(input)
        .ok()
        .as_ref()
        .and_then(System::find_centre)
}

#[must_use]
pub const fn part_two(_input: &str) -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example_system() -> System {
        let mut connections = vec![false; CONNECTIONS_SIZE * CONNECTIONS_SIZE];
        connections[CONNECTIONS_SIZE + 3] = true;
        connections[CONNECTIONS_SIZE + 4] = true;
        connections[CONNECTIONS_SIZE + 6] = true;
        connections[(2 * CONNECTIONS_SIZE) + 5] = true;
        connections[(2 * CONNECTIONS_SIZE) + 9] = true;
        connections[(3 * CONNECTIONS_SIZE) + 1] = true;
        connections[(3 * CONNECTIONS_SIZE) + 8] = true;
        connections[(4 * CONNECTIONS_SIZE) + 1] = true;
        connections[(4 * CONNECTIONS_SIZE) + 9] = true;
        connections[(5 * CONNECTIONS_SIZE) + 2] = true;
        connections[(5 * CONNECTIONS_SIZE) + 6] = true;
        connections[(5 * CONNECTIONS_SIZE) + 7] = true;
        connections[(6 * CONNECTIONS_SIZE) + 1] = true;
        connections[(6 * CONNECTIONS_SIZE) + 5] = true;
        connections[(6 * CONNECTIONS_SIZE) + 8] = true;
        connections[(6 * CONNECTIONS_SIZE) + 9] = true;
        connections[(7 * CONNECTIONS_SIZE) + 5] = true;
        connections[(7 * CONNECTIONS_SIZE) + 8] = true;
        connections[(8 * CONNECTIONS_SIZE) + 3] = true;
        connections[(8 * CONNECTIONS_SIZE) + 6] = true;
        connections[(8 * CONNECTIONS_SIZE) + 7] = true;
        connections[(9 * CONNECTIONS_SIZE) + 2] = true;
        connections[(9 * CONNECTIONS_SIZE) + 4] = true;
        connections[(9 * CONNECTIONS_SIZE) + 6] = true;
        System { connections }
    }

    #[test]
    fn test_system_from_str() {
        assert_eq!(
            advent_of_code::template::read_file("examples", DAY).parse(),
            Ok(example_system()),
        );
    }

    #[test]
    fn test_connections() {
        let system = example_system();
        assert_eq!(
            system.connected_to(5).collect::<Vec<usize>>(),
            vec![2, 6, 7]
        );
        assert_eq!(
            system.connected_to(6).collect::<Vec<usize>>(),
            vec![1, 5, 8, 9]
        );
        assert_eq!(
            system.connected_to(9).collect::<Vec<usize>>(),
            vec![2, 4, 6]
        );
    }

    #[test]
    fn test_corners() {
        let system = example_system();
        assert_eq!(system.corners().collect::<Vec<usize>>(), vec![2, 3, 4, 7]);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
