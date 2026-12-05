use crate::ParseError;
use std::{collections::HashSet, str::FromStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Append(usize),                      // [A]
    Multiply(usize),                    // [*A]
    Divide(usize),                      // [/A]
    Replace { from: usize, to: usize }, // [A->]
    Octal,                              // [oct]
    Backspace,                          // [bksp]
}

impl Button {
    fn parse_body(body: &str) -> Option<Self> {
        match body {
            "oct" => return Some(Self::Octal),
            "bksp" => return Some(Self::Backspace),
            _ => {}
        }
        if let Some((from, to)) = body.split_once("->") {
            return Some(Self::Replace {
                from: from.parse().ok()?,
                to: to.parse().ok()?,
            });
        }
        if let Some(factor) = body.strip_prefix('*') {
            return Some(Self::Multiply(factor.parse().ok()?));
        }
        if let Some(divisor) = body.strip_prefix('/') {
            return Some(Self::Divide(divisor.parse().ok()?));
        }
        Some(Self::Append(body.parse().ok()?))
    }

    fn press(self, value: usize) -> usize {
        match self {
            Self::Append(digits) => {
                let width = digits.checked_ilog10().map_or(1, |log| log + 1);
                value * 10usize.pow(width) + digits
            }
            Self::Multiply(factor) => value * factor,
            Self::Divide(divisor) => value / divisor,
            Self::Replace { from, to } => value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .expect("replacing digits with digits yields digits"),
            Self::Octal => format!("{value:o}")
                .parse()
                .expect("octal digits are decimal digits"),
            Self::Backspace => value / 10,
        }
    }
}

impl FromStr for Button {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let body = s
            .strip_prefix('[')
            .ok_or(ParseError::MissingPrefix)?
            .strip_suffix(']')
            .ok_or(ParseError::MissingSuffix)?;
        Self::parse_body(body).ok_or_else(|| ParseError::InvalidButton {
            token: s.to_owned(),
        })
    }
}

#[derive(Debug, Clone)]
struct Panel(Vec<Button>);

impl Panel {
    fn reachable(&self, max_pressed: usize) -> HashSet<usize> {
        let mut seen = HashSet::from([0]);
        let mut frontier = vec![0];
        for _ in 0..max_pressed {
            frontier = frontier
                .iter()
                .flat_map(|&value| self.0.iter().map(move |button| button.press(value)))
                .filter(|&next| seen.insert(next))
                .collect();
        }
        seen
    }
}

impl FromStr for Panel {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            s.split_whitespace()
                .map(Button::from_str)
                .collect::<Result<Vec<_>, _>>()?,
        ))
    }
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<usize> {
    Ok(Panel::from_str(input)?.reachable(3).into_iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok_eq;
    use rstest::rstest;

    #[rstest]
    #[case(0, Button::Append(3), 3)]
    #[case(3, Button::Append(3), 33)]
    #[case(0, Button::Multiply(11), 0)]
    #[case(123, Button::Multiply(11), 1353)]
    #[case(118, Button::Divide(7), 16)]
    #[case(16, Button::Divide(7), 2)]
    #[case(101, Button::Replace { from: 1, to: 8 }, 808)]
    #[case(0, Button::Replace { from: 0, to: 8 }, 8)]
    #[case(123, Button::Octal, 173)]
    #[case(173, Button::Octal, 255)]
    #[case(26, Button::Backspace, 2)]
    #[case(2, Button::Backspace, 0)]
    #[case(0, Button::Backspace, 0)]
    fn test_press(#[case] value: usize, #[case] button: Button, #[case] expected: usize) {
        assert_eq!(button.press(value), expected);
    }

    #[rstest]
    #[case("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268)]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_ok_eq!(process(input), expected);
    }
}
