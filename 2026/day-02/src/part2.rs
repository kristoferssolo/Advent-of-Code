use miette::Diagnostic;
use std::{cmp::Reverse, str::FromStr};
use strum::{EnumIter, EnumString, VariantArray};
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
enum ParseError {
    #[error("invalid color char {ch:?}")]
    InvalidColorChar {
        ch: char,
        #[source]
        source: strum::ParseError,
    },
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, EnumIter, VariantArray, EnumString, Default, PartialOrd, Ord,
)]
enum Waypoint {
    #[default]
    #[strum(serialize = "r")]
    Red,
    #[strum(serialize = "o")]
    Orange,
    #[strum(serialize = "y")]
    Yellow,
    #[strum(serialize = "g")]
    Green,
    #[strum(serialize = "b")]
    Blue,
    #[strum(serialize = "v")]
    Violet,
}

impl Waypoint {
    const fn distance_to(self, other: Self) -> usize {
        let len = Self::VARIANTS.len();
        (other as usize + len - self as usize - 1) % len + 1
    }
}

impl TryFrom<char> for Waypoint {
    type Error = ParseError;
    fn try_from(ch: char) -> Result<Self, Self::Error> {
        Self::from_str(&ch.to_string())
            .map_err(|source| ParseError::InvalidColorChar { ch, source })
    }
}

#[derive(Debug, Clone, Default)]
struct Program {
    program: Vec<Waypoint>,
    current: Waypoint,
}

impl Program {
    fn walk(&mut self) -> usize {
        let current = self.current;
        self.program
            .sort_unstable_by_key(|&waypoint| Reverse(current.distance_to(waypoint)));
        self.program.iter().fold(0, |distance, &next_waypoint| {
            let step = self.current.distance_to(next_waypoint);
            self.current = next_waypoint;
            distance + step
        })
    }
}

impl FromStr for Program {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let program = s
            .trim()
            .chars()
            .map(Waypoint::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            program,
            ..Default::default()
        })
    }
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<usize> {
    let mut program = Program::from_str(input)?;
    Ok(program.walk())
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok_eq;
    use rstest::rstest;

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
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_ok_eq!(process(input), expected);
    }
}
