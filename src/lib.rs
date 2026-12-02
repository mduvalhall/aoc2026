mod counter;
pub mod day01;
pub mod day02;

use std::{error, str};

pub type AocResult = Result<String, Box<dyn std::error::Error>>;
pub type Solver = fn(&str) -> AocResult;

#[derive(Default)]
pub enum Part {
    #[default]
    Both,
    First,
    Second,
}

impl str::FromStr for Part {
    type Err = Box<dyn error::Error>;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let i: usize = s.parse()?;
        match i {
            1 => Ok(Self::First),
            2 => Ok(Self::Second),
            _ => Err("Part can only be 1 or 2".into()),
        }
    }
}
