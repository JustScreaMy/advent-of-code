fn solve(input: &str, usable_batteries: usize) -> u64 {
    let input = input.trim();

    let mut total = 0;
    for battery_bank in input.lines() {
        let batteries: Vec<u64> = battery_bank
            .trim()
            .chars()
            .map(|x| x.to_digit(10).unwrap())
            .map(|v| v as u64)
            .collect();

        let mut start = 0;
        let mut number: u64 = 0;

        for b in (0..usable_batteries).rev() {
            let window = &batteries[start..batteries.len() - b];
            let (idx, max) = window
                .iter()
                .enumerate()
                .rev()
                .max_by_key(|(_, c)| **c)
                .unwrap();
            // let max = *window.iter().max().unwrap();
            // let idx = window.iter().position(|&d| d == max).unwrap();
            start += idx + 1;
            number = number * 10 + max;
        }

        total += number;
    }
    total
}

fn main() {
    let input = aoc::input(env!("CARGO_MANIFEST_DIR"));
    aoc::run(1, |s| solve(s, 2), &input);
    aoc::run(2, |s| solve(s, 12), &input);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "
    987654321111111
    811111111111119
    234234234234278
    818181911112111
    ";

    #[test]
    fn example1() {
        assert_eq!(solve(EXAMPLE, 2), 357);
    }

    #[test]
    fn example2() {
        assert_eq!(solve(EXAMPLE, 12), 3121910778619);
    }
}
