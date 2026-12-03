use crate::ParseError;
use itertools::Itertools;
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
        Ok(Self { cells })
    }
}

impl Forest {
    fn count_squares(&self) -> usize {
        let trees = self.trees();
        trees
            .iter()
            .array_combinations()
            .filter(|&[&(row_a, col_a), &(row_b, col_b)]| {
                let (dr, dc) = (row_b - row_a, col_b - col_a);
                if dr <= 0 || dc < 0 {
                    return false;
                }
                self.is_tree(row_a + dc, col_a - dr) && self.is_tree(row_b + dc, col_b - dr)
            })
            .count()
    }

    fn trees(&self) -> Vec<(isize, isize)> {
        self.cells
            .iter()
            .zip(0..)
            .flat_map(|(cells_row, row)| {
                cells_row
                    .iter()
                    .zip(0..)
                    .filter(|(tile, _)| tile.is_tree())
                    .map(move |(_, col)| (row, col))
            })
            .collect()
    }

    fn is_tree(&self, row: isize, col: isize) -> bool {
        let (Ok(row), Ok(col)) = (usize::try_from(row), usize::try_from(col)) else {
            return false;
        };
        self.cells
            .get(row)
            .and_then(|cells_row| cells_row.get(col))
            .copied()
            .is_some_and(Tile::is_tree)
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
        ".#...
....#
.....
#....
...#.",
        1
    )]
    #[case(
        "

..#..
.....
#...#
.....
..#..
",
        1
    )]
    #[case(
        "....#..
.......
#......
.......
......#
.......
..#....",
        1
    )]
    #[case(
        "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        6
    )]
    #[case(
        "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        6
    )]
    #[case(
        "#.###
.##.#
##.##
.#.#.
.##.#",
        5
    )]
    #[case(
        "#######
#######
#######
#######
#######
#######
#######",
        196
    )]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_ok_eq!(process(input), expected);
    }
}
