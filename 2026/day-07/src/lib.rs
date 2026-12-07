pub mod part1;
pub mod part2;

use miette::Diagnostic;
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
pub enum Error {
    #[error(transparent)]
    #[diagnostic(transparent)]
    Parse(#[from] ParseError),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Resolve(#[from] ResolveError),
}

#[derive(Debug, Error, Diagnostic)]
pub enum ParseError {
    #[error("unrecognized line {line:?}")]
    InvalidLine { line: String },
    #[error("invalid coordinates {token:?}")]
    InvalidCoords { token: String },
}

#[derive(Debug, Error, Diagnostic)]
pub enum ResolveError {
    #[error("unknown location {name:?}")]
    UnknownLocation { name: String },
    #[error("cycle through location {name:?}")]
    Cycle { name: String },
}
