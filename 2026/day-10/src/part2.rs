use crate::{
    Error, SolveError,
    region::{OFFSETS, Position, Region},
};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet},
    str::FromStr,
};

impl Region {
    fn min_broadcasts(&self) -> Result<usize, SolveError> {
        let distances = self.shelter_distances();
        let robots = self.robots().collect::<Vec<_>>();
        if let Some(&(row, col)) = robots.iter().find(|robot| !distances.contains_key(robot)) {
            return Err(SolveError::NoShelter { row, col });
        }

        let remaining = |robots: &[Position]| {
            robots
                .iter()
                .map(|robot| distances[robot])
                .max()
                .unwrap_or_default()
        };

        let mut visited = HashSet::new();
        let mut queue = BinaryHeap::from([(Reverse(remaining(&robots)), 0, robots)]);

        while let Some((Reverse(total), sent, robots)) = queue.pop() {
            if total == sent {
                return Ok(sent);
            }
            if visited.contains(&robots) {
                continue;
            }
            for offset in OFFSETS {
                let moved = self.broadcast(&robots, offset);
                if !visited.contains(&moved) {
                    queue.push((Reverse(sent + 1 + remaining(&moved)), sent + 1, moved));
                }
            }
            visited.insert(robots);
        }
        Err(SolveError::NoSequence)
    }

    fn broadcast(&self, robots: &[Position], offset: (isize, isize)) -> Vec<Position> {
        robots
            .iter()
            .map(|&robot| self.open_neighbour(robot, offset).unwrap_or(robot))
            .collect()
    }
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<usize, Error> {
    input
        .split("\n\n")
        .map(|region| Ok(Region::from_str(region)?.min_broadcasts()?))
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
        11424
    )]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_ok_eq!(process(input), expected);
    }
}
