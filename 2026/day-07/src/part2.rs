use crate::{Error, ParseError, SolveError};
use std::{collections::HashMap, fmt::Display, ops::Add, str::FromStr};

const TARGET: Name<'static> = Name("X");

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Coords {
    x: i64,
    y: i64,
}

impl Coords {
    const ZERO: Self = Self { x: 0, y: 0 };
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

#[derive(Debug, Clone, PartialEq, Eq)]
struct Equation<'a> {
    terms: HashMap<Name<'a>, i64>,
    rhs: Coords,
}

impl<'a> Equation<'a> {
    fn new(name: Name<'a>, rule: Rule<'a>) -> Self {
        let mut equation = Self {
            terms: HashMap::new(),
            rhs: Coords::ZERO,
        };
        equation.add(name, 1);
        match rule {
            Rule::At(coords) => equation.rhs = coords,
            Rule::Offset { from, delta } => {
                equation.add(from, -1);
                equation.rhs = delta;
            }
            Rule::Between(a, b) => {
                equation.add(name, 1);
                equation.add(a, -1);
                equation.add(b, -1);
            }
        }
        equation.terms.retain(|_, coefficient| *coefficient != 0);
        equation
    }

    fn add(&mut self, name: Name<'a>, coefficient: i64) {
        *self.terms.entry(name).or_default() += coefficient;
    }

    fn eliminate(&mut self, name: Name<'a>, pivot: &Self) {
        let Some(&scale) = self.terms.get(&name) else {
            return;
        };
        let pivot_scale = pivot.terms[&name];
        for coefficient in self.terms.values_mut() {
            *coefficient *= pivot_scale;
        }
        for (&other, &coefficient) in &pivot.terms {
            *self.terms.entry(other).or_default() -= scale * coefficient;
        }
        self.terms.retain(|_, coefficient| *coefficient != 0);
        self.rhs = Coords {
            x: pivot_scale * self.rhs.x - scale * pivot.rhs.x,
            y: pivot_scale * self.rhs.y - scale * pivot.rhs.y,
        };
        self.reduce();
    }

    fn reduce(&mut self) {
        let divisor = self
            .terms
            .values()
            .chain([&self.rhs.x, &self.rhs.y])
            .fold(0, |acc, &value| gcd(acc, value));
        if divisor <= 1 {
            return;
        }
        for coefficient in self.terms.values_mut() {
            *coefficient /= divisor;
        }
        self.rhs = Coords {
            x: self.rhs.x / divisor,
            y: self.rhs.y / divisor,
        }
    }
}

const fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn solve<'a>(equations: Vec<Equation<'a>>, target: Name<'a>) -> Result<Coords, SolveError> {
    let mut pivots = HashMap::new();
    for mut equation in equations {
        for (&name, pivot) in &pivots {
            equation.eliminate(name, pivot);
        }
        let Some((&name, _)) = equation
            .terms
            .iter()
            .min_by_key(|(_, coefficient)| coefficient.abs())
        else {
            if equation.rhs != Coords::ZERO {
                return Err(SolveError::Inconsistent);
            }
            continue;
        };
        for pivot in pivots.values_mut() {
            pivot.eliminate(name, &equation);
        }
        pivots.insert(name, equation);
    }

    let row = pivots
        .get(&target)
        .filter(|row| row.terms.len() == 1)
        .ok_or_else(|| SolveError::Underdetermined {
            name: target.0.to_owned(),
        })?;
    let coefficient = row.terms[&target];
    if row.rhs.x % coefficient != 0 || row.rhs.y % coefficient != 0 {
        return Err(SolveError::NonInteger {
            name: target.0.to_owned(),
        });
    }
    Ok(Coords {
        x: row.rhs.x / coefficient,
        y: row.rhs.y / coefficient,
    })
}

fn parse(input: &str) -> Result<Vec<Equation<'_>>, ParseError> {
    input
        .trim()
        .lines()
        .map(|line| {
            let (name, rule) = line
                .split_once(" is ")
                .ok_or_else(|| ParseError::InvalidLine {
                    line: line.to_owned(),
                })?;
            Ok(Equation::new(Name(name), Rule::try_from(rule)?))
        })
        .collect()
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<String, Error> {
    Ok(solve(parse(input)?, TARGET)?.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_matches, assert_ok_eq};
    use rstest::rstest;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn solves_part_1_example() {
        let equations = parse(EXAMPLE).unwrap();
        assert_ok_eq!(
            solve(equations, Name("SHOVEL")).map(|coords| coords.to_string()),
            "10185,13797".to_owned()
        );
    }

    /// Needs two equations at once: no single equation has only one unknown
    #[rstest]
    #[case(
        "X is between A and B\nA is at 0,0\nM is between X and B\nM is at 3,3",
        "2,2"
    )]
    fn test_process(#[case] input: &str, #[case] expected: &str) {
        assert_ok_eq!(process(input), expected.to_owned());
    }

    #[test]
    fn rejects_underdetermined() {
        assert_matches!(
            process("X is between A and B\nA is at 0,0"),
            Err(Error::Solve(SolveError::Underdetermined { .. }))
        );
    }

    #[test]
    fn rejects_contradiction() {
        assert_matches!(
            process("X is at 1,1\nX is at 2,2"),
            Err(Error::Solve(SolveError::Inconsistent))
        );
    }

    #[test]
    fn rejects_non_integer() {
        assert_matches!(
            process("X is between A and B\nA is at 0,0\nB is at 1,0"),
            Err(Error::Solve(SolveError::NonInteger { .. }))
        );
    }
}
