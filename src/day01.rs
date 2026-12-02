use crate::{AocResult, counter::Counter};

fn parse_input(input: &str) -> Result<Vec<u32>, std::num::ParseIntError> {
    input.lines().map(|l| l.trim().parse()).collect()
}

pub fn part1(input: &str) -> AocResult {
    let ids = parse_input(input)?;
    let counter = Counter::from(ids);
    let product: u32 = counter.most_common(3).iter().map(|(v, _)| *v).product();
    Ok(product.to_string())
}

pub fn part2(input: &str) -> AocResult {
    let ids = parse_input(input)?;
    let counter = Counter::from(ids);
    let product: u32 = counter.least_common(3).iter().map(|(v, _)| *v).product();
    Ok(product.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT).unwrap(), "186276");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT).unwrap(), "193050");
    }
}
