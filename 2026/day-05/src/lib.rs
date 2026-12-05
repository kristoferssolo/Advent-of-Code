pub mod part1;
pub mod part2;

use miette::Diagnostic;
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
#[expect(
    dead_code,
    clippy::empty_enums,
    reason = "add variants as the day's parser needs them"
)]
pub(crate) enum ParseError {}
