module AoC
  def self.input(dir)
    File.read(File.join(dir, "input.txt"))
  end

  def self.lines(input)
    input.lines.map(&:strip).reject(&:empty?)
  end

  def self.numbers(input)
    input.split.grep(/\A-?\d+\z/).map(&:to_i)
  end
end
