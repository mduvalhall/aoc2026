use std::{env, error};

use aoc2026::{Part, Solver, day01, day02, day03, day04, day05, day06, day07, day08, day09};

static SOLUTIONS: &[(Solver, Solver)] = &[
    (day01::part1, day01::part2),
    (day02::part1, day02::part2),
    (day03::part1, day03::part2),
    (day04::part1, day04::part2),
    (day05::part1, day05::part2),
    (day06::part1, day06::part2),
    (day07::part1, day07::part2),
    (day08::part1, day08::part2),
    (day09::part1, day09::part2),
];

fn main() -> Result<(), Box<dyn error::Error>> {
    let day = match env::args().nth(1) {
        Some(day) => {
            let day: usize = day.parse()?;
            if day > SOLUTIONS.len() {
                return Err(format!("Day {day} not yet implemented").into());
            }
            day
        }
        None => return Err("Usage: cargo run [--release] -- [day] [1 | 2]".into()),
    };

    let part: Part = match env::args().nth(2) {
        Some(part) => part.parse()?,
        None => Part::Both,
    };

    let input = std::fs::read_to_string(format!("inputs/day{day:02}.txt"))?;

    if matches!(part, Part::Both | Part::First) {
        println!("Part 1: {}", SOLUTIONS[day - 1].0(&input)?);
    }
    if matches!(part, Part::Both | Part::Second) {
        println!("Part 2: {}", SOLUTIONS[day - 1].1(&input)?);
    }

    Ok(())
}
