use crate::{Error, ParseError, ResolveError};
use std::{collections::HashMap, fmt::Display, ops::Add, str::FromStr};

const TARGET: Name<'static> = Name("SHOVEL");

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Coords {
    x: i64,
    y: i64,
}

impl Coords {
    const fn midpoint(self, other: Self) -> Self {
        Self {
            x: self.x.midpoint(other.x),
            y: self.y.midpoint(other.y),
        }
    }
}

impl Add for Coords {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Display for Coords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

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
struct Name<'a>(&'a str);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rule<'a> {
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

#[derive(Debug, Clone)]
struct Map<'a>(HashMap<Name<'a>, Rule<'a>>);

impl<'a> Map<'a> {
    fn locate(&self, name: Name<'a>) -> Result<Coords, ResolveError> {
        self.resolve(name, &mut HashMap::new())
    }

    fn resolve(
        &self,
        name: Name<'a>,
        cache: &mut HashMap<Name<'a>, Option<Coords>>,
    ) -> Result<Coords, ResolveError> {
        match cache.get(&name) {
            Some(Some(coords)) => return Ok(*coords),
            Some(None) => {
                return Err(ResolveError::Cycle {
                    name: name.0.to_owned(),
                });
            }
            None => {}
        }
        let rule = self
            .0
            .get(&name)
            .ok_or_else(|| ResolveError::UnknownLocation {
                name: name.0.to_owned(),
            })?;
        cache.insert(name, None);
        let coords = match *rule {
            Rule::At(coords) => coords,
            Rule::Offset { from, delta } => self.resolve(from, cache)? + delta,
            Rule::Between(a, b) => self.resolve(a, cache)?.midpoint(self.resolve(b, cache)?),
        };
        cache.insert(name, Some(coords));
        Ok(coords)
    }
}

impl<'a> TryFrom<&'a str> for Map<'a> {
    type Error = ParseError;
    fn try_from(lines: &'a str) -> Result<Self, Self::Error> {
        lines
            .trim()
            .lines()
            .map(|line| {
                let (name, rule) =
                    line.split_once(" is ")
                        .ok_or_else(|| ParseError::InvalidLine {
                            line: line.to_owned(),
                        })?;
                Ok((Name(name), Rule::try_from(rule)?))
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<String, Error> {
    Ok(Map::try_from(input)?.locate(TARGET)?.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok_eq};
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

    #[rstest]
    #[case("SHOVEL is between A and B\nA is at 0,0")]
    #[case("SHOVEL is +1,+1 from A\nA is between SHOVEL and B\nB is at 0,0")]
    fn rejects_unresolvable(#[case] input: &str) {
        assert_err!(process(input));
    }

    #[rstest]
    #[case(
        "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B",
        "10185,13797"
    )]
    fn test_process(#[case] input: &str, #[case] expected: String) {
        assert_ok_eq!(process(input), expected);
    }
}
