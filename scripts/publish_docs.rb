# frozen_string_literal: true

# YARD renders the README inside doc/. Its repository links still refer to
# the root of the checkout. Keep the Org sources at the same revision as the API.
require 'fileutils'
require 'pathname'
require_relative 'manual_index'

revision = ARGV.fetch(0)
abort 'Expected a full source revision' unless revision.match?(/\A[0-9a-f]{40}\z/)
root = "https://github.com/HaoZeke/vangrail/blob/#{revision}"
FileUtils.mkdir_p('doc/docs')
FileUtils.cp_r('docs/assets', 'doc/docs')

%w[first-input.html first-input.rb Vangrail/Result.html Vangrail/Rails/Pattern.html].each do |file|
  abort "Missing #{file}" unless File.size?("doc/#{file}")
end

tutorial = '<p><a href="first-input.html">Test an input rule</a> | ' \
           '<a href="first-input.rb" download>Download the Ruby example</a></p>'
Dir.glob('doc/*.html').each do |file|
  page = File.read(file, encoding: 'UTF-8')
  page.gsub!(/href="((?:docs\/orgmode\/[\w.\/-]+\.org|CONTRIBUTING\.md|CHANGELOG\.md|LICENSE))(#[^"]*)?"/) do
    path = Regexp.last_match(1)
    anchor = Regexp.last_match(2)
    abort "Missing source file #{path}" unless File.file?(path) && !path.split('/').include?('..')
    %(href="#{root}/#{path}#{anchor}")
  end
  manual_page = page.include?("#{root}/docs/orgmode/index.org")
  page.sub!(/<div id=['"]filecontents['"]>/) { |tag| tag + tutorial } if manual_page
  File.write(file, page, encoding: 'UTF-8')
end
index = File.read('doc/index.html', encoding: 'UTF-8')
abort 'Missing tutorial link' unless index.include?(tutorial)
abort 'Missing Org manual link' unless index.include?("#{root}/docs/orgmode/index.org")

# YARD writes one page per class, at arbitrary depths under doc/.
head = File.read('docs/reader-head.html', encoding: 'UTF-8')
controls = File.read('docs/reader-controls.html', encoding: 'UTF-8')
badges = Pathname('doc/docs/assets/badges')
manual = ManualIndex.new
Dir.glob('doc/**/*.html').each do |file|
  page = File.read(file, encoding: 'UTF-8')
  if file == 'doc/frames.html'
    # Preserve deep links from YARD's hash router. Readers without scripts
    # go straight to the index and register one visit at the destination.
    fallback = '<noscript><meta http-equiv="refresh" content="0; url=index.html"></noscript>'
    abort 'Missing redirect head' unless page.sub!('</head>', "#{fallback}</head><body>")
    page.sub!(/<noscript>\s*<h1>.*?<\/noscript>/m, '<p><a href="index.html">Manual</a></p>')
    page.sub!('</html>', '</body></html>')
    File.write(file, page, encoding: 'UTF-8')
    next
  end
  next if page.match?(/<meta\b[^>]*http-equiv=["']?refresh\b/i)

  path = badges.relative_path_from(Pathname(file).dirname)
  footer = controls.gsub('@badges@', path.to_s)
  abort "Duplicate reader controls in #{file}" if page.include?('antics.js')
  metadata = manual.annotate(file, page)
  abort "Missing head in #{file}" unless page.sub!(/<\/head>/i) { |tag| metadata + head + tag }
  abort "Missing body in #{file}" unless page.sub!(/<\/body>/i) { |tag| footer + tag }
  File.write(file, page, encoding: 'UTF-8')
end
manual.write
