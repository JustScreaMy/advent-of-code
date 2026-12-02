const MAP: &str = "roygbv";

fn part1(input: &str) -> u64 {
    let mut position = 0;
    let mut travelled = 0;
    for char in input.trim().chars() {
        let target = MAP.find(char).unwrap();
        let dist = (target + MAP.len() - position - 1) % MAP.len() + 1;
        position = target;
        travelled += dist
    }
    travelled as u64
}

fn part2(input: &str) -> u64 {
    // how many of each color: counts[0] = r, counts[1] = o, ... counts[5] = v
    let mut counts = [0usize; 6];
    for c in input.trim().chars() {
        counts[MAP.find(c).unwrap()] += 1;
    }

    let mut position = 0;
    let mut travelled: u64 = 0;

    while counts.iter().any(|&n| n > 0) {
        // try same color (dist 6), then one back (dist 5), then two back (dist 4)...
        let target = (0..6)
            .map(|k| (position + 6 - k) % 6)
            .find(|&t| counts[t] > 0)
            .unwrap();

        let dist = (target + 6 - position - 1) % 6 + 1;
        counts[target] -= 1;
        travelled += dist as u64;
        position = target;
    }

    travelled
}

fn main() {
    let input = aoc::input(env!("CARGO_MANIFEST_DIR"));
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "vvvvvv";
    const EXAMPLE2: &str = "vrvbvg";

    #[test]
    fn example1() {
        assert_eq!(part1(EXAMPLE1), 35);
    }

    #[test]
    fn example2() {
        assert_eq!(part2(EXAMPLE2), 33);
    }
}
