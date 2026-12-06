use crate::ParseError;
use itertools::Itertools;
use std::{collections::VecDeque, str::FromStr};

type Point = (i64, i64);

const ANCHORES: [(LightId, Point); 3] = [
    (LightId(1), (47, 30)),
    (LightId(2), (29, 59)),
    (LightId(3), (56, 35)),
];
const TARGET: LightId = LightId(2026);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct LightId(usize);

impl LightId {
    fn max(self, other: Self) -> Self {
        Self(self.0.max(other.0))
    }
}

impl FromStr for LightId {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(Self).map_err(|_| ParseError::InvalidId {
            token: s.to_owned(),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Transform {
    matrix: [[i64; 2]; 2],
    offset: Point,
}

impl Transform {
    const ORIENTATIONS: [[[i64; 2]; 2]; 8] = [
        [[1, 0], [0, 1]],
        [[0, -1], [1, 0]],
        [[-1, 0], [0, -1]],
        [[0, 1], [-1, 0]],
        [[1, 0], [0, -1]],
        [[-1, 0], [0, 1]],
        [[0, 1], [1, 0]],
        [[0, -1], [-1, 0]],
    ];

    const fn apply(self, (row, col): Point) -> Point {
        let [[a, b], [c, d]] = self.matrix;
        (
            a * row + b * col + self.offset.0,
            c * row + d * col + self.offset.1,
        )
    }

    fn fit(anchors: &[(Point, Point)]) -> Option<Self> {
        let &(first_position, firts_coords) = anchors.first()?;
        Self::ORIENTATIONS
            .into_iter()
            .map(|matrix| {
                let (x, y) = Self {
                    matrix,
                    offset: (0, 0),
                }
                .apply(first_position);
                Self {
                    matrix,
                    offset: (firts_coords.0 - x, firts_coords.1 - y),
                }
            })
            .filter(|transform| {
                anchors
                    .iter()
                    .all(|&(position, coords)| transform.apply(position) == coords)
            })
            .exactly_one()
            .ok()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    light: LightId,
    neighbors: Vec<LightId>,
}

impl FromStr for Entry {
    type Err = ParseError;
    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let (light, rest) = line
            .split_once('-')
            .ok_or_else(|| ParseError::MissingDash {
                line: line.to_owned(),
            })?;
        Ok(Self {
            light: light.parse()?,
            neighbors: rest
                .split(',')
                .map(LightId::from_str)
                .collect::<Result<_, _>>()?,
        })
    }
}

#[derive(Debug, Clone, Default)]
struct Wiring(Vec<Vec<LightId>>);

impl Wiring {
    fn connect(&mut self, a: LightId, b: LightId) {
        let needed = a.max(b).0 + 1;
        if self.0.len() < needed {
            self.0.resize_with(needed, Vec::new);
        }
        self.0[a.0].push(b);
        self.0[b.0].push(a);
    }

    fn distance_from(&self, start: LightId) -> Vec<Option<i64>> {
        let mut distance = vec![None; self.0.len()];
        distance[start.0] = Some(0);
        let mut queue = VecDeque::from([(start, 0)]);
        while let Some((light, dist)) = queue.pop_front() {
            for &neighbor in &self.0[light.0] {
                if distance[neighbor.0].is_none() {
                    distance[neighbor.0] = Some(dist + 1);
                    queue.push_back((neighbor, dist + 1));
                }
            }
        }
        distance
    }

    fn positions(&self) -> Option<Vec<Option<Point>>> {
        let corners = self
            .0
            .iter()
            .positions(|neighbors| neighbors.len() == 2)
            .map(LightId)
            .collect_vec();
        let &origin = corners.first()?;
        let from_origin = self.distance_from(origin);
        let (side, along) = corners
            .iter()
            .filter_map(|&corner| Some((from_origin[corner.0]?, corner)))
            .filter(|&(dist, _)| dist > 0)
            .min()?;
        let from_along = self.distance_from(along);
        Some(
            from_origin
                .iter()
                .zip(&from_along)
                .map(|(&to_origin, &to_along)| {
                    let (to_origin, to_along) = (to_origin?, to_along?);
                    Some((
                        i64::midpoint(to_origin + to_along, -side),
                        i64::midpoint(to_origin - to_along, side),
                    ))
                })
                .collect(),
        )
    }
}

impl FromStr for Wiring {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut wiring = Self::default();
        for line in s.trim().lines() {
            let entry = Entry::from_str(line)?;
            for neighbor in entry.neighbors {
                wiring.connect(entry.light, neighbor);
            }
        }
        Ok(wiring)
    }
}

fn locate(input: &str, anchors: &[(LightId, Point)], target: LightId) -> miette::Result<Point> {
    let positions = Wiring::from_str(input)?
        .positions()
        .ok_or_else(|| miette::miette!("wiring has no corner light"))?;
    let position_of = |light: LightId| {
        positions
            .get(light.0)
            .copied()
            .flatten()
            .ok_or_else(|| miette::miette!("light {} is not in the grid", light.0))
    };
    let pairs = anchors
        .iter()
        .map(|&(light, coords)| Ok((position_of(light)?, coords)))
        .collect::<miette::Result<Vec<_>>>()?;
    let transform = Transform::fit(&pairs)
        .ok_or_else(|| miette::miette!("no single orientation fits the anchor lights"))?;
    Ok(transform.apply(position_of(target)?))
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let (x, y) = locate(input, &ANCHORES, TARGET)?;
    Ok(format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok_eq;
    use rstest::rstest;

    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[rstest]
    #[case(LightId(7), (12, 22))]
    #[case(LightId(6), (11, 21))]
    #[case(LightId(4), (10, 20))]
    fn test_locate(#[case] target: LightId, #[case] expected: Point) {
        let anchors = [
            (LightId(1), (11, 20)),
            (LightId(2), (10, 22)),
            (LightId(3), (12, 20)),
        ];
        assert_ok_eq!(locate(EXAMPLE, &anchors, target), expected);
    }
}
