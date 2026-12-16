pub mod part1;
pub mod part2;
mod workshop;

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
    #[error("invalid room header {text:?}")]
    InvalidHeader { text: String },
    #[error("unknown tile {tile:?}")]
    UnknownTile { tile: char },
    #[error("the schematic does not describe room {name:?}")]
    UnknownRoom { name: char },
}

#[derive(Debug, Error, Diagnostic)]
pub enum SolveError {
    #[error("no path leads from the front door to the receiving department")]
    NoPath,
}
