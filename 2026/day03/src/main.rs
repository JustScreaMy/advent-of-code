#[derive(Debug, Clone, Copy)]
enum Object {
    Tree,
    Ground,
}

impl TryFrom<char> for Object {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Self::Ground),
            '#' => Ok(Self::Tree),
            _ => Err(value),
        }
    }
}

fn parse_map(input: &str) -> Vec<Vec<Object>> {
    input
        .trim()
        .lines()
        .map(|r| {
            r.trim()
                .chars()
                .map(|x| x.try_into().expect("invalid character"))
                .collect()
        })
        .collect()
}

fn part1(input: &str) -> u64 {
    let map = parse_map(input);
    println!("{:?}", map);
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

    const EXAMPLE: &str = "
    #.#.#
    .....
    #.#.#
    .....
    #.#.#
    ";

    #[test]
    fn example1() {
        assert_eq!(part1(EXAMPLE), 5);
    }

    #[test]
    fn example2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
