pub mod part1;
pub mod part2;
mod software;

use miette::Diagnostic;
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
pub enum Error {
    #[error(transparent)]
    #[diagnostic(transparent)]
    Parse(#[from] ParseError),
}

#[derive(Debug, Error, Diagnostic)]
pub enum ParseError {
    #[error("invalid instruction {line:?}: {reason}")]
    Instruction { line: String, reason: String },
}
