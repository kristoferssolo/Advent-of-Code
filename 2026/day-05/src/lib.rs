pub mod part1;
pub mod part2;

use miette::Diagnostic;
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
pub(crate) enum ParseError {
    #[error("incalid button {token:?}")]
    InvalidButton { token: String },
    #[error("missing '[' prefix")]
    MissingPrefix,
    #[error("missing ']' suffix")]
    MissingSuffix,
}
