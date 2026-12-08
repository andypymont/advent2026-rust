use std::str::FromStr;

advent_of_code::solution!(8);

#[derive(Debug, PartialEq)]
struct Parameters {
    seed: Vec<char>,
    start: usize,
    length: usize,
}

impl Parameters {
    fn generate_password(self) -> String {
        let mut password = String::new();

        for pos in (self.start - 1)..(self.start + self.length - 1) {
            password.push(self.get_char(pos));
        }

        password
    }

    fn get_char(&self, mut pos: usize) -> char {
        let len = self.seed.len();
        while pos >= len {
            let ix = pos - len;
            let block = (8 * ix + 1).isqrt().div_ceil(2);
            let block_ix = ix - block * (block - 1) / 2;
            pos = 2 * block - 2 - block_ix;
        }
        self.seed[pos]
    }

    fn update_security_protocol(self) -> Self {
        Self {
            start: self.start + 100_000_000_000_000,
            ..self
        }
    }
}

#[derive(Debug, PartialEq)]
struct ParseParametersError;

impl FromStr for Parameters {
    type Err = ParseParametersError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut lines = input
            .lines()
            .filter_map(|line| line.split_once(": "))
            .map(|(_, second)| second);

        let seed = lines
            .next()
            .map(|s| s.chars().collect())
            .ok_or(ParseParametersError)?;
        let start = lines
            .next()
            .ok_or(ParseParametersError)
            .and_then(|s| s.parse().map_err(|_| ParseParametersError))?;
        let length = lines
            .next()
            .ok_or(ParseParametersError)
            .and_then(|s| s.parse().map_err(|_| ParseParametersError))?;

        Ok(Self {
            seed,
            start,
            length,
        })
    }
}

#[must_use]
pub fn part_one(input: &str) -> Option<String> {
    Parameters::from_str(input)
        .ok()
        .map(Parameters::generate_password)
}

#[must_use]
pub fn part_two(input: &str) -> Option<String> {
    Parameters::from_str(input)
        .ok()
        .map(Parameters::update_security_protocol)
        .map(Parameters::generate_password)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example_parameters() -> Parameters {
        Parameters {
            seed: vec!['a', 'b', 'c', 'd', 'e'],
            start: 60,
            length: 8,
        }
    }

    #[test]
    fn test_parameters_from_str() {
        assert_eq!(
            advent_of_code::template::read_file("examples", DAY).parse(),
            Ok(example_parameters()),
        );
    }

    #[test]
    fn test_get_char() {
        let params = example_parameters();
        assert_eq!(params.get_char(56), 'a');
        assert_eq!(params.get_char(59), 'd');
        assert_eq!(params.get_char(60), 'c');
        assert_eq!(params.get_char(61), 'e');
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
