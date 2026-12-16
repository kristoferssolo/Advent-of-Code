use itertools::Itertools;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    hash::Hash,
    iter::once,
    str::FromStr,
};

use crate::ParseError;

const ENTRANCE: char = 'T';

type Position = (usize, usize);

type Links = HashMap<(Side, Side), usize>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Side {
    North,
    East,
    South,
    West,
}

impl Side {
    const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    const fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }

    const fn door(self, size: usize) -> Position {
        let (middle, last) = (size / 2, size - 1);
        match self {
            Self::North => (0, middle),
            Self::East => (middle, last),
            Self::South => (last, middle),
            Self::West => (middle, 0),
        }
    }

    fn step(self, (row, col): Position, size: usize) -> Option<Position> {
        let (row, col) = match self {
            Self::North => (row.checked_sub(1)?, col),
            Self::East => (row, col + 1),
            Self::South => (row + 1, col),
            Self::West => (row, col.checked_sub(1)?),
        };
        (row < size && col < size).then_some((row, col))
    }
}

#[derive(Debug)]
struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<bool>>,
}

impl Room {
    fn mundane_links(&self) -> Links {
        let size = self.mundane.len();
        links(
            |side| side.door(size),
            |position| {
                Side::ALL
                    .into_iter()
                    .filter_map(|side| side.step(position, size))
                    .filter(|&(row, col)| self.mundane[row][col])
                    .map(|next| (next, 1))
                    .collect()
            },
        )
    }

    fn recursive_links(&self, inner: &HashMap<char, Links>) -> Links {
        let size = self.recursive.len();
        links(
            |side| (side.door(size), side),
            |(position, side)| {
                let (row, col) = position;
                let room = &inner[&self.recursive[row][col]];

                let accross = Side::ALL
                    .into_iter()
                    .filter_map(|to| Some(((position, to), *room.get(&(side, to))?)));
                let next_room = side
                    .step(position, size)
                    .map(|next| ((next, side.opposite()), 1));

                accross.chain(next_room).collect()
            },
        )
    }
}

#[derive(Debug)]
pub struct Workshop(HashMap<char, Room>);

impl Workshop {
    pub fn fewest_steps(&self, expansions: usize) -> Option<usize> {
        let mundane = self.links(Room::mundane_links);
        let expanded = (0..=expansions).fold(mundane, |inner, _| {
            self.links(|room| room.recursive_links(&inner))
        });
        expanded[&ENTRANCE].get(&(Side::West, Side::East)).copied()
    }

    fn links(&self, room_links: impl Fn(&Room) -> Links) -> HashMap<char, Links> {
        self.0
            .iter()
            .map(|(&name, room)| (name, room_links(room)))
            .collect()
    }
}

impl FromStr for Workshop {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let rooms = input
            .split("\n\n")
            .map(str::trim)
            .filter(|block| !block.is_empty())
            .tuples()
            .map(|(header, recursive, mundane)| {
                let room = Room {
                    recursive: recursive.lines().map(|row| row.chars().collect()).collect(),
                    mundane: parse_mundane(mundane)?,
                };
                Ok((parse_name(header)?, room))
            })
            .collect::<Result<HashMap<_, _>, ParseError>>()?;

        let unknown = rooms
            .values()
            .flat_map(|room| room.recursive.iter().flatten())
            .chain(once(&ENTRANCE))
            .find(|name| !rooms.contains_key(name));
        if let Some(&name) = unknown {
            return Err(ParseError::UnknownRoom { name });
        }
        Ok(Self(rooms))
    }
}

fn parse_name(header: &str) -> Result<char, ParseError> {
    header
        .strip_prefix("Room \"")
        .and_then(|rest| rest.strip_suffix("\":"))
        .and_then(|name| name.chars().exactly_one().ok())
        .ok_or_else(|| ParseError::InvalidHeader {
            text: header.to_owned(),
        })
}

fn parse_mundane(diagram: &str) -> Result<Vec<Vec<bool>>, ParseError> {
    diagram
        .lines()
        .map(|row| {
            row.chars()
                .map(|tile| match tile {
                    '.' => Ok(true),
                    '#' => Ok(false),
                    _ => Err(ParseError::UnknownTile { tile }),
                })
                .collect()
        })
        .collect()
}

fn links<Node: Copy + Ord + Hash>(
    door: impl Fn(Side) -> Node,
    neighbors: impl Fn(Node) -> Vec<(Node, usize)>,
) -> Links {
    Side::ALL
        .into_iter()
        .flat_map(|from| {
            let distances = distances(door(from), &neighbors);
            Side::ALL
                .into_iter()
                .filter(move |&to| to != from)
                .filter_map(|to| Some(((from, to), *distances.get(&door(to))?)))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn distances<Node: Copy + Ord + Hash>(
    start: Node,
    neighbors: impl Fn(Node) -> Vec<(Node, usize)>,
) -> HashMap<Node, usize> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = BinaryHeap::from([Reverse((0, start))]);

    while let Some(Reverse((distance, node))) = queue.pop() {
        if distance > distances[&node] {
            continue;
        }
        for (next, steps) in neighbors(node) {
            let total = distance + steps;
            if distances.get(&next).is_none_or(|&known| total < known) {
                distances.insert(next, total);
                queue.push(Reverse((total, next)));
            }
        }
    }
    distances
}
