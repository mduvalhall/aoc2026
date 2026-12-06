use std::collections::{HashMap, HashSet};

use crate::AocResult;

fn parse_input(input: &str) -> HashMap<u32, HashSet<u32>> {
    let mut ids: HashMap<u32, HashSet<u32>> = HashMap::new();
    for line in input.lines() {
        let (id, others): (u32, Vec<u32>) = line
            .split_once("-")
            .map(|(id, others)| {
                (
                    id.parse().unwrap(),
                    others
                        .split(",")
                        .map(|other| other.parse().unwrap())
                        .collect(),
                )
            })
            .unwrap();
        for other in others {
            ids.entry(id)
                .and_modify(|set| {
                    set.insert(other);
                })
                .or_insert(HashSet::from([other]));
            ids.entry(other)
                .and_modify(|set| {
                    set.insert(id);
                })
                .or_insert(HashSet::from([id]));
        }
    }
    ids
}

pub fn part1(input: &str) -> AocResult {
    let mut ids = parse_input(input);
    let center = loop {
        if ids.len() <= 1 {
            break ids.keys().next().unwrap();
        }
        let to_remove: Vec<u32> = ids
            .iter()
            .filter_map(|(id, set)| if set.len() <= 3 { Some(*id) } else { None })
            .collect();
        for remove in to_remove {
            ids.remove(&remove);
            for set in ids.values_mut() {
                set.remove(&remove);
            }
        }
    };
    Ok(center.to_string())
}

pub fn part2(_input: &str) -> AocResult {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        assert_eq!(part1(input).unwrap(), "6");
    }
}
