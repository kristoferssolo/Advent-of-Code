use crate::{Error, ParseError};
use std::{num::NonZeroUsize, str::FromStr};

const START_OFFSET: usize = 100_000_000_000_000;

#[derive(Debug, Clone, Copy)]
struct Parameters {
    /// 1-indexed
    start_pos: NonZeroUsize,
    len: usize,
}

#[derive(Debug, Clone)]
struct Password {
    seed: String,
    parameters: Parameters,
}

impl Password {
    fn find_password(&self) -> String {
        let seed = self.seed.chars().collect::<Vec<_>>();
        let start = START_OFFSET + self.parameters.start_pos.get() - 1;
        let end = start + self.parameters.len;

        (start..end)
            .map(|position| seed[seed_position(position, seed.len())])
            .collect()
    }
}

/// Follows a 0-indexed position in the extended string back to the seed letter
/// it was copied from.
const fn seed_position(mut position: usize, seed_len: usize) -> usize {
    while position >= seed_len {
        // Steps before `step` append `step * (step - 1) / 2` letters in total.
        let appended = position - seed_len;
        let step = usize::midpoint(1, (8 * appended + 1).isqrt());
        let offset = appended - step * (step - 1) / 2;
        // Step `step` copies `step - 1..=2 * step - 2` in reverse.
        position = 2 * step - 2 - offset;
    }
    position
}

impl FromStr for Password {
    type Err = ParseError;
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut lines = input.lines();
        let mut field = |label: &'static str| {
            lines
                .next()
                .and_then(|line| line.strip_prefix(label))
                .ok_or(ParseError::MissingField { label })
        };

        let seed = field("Seed: ")?.to_owned();
        // With a shorter seed, step 2 would read past the end of the string.
        if seed.chars().count() < 2 {
            return Err(ParseError::SeedTooShort { seed });
        }

        Ok(Self {
            seed,
            parameters: Parameters {
                start_pos: field("Password start: ")?.parse()?,
                len: field("Password length: ")?.parse()?,
            },
        })
    }
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<String, Error> {
    Ok(Password::from_str(input)?.find_password())
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok_eq;
    use rstest::rstest;

    #[rstest]
    #[case(
        "Seed: abcde
Password start: 60
Password length: 8",
        "edebcaac"
    )]
    fn test_process(#[case] input: &str, #[case] expected: String) {
        assert_ok_eq!(process(input), expected);
    }
}
