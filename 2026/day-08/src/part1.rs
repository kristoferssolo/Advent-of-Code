use crate::{Error, ParseError};
use std::{num::NonZeroUsize, str::FromStr};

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
        let start = self.parameters.start_pos.get() - 1;
        let end = start + self.parameters.len;

        let mut letters = self.seed.chars().collect::<Vec<_>>();
        let mut step = 1;
        while letters.len() < end {
            let append_from = letters.len();
            letters.extend_from_within(step - 1..2 * step - 1);
            letters[append_from..].reverse();
            step += 1;
        }
        letters[start..end].iter().collect()
    }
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
        "dceacbed"
    )]
    fn test_process(#[case] input: &str, #[case] expected: String) {
        assert_ok_eq!(process(input), expected);
    }
}
