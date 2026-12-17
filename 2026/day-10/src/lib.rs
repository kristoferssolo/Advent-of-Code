pub mod part1;
pub mod part2;
pub mod part2_fast;
mod region;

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
    #[error("the robot at row {row}, column {col} cannot reach a shelter")]
    NoShelter { row: usize, col: usize },
    #[error("no instruction sequence shelters every robot at once")]
    NoSequence,
}
