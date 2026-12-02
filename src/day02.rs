use crate::AocResult;

#[derive(Clone, Copy, PartialOrd, Ord, PartialEq, Eq)]
enum WayPoint {
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Red,
}

impl WayPoint {
    fn next(&self) -> Self {
        match self {
            WayPoint::Red => WayPoint::Orange,
            WayPoint::Orange => WayPoint::Yellow,
            WayPoint::Yellow => WayPoint::Green,
            WayPoint::Green => WayPoint::Blue,
            WayPoint::Blue => WayPoint::Violet,
            WayPoint::Violet => WayPoint::Red,
        }
    }
}

impl TryFrom<char> for WayPoint {
    type Error = String;
    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(format!("Unknown waypoint colour: {c}")),
        }
    }
}

impl From<WayPoint> for char {
    fn from(w: WayPoint) -> Self {
        match w {
            WayPoint::Red => 'r',
            WayPoint::Orange => 'o',
            WayPoint::Yellow => 'y',
            WayPoint::Green => 'g',
            WayPoint::Blue => 'b',
            WayPoint::Violet => 'v',
        }
    }
}

fn parse_input(input: &str) -> Result<Vec<WayPoint>, String> {
    input.chars().map(|c| c.try_into()).collect()
}

fn distance(program: Vec<WayPoint>) -> i32 {
    let mut waypoint = WayPoint::Red;
    let mut distance = 0;
    for instruction in program {
        waypoint = waypoint.next();
        distance += 1;
        while waypoint != instruction {
            waypoint = waypoint.next();
            distance += 1;
        }
    }
    distance
}

pub fn part1(input: &str) -> AocResult {
    let program = parse_input(input)?;
    let distance = distance(program);
    Ok(distance.to_string())
}

pub fn part2(input: &str) -> AocResult {
    let mut program = parse_input(input)?;
    program.sort_by(|a, b| b.cmp(a));
    let distance = distance(program);
    Ok(distance.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        const PROGRAMS: [&str; 3] = ["roygbv", "vbgyor", "vvvvvv"];
        assert_eq!(part1(PROGRAMS[0]).unwrap(), "11");
        assert_eq!(part1(PROGRAMS[1]).unwrap(), "30");
        assert_eq!(part1(PROGRAMS[2]).unwrap(), "35");
    }

    #[test]
    fn test_part2() {
        const PROGRAMS: [&str; 3] = ["vrvbvg", "groovyyoyo", "roygbvroygbvroygbv"];
        assert_eq!(part2(PROGRAMS[0]).unwrap(), "33");
        assert_eq!(part2(PROGRAMS[1]).unwrap(), "55");
        assert_eq!(part2(PROGRAMS[2]).unwrap(), "103");
    }
}
