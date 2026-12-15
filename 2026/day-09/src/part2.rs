use crate::{
    Board, Error, SolveError,
    board::{Position, SIDES, step},
};
use std::str::FromStr;

impl Board {
    /// Deduces every trace, given that they all form a single loop
    fn repair(&mut self) -> Result<(), SolveError> {
        self.deduce();
        while self.block_early_loops() {
            self.deduce();
        }

        let mut traces = self.0.iter().flatten().flatten();
        if traces.any(|trace| trace.base_time().is_none()) {
            return Err(SolveError::Unrepaired);
        }
        Ok(())
    }

    fn block_early_loops(&mut self) -> bool {
        let mut changed = false;
        for row in 0..self.0.len() {
            for col in 0..self.0[row].len() {
                let Some(end) = self.other_end((row, col)) else {
                    continue;
                };
                let Some(trace) = &mut self.0[row][col] else {
                    continue;
                };
                for (side, offset, _) in SIDES {
                    let undecided = (trace.connected | trace.blocked) & side == 0;
                    if undecided && step((row, col), offset) == Some(end) {
                        trace.blocked |= side;
                        changed = true;
                    }
                }
            }
        }
        changed
    }

    fn other_end(&self, start: Position) -> Option<Position> {
        let mut position = start;
        let mut next_side = self.tile(start)?.connected;
        if next_side.count_ones() != 1 {
            return None;
        }

        while next_side != 0 {
            let (_, offset, facing) = SIDES.into_iter().find(|&(side, ..)| side == next_side)?;
            position = step(position, offset)?;
            next_side = self.tile(position)?.connected & !facing;
        }
        Some(position)
    }
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<usize, Error> {
    let mut board = Board::from_str(input)?;
    board.repair()?;
    Ok(board.print_time())
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok_eq;
    use rstest::rstest;

    #[rstest]
    #[case(
        "F-7
|#|
L-J",
        50104
    )]
    #[case(
        "...#..
......
F...F.
L..7..
......
...#..",
        662_985
    )]
    #[case(
        "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
        2_663_193
    )]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_ok_eq!(process(input), expected);
    }
}
