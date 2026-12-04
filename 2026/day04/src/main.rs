fn part1(input: &str) -> u64 {
    let _ = input;
    todo!()
}

fn part2(input: &str) -> u64 {
    let _ = input;
    todo!()
}

fn main() {
    let input = aoc::input(env!("CARGO_MANIFEST_DIR"));
    aoc::run(1, part1, &input);
    aoc::run(2, part2, &input);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    fn example1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn example2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
