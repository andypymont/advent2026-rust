use std::str::FromStr;

advent_of_code::solution!(3);

const GRID_SIZE: usize = if cfg!(test) { 5 } else { 141 };

#[derive(Debug, PartialEq)]
struct Grid {
    trees: Vec<bool>,
}

impl Grid {
    fn count_squares(&self) -> usize {
        (0..GRID_SIZE)
            .map(|y| {
                (0..GRID_SIZE)
                    .map(|x| {
                        if self.get(x, y) {
                            (1..GRID_SIZE)
                                .map(|size| {
                                    usize::from(
                                        self.get(x + size, y)
                                            && self.get(x, y + size)
                                            && self.get(x + size, y + size),
                                    )
                                })
                                .sum()
                        } else {
                            0
                        }
                    })
                    .sum::<usize>()
            })
            .sum()
    }

    fn count_all_squares(&self) -> usize {
        (0..GRID_SIZE)
            .map(|y| {
                (0..GRID_SIZE)
                    .map(|x| {
                        if self.get(x, y) {
                            (0..GRID_SIZE)
                                .map(|vy| {
                                    (1..GRID_SIZE)
                                        .map(|vx| {
                                            let top_right = self.get(x + vx, y + vy);
                                            let bottom_left = x
                                                .checked_sub(vy)
                                                .is_some_and(|x| self.get(x, y + vx));
                                            let bottom_right = (x + vx)
                                                .checked_sub(vy)
                                                .is_some_and(|x| self.get(x, y + vy + vx));
                                            usize::from(top_right && bottom_left && bottom_right)
                                        })
                                        .sum::<usize>()
                                })
                                .sum()
                        } else {
                            0
                        }
                    })
                    .sum::<usize>()
            })
            .sum()
    }

    fn get(&self, x: usize, y: usize) -> bool {
        if x >= GRID_SIZE || y >= GRID_SIZE {
            false
        } else {
            self.trees[(y * GRID_SIZE) + x]
        }
    }
}

#[derive(Debug, PartialEq)]
struct ParseGridError;

impl FromStr for Grid {
    type Err = ParseGridError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut trees = Vec::new();

        for line in input.lines() {
            for ch in line.chars() {
                trees.push(ch == '#');
            }
        }

        Ok(Self { trees })
    }
}

#[must_use]
pub fn part_one(input: &str) -> Option<usize> {
    input.parse().ok().as_ref().map(Grid::count_squares)
}

#[must_use]
pub fn part_two(input: &str) -> Option<usize> {
    input.parse().ok().as_ref().map(Grid::count_all_squares)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example_grid() -> Grid {
        Grid {
            trees: vec![
                true, true, true, true, true, true, true, true, true, true, true, true, true, true,
                true, true, true, true, true, true, true, true, true, true, true,
            ],
        }
    }

    #[test]
    fn test_parse_grid() {
        assert_eq!(
            advent_of_code::template::read_file("examples", DAY).parse(),
            Ok(example_grid())
        );
    }

    #[test]
    fn test_count_squares() {
        let grid = Grid {
            trees: vec![
                true, false, false, false, true, false, false, false, false, false, false, false,
                false, false, false, false, false, false, false, false, true, false, false, false,
                true,
            ],
        };
        assert_eq!(grid.count_squares(), 1);

        let grid = Grid {
            trees: vec![
                false, true, false, false, true, false, false, false, false, false, false, false,
                false, false, false, false, true, false, false, true, false, false, false, false,
                false,
            ],
        };
        assert_eq!(grid.count_squares(), 1);

        let grid = Grid {
            trees: vec![
                true, false, true, true, true, false, true, true, false, true, true, true, false,
                true, true, false, true, false, true, false, false, true, true, false, true,
            ],
        };
        assert_eq!(grid.count_squares(), 1);

        let grid = Grid {
            trees: vec![
                true, false, false, true, false, false, true, true, false, false, false, true,
                true, false, false, true, false, false, true, false, false, false, false, false,
                false,
            ],
        };
        assert_eq!(grid.count_squares(), 2);

        let grid = Grid {
            trees: vec![
                true, false, true, false, true, false, false, false, false, false, true, false,
                true, false, true, false, false, false, false, false, true, false, true, false,
                true,
            ],
        };
        assert_eq!(grid.count_squares(), 5);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_count_all_squares() {
        let grid = Grid {
            trees: vec![
                true, false, false, false, true, false, false, false, false, false, false, false,
                false, false, false, false, false, false, false, false, true, false, false, false,
                true,
            ],
        };
        assert_eq!(grid.count_all_squares(), 1);

        let grid = Grid {
            trees: vec![
                false, true, false, false, false, false, false, false, false, true, false, false,
                false, false, false, true, false, false, false, false, false, false, false, true,
                false,
            ],
        };
        assert_eq!(grid.count_all_squares(), 1);

        let grid = Grid {
            trees: vec![
                true, false, true, true, true, false, true, true, false, true, true, true, false,
                true, true, false, true, false, true, false, false, true, true, false, true,
            ],
        };
        assert_eq!(grid.count_all_squares(), 5);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(50));
    }
}
