from pathlib import Path


def read_input(script: str) -> str:
    return (Path(script).parent / "input.txt").read_text()


def lines(data: str) -> list[str]:
    return [l.strip() for l in data.splitlines() if l.strip()]


def numbers(data: str) -> list[int]:
    return [int(x) for x in data.split() if x.lstrip("-").isdigit()]
