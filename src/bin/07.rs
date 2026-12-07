use std::collections::BTreeMap;
use std::str::FromStr;

advent_of_code::solution!(7);

#[derive(Debug, PartialEq)]
enum Location {
    Absolute(i64, i64),
    Relative(String, i64, i64),
    Between(String, String),
}

#[derive(Debug, PartialEq)]
struct Instructions {
    instructions: BTreeMap<String, Location>,
}

impl Instructions {
    fn get_location(&self, key: &String) -> Option<(i64, i64)> {
        self.instructions
            .get(key)
            .and_then(|location| match location {
                Location::Absolute(x, y) => Some((*x, *y)),
                Location::Relative(origin, x, y) => {
                    self.get_location(origin).map(|(ox, oy)| (ox + x, oy + y))
                }
                Location::Between(first, second) => {
                    self.get_location(first).and_then(|(ax, ay)| {
                        self.get_location(second)
                            .map(|(bx, by)| (i64::midpoint(ax, bx), i64::midpoint(ay, by)))
                    })
                }
            })
    }
}

#[derive(Debug, PartialEq)]
struct ParseInstructionsError;

impl FromStr for Instructions {
    type Err = ParseInstructionsError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut instructions = BTreeMap::new();

        for line in input.lines() {
            let Some((key, instruction)) = line.split_once(" is ") else {
                return Err(ParseInstructionsError);
            };
            let key = key.to_string();

            if let Some(coordinates) = instruction.strip_prefix("at ") {
                let Some((x, y)) = coordinates.split_once(',') else {
                    return Err(ParseInstructionsError);
                };
                let x = x.parse().map_err(|_| ParseInstructionsError)?;
                let y = y.parse().map_err(|_| ParseInstructionsError)?;
                instructions.insert(key, Location::Absolute(x, y));
                continue;
            }

            if let Some((coordinates, other)) = instruction.split_once(" from ") {
                let Some((x, y)) = coordinates.split_once(',') else {
                    return Err(ParseInstructionsError);
                };
                let x = x.parse().map_err(|_| ParseInstructionsError)?;
                let y = y.parse().map_err(|_| ParseInstructionsError)?;
                instructions.insert(key, Location::Relative(other.to_string(), x, y));
                continue;
            }

            let Some(locations) = instruction.strip_prefix("between ") else {
                return Err(ParseInstructionsError)?;
            };
            let Some((first, second)) = locations.split_once(" and ") else {
                return Err(ParseInstructionsError)?;
            };
            instructions.insert(
                key,
                Location::Between(first.to_string(), second.to_string()),
            );
        }

        Ok(Self { instructions })
    }
}

#[must_use]
pub fn part_one(input: &str) -> Option<String> {
    Instructions::from_str(input)
        .ok()
        .and_then(|i| i.get_location(&"SHOVEL".to_string()))
        .map(|(x, y)| format!("{x},{y}"))
}

#[must_use]
pub const fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example_instructions() -> Instructions {
        let mut instructions = BTreeMap::new();
        instructions.insert("A".to_string(), Location::Absolute(10606, 13707));
        instructions.insert(
            "B".to_string(),
            Location::Relative("A".to_string(), 17, -161),
        );
        instructions.insert(
            "C".to_string(),
            Location::Relative("D".to_string(), -91, 60),
        );
        instructions.insert("E".to_string(), Location::Absolute(10379, 13888));
        instructions.insert("G".to_string(), Location::Relative("H".to_string(), 0, 0));
        instructions.insert(
            "SHOVEL".to_string(),
            Location::Between("F".to_string(), "C".to_string()),
        );
        instructions.insert("F".to_string(), Location::Absolute(9960, 13817));
        instructions.insert(
            "D".to_string(),
            Location::Between("E".to_string(), "B".to_string()),
        );

        Instructions { instructions }
    }

    #[test]
    fn test_instructions_from_str() {
        assert_eq!(
            advent_of_code::template::read_file("examples", DAY).parse(),
            Ok(example_instructions()),
        );
    }

    #[test]
    fn test_get_location() {
        let instructions = example_instructions();
        assert_eq!(
            instructions.get_location(&"A".to_string()),
            Some((10606, 13707))
        );
        assert_eq!(
            instructions.get_location(&"B".to_string()),
            Some((10623, 13546))
        );
        assert_eq!(instructions.get_location(&"HAT".to_string()), None);
        assert_eq!(
            instructions.get_location(&"SHOVEL".to_string()),
            Some((10185, 13797))
        );
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
