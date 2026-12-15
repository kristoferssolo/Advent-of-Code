use crate::{
    Error, SolveError,
    region::{OFFSETS, Position, Region, Tile, step},
};
use std::{
    collections::{HashSet, VecDeque},
    str::FromStr,
};

impl Region {
    fn min_instructions(&self) -> Result<usize, SolveError> {
        self.robots()
            .map(|robot| self.shelter_distance(robot))
            .sum()
    }

    fn shelter_distance(&self, robot: Position) -> Result<usize, SolveError> {
        let mut seen = HashSet::from([robot]);
        let mut queue = VecDeque::from([(robot, 0)]);

        while let Some((position, distance)) = queue.pop_front() {
            if self.tile(position) == Some(Tile::Shelter) {
                return Ok(distance);
            }
            for next in OFFSETS.iter().filter_map(|&offset| step(position, offset)) {
                let is_open = self.tile(next).is_some_and(|tile| tile != Tile::Crystal);
                if is_open && seen.insert(next) {
                    queue.push_back((next, distance + 1));
                }
            }
        }
        let (row, col) = robot;
        Err(SolveError::NoShelter { row, col })
    }
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<usize, Error> {
    input
        .split("\n\n")
        .map(|region| Ok(Region::from_str(region)?.min_instructions()?))
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok_eq;
    use rstest::rstest;

    #[rstest]
    #[case(
        "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################",
        48384
    )]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_ok_eq!(process(input), expected);
    }
}
