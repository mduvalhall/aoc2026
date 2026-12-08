use std::str::FromStr;

use crate::AocResult;

struct Parameters {
    seed: String,
    password_start: usize,
    password_length: usize,
}

impl FromStr for Parameters {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.lines();
        let seed = lines
            .next()
            .unwrap()
            .trim_start_matches("Seed: ")
            .to_owned();
        let password_start = lines
            .next()
            .unwrap()
            .trim_start_matches("Password start: ")
            .parse()
            .unwrap();
        let password_length = lines
            .next()
            .unwrap()
            .trim_start_matches("Password length: ")
            .parse()
            .unwrap();
        Ok(Self {
            seed,
            password_start,
            password_length,
        })
    }
}

pub fn part1(input: &str) -> AocResult {
    let mut parameters = Parameters::from_str(input)?;
    let mut start = 0;
    let mut width = 1;
    while parameters.seed.len() <= parameters.password_start + parameters.password_length {
        let prefix = &parameters.seed[start..start + width];
        let reversed: String = prefix.chars().rev().collect();
        dbg!(start, width, prefix, &parameters.seed);
        parameters.seed.push_str(&reversed);
        start += 1;
        width += 1;
    }
    Ok(parameters.seed
        [parameters.password_start - 1..parameters.password_start - 1 + parameters.password_length]
        .to_owned())
}

pub fn part2(_input: &str) -> AocResult {
    todo!()
}
