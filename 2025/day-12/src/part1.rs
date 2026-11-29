use miette::miette;
use std::{collections::HashSet, str::FromStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Coords {
    x: usize,
    y: usize,
}

impl Coords {
    #[inline]
    #[must_use]
    const fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    const fn rotated_90(&self) -> Self {
        Self::new(self.y, self.x)
    }

    const fn flipped_h(&self, max_x: usize) -> Self {
        Self::new(max_x - self.x, self.y)
    }
}

impl From<(usize, usize)> for Coords {
    fn from(value: (usize, usize)) -> Self {
        Self::new(value.0, value.1)
    }
}

#[derive(Debug, Clone)]
struct Cells(Vec<Coords>);

impl Cells {
    fn normalize(&self) -> Vec<Coords> {
        if self.0.is_empty() {
            return Vec::new();
        }

        let min_x = self.0.iter().map(|c: &Coords| c.x).min().unwrap();
        let min_y = self.0.iter().map(|c| c.y).min().unwrap();
        let mut normalized = self
            .0
            .iter()
            .map(|c| Coords::new(c.x - min_x, c.y - min_y))
            .collect::<Vec<_>>();
        normalized.sort_by_key(|c| (c.y, c.x));
        normalized
    }

    fn rotate_90(&self) -> Vec<Coords> {
        let rotated = self.0.iter().map(Coords::rotated_90).collect::<Vec<_>>();
        Self(rotated).normalize()
    }

    fn flit_horizontal(&self) -> Vec<Coords> {
        if self.0.is_empty() {
            return Vec::new();
        }

        let max_x = self.0.iter().map(|c| c.x).max().unwrap();
        let flipped = self
            .0
            .iter()
            .map(|c| c.flipped_h(max_x))
            .collect::<Vec<_>>();

        Self(flipped).normalize()
    }

    fn get_all_variants(&self) -> Vec<Vec<Coords>> {
        let mut variants = HashSet::new();
        variants.insert(self.normalize());

        let mut current = self.normalize();
        for _ in 0..3 {
            current = Self(current).rotate_90();
            variants.insert(current.clone());
        }

        let mut flipped = self.flit_horizontal();
        variants.insert(flipped.clone());

        for _ in 0..3 {
            flipped = Self(flipped).rotate_90();
            variants.insert(flipped.clone());
        }

        variants.into_iter().collect()
    }
}

impl FromStr for Cells {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut cells = Vec::new();
        for (y, line) in s.lines().enumerate() {
            for (x, ch) in line.chars().enumerate() {
                if ch == '#' {
                    cells.push((x, y).into());
                }
            }
        }

        if !cells.is_empty() {
            let min_x = cells.iter().map(|c: &Coords| c.x).min().unwrap();
            let min_y = cells.iter().map(|c| c.y).min().unwrap();
            for cell in &mut cells {
                cell.x -= min_x;
                cell.y -= min_y;
            }
            cells.sort_by_key(|c| (c.y, c.x));
        }
        Ok(Self(cells))
    }
}

#[derive(Debug, Clone)]
struct Shape {
    index: usize,
    cells: Cells,
}

impl FromStr for Shape {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.trim().lines();

        let index = lines
            .next()
            .ok_or("No index line")?
            .split(':')
            .next()
            .ok_or("No colon in index line")?
            .trim()
            .parse()
            .map_err(|e| format!("Failed to parse index: {e}"))?;

        let shape_data = lines.collect::<Vec<_>>().join("\n");
        let cells = Cells::from_str(&shape_data)?;

        Ok(Self { index, cells })
    }
}

impl Shape {}

#[derive(Debug, Clone)]
struct Region {
    width: usize,
    height: usize,
    required: Vec<usize>,
}

impl FromStr for Region {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (size_part, counts_part) = s.split_once(": ").ok_or("Missing ': ' separator")?;

        let (width_str, height_str) = size_part.split_once('x').ok_or("Invalid size format")?;

        let width = width_str
            .parse::<usize>()
            .map_err(|e| format!("Failed to parse width: {e}"))?;
        let height = height_str
            .parse::<usize>()
            .map_err(|e| format!("Failed to parse length: {e}"))?;

        let required = counts_part
            .split_whitespace()
            .map(|s| s.parse::<usize>().unwrap_or(0))
            .collect();

        Ok(Self {
            width,
            height,
            required,
        })
    }
}

#[tracing::instrument]
#[allow(clippy::missing_panics_doc)]
#[allow(clippy::missing_errors_doc)]
pub fn process(input: &str) -> miette::Result<usize> {
    let parts = input.split("\n\n").collect::<Vec<_>>();

    let shapes = parts
        .iter()
        .filter(|part| part.chars().next().is_some_and(|ch| ch.is_ascii_digit()))
        .map(|part| Shape::from_str(part))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| miette!("Failed to parse shape: {e}"))?;

    let regions = parts
        .iter()
        .find(|part| part.contains(": "))
        .ok_or_else(|| miette!("No regiuons found"))?
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(Region::from_str)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| miette!("Failed to parse regions: {e}"))?;

    let variants = shapes
        .iter()
        .map(|s| s.cells.get_all_variants())
        .collect::<Vec<_>>();

    let count = regions
        .iter()
        .filter(|region| can_fit(region, &variants))
        .count();

    Ok(count)
}

fn can_fit(region: &Region, variants: &[Vec<Vec<Coords>>]) -> bool {
    let mut grid = vec![vec![false; region.width]; region.height];
    let mut remaining = region.required.clone();

    backtrack(
        &mut grid,
        region.width,
        region.height,
        variants,
        &mut remaining,
        0,
    )
}

fn backtrack(
    grid: &mut Vec<Vec<bool>>,
    width: usize,
    height: usize,
    variants: &[Vec<Vec<Coords>>],
    remaining: &mut [usize],
    shape_idx: usize,
) -> bool {
    if shape_idx == remaining.len() {
        return remaining.iter().all(|&c| c == 0);
    }
    if remaining[shape_idx] == 0 {
        return backtrack(grid, width, height, variants, remaining, shape_idx + 1);
    }

    for variant in &variants[shape_idx] {
        for r in 0..height {
            for c in 0..width {
                if can_place(grid, r, c, variant, width, height) {
                    place(grid, r, c, variant, true);
                    remaining[shape_idx] -= 1;

                    if backtrack(grid, width, height, variants, remaining, shape_idx) {
                        return true;
                    }

                    remaining[shape_idx] += 1;
                    place(grid, r, c, variant, false);
                }
            }
        }
    }

    backtrack(grid, width, height, variants, remaining, shape_idx + 1)
}

fn can_place(
    grid: &[Vec<bool>],
    start_r: usize,
    start_c: usize,
    cells: &[Coords],
    width: usize,
    height: usize,
) -> bool {
    for cell in cells {
        let r = start_r + cell.y;
        let c = start_c + cell.x;
        if r >= height || c >= width || grid[r][c] {
            return false;
        }
    }
    true
}

fn place(grid: &mut [Vec<bool>], start_r: usize, start_c: usize, cells: &[Coords], filled: bool) {
    for cell in cells {
        grid[start_r + cell.y][start_c + cell.x] = filled;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "0:
###
##.
##.

1:
###
##.
.##

2:
.##
###
##.

3:
##.
###
##.

4:
###
#..
###

5:
###
.#.
###

4x4: 0 0 0 0 2 0
12x5: 1 0 1 0 2 2
12x5: 1 0 1 0 3 2";
        let result = 2;
        assert_eq!(process(input)?, result);
        Ok(())
    }
}
