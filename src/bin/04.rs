use std::str::FromStr;

advent_of_code::solution!(4);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Colour {
    Any,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Colour {
    fn matches(self, other: Self) -> bool {
        self == Self::Any || other == Self::Any || self == other
    }

    fn matching_colours(self) -> Box<dyn Iterator<Item = Self>> {
        if self == Self::Any {
            Box::new(
                [
                    Self::Red,
                    Self::Orange,
                    Self::Yellow,
                    Self::Green,
                    Self::Blue,
                    Self::Violet,
                ]
                .into_iter(),
            )
        } else {
            Box::new([self].into_iter())
        }
    }
}

#[derive(Debug, PartialEq)]
struct Barcode {
    colours: Vec<Colour>,
}

impl Barcode {
    fn matches_pattern(&self, pattern: &[Colour]) -> bool {
        self.colours
            .iter()
            .enumerate()
            .all(|(ix, colour)| colour.matches(pattern[ix % pattern.len()]))
    }

    fn shortest_matching_pattern(&self) -> usize {
        let pattern = Vec::new();
        let mut patterns = vec![pattern];

        for colour in &self.colours {
            let mut next_patterns = Vec::new();

            for pattern in patterns {
                for colour in colour.matching_colours() {
                    let mut pattern = pattern.clone();
                    pattern.push(colour);
                    if self.matches_pattern(&pattern) {
                        return pattern.len();
                    }
                    next_patterns.push(pattern);
                }
            }

            patterns = next_patterns;
        }

        0
    }
}

#[derive(Debug, PartialEq)]
struct ParseBarcodeError;

impl TryFrom<char> for Colour {
    type Error = ParseBarcodeError;

    fn try_from(ch: char) -> Result<Self, Self::Error> {
        match ch {
            '?' => Ok(Self::Any),
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(ParseBarcodeError),
        }
    }
}

impl FromStr for Barcode {
    type Err = ParseBarcodeError;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let mut colours = Vec::new();

        for ch in line.chars() {
            let colour = ch.try_into()?;
            colours.push(colour);
        }

        Ok(Self { colours })
    }
}

fn parse_barcodes(input: &str) -> Result<Vec<Barcode>, ParseBarcodeError> {
    let mut barcodes = Vec::new();

    for line in input.lines() {
        let barcode = line.parse()?;
        barcodes.push(barcode);
    }

    Ok(barcodes)
}

#[must_use]
pub fn part_one(input: &str) -> Option<usize> {
    parse_barcodes(input).ok().map(|barcodes| {
        barcodes
            .iter()
            .map(Barcode::shortest_matching_pattern)
            .sum()
    })
}

#[must_use]
pub const fn part_two(_input: &str) -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example_barcodes() -> Vec<Barcode> {
        vec![
            Barcode {
                colours: vec![
                    Colour::Red,
                    Colour::Green,
                    Colour::Blue,
                    Colour::Red,
                    Colour::Green,
                    Colour::Blue,
                    Colour::Red,
                    Colour::Green,
                    Colour::Blue,
                    Colour::Red,
                ],
            },
            Barcode {
                colours: vec![Colour::Any, Colour::Red, Colour::Violet],
            },
            Barcode {
                colours: vec![
                    Colour::Orange,
                    Colour::Any,
                    Colour::Any,
                    Colour::Violet,
                    Colour::Any,
                    Colour::Any,
                    Colour::Any,
                    Colour::Yellow,
                ],
            },
            Barcode {
                colours: vec![
                    Colour::Any,
                    Colour::Any,
                    Colour::Blue,
                    Colour::Green,
                    Colour::Any,
                    Colour::Violet,
                    Colour::Any,
                    Colour::Any,
                ],
            },
            Barcode {
                colours: vec![
                    Colour::Any,
                    Colour::Any,
                    Colour::Blue,
                    Colour::Any,
                    Colour::Any,
                    Colour::Any,
                    Colour::Any,
                    Colour::Any,
                ],
            },
            Barcode {
                colours: vec![Colour::Any, Colour::Any, Colour::Any],
            },
        ]
    }

    #[test]
    fn test_parse_barcodes() {
        assert_eq!(
            parse_barcodes(&advent_of_code::template::read_file("examples", DAY)),
            Ok(example_barcodes()),
        );
    }

    #[test]
    fn test_barcode_matches_pattern() {
        let barcode = &example_barcodes()[1];

        let pattern = vec![Colour::Yellow, Colour::Red, Colour::Red];
        assert_eq!(barcode.matches_pattern(&pattern), false);

        let pattern = vec![Colour::Orange, Colour::Red, Colour::Violet];
        assert_eq!(barcode.matches_pattern(&pattern), true);

        let pattern = vec![Colour::Violet, Colour::Red];
        assert_eq!(barcode.matches_pattern(&pattern), true);
    }

    #[test]
    fn test_shortest_matching_pattern() {
        let barcodes = example_barcodes();
        assert_eq!(barcodes[0].shortest_matching_pattern(), 3);
        assert_eq!(barcodes[1].shortest_matching_pattern(), 2);
        assert_eq!(barcodes[2].shortest_matching_pattern(), 5);
        assert_eq!(barcodes[3].shortest_matching_pattern(), 4);
        assert_eq!(barcodes[4].shortest_matching_pattern(), 1);
        assert_eq!(barcodes[5].shortest_matching_pattern(), 1);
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
