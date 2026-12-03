use std::{
    env,
    fmt::Display,
    fs,
    io::{self, IsTerminal, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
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

pub fn run<T: Display>(part: u8, solve: impl FnOnce(&str) -> T, input: &str) {
    let start = Instant::now();
    let answer = solve(input);
    let elapsed = format_duration(start.elapsed());
    println!("part {part}: {answer} ({elapsed})");
}

fn format_duration(duration: Duration) -> String {
    let secs = duration.as_secs_f64();
    if secs < 1.0 {
        format!("{:.3} ms", secs * 1000.0)
    } else {
        format!("{secs:.3} s")
    }
}

fn fetch(dir: &Path) -> String {
    let day: u32 = dir_name(dir)
        .strip_prefix("day")
        .and_then(|d| d.parse().ok())
        .unwrap_or_else(|| panic!("{} is not a dayNN folder", dir.display()));
    let year = dir_name(dir.parent().expect("day folder has no parent"));
    let url = format!("https://adventofcode.com/{year}/day/{day}/input");

    if let Ok(token) = env::var("AOC_SESSION")
        && !token.trim().is_empty()
    {
        return get(&url, token.trim()).expect("AOC_SESSION was rejected");
    }

    let file = session_file();
    let stored = fs::read_to_string(&file).unwrap_or_default();
    if !stored.trim().is_empty()
        && let Some(body) = get(&url, stored.trim())
    {
        return body;
    }
    loop {
        let token = prompt(&file);
        if let Some(body) = get(&url, &token) {
            save(&file, &token);
            return body;
        }
    }
}

/// Returns None when the session is rejected.
fn get(url: &str, token: &str) -> Option<String> {
    let result = ureq::get(url)
        .header("Cookie", format!("session={token}"))
        .header("User-Agent", USER_AGENT)
        .call();
    match result {
        Ok(mut response) => Some(
            response
                .body_mut()
                .read_to_string()
                .expect("cannot read response body"),
        ),
        Err(ureq::Error::StatusCode(404)) => panic!("{url} returned 404: puzzle not unlocked yet?"),
        Err(ureq::Error::StatusCode(code)) => {
            eprintln!("AoC rejected the session (HTTP {code}), probably expired");
            None
        }
        Err(e) => panic!("fetching {url} failed: {e}"),
    }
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

fn prompt(file: &Path) -> String {
    if !io::stdin().is_terminal() {
        panic!(
            "no valid AoC session: set AOC_SESSION or save the cookie to {}",
            file.display()
        );
    }
    loop {
        let _ = Command::new("stty").arg("-echo").status();
        eprint!("AoC session cookie (from your browser): ");
        io::stderr().flush().ok();
        let mut line = String::new();
        let read = io::stdin().read_line(&mut line);
        let _ = Command::new("stty").arg("echo").status();
        eprintln!();
        if read.expect("cannot read stdin") == 0 {
            panic!("no session given");
        }
        if !line.trim().is_empty() {
            return line.trim().to_string();
        }
    }
}

fn save(file: &Path, token: &str) {
    fs::create_dir_all(file.parent().unwrap()).expect("cannot create config dir");
    fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(file)
        .and_then(|mut out| out.write_all(token.as_bytes()))
        .expect("cannot save session");
    eprintln!("saved to {}", file.display());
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
