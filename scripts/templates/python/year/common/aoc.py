import getpass
import os
import sys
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


def _fetch(day_dir: Path) -> str:
    day = int(day_dir.name.removeprefix("day"))
    url = f"https://adventofcode.com/{day_dir.parent.name}/day/{day}/input"
    request = urllib.request.Request(
        url, headers={"Cookie": f"session={_session()}", "User-Agent": USER_AGENT}
    )
    try:
        with urllib.request.urlopen(request) as response:
            return response.read().decode()
    except Exception as e:
        sys.exit(f"fetching {url} failed: {e} (expired session? delete {_session_file()})")


def _session_file() -> Path:
    config = os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config"
    return Path(config) / "aoc" / "session"


def _session() -> str:
    if token := os.environ.get("AOC_SESSION"):
        return token.strip()
    file = _session_file()
    if file.exists():
        return file.read_text().strip()
    if not sys.stdin.isatty():
        sys.exit(f"no AoC session: set AOC_SESSION or save the cookie to {file}")
    token = getpass.getpass("AoC session cookie (from your browser): ").strip()
    file.parent.mkdir(parents=True, exist_ok=True)
    file.touch(mode=0o600)
    file.write_text(token)
    print(f"saved to {file}", file=sys.stderr)
    return token


def lines(data: str) -> list[str]:
    return [l.strip() for l in data.splitlines() if l.strip()]


def numbers(data: str) -> list[int]:
    return [int(x) for x in data.split() if x.lstrip("-").isdigit()]
