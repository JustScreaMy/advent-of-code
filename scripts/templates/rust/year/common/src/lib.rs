use std::{fs, path::Path};

pub fn input(day_dir: &str) -> String {
    let path = Path::new(day_dir).join("input.txt");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

pub fn lines(input: &str) -> impl Iterator<Item = &str> {
    input.lines().map(str::trim).filter(|l| !l.is_empty())
}

pub fn numbers<T: std::str::FromStr>(input: &str) -> Vec<T> {
    input.split_whitespace().filter_map(|s| s.parse().ok()).collect()
}
