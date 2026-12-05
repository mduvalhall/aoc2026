use std::collections::{HashSet, VecDeque};

use crate::AocResult;

enum Operation {
    Append(char),
    Multiply(u32),
    Divide(u32),
    Replace { from: char, to: char },
    Octal,
    Backspace,
}

impl Operation {
    fn apply(&self, number: u32) -> u32 {
        match self {
            Self::Append(c) => {
                let mut s = number.to_string();
                s.push(*c);
                s.parse().unwrap()
            }
            Self::Multiply(v) => number * v,
            Self::Divide(v) => number / v,
            Self::Replace { from, to } => number
                .to_string()
                .replace(*from, &to.to_string())
                .parse()
                .unwrap(),
            Self::Octal => format!("{:o}", number).parse().unwrap(),
            Self::Backspace => {
                let mut s = number.to_string();
                s.pop();
                s.parse().unwrap_or(0)
            }
        }
    }
}

fn parse_input(input: &str) -> Vec<Operation> {
    input
        .split_whitespace()
        .map(|s| {
            if s.starts_with("[*") {
                Operation::Multiply(s.chars().nth(2).unwrap().to_digit(10).unwrap())
            } else if s.starts_with("[/") {
                Operation::Divide(s.chars().nth(2).unwrap().to_digit(10).unwrap())
            } else if s.contains("->") {
                let from = s.chars().nth(1).unwrap();
                let to = s.chars().nth(4).unwrap();
                Operation::Replace { from, to }
            } else if s.contains("bksp") {
                Operation::Backspace
            } else if s.contains("oct") {
                Operation::Octal
            } else {
                Operation::Append(s.chars().nth(1).unwrap())
            }
        })
        .collect()
}

pub fn part1(input: &str) -> AocResult {
    let operations = parse_input(input);
    let mut numbers = HashSet::new();
    for i in 0..operations.len() {
        for j in 0..operations.len() {
            for k in 0..operations.len() {
                let number = operations[i].apply(0);
                let number = operations[j].apply(number);
                let number = operations[k].apply(number);
                numbers.insert(number);
            }
        }
    }
    Ok(numbers.into_iter().sum::<u32>().to_string())
}

pub fn part2(input: &str) -> AocResult {
    let operations = parse_input(input);
    let mut numbers = HashSet::from([0]);
    let mut queue = VecDeque::from([0]);
    while !queue.is_empty() {
        let number = queue.pop_front().unwrap();
        for operation in &operations {
            let attempt = operation.apply(number);
            let number = if attempt.to_string().len() > 4 {
                number
            } else {
                attempt
            };
            if !numbers.contains(&number) {
                numbers.insert(number);
                queue.push_back(number);
            }
        }
    }
    Ok(numbers.into_iter().sum::<u32>().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part1(input).unwrap(), "4268");
    }

    #[test]
    fn test_part2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part2(input).unwrap(), "35332647");
    }
}
