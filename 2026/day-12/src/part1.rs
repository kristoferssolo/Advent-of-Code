use crate::{Error, SolveError, workshop::Workshop};
use std::str::FromStr;

const EXPANSIONS: usize = 8;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<usize, Error> {
    Ok(Workshop::from_str(input)?
        .fewest_steps(EXPANSIONS)
        .ok_or(SolveError::NoPath)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok_eq;
    use rstest::rstest;

    #[rstest]
    #[case(
        r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#,
        19_472_200
    )]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_ok_eq!(process(input), expected);
    }
}
