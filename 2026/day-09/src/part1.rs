use crate::{Error, ParseError};
use std::str::FromStr;

const UP: u8 = 0b0001;
const RIGHT: u8 = 0b0010;
const DOWN: u8 = 0b0100;
const LEFT: u8 = 0b1000;
const ALL: u8 = UP | RIGHT | DOWN | LEFT;

/// Each side of a tile, the row and column offset of the neighbour there, and
/// the neighbour's side facing back.
const SIDES: [(u8, (isize, isize), u8); 4] = [
    (UP, (-1, 0), DOWN),
    (RIGHT, (0, 1), LEFT),
    (DOWN, (1, 0), UP),
    (LEFT, (0, -1), RIGHT),
];

/// What is known about a trace, as bit masks of its sides
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Trace {
    connected: u8,
    blocked: u8,
}

impl Trace {
    const fn new(connected: u8) -> Self {
        Self {
            connected,
            blocked: 0,
        }
    }

    /// Fills in the remaining sides once two are connected or two are blocked
    const fn settle(&mut self) {
        if self.connected.count_ones() == 2 {
            self.blocked |= ALL ^ self.connected;
        } else if self.blocked.count_ones() == 2 {
            self.connected |= ALL ^ self.blocked;
        }
    }

    /// Base print time, or `None` while the shape is unknown
    const fn base_time(self) -> Option<usize> {
        const VERTICAL: u8 = UP | DOWN;
        const HORIZONTAL: u8 = LEFT | RIGHT;
        const DOWN_RIGHT: u8 = DOWN | RIGHT;
        const DOWN_LEFT: u8 = DOWN | LEFT;
        const UP_RIGHT: u8 = UP | RIGHT;
        const UP_LEFT: u8 = UP | LEFT;

        match self.connected {
            VERTICAL => Some(2),
            HORIZONTAL => Some(3),
            DOWN_RIGHT => Some(5),
            DOWN_LEFT => Some(7),
            UP_RIGHT => Some(11),
            UP_LEFT => Some(13),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
struct Board(Vec<Vec<Option<Trace>>>);

impl Board {
    fn neighbour(&self, row: usize, col: usize, offset: (isize, isize)) -> Option<Trace> {
        let row = row.checked_add_signed(offset.0)?;
        let col = col.checked_add_signed(offset.1)?;
        *self.0.get(row)?.get(col)?
    }

    /// Repeats the local deductions until a full sweep changes nothing
    fn deduce(&mut self) {
        let mut changed = true;
        while changed {
            changed = false;
            for row in 0..self.0.len() {
                for col in 0..self.0[row].len() {
                    let Some(trace) = self.0[row][col] else {
                        continue;
                    };
                    let updated = self.update(row, col, trace);

                    if updated != trace {
                        self.0[row][col] = Some(updated);
                        changed = true;
                    }
                }
            }
        }
    }

    fn update(&self, row: usize, col: usize, mut trace: Trace) -> Trace {
        for (side, offset, facing) in SIDES {
            match self.neighbour(row, col, offset) {
                Some(neighbour) if neighbour.connected & facing != 0 => trace.connected |= side,
                Some(neighbour) if neighbour.blocked & facing == 0 => {}
                _ => trace.blocked |= side,
            }
        }
        trace.settle();
        trace
    }

    fn print_time(&self) -> usize {
        self.0
            .iter()
            .enumerate()
            .flat_map(|(row, tiles)| {
                tiles.iter().enumerate().filter_map(move |(col, tile)| {
                    let base_time = (*tile)?.base_time()?;
                    Some(base_time * (1 + row + 1000 * col))
                })
            })
            .sum()
    }
}

impl FromStr for Board {
    type Err = ParseError;
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        input
            .lines()
            .map(|line| line.chars().map(parse_line).collect())
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

const fn parse_line(tile: char) -> Result<Option<Trace>, ParseError> {
    let connected = match tile {
        '#' => return Ok(None),
        '.' => 0,
        '|' => UP | DOWN,
        '-' => LEFT | RIGHT,
        'F' => DOWN | RIGHT,
        '7' => DOWN | LEFT,
        'L' => UP | RIGHT,
        'J' => UP | LEFT,
        _ => return Err(ParseError::UnknownTile { tile }),
    };
    Ok(Some(Trace::new(connected)))
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<usize, Error> {
    let mut board = Board::from_str(input)?;
    board.deduce();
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
        290_521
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
        1_853_455
    )]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_ok_eq!(process(input), expected);
    }
}
