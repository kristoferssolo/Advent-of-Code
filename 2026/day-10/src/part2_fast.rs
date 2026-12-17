use crate::{
    Error, SolveError,
    region::{OFFSETS, Region},
};
use rustc_hash::FxHashSet;
use std::{collections::HashMap, str::FromStr, vec};

type State = u128;

#[derive(Debug, Clone, Copy, Default)]
struct Cell {
    next: [State; OFFSETS.len()],
    remaining: [usize; OFFSETS.len()],
}

impl Region {
    fn fast_min_broadcasts(&self) -> Result<usize, SolveError> {
        let distances = self.shelter_distances();
        let index = distances
            .keys()
            .copied()
            .zip(0..)
            .collect::<HashMap<_, State>>();
        let cells = distances
            .keys()
            .map(|&position| {
                let next =
                    OFFSETS.map(|offset| self.open_neighbour(position, offset).unwrap_or(position));
                Cell {
                    next: next.map(|position| index[&position]),
                    remaining: next.map(|position| distances[&position]),
                }
            })
            .collect::<Vec<_>>();

        let bits = cells.len().next_power_of_two().ilog2() as usize;
        let mask = (1 << bits) - 1;
        let mut shifts = Vec::new();
        let mut start = 0;
        let mut total = 0;
        for (robot, (row, col)) in self.robots().enumerate() {
            let cell = index
                .get(&(row, col))
                .ok_or(SolveError::NoShelter { row, col })?;
            shifts.push(robot * bits);
            start |= cell << (robot * bits);
            total = total.max(distances[&(row, col)]);
        }

        let mut visited = FxHashSet::default();
        let mut queue = vec![vec![]; total + 1];
        queue[total].push((0, start));

        while total < queue.len() {
            let Some((sent, state)) = queue[total].pop() else {
                total += 1;
                continue;
            };
            if total == sent {
                return Ok(sent);
            }
            if !visited.insert(state) {
                continue;
            }

            let mut moved = Cell::default();
            for shift in &shifts {
                let cell = &cells[((state >> shift) & mask) as usize];
                for instruction in 0..OFFSETS.len() {
                    moved.next[instruction] |= cell.next[instruction] << shift;
                    moved.remaining[instruction] =
                        moved.remaining[instruction].max(cell.remaining[instruction]);
                }
            }
            for (next, remaining) in moved.next.into_iter().zip(moved.remaining) {
                let total = sent + 1 + remaining;
                if queue.len() <= total {
                    queue.resize(total + 1, vec![]);
                }
                queue[total].push((sent + 1, next));
            }
        }
        Err(SolveError::NoSequence)
    }
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<usize, Error> {
    input
        .split("\n\n")
        .map(|region| Ok(Region::from_str(region)?.fast_min_broadcasts()?))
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
