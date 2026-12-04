use std::collections::{HashSet, VecDeque};

use crate::AocResult;

#[derive(Debug, Clone, Copy, Eq)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Any,
}

impl PartialEq for Colour {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Colour::Red, Colour::Red) => true,
            (Colour::Orange, Colour::Orange) => true,
            (Colour::Yellow, Colour::Yellow) => true,
            (Colour::Green, Colour::Green) => true,
            (Colour::Blue, Colour::Blue) => true,
            (Colour::Violet, Colour::Violet) => true,
            (Colour::Any, _) => true,
            (_, Colour::Any) => false,
            _ => false,
        }
    }
}

impl TryFrom<char> for Colour {
    type Error = String;
    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            '?' => Ok(Self::Any),
            _ => Err(format!("Unknown colour: {c}")),
        }
    }
}

fn parse_input(input: &str) -> Vec<Vec<Colour>> {
    input
        .lines()
        .map(|s| s.chars().filter_map(|c| c.try_into().ok()).collect())
        .collect()
}

fn coalesce(colours: Vec<Colour>) -> Vec<Colour> {
    let mut coalesced = Vec::new();
    let mut prev = None;
    for colour in colours {
        if let Some(prev_colour) = prev {
            match (prev_colour, colour) {
                (Colour::Any, Colour::Any) => continue,
                (Colour::Any, colour) => {
                    coalesced.push(colour);
                    prev = Some(colour);
                }
                _ => {
                    coalesced.push(colour);
                    prev = Some(colour);
                }
            };
        } else {
            coalesced.push(colour);
            prev = Some(colour);
        }
    }
    coalesced
}

fn extract_pattern(colours: Vec<Colour>) -> Vec<Colour> {
    let len = colours.len();
    for pattern_len in 1..=len {
        let mut found = true;
        for chunk in colours.chunks(pattern_len) {
            if !colours[0..pattern_len].starts_with(chunk) {
                found = false;
                break;
            }
        }
        if found {
            return colours[0..pattern_len].to_vec();
        }
    }
    colours
}

pub fn part1(input: &str) -> AocResult {
    let bar_codes = parse_input(input);
    let mut instructions = 0;
    for bar_code in bar_codes {
        // let mut colours = coalesce(bar_code);
        let mut colours = VecDeque::from(bar_code.clone());
        for colour in bar_code {
            if let Colour::Any = colour {
                colours.pop_front();
                colours.push_back(Colour::Any);
            } else {
                break;
            }
        }
        // if colours.len() >= 2 {
        //     if let Some(Colour::Any) = colours.first() {
        //         colours.remove(0);
        //     }
        //     if let Some(Colour::Any) = colours.last() {
        //         colours.pop();
        //     }
        // }
        let colours = coalesce(colours.into());
        dbg!(&colours);
        let pattern = extract_pattern(colours);
        dbg!(&pattern);
        instructions += pattern.len();
    }
    Ok(instructions.to_string())
}

pub fn part2(_input: &str) -> AocResult {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_coalesce() {
        assert_eq!(
            coalesce(vec![
                Colour::Any,
                Colour::Any,
                Colour::Any,
                Colour::Any,
                Colour::Red,
                Colour::Any,
                Colour::Any,
                Colour::Blue,
                Colour::Any,
                Colour::Any,
                Colour::Any,
                Colour::Red,
                Colour::Any,
                Colour::Any
            ]),
            vec![
                Colour::Any,
                Colour::Red,
                Colour::Any,
                Colour::Blue,
                Colour::Any,
                Colour::Red,
                Colour::Any
            ]
        );
    }

    #[test]
    fn test_extract_pattern() {
        assert_eq!(
            extract_pattern(vec![Colour::Red, Colour::Blue, Colour::Red, Colour::Blue]),
            vec![Colour::Red, Colour::Blue]
        );
        assert_eq!(
            extract_pattern(vec![Colour::Red, Colour::Blue, Colour::Red]),
            vec![Colour::Red, Colour::Blue]
        );
    }

    #[test]
    fn test_part1() {
        let input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        assert_eq!(part1(input).unwrap(), "16");
    }
}
