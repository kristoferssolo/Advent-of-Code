use crate::ParseError;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Color {
    type Error = ParseError;
    fn try_from(ch: char) -> Result<Self, Self::Error> {
        match ch {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(ParseError::InvalidColorChar { ch }),
        }
    }
}

#[derive(Debug, Clone)]
struct Barcode(Vec<Option<Color>>);

impl Barcode {
    fn min_period(&self) -> usize {
        (1..=self.0.len())
            .find(|&period| self.fits_period(period))
            .unwrap_or(1)
    }

    fn fits_period(&self, period: usize) -> bool {
        let mut slots: Vec<Option<Color>> = vec![None; period];

        for (idx, cell) in self.0.iter().enumerate() {
            let Some(color) = cell else {
                continue;
            };
            let slot = &mut slots[idx % period];

            match slot {
                None => *slot = Some(*color),
                Some(existing) if *existing != *color => return false,
                Some(_) => {}
            }
        }

        true
    }
}

impl FromStr for Barcode {
    type Err = ParseError;
    fn from_str(line: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            line.chars()
                .map(|ch| match ch {
                    '?' => Ok(None),
                    ch => Color::try_from(ch).map(Some),
                })
                .collect::<Result<Vec<_>, _>>()?,
        ))
    }
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<usize> {
    Ok(input
        .lines()
        .map(|line| Barcode::from_str(line).map(|barcode| barcode.min_period()))
        .sum::<Result<_, _>>()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_ok, assert_ok_eq};
    use rstest::rstest;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    fn test_barcode(#[case] input: &str, #[case] expected: usize) {
        let barcode = assert_ok!(Barcode::from_str(input));
        assert_eq!(barcode.min_period(), expected);
    }

    #[rstest]
    #[case(
        "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
",
        16
    )]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_ok_eq!(process(input), expected);
    }
}
