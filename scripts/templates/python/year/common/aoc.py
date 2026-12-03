import getpass
import os
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

USER_AGENT = "aoc-input-fetcher (personal puzzle solver)"


def read_input(script: str) -> str:
    day_dir = Path(script).resolve().parent
    path = day_dir / "input.txt"
    if path.exists() and path.read_text().strip():
        return path.read_text()
    data = _fetch(day_dir)
    path.write_text(data)
    return data


def run(part: int, solve, data: str) -> None:
    start = time.perf_counter()
    answer = solve(data)
    secs = time.perf_counter() - start
    elapsed = f"{secs * 1000:.3f} ms" if secs < 1 else f"{secs:.3f} s"
    print(f"part {part}: {answer} ({elapsed})")


def _fetch(day_dir: Path) -> str:
    day = int(day_dir.name.removeprefix("day"))
    url = f"https://adventofcode.com/{day_dir.parent.name}/day/{day}/input"

    if token := os.environ.get("AOC_SESSION", "").strip():
        if (data := _get(url, token)) is None:
            sys.exit("AOC_SESSION was rejected")
        return data

    file = _session_file()
    token = file.read_text().strip() if file.exists() else ""
    if token and (data := _get(url, token)) is not None:
        return data
    while True:
        token = _prompt(file)
        if (data := _get(url, token)) is not None:
            file.parent.mkdir(parents=True, exist_ok=True)
            file.touch(mode=0o600)
            file.write_text(token)
            print(f"saved to {file}", file=sys.stderr)
            return data


def _get(url: str, token: str) -> str | None:
    """Return the input, or None when the session is rejected."""
    request = urllib.request.Request(
        url, headers={"Cookie": f"session={token}", "User-Agent": USER_AGENT}
    )
    try:
        with urllib.request.urlopen(request) as response:
            return response.read().decode()
    except urllib.error.HTTPError as e:
        if e.code == 404:
            sys.exit(f"{url} returned 404: puzzle not unlocked yet?")
        print(f"AoC rejected the session (HTTP {e.code}), probably expired", file=sys.stderr)
        return None
    except urllib.error.URLError as e:
        sys.exit(f"fetching {url} failed: {e.reason}")


def _session_file() -> Path:
    config = os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config"
    return Path(config) / "aoc" / "session"


def _prompt(file: Path) -> str:
    if not sys.stdin.isatty():
        sys.exit(f"no valid AoC session: set AOC_SESSION or save the cookie to {file}")
    token = ""
    while not token:
        try:
            token = getpass.getpass("AoC session cookie (from your browser): ").strip()
        except EOFError:
            sys.exit("no session given")
    return token


def lines(data: str) -> list[str]:
    return [l.strip() for l in data.splitlines() if l.strip()]


def numbers(data: str) -> list[int]:
    return [int(x) for x in data.split() if x.lstrip("-").isdigit()]
