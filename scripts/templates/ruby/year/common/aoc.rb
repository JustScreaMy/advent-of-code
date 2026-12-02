require "fileutils"
require "io/console"
require "net/http"

module AoC
  USER_AGENT = "aoc-input-fetcher (personal puzzle solver)".freeze

  def self.input(dir)
    dir = File.expand_path(dir)
    path = File.join(dir, "input.txt")
    return File.read(path) if File.exist?(path) && !File.read(path).strip.empty?

    data = fetch(dir)
    File.write(path, data)
    data
  end

  def self.fetch(dir)
    day = File.basename(dir).delete_prefix("day").to_i
    year = File.basename(File.dirname(dir))
    uri = URI("https://adventofcode.com/#{year}/day/#{day}/input")
    response = Net::HTTP.get_response(
      uri, { "Cookie" => "session=#{session}", "User-Agent" => USER_AGENT }
    )
    unless response.is_a?(Net::HTTPSuccess)
      abort "fetching #{uri} failed: #{response.code} (expired session? delete #{session_file})"
    end
    response.body
  end

  def self.session_file
    config = ENV["XDG_CONFIG_HOME"].to_s.empty? ? File.join(Dir.home, ".config") : ENV["XDG_CONFIG_HOME"]
    File.join(config, "aoc", "session")
  end

  def self.session
    return ENV["AOC_SESSION"].strip if ENV["AOC_SESSION"]
    return File.read(session_file).strip if File.exist?(session_file)
    abort "no AoC session: set AOC_SESSION or save the cookie to #{session_file}" unless $stdin.tty?

    $stderr.print "AoC session cookie (from your browser): "
    token = $stdin.noecho(&:gets).to_s.strip
    $stderr.puts
    FileUtils.mkdir_p(File.dirname(session_file))
    File.write(session_file, token, perm: 0o600)
    $stderr.puts "saved to #{session_file}"
    token
  end

  def self.lines(input)
    input.lines.map(&:strip).reject(&:empty?)
  end

  def self.numbers(input)
    input.split.grep(/\A-?\d+\z/).map(&:to_i)
  end
end
