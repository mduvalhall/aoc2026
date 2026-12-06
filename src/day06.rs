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
    let mut lights = parse_input(input);
    let center = loop {
        if lights.len() <= 1 {
            break lights.keys().next().unwrap();
        }
        let to_remove: Vec<u32> = lights
            .iter()
            .filter_map(|(id, set)| if set.len() <= 3 { Some(*id) } else { None })
            .collect();
        for id in to_remove {
            lights.remove(&id);
            for set in lights.values_mut() {
                set.remove(&id);
            }
        }
    };
    Ok(center.to_string())
}
//
// fn build_grid(lights: &HashMap<u32, HashSet<u32>>) -> HashMap<(u32, u32), u32> {
//     let (&start, ns) = lights.iter().find(|(l, ns)| ns.len() == 2).unwrap();
// }

pub fn part2(input: &str) -> AocResult {
    let _ids = parse_input(input);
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

    // #[test]
    // fn test_part2() {
    //     let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
    //     assert_eq!(part2(input).unwrap(), "12,22");
    // }
}
