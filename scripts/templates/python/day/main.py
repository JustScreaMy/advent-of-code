import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1] / "common"))
import aoc  # noqa: E402


def part1(data: str):
    raise NotImplementedError


def part2(data: str):
    raise NotImplementedError


EXAMPLE = ""


def test_example1():
    assert part1(EXAMPLE) == 0


def test_example2():
    assert part2(EXAMPLE) == 0


if __name__ == "__main__":
    data = aoc.read_input(__file__)
    print("part 1:", part1(data))
    print("part 2:", part2(data))
