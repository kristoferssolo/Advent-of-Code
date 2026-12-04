use crate::ParseError;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<usize> {
    todo!("day xx - part 2");
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok_eq;
    use rstest::rstest;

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
