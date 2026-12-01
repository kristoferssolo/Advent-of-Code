use itertools::Itertools;
use miette::Diagnostic;
use std::{cmp::Reverse, num::ParseIntError, str::FromStr};
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
enum ParseError {
    #[error("invalid container id {line:?}")]
    InvalidContainerId {
        line: String,
        #[source]
        source: ParseIntError,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct ContainerId(usize);

impl FromStr for ContainerId {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse::<usize>()
            .map(Self)
            .map_err(|source| ParseError::InvalidContainerId {
                line: s.to_owned(),
                source,
            })
    }
}

#[derive(Debug, Clone)]
struct Containers(Vec<ContainerId>);

impl Containers {
    fn counts(&self) -> Vec<u32> {
        let len = self.0.iter().map(|id| id.0 + 1).max().unwrap_or(0);
        let mut counts = vec![0; len];
        for id in &self.0 {
            counts[id.0] += 1;
        }
        counts
    }
}

impl FromStr for Containers {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.lines()
            .map(str::parse)
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<usize> {
    let containers = Containers::from_str(input)?;
    let product = containers
        .counts()
        .into_iter()
        .enumerate()
        .filter(|&(_, count)| count > 0)
        .k_smallest_by_key(3, |&(id, count)| (count, Reverse(id)))
        .map(|(id, _)| id)
        .product();
    Ok(product)
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok_eq;
    use rstest::rstest;

    #[rstest]
    #[case(
        "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76",
        193_050
    )]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_ok_eq!(process(input), expected);
    }
}
