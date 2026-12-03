require_relative "../common/aoc"

def part1(input)
  raise NotImplementedError
end

def part2(input)
  raise NotImplementedError
end

if $PROGRAM_NAME == __FILE__
  input = AoC.input(__dir__)
  AoC.run(1, input) { part1(_1) }
  AoC.run(2, input) { part2(_1) }
end
