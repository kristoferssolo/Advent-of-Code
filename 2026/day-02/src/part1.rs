use itertools::Itertools;
use miette::Diagnostic;
use std::str::FromStr;
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
enum ParseError {
    #[error("invalid color char {ch:?}")]
    InvalidColorChar { ch: char },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    const START: Self = Self::Red;

    const fn distance_to(self, other: Self) -> usize {
        const COUNT: usize = 6;
        (other as usize + COUNT - self as usize - 1) % COUNT + 1
    }
}

impl TryFrom<char> for Waypoint {
    type Error = ParseError;
    fn try_from(ch: char) -> Result<Self, Self::Error> {
        match ch {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(ParseError::InvalidColorChar { ch }),
        }
    }
}

#[derive(Debug, Clone)]
struct Program(Vec<Waypoint>);

impl Program {
    fn total_distance(&self) -> usize {
        std::iter::once(Waypoint::START)
            .chain(self.0.iter().copied())
            .tuple_windows()
            .map(|(from, to)| from.distance_to(to))
            .sum()
    }
}

impl FromStr for Program {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            s.trim()
                .chars()
                .map(Waypoint::try_from)
                .collect::<Result<Vec<_>, _>>()?,
        ))
    }
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<usize> {
    Ok(Program::from_str(input)?.total_distance())
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok_eq;
    use rstest::rstest;

    #[test]
    fn rejects_unknown_color() {
        claims::assert_err!(process("rx"));
    }

    #[rstest]
    #[case(Waypoint::Red, Waypoint::Orange, 1)]
    #[case(Waypoint::Orange, Waypoint::Blue, 3)]
    #[case(Waypoint::Blue, Waypoint::Blue, 6)]
    #[case(Waypoint::Blue, Waypoint::Violet, 1)]
    #[case(Waypoint::Violet, Waypoint::Blue, 5)]
    fn distance_to(#[case] from: Waypoint, #[case] to: Waypoint, #[case] distance: usize) {
        assert_eq!(from.distance_to(to), distance);
    }

    #[rstest]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_ok_eq!(process(input), expected);
    }
}
