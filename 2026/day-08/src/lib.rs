pub mod part1;
pub mod part2;
mod password;

use miette::Diagnostic;
pub use password::Password;
use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
pub enum Error {
    #[error(transparent)]
    #[diagnostic(transparent)]
    Parse(#[from] ParseError),
}

#[derive(Debug, Error, Diagnostic)]
pub enum ParseError {
    #[error("expected a line starting with {label:?}")]
    MissingField { label: &'static str },
    #[error("seed {seed:?} needs at least two letters")]
    SeedTooShort { seed: String },
    #[error("invalid number")]
    InvalidNumber(#[from] ParseIntError),
}
