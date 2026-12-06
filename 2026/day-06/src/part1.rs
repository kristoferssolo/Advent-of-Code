use crate::ParseError;
use itertools::Itertools;
use std::{collections::VecDeque, str::FromStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct LightId(usize);

impl LightId {
    fn max(self, other: Self) -> Self {
        Self(self.0.max(other.0))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    light: LightId,
    neighbors: Vec<LightId>,
}

impl FromStr for LightId {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(Self).map_err(|_| ParseError::InvalidId {
            token: s.to_owned(),
        })
    }
}

impl FromStr for Entry {
    type Err = ParseError;
    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let (light, rest) = line
            .split_once('-')
            .ok_or_else(|| ParseError::MissingDash {
                line: line.to_owned(),
            })?;
        Ok(Self {
            light: light.parse()?,
            neighbors: rest
                .split(',')
                .map(LightId::from_str)
                .collect::<Result<_, _>>()?,
        })
    }
}

#[derive(Debug, Clone, Default)]
struct Wiring(Vec<Vec<LightId>>);

impl Wiring {
    fn connect(&mut self, a: LightId, b: LightId) {
        let needed = a.max(b).0 + 1;
        if self.0.len() < needed {
            self.0.resize_with(needed, Vec::new);
        }
        self.0[a.0].push(b);
        self.0[b.0].push(a);
    }

    fn center(&self) -> Option<LightId> {
        let mut distnace = vec![None; self.0.len()];
        let mut queue = VecDeque::new();
        for (id, neighbors) in self.0.iter().enumerate() {
            if matches!(neighbors.len(), 2 | 3) {
                distnace[id] = Some(0);
                queue.push_front((LightId(id), 0));
            }
        }
        while let Some((light, dist)) = queue.pop_front() {
            for &neighbor in &self.0[light.0] {
                if distnace[neighbor.0].is_none() {
                    distnace[neighbor.0] = Some(dist + 1);
                    queue.push_back((neighbor, dist + 1));
                }
            }
        }
        let deepest = distnace.iter().flatten().max().copied()?;
        distnace
            .iter()
            .positions(|&dist| dist == Some(deepest))
            .exactly_one()
            .ok()
            .map(LightId)
    }
}

impl FromStr for Wiring {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut wiring = Self::default();
        for line in s.trim().lines() {
            let entry = Entry::from_str(line)?;
            for neighbor in entry.neighbors {
                wiring.connect(entry.light, neighbor);
            }
        }
        Ok(wiring)
    }
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<usize> {
    Wiring::from_str(input)?
        .center()
        .map(|light| light.0)
        .ok_or_else(|| miette::miette!("no unique center light"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok_eq;
    use rstest::rstest;

    #[rstest]
    #[case(
        "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
        6
    )]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_ok_eq!(process(input), expected);
    }
}
