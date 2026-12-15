use crate::{Board, Error};
use std::str::FromStr;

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
