use crate::ParseError;
use std::{fmt::Display, str::FromStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Coords {
    pub x: i64,
    pub y: i64,
}

impl Coords {
    pub const ZERO: Self = Self { x: 0, y: 0 };
}

impl Display for Coords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

/// Parses `x,y`, with optional signs as in `-91,+60`
impl FromStr for Coords {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let invalid = || ParseError::InvalidCoords {
            token: s.to_owned(),
        };
        let (x, y) = s.split_once(',').ok_or_else(invalid)?;
        Ok(Self {
            x: x.parse().map_err(|_| invalid())?,
            y: y.parse().map_err(|_| invalid())?,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Name<'a>(pub &'a str);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule<'a> {
    At(Coords),
    Offset { from: Name<'a>, delta: Coords },
    Between(Name<'a>, Name<'a>),
}

impl<'a> TryFrom<&'a str> for Rule<'a> {
    type Error = ParseError;
    fn try_from(s: &'a str) -> Result<Self, Self::Error> {
        if let Some(coords) = s.strip_prefix("at ") {
            return Ok(Self::At(coords.parse()?));
        }
        if let Some((a, b)) = s
            .strip_prefix("between ")
            .and_then(|rest| rest.split_once(" and "))
        {
            return Ok(Self::Between(Name(a), Name(b)));
        }
        let (delta, from) = s
            .split_once(" from ")
            .ok_or_else(|| ParseError::InvalidLine { line: s.to_owned() })?;
        Ok(Self::Offset {
            from: Name(from),
            delta: delta.parse()?,
        })
    }
}

/// Parses each `NAME is RULE` line; the same name can appear on several lines
pub fn parse_lines(input: &str) -> impl Iterator<Item = Result<(Name<'_>, Rule<'_>), ParseError>> {
    input.trim().lines().map(|line| {
        let (name, rule) = line
            .split_once(" is ")
            .ok_or_else(|| ParseError::InvalidLine {
                line: line.to_owned(),
            })?;
        Ok((Name(name), Rule::try_from(rule)?))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok_eq;
    use rstest::rstest;

    #[rstest]
    #[case("at 10606,13707", Rule::At(Coords { x: 10606, y: 13707 }))]
    #[case(
        "+17,-161 from A",
        Rule::Offset { from: Name("A"), delta: Coords { x: 17, y: -161 } }
    )]
    #[case("between F and C", Rule::Between(Name("F"), Name("C")))]
    fn test_rule(#[case] input: &str, #[case] expected: Rule) {
        assert_ok_eq!(Rule::try_from(input), expected);
    }
}
