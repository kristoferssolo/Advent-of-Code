use std::str::FromStr;

use crate::ParseError;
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
}

impl Condition {
    const fn eval(&self, acc: i64) -> bool {
        match self {
            Self::Below(Cons { third: y, .. }) => acc < *y,
            Self::Above(Cons { third: y, .. }) => acc > *y,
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
}

pub struct Software(Vec<Instruction>);

impl Software {
    pub fn locate(&self, item: i64) -> i64 {
        self.0
            .iter()
            .fold(item, |acc, instruction| instruction.run(acc))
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
