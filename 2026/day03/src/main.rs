#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    let mut total_squares = 0;

    for r in 0..map.len() {
        for c in 0..map[r].len() {
            if map[r][c] != Object::Tree {
                continue;
            }
            // first tree found

            for cn in (c + 1)..map[r].len() {
                if map[r][cn] != Object::Tree {
                    continue;
                }
                // second tree in row found

                let dist = cn - c; // tree distance

                // now we verify if 2 next trees to make square exist
                let bot_left = map.get(r + dist).and_then(|r| r.get(c));
                let bot_right = map.get(r + dist).and_then(|r| r.get(cn));
                if bot_left == Some(&Object::Tree) && bot_right == Some(&Object::Tree) {
                    total_squares += 1;
                }
            }
        }
    }

    total_squares
}

fn part2(input: &str) -> u64 {
    let map = parse_map(input);
    let rows = map.len() as isize;
    let cols = map[0].len() as isize;

    let is_tree = |r: isize, c: isize| {
        usize::try_from(r)
            .ok()
            .zip(usize::try_from(c).ok())
            .and_then(|(r, c)| map.get(r)?.get(c))
            == Some(&Object::Tree)
    };

    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            if !is_tree(r, c) {
                continue;
            }
            for dr in 0..rows {
                for dc in 1..cols {
                    if is_tree(r + dr, c + dc)
                        && is_tree(r + dc, c - dr)
                        && is_tree(r + dr + dc, c + dc - dr)
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn main() {
    let input = aoc::input(env!("CARGO_MANIFEST_DIR"));
    aoc::run(1, part1, &input);
    aoc::run(2, part2, &input);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EASY_SQUARES: &str = "
    #.#.#
    .....
    #.#.#
    .....
    #.#.#
    ";

    const FULL_FILL: &str = "
    #######
    #######
    #######
    #######
    #######
    #######
    #######";

    const DIAMOND: &str = "
    ..#..
    .....
    #...#
    .....
    ..#..
    ";

    #[test]
    fn example1() {
        assert_eq!(part1(EASY_SQUARES), 5);
    }

    #[test]
    fn example2() {
        assert_eq!(part2(DIAMOND), 1);
        assert_eq!(part2(FULL_FILL), 196);
    }
}
