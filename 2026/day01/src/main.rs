use std::{cmp::Reverse, collections::HashMap};

fn parse_input(input: &str) -> Vec<(u64, usize)> {
    let mut map: HashMap<u64, usize> = HashMap::new();

    for line in input.lines() {
        let value: u64 = line.trim().parse().expect("Valid number");
        *map.entry(value).or_default() += 1;
    }

    map.into_iter().collect()
}

fn part1(input: &str) -> u64 {
    let mut counts = parse_input(input);

    counts.sort_unstable_by_key(|(_, b)| Reverse(*b));
    counts.iter().take(3).map(|&(id, _)| id as u64).product()
}

fn part2(input: &str) -> u64 {
    let mut counts = parse_input(input);

    counts.sort_unstable_by_key(|(_, b)| *b);
    counts.iter().take(3).map(|&(id, _)| id as u64).product()
}

fn main() {
    let input = aoc::input(env!("CARGO_MANIFEST_DIR"));
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76";

    #[test]
    fn example1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn example2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
