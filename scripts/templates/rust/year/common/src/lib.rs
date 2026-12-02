use std::{
    env, fs,
    io::{self, IsTerminal, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};

const USER_AGENT: &str = "aoc-input-fetcher (personal puzzle solver)";

pub fn input(day_dir: &str) -> String {
    let dir = Path::new(day_dir);
    let path = dir.join("input.txt");
    if let Ok(cached) = fs::read_to_string(&path)
        && !cached.trim().is_empty()
    {
        return cached;
    }
    let fetched = fetch(dir);
    fs::write(&path, &fetched).unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));
    fetched
}

fn fetch(dir: &Path) -> String {
    let day: u32 = dir_name(dir)
        .strip_prefix("day")
        .and_then(|d| d.parse().ok())
        .unwrap_or_else(|| panic!("{} is not a dayNN folder", dir.display()));
    let year = dir_name(dir.parent().expect("day folder has no parent"));
    let url = format!("https://adventofcode.com/{year}/day/{day}/input");

    let mut response = ureq::get(&url)
        .header("Cookie", format!("session={}", session()))
        .header("User-Agent", USER_AGENT)
        .call()
        .unwrap_or_else(|e| {
            panic!(
                "fetching {url} failed: {e} (expired session? delete {})",
                session_file().display()
            )
        });
    response
        .body_mut()
        .read_to_string()
        .expect("cannot read response body")
}

fn dir_name(dir: &Path) -> &str {
    dir.file_name()
        .and_then(|n| n.to_str())
        .expect("bad folder name")
}

fn session_file() -> PathBuf {
    let config = env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env::var_os("HOME").expect("HOME not set")).join(".config")
        });
    config.join("aoc/session")
}

fn session() -> String {
    if let Ok(token) = env::var("AOC_SESSION") {
        return token.trim().to_string();
    }
    let file = session_file();
    if let Ok(token) = fs::read_to_string(&file) {
        return token.trim().to_string();
    }
    if !io::stdin().is_terminal() {
        panic!(
            "no AoC session: set AOC_SESSION or save the cookie to {}",
            file.display()
        );
    }

    eprint!("AoC session cookie (from your browser): ");
    io::stderr().flush().ok();
    let mut token = String::new();
    io::stdin()
        .read_line(&mut token)
        .expect("cannot read stdin");
    let token = token.trim().to_string();

    fs::create_dir_all(file.parent().unwrap()).expect("cannot create config dir");
    let mut out = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&file)
        .expect("cannot save session");
    out.write_all(token.as_bytes())
        .expect("cannot save session");
    eprintln!("saved to {}", file.display());
    token
}

pub fn lines(input: &str) -> impl Iterator<Item = &str> {
    input.lines().map(str::trim).filter(|l| !l.is_empty())
}

pub fn numbers<T: std::str::FromStr>(input: &str) -> Vec<T> {
    input
        .split_whitespace()
        .filter_map(|s| s.parse().ok())
        .collect()
}
