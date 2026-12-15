mod board;
pub mod part1;
pub mod part2;

pub use board::Board;
use miette::Diagnostic;
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
pub enum Error {
    #[error(transparent)]
    #[diagnostic(transparent)]
    Parse(#[from] ParseError),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Solve(#[from] SolveError),
}

#[derive(Debug, Error, Diagnostic)]
pub enum ParseError {
    #[error("unknown tile {tile:?}")]
    UnknownTile { tile: char },
}

#[derive(Debug, Error, Diagnostic)]
pub enum SolveError {
    #[error("some damaged traces could not be deduced")]
    Unrepaired,
}
