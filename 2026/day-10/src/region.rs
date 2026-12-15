use crate::ParseError;
use std::str::FromStr;

pub type Position = (usize, usize);

pub const OFFSETS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl TryFrom<char> for Tile {
    type Error = ParseError;
    fn try_from(tile: char) -> Result<Self, Self::Error> {
        match tile {
            '.' => Ok(Self::Path),
            '#' => Ok(Self::Crystal),
            '@' => Ok(Self::Robot),
            'S' => Ok(Self::Shelter),
            _ => Err(ParseError::UnknownTile { tile }),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Region(Vec<Vec<Tile>>);

impl Region {
    pub fn tile(&self, (row, col): Position) -> Option<Tile> {
        self.0.get(row)?.get(col).copied()
    }

    pub fn robots(&self) -> impl Iterator<Item = Position> {
        self.0.iter().enumerate().flat_map(|(row, tiles)| {
            tiles
                .iter()
                .enumerate()
                .filter(|(_, tile)| **tile == Tile::Robot)
                .map(move |(col, _)| (row, col))
        })
    }
}

impl FromStr for Region {
    type Err = ParseError;
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        input
            .lines()
            .map(|line| line.chars().map(Tile::try_from).collect())
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

pub fn step((row, col): Position, offset: (isize, isize)) -> Option<Position> {
    Some((
        row.checked_add_signed(offset.0)?,
        col.checked_add_signed(offset.1)?,
    ))
}
