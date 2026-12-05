use std::collections::VecDeque;
use std::iter::successors;
use std::str::FromStr;

advent_of_code::solution!(5);

const MAX_DISPLAY: usize = 9999;

#[derive(Debug, PartialEq)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

impl Button {
    fn press(&self, current: usize) -> usize {
        match self {
            Self::Append(append) => (current * 10) + append,
            Self::Multiply(multiply) => current * multiply,
            Self::Divide(divide) => current / divide,
            Self::Replace(original, replace) => {
                (0..=current.checked_ilog10().unwrap_or(0))
                    .fold((current, 0), |(remaining, replaced), pos| {
                        let digit = remaining % 10;
                        let digit = if digit == *original { *replace } else { digit };
                        (remaining / 10, (digit * 10usize.pow(pos)) + replaced)
                    })
                    .1
            }
            Self::Oct => successors(Some((current, 0, 0)), |(remaining, replaced, pos)| {
                if *remaining == 0 {
                    None
                } else {
                    Some((
                        remaining / 8,
                        replaced + ((remaining % 8) * 10usize.pow(*pos)),
                        pos + 1,
                    ))
                }
            })
            .last()
            .map_or(0, |(_, replaced, _)| replaced),
            Self::Bksp => current / 10,
        }
    }
}

#[derive(Debug, PartialEq)]
struct ParseButtonError;

impl FromStr for Button {
    type Err = ParseButtonError;

    fn from_str(button_str: &str) -> Result<Self, Self::Err> {
        let Some(button_str) = button_str
            .strip_prefix("[")
            .and_then(|s| s.strip_suffix("]"))
        else {
            return Err(ParseButtonError);
        };

        if button_str == "oct" {
            return Ok(Self::Oct);
        }
        if button_str == "bksp" {
            return Ok(Self::Bksp);
        }
        if let Some((left, right)) = button_str.split_once("->") {
            let left = left.parse().map_err(|_| ParseButtonError)?;
            let right = right.parse().map_err(|_| ParseButtonError)?;
            return Ok(Self::Replace(left, right));
        }
        if let Some(digit) = button_str.strip_prefix("*") {
            let digit = digit.parse().map_err(|_| ParseButtonError)?;
            return Ok(Self::Multiply(digit));
        }
        if let Some(digit) = button_str.strip_prefix("/") {
            let digit = digit.parse().map_err(|_| ParseButtonError)?;
            return Ok(Self::Divide(digit));
        }
        let digit = button_str.parse().map_err(|_| ParseButtonError)?;
        Ok(Self::Append(digit))
    }
}

fn parse_buttons(input: &str) -> Result<Vec<Button>, ParseButtonError> {
    let mut buttons = Vec::new();

    for button_str in input.split_whitespace() {
        let button = button_str.parse()?;
        buttons.push(button);
    }

    Ok(buttons)
}

fn sum_of_reachable_numbers(buttons: &[Button], limit: Option<usize>) -> usize {
    let mut visited = [false; MAX_DISPLAY + 1];
    visited[0] = true;

    let mut queue = VecDeque::new();
    queue.push_back((0, 0));

    while let Some((presses, display)) = queue.pop_front() {
        if limit.is_some_and(|limit| presses >= limit) {
            continue;
        }

        for button in buttons {
            let display = button.press(display);
            if display <= MAX_DISPLAY && !visited[display] {
                visited[display] = true;
                queue.push_back((presses + 1, display));
            }
        }
    }

    visited
        .iter()
        .enumerate()
        .filter_map(|(pos, visited)| if *visited { Some(pos) } else { None })
        .sum()
}

#[must_use]
pub fn part_one(input: &str) -> Option<usize> {
    parse_buttons(input)
        .ok()
        .map(|buttons| sum_of_reachable_numbers(&buttons, Some(3)))
}

#[must_use]
pub fn part_two(input: &str) -> Option<usize> {
    parse_buttons(input)
        .ok()
        .map(|buttons| sum_of_reachable_numbers(&buttons, None))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_buttons() {
        assert_eq!(
            parse_buttons(&advent_of_code::template::read_file("examples", DAY)),
            Ok(vec![
                Button::Append(9),
                Button::Multiply(9),
                Button::Divide(2),
                Button::Replace(1, 9),
                Button::Oct,
                Button::Bksp,
            ]),
        );
    }

    #[test]
    fn test_press_append() {
        let button = Button::Append(3);
        assert_eq!(button.press(0), 3);
        assert_eq!(button.press(3), 33);
    }

    #[test]
    fn test_press_multiply() {
        let button = Button::Multiply(11);
        assert_eq!(button.press(0), 0);
        assert_eq!(button.press(123), 1353);
    }

    #[test]
    fn test_press_divide() {
        let button = Button::Divide(7);
        assert_eq!(button.press(118), 16);
        assert_eq!(button.press(16), 2);
    }

    #[test]
    fn test_press_replace() {
        let button = Button::Replace(1, 9);
        assert_eq!(button.press(101), 909);
        assert_eq!(button.press(81), 89);
        let button = Button::Replace(0, 8);
        assert_eq!(button.press(0), 8);
    }

    #[test]
    fn test_press_oct() {
        let button = Button::Oct;
        assert_eq!(button.press(9), 11);
        assert_eq!(button.press(123), 173);
        assert_eq!(button.press(173), 255);
    }

    #[test]
    fn test_press_bksp() {
        let button = Button::Bksp;
        assert_eq!(button.press(26), 2);
        assert_eq!(button.press(2), 0);
        assert_eq!(button.press(0), 0);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35_332_647));
    }
}
