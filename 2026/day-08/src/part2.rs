use crate::{Error, Password};
use std::str::FromStr;

const START_OFFSET: usize = 100_000_000_000_000;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<String, Error> {
    Ok(Password::from_str(input)?.find_password(START_OFFSET))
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
