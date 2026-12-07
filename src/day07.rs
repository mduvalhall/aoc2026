use std::collections::HashMap;

use crate::AocResult;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Location {
    Absolute { x: i32, y: i32 },
    Relative { to: String, dx: i32, dy: i32 },
    Between { a: String, b: String },
}

fn parse_input_part1(input: &str) -> HashMap<String, Location> {
    input.lines().fold(HashMap::new(), |mut locations, line| {
        if line.contains("at") {
            let (name, (x, y)) = line
                .split_once(" is at ")
                .map(|(name, coords)| (name.to_owned(), parse_coords(coords)))
                .unwrap();
            if locations.contains_key(&name) {
                println!("Duplicate key {line}");
            }
            locations.insert(name, Location::Absolute { x, y });
        } else if line.contains("from") {
            let (name, from) = line.split_once(" is ").unwrap();
            let ((dx, dy), from) = from
                .split_once(" from ")
                .map(|(coords, from)| (parse_coords(coords), from.to_owned()))
                .unwrap();
            if locations.contains_key(name) {
                println!("Duplicate key {line}");
            }
            locations.insert(name.to_owned(), Location::Relative { to: from, dx, dy });
        } else {
            let (name, between) = line.split_once(" is between ").unwrap();
            let (a, b) = between.split_once(" and ").unwrap();
            if locations.contains_key(name) {
                println!("Duplicate key {line}");
            }
            locations.insert(
                name.to_owned(),
                Location::Between {
                    a: a.to_owned(),
                    b: b.to_owned(),
                },
            );
        }
        locations
    })
}

fn parse_input_part2(input: &str) -> Vec<(String, Location)> {
    input.lines().fold(Vec::new(), |mut locations, line| {
        if line.contains("at") {
            let (name, (x, y)) = line
                .split_once(" is at ")
                .map(|(name, coords)| (name.to_owned(), parse_coords(coords)))
                .unwrap();
            locations.push((name, Location::Absolute { x, y }));
        } else if line.contains("from") {
            let (name, from) = line.split_once(" is ").unwrap();
            let ((dx, dy), from) = from
                .split_once(" from ")
                .map(|(coords, from)| (parse_coords(coords), from.to_owned()))
                .unwrap();
            locations.push((name.to_owned(), Location::Relative { to: from, dx, dy }));
        } else {
            let (name, between) = line.split_once(" is between ").unwrap();
            let (a, b) = between.split_once(" and ").unwrap();
            locations.push((
                name.to_owned(),
                Location::Between {
                    a: a.to_owned(),
                    b: b.to_owned(),
                },
            ));
        }
        locations
    })
}

fn parse_coords(coords: &str) -> (i32, i32) {
    coords
        .split_once(",")
        .map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap()))
        .unwrap()
}

fn midpoint((x1, y1): (i32, i32), (x2, y2): (i32, i32)) -> (i32, i32) {
    ((x1 + x2) / 2, (y1 + y2) / 2)
}

fn get_part1(name: &str, locations: &HashMap<String, Location>) -> (i32, i32) {
    match locations.get(name).unwrap() {
        Location::Absolute { x, y } => (*x, *y),
        Location::Relative { to, dx, dy } => {
            let (x, y) = get_part1(to, locations);
            (x + dx, y + dy)
        }
        Location::Between { a, b } => {
            let a = get_part1(a, locations);
            let b = get_part1(b, locations);
            midpoint(a, b)
        }
    }
}

pub fn part1(input: &str) -> AocResult {
    let locations = parse_input_part1(input);
    let (x, y) = get_part1("SHOVEL", &locations);
    Ok(format!("{x},{y}"))
}

pub fn part2(input: &str) -> AocResult {
    let _locations = parse_input_part2(input);
    // probably can do it by traversing all available paths and using the one that works
    todo!("Need to implement getting locations from a Vec and managing conflicting information")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B";
        assert_eq!(part1(input).unwrap(), "10185,13797");
    }
}
