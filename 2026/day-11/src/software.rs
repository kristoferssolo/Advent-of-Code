#![expect(
    clippy::result_large_err,
    reason = "unsynn! generates code that returns the large unsynn::Error by value"
)]

use crate::ParseError;
use itertools::Itertools;
use std::{ops::RangeInclusive, str::FromStr};
use unsynn::{Assign, Cons, Gt, IParse, Lt, Minus, Plus, ToTokens, unsynn};

unsynn! {
    keyword Acc = "acc";
    keyword If = "if";

    enum Operation {
        Add(Cons<Acc, Plus, i64>),
        SubtractFrom(Cons<i64, Minus, Acc>)
    }

    enum Condition {
        Below(Cons<Acc, Lt, i64>),
        Above(Cons<Acc, Gt, i64>),
    }

    struct Instruction {
        target: Cons<Acc, Assign>,
        operation: Operation,
        condition: Option<Cons<If, Condition>>
    }
}

impl Operation {
    const fn eval(&self, acc: i64) -> i64 {
        match self {
            Self::Add(Cons { third: x, .. }) => acc + *x,
            Self::SubtractFrom(Cons { first: x, .. }) => *x - acc,
        }
    }

    const fn undo(&self, range: &RangeInclusive<i64>) -> RangeInclusive<i64> {
        let (start, end) = (*range.start(), *range.end());
        match self {
            Self::Add(Cons { third: x, .. }) => start - *x..=end - *x,
            Self::SubtractFrom(Cons { first: x, .. }) => *x - end..=*x - start,
        }
    }
}

impl Condition {
    const fn eval(&self, acc: i64) -> bool {
        match self {
            Self::Below(Cons { third: y, .. }) => acc < *y,
            Self::Above(Cons { third: y, .. }) => acc > *y,
        }
    }

    const fn split(&self) -> (RangeInclusive<i64>, RangeInclusive<i64>) {
        match self {
            Self::Below(Cons { third: y, .. }) => (i64::MIN..=*y - 1, *y..=i64::MAX),
            Self::Above(Cons { third: y, .. }) => (*y + 1..=i64::MAX, i64::MIN..=*y),
        }
    }
}

impl Instruction {
    fn run(&self, acc: i64) -> i64 {
        let applies = self
            .condition
            .as_ref()
            .is_none_or(|condition| condition.second.eval(acc));
        if applies {
            return self.operation.eval(acc);
        }
        acc
    }

    fn undo(&self, ranges: &[RangeInclusive<i64>]) -> Vec<RangeInclusive<i64>> {
        let ran = ranges.iter().map(|range| self.operation.undo(range));
        let Some(condition) = &self.condition else {
            return ran.collect();
        };
        let (met, unmet) = condition.second.split();
        let skipped = ranges.iter().filter_map(|range| overlap(range, &unmet));

        ran.filter_map(|range| overlap(&range, &met))
            .chain(skipped)
            .sorted_unstable_by_key(|range| *range.start())
            .coalesce(|left, right| {
                if *left.end() + 1 == *right.start() {
                    Ok(*left.start()..=*right.end())
                } else {
                    Err((left, right))
                }
            })
            .collect()
    }
}

fn overlap(left: &RangeInclusive<i64>, right: &RangeInclusive<i64>) -> Option<RangeInclusive<i64>> {
    let start = *left.start().max(right.start());
    let end = *left.end().min(right.end());
    (start <= end).then_some(start..=end)
}

pub struct Software(Vec<Instruction>);

impl Software {
    pub fn locate(&self, item: i64) -> i64 {
        self.0
            .iter()
            .fold(item, |acc, instruction| instruction.run(acc))
    }

    pub fn inputs_for(&self, output: i64) -> Vec<RangeInclusive<i64>> {
        let target = output..=output;
        self.0
            .iter()
            .rev()
            .fold(vec![target], |ranges, instruction| {
                instruction.undo(&ranges)
            })
    }
}

impl FromStr for Software {
    type Err = ParseError;
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        input
            .lines()
            .map(|line| {
                line.to_token_iter()
                    .parse_all()
                    .map_err(|error| ParseError::Instruction {
                        line: line.to_owned(),
                        reason: error.to_string(),
                    })
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }
}
