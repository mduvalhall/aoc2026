use std::{env, error};

use aoc2026::{Part, Solver, day01, day02};

static SOLUTIONS: &[(Solver, Solver)] =
    &[(day01::part1, day01::part2), (day02::part1, day02::part2)];

fn main() -> Result<(), Box<dyn error::Error>> {
    let day: usize = match env::args().nth(1) {
        Some(day) => day.parse()?,
        None => return Err("Usage: cargo run --release -- [day]".into()),
    };

    let part: Part = match env::args().nth(2) {
        Some(part) => part.parse()?,
        None => Part::default(),
    };

    if day > SOLUTIONS.len() {
        return Err(format!("Day {day} not yet implemented").into());
    }

    let input = std::fs::read_to_string(format!("inputs/day{day:02}.txt"))?;

    if matches!(part, Part::Both | Part::First) {
        println!("Part 1: {}", SOLUTIONS[day - 1].0(&input)?);
    }
    if matches!(part, Part::Both | Part::Second) {
        println!("Part 2: {}", SOLUTIONS[day - 1].1(&input)?);
    }

    Ok(())
}
