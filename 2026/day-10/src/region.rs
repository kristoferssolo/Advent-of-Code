use crate::ParseError;
use std::{
    collections::{HashMap, VecDeque, hash_map::Entry},
    str::FromStr,
};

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
        self.positions(Tile::Robot)
    }

    pub fn positions(&self, wanted: Tile) -> impl Iterator<Item = Position> {
        self.0.iter().enumerate().flat_map(move |(row, tiles)| {
            tiles
                .iter()
                .enumerate()
                .filter(move |(_, tile)| **tile == wanted)
                .map(move |(col, _)| (row, col))
        })
    }

    pub fn open_neighbour(&self, position: Position, offset: (isize, isize)) -> Option<Position> {
        let next = step(position, offset)?;
        (self.tile(next)? != Tile::Crystal).then_some(next)
    }

    pub fn shelter_distances(&self) -> HashMap<Position, usize> {
        let mut distances = self
            .positions(Tile::Shelter)
            .map(|shelter| (shelter, 0))
            .collect::<HashMap<_, _>>();
        let mut queue = distances.keys().copied().collect::<VecDeque<_>>();

        while let Some(position) = queue.pop_front() {
            let distance = distances[&position] + 1;
            for offset in OFFSETS {
                let Some(next) = self.open_neighbour(position, offset) else {
                    continue;
                };
                if let Entry::Vacant(entry) = distances.entry(next) {
                    entry.insert(distance);
                    queue.push_back(next);
                }
            }
        }
        distances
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
