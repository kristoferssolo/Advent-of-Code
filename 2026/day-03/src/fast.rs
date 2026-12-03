//! Faster solutions for both parts, kept separate from the originals in
//! `part1` and `part2` so the two can be benchmarked side by side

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

/// Trees as a row-major grid, plus each row's tree columns in ascending order
#[derive(Debug, Clone)]
struct Forest {
    cells: Vec<Tile>,
    width: usize,
    height: usize,
    tree_cols: Vec<Vec<usize>>,
}

impl FromStr for Forest {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut cells = Vec::with_capacity(s.len());
        let mut tree_cols = Vec::new();
        for line in s.trim().lines() {
            let mut cols = Vec::new();
            for (col, ch) in line.chars().enumerate() {
                let tile = Tile::try_from(ch)?;
                if tile.is_tree() {
                    cols.push(col);
                }
                cells.push(tile);
            }
            tree_cols.push(cols);
        }
        let height = tree_cols.len();
        Ok(Self {
            width: cells.len().checked_div(height).unwrap_or(0),
            height,
            cells,
            tree_cols,
        })
    }
}

impl Forest {
    /// Counts grid-aligned squares whose four corners are all trees
    ///
    /// Each square is counted once, from its top edge: two trees in the same
    /// row `d` columns apart, with both cells `d` rows below also trees
    fn count_aligned_squares(&self) -> usize {
        let mut count = 0;
        for (row, cols) in self.tree_cols.iter().enumerate() {
            for (index, &col_a) in cols.iter().enumerate() {
                for &col_b in &cols[index + 1..] {
                    let bottom_row = row + col_b - col_a;
                    if bottom_row >= self.height {
                        break;
                    }
                    if self.is_tree(bottom_row, col_a) && self.is_tree(bottom_row, col_b) {
                        count += 1;
                    }
                }
            }
        }
        count
    }

    /// Counts squares at any rotation whose four corners are all trees
    ///
    /// Each square is counted once, from its only edge `a -> b` with
    /// `dr > 0 && dc >= 0`. The other corners are `a` and `b` shifted by the
    /// edge turned 90 degrees, `(dc, -dr)`, so they stay on the grid exactly
    /// when `dr <= col_a` and `row_b + dc < height`. Those bounds limit which
    /// `b` are visited and make every corner lookup in bounds
    fn count_squares(&self) -> usize {
        let mut count = 0;
        for (row_a, cols_a) in self.tree_cols.iter().enumerate() {
            for &col_a in cols_a {
                let last_row_b = (row_a + col_a).min(self.height - 1);
                for row_b in row_a + 1..=last_row_b {
                    let dr = row_b - row_a;
                    let max_dc = self.height - 1 - row_b;
                    let cols_b = &self.tree_cols[row_b];
                    let first_b = cols_b.partition_point(|&col_b| col_b < col_a);
                    for &col_b in &cols_b[first_b..] {
                        let dc = col_b - col_a;
                        if dc > max_dc {
                            break;
                        }
                        if self.is_tree(row_a + dc, col_a - dr)
                            && self.is_tree(row_b + dc, col_b - dr)
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
        count
    }

    fn is_tree(&self, row: usize, col: usize) -> bool {
        self.cells[row * self.width + col].is_tree()
    }
}

#[tracing::instrument(skip(input))]
pub fn part1(input: &str) -> miette::Result<usize> {
    Ok(input.parse::<Forest>()?.count_aligned_squares())
}

#[tracing::instrument(skip(input))]
pub fn part2(input: &str) -> miette::Result<usize> {
    Ok(input.parse::<Forest>()?.count_squares())
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_ok, assert_ok_eq};
    use rstest::rstest;

    /// The puzzle examples plus edge cases, checked against the original
    /// solutions rather than repeating their expected counts
    #[rstest]
    #[case("#.#.#\n.....\n#.#.#\n.....\n#.#.#")]
    #[case("#.###\n.##.#\n##.##\n.#.#.\n.##.#")]
    #[case("#######\n#######\n#######\n#######\n#######\n#######\n#######")]
    #[case("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..")]
    #[case("\n\n..#..\n.....\n#...#\n.....\n..#..\n")]
    #[case("#..#..#\n.......\n#..#..#")]
    #[case("##\n##\n##\n##\n##")]
    #[case("#")]
    #[case("")]
    fn matches_original(#[case] input: &str) {
        let expected_part1 = assert_ok!(crate::part1::process(input));
        assert_ok_eq!(part1(input), expected_part1);
        let expected_part2 = assert_ok!(crate::part2::process(input));
        assert_ok_eq!(part2(input), expected_part2);
    }
}
