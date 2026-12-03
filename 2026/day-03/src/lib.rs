pub mod fast;
pub mod part1;
pub mod part2;

use miette::Diagnostic;
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
pub(crate) enum ParseError {
    #[error("invalid tile character {ch:?}")]
    InvalidCharacter { ch: char },
}
