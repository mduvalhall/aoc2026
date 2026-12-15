use std::str::FromStr;

use crate::AocResult;

struct Parameters {
    seed: String,
    start: u64,
    length: u64,
}

impl FromStr for Parameters {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (seed, start, length) = take(s.lines());
        let (seed, start, length) = (
            trim(seed, "Seed: "),
            trim(start, "Password start: "),
            trim(length, "Password length: "),
        );
        let (start, length) = (start.parse().unwrap(), length.parse().unwrap());
        Ok(Self {
            seed,
            start,
            length,
        })
    }
}

fn take<'a>(mut lines: impl Iterator<Item = &'a str>) -> (&'a str, &'a str, &'a str) {
    (
        lines.next().unwrap(),
        lines.next().unwrap(),
        lines.next().unwrap(),
    )
}

fn trim<'a>(s: &'a str, prefix: &'a str) -> String {
    s.trim_start_matches(prefix).to_owned()
}

pub fn part1(input: &str) -> AocResult {
    let mut params = Parameters::from_str(input)?;
    let mut start = 0;
    let mut width = 1;
    while params.seed.len() as u64 <= params.start + params.length {
        let prefix = &params.seed[start..start + width];
        let reversed: String = prefix.chars().rev().collect();
        dbg!(start, width, prefix, &params.seed);
        params.seed.push_str(&reversed);
        start += 1;
        width += 1;
    }
    Ok(
        params.seed[params.start as usize - 1..params.start as usize - 1 + params.length as usize]
            .to_owned(),
    )
}

pub fn part2(_input: &str) -> AocResult {
    todo!()
}
