pub mod part1;
pub mod part2;

use miette::Diagnostic;
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
pub(crate) enum ParseError {
    #[error("missing '-' in line {line:?}")]
    MissingDash { line: String },
    #[error("invalid light id {token:?}")]
    InvalidId { token: String },
}
