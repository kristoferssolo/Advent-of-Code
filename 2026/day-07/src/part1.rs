use crate::{
    Error, ParseError, ResolveError,
    location::{Coords, Name, Rule, parse_lines},
};
use std::{collections::HashMap, ops::Add};

const TARGET: Name<'static> = Name("SHOVEL");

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
    fn try_from(input: &'a str) -> Result<Self, Self::Error> {
        parse_lines(input).collect::<Result<_, _>>().map(Self)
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
