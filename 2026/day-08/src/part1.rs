use crate::{Error, Password};
use std::str::FromStr;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> Result<String, Error> {
    Ok(Password::from_str(input)?.find_password(0))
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
