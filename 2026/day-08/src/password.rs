use crate::ParseError;
use std::{num::NonZeroUsize, str::FromStr};

#[derive(Debug, Clone, Copy)]
struct Parameters {
    /// 1-indexed
    start_pos: NonZeroUsize,
    len: usize,
}

#[derive(Debug, Clone)]
pub struct Password {
    seed: String,
    parameters: Parameters,
}

impl Password {
    /// Reads the password, starting `start_offset` letters after `start_pos`.
    pub fn find_password(&self, start_offset: usize) -> String {
        let seed = self.seed.chars().collect::<Vec<_>>();
        let start = start_offset + self.parameters.start_pos.get() - 1;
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
