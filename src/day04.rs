use crate::AocResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Any,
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

fn find_pattern(colours: Vec<Colour>) -> Vec<Colour> {
    for pattern_len in 1..=colours.len() {
        let mut pattern = vec![Colour::Any; pattern_len];
        let mut found = true;
        for (i, &colour) in colours.iter().enumerate() {
            if colour == Colour::Any {
                continue;
            }
            let pattern_i = i % pattern_len;
            if pattern[pattern_i] == Colour::Any {
                pattern[pattern_i] = colour;
            } else if pattern[pattern_i] != colour {
                found = false;
                break;
            }
        }
        if found {
            return pattern;
        }
    }
    colours
}

pub fn part1(input: &str) -> AocResult {
    let bar_codes = parse_input(input);
    let instructions = bar_codes.into_iter().fold(0, |instructions, bar_code| {
        let pattern = find_pattern(bar_code);
        instructions + pattern.len()
    });
    Ok(instructions.to_string())
}

pub fn part2(input: &str) -> AocResult {
    let bar_code = parse_input(input).into_iter().flatten().collect();
    let pattern = find_pattern(bar_code);
    Ok(pattern.len().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        assert_eq!(part1(input).unwrap(), "16");
    }

    #[test]
    fn test_part2() {
        let input = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";
        assert_eq!(part2(input).unwrap(), "16");
    }
}
