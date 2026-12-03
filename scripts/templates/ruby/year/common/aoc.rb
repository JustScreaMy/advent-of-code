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

  def self.run(part, input)
    start = Process.clock_gettime(Process::CLOCK_MONOTONIC)
    answer = yield input
    secs = Process.clock_gettime(Process::CLOCK_MONOTONIC) - start
    elapsed = secs < 1 ? format("%.3f ms", secs * 1000) : format("%.3f s", secs)
    puts "part #{part}: #{answer} (#{elapsed})"
  end

  def self.fetch(dir)
    day = File.basename(dir).delete_prefix("day").to_i
    year = File.basename(File.dirname(dir))
    uri = URI("https://adventofcode.com/#{year}/day/#{day}/input")

    token = ENV["AOC_SESSION"].to_s.strip
    return get(uri, token) || abort("AOC_SESSION was rejected") unless token.empty?

    token = File.exist?(session_file) ? File.read(session_file).strip : ""
    data = get(uri, token) unless token.empty?
    return data if data

    loop do
      token = prompt
      next unless (data = get(uri, token))

      FileUtils.mkdir_p(File.dirname(session_file))
      File.write(session_file, token, perm: 0o600)
      $stderr.puts "saved to #{session_file}"
      return data
    end
  end

  # Returns nil when the session is rejected.
  def self.get(uri, token)
    response = Net::HTTP.get_response(
      uri, { "Cookie" => "session=#{token}", "User-Agent" => USER_AGENT }
    )
    return response.body if response.is_a?(Net::HTTPSuccess)
    abort "#{uri} returned 404: puzzle not unlocked yet?" if response.code == "404"

    $stderr.puts "AoC rejected the session (HTTP #{response.code}), probably expired"
    nil
  rescue StandardError => e
    abort "fetching #{uri} failed: #{e.message}"
  end

  def self.session_file
    config = ENV["XDG_CONFIG_HOME"].to_s.empty? ? File.join(Dir.home, ".config") : ENV["XDG_CONFIG_HOME"]
    File.join(config, "aoc", "session")
  end

  def self.prompt
    abort "no valid AoC session: set AOC_SESSION or save the cookie to #{session_file}" unless $stdin.tty?

    token = ""
    while token.empty?
      $stderr.print "AoC session cookie (from your browser): "
      line = $stdin.noecho(&:gets)
      $stderr.puts
      abort "no session given" if line.nil?
      token = line.strip
    end
    token
  end

  def self.lines(input)
    input.lines.map(&:strip).reject(&:empty?)
  end

  def self.numbers(input)
    input.split.grep(/\A-?\d+\z/).map(&:to_i)
  end
end
