# frozen_string_literal: true

require 'bashcov'
require 'bashcov/runner'
require 'fileutils'
require 'tmpdir'

report_dir = File.expand_path(ARGV.fetch(0))
root = File.expand_path('../..', __dir__)
Dir.chdir(root)
FileUtils.mkdir_p(report_dir)

shell_sources = %w[
  .github/actions/changelog-line/check.sh
  .github/check/check.sh
  .github/releases/activity.sh
  .github/releases/update.sh
]
awk_sources = Dir.glob('.github/{check,lib,releases}/*.awk')
ENV['PROFILE_COVERAGE_ROOT'] = root
ENV['PATH'] = [File.join(__dir__, 'bin'), ENV.fetch('PATH')].join(File::PATH_SEPARATOR)

Dir.mktmpdir('profile-awk-coverage-') do |awk_dir|
  ENV['PROFILE_AWK_COVERAGE_DIR'] = awk_dir
  runner = Bashcov::Runner.new([Bashcov.bash_path, '-e', '-c', <<~SHELL])
    bash .github/actions/changelog-line/test.sh
    bash .github/check/test.sh
    bash .github/releases/test.sh
    bash .github/releases/activity-test.sh
  SHELL
  status = runner.run
  exit(status.exitstatus || 1) unless status.success?

  coverage = runner.result
  File.open(File.join(report_dir, 'coverage-bash.lcov'), 'w') do |report|
    shell_sources.each do |source|
      lines = coverage.fetch(File.join(root, source)).fetch('lines')
      measured = lines.compact
      abort "No Bash coverage for #{source}" if measured.empty?
      report.puts "SF:#{source}"
      lines.each_with_index do |hits, index|
        report.puts "DA:#{index + 1},#{hits}" unless hits.nil?
      end
      report.puts "LF:#{measured.size}", "LH:#{measured.count(&:positive?)}", 'end_of_record'
    end
  end

  blocks = {}
  measured_awk = {}
  Dir.glob(File.join(awk_dir, 'awk.*')).each do |profile|
    File.foreach(profile, chomp: true) do |line|
      next if line == 'mode: set'

      block, _, hits = line.delete_prefix("#{root}/").rpartition(' ')
      source = block.rpartition(':').first
      abort "Invalid GoAWK coverage row in #{profile}" unless awk_sources.include?(source) && %w[0 1].include?(hits)
      measured_awk[source] = true
      blocks[block] = [blocks.fetch(block, 0), hits.to_i].max
    end
  end
  missing = awk_sources - measured_awk.keys
  abort "No AWK coverage for #{missing.join(', ')}" unless missing.empty?

  File.open(File.join(report_dir, 'coverage-awk.txt'), 'w') do |report|
    report.puts 'mode: set'
    blocks.sort.each { |block, hits| report.puts "#{block} #{hits}" }
  end
end
