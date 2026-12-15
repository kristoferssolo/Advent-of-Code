use crate::Error;

#[tracing::instrument(skip(_input))]
pub fn process(_input: &str) -> Result<usize, Error> {
    todo!("day xx - part 1");
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok_eq;
    use rstest::rstest;

    #[rstest]
    #[case("", 0)]
    fn test_process(#[case] input: &str, #[case] expected: usize) {
        assert_ok_eq!(process(input), expected);
    }
}
