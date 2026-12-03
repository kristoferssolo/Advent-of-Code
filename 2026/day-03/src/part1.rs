use crate::ParseError;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Ground,
    Tree,
}

impl Tile {
    const fn is_tree(self) -> bool {
        matches!(self, Self::Tree)
    }
}

impl TryFrom<char> for Tile {
    type Error = ParseError;
    fn try_from(ch: char) -> Result<Self, Self::Error> {
        match ch {
            '.' => Ok(Self::Ground),
            '#' => Ok(Self::Tree),
            _ => Err(ParseError::InvalidCharacter { ch }),
        }
    }
}

#[derive(Debug, Clone)]
struct Forest {
    cells: Vec<Vec<Tile>>,
    width: usize,
    height: usize,
}

impl FromStr for Forest {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let cells = s
            .trim()
            .lines()
            .map(|line| {
                line.chars()
                    .map(Tile::try_from)
                    .collect::<Result<Vec<_>, _>>()
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            width: cells.first().map_or(0, Vec::len),
            height: cells.len(),
            cells,
        })
    }
}

impl Forest {
    fn count_squares(&self) -> usize {
        let mut sum = 0;
        for col in 0..self.width {
            for row in 0..self.height {
                if !self.is_tree(row, col) {
                    continue;
                }
                for d in 1..(self.width - col).min(self.height - row) {
                    if self.is_tree(row + d, col)
                        && self.is_tree(row, col + d)
                        && self.is_tree(row + d, col + d)
                    {
                        sum += 1;
                    }
                }
            }
        }
        sum
    }

    fn is_tree(&self, row: usize, col: usize) -> bool {
        self.cells[row][col].is_tree()
    }
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<usize> {
    Ok(Forest::from_str(input)?.count_squares())
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok_eq;
    use rstest::rstest;

    #[rstest]
    #[case(
        "#...#
.....
.....
.....
#...#",
        1
    )]
    #[case(
        ".#..#
.....
.....
.#..#
.....",
        1
    )]
    #[case(
        ".....
.....
.##..
.##..
.....",
        1
    )]
    #[case(
        "#.###
.##.#
##.##
.#.#.
.##.#",
        1
    )]
    #[case(
        "#..#
.##.
.##.
#..#",
        2
    )]
    #[case(
        "#...#
.....
..#.#
.....
#.#.#
",
        2
    )]
    #[case(
        "#...#..
.......
..#...#
.......
#...#..
.......
..#...#

",
        2
    )]
    #[case(
        ".##..
.##.#
.....
#.##.
..##.",
        2
    )]
    #[case(
        "#.#.#
.....
#.#.#
.....
#.#.#",
        5
    )]
    #[case(
        "#####
#####
#####
#####
#####",
        30
    )]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_ok_eq!(process(input), expected);
    }
}
