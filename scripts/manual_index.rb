# frozen_string_literal: true

require 'cgi'
require 'fileutils'
require 'json'

# YARD writes class pages under their namespaces. Every link in a preview
# must resolve without a base tag, even several directories below the index.
class ManualIndex
  ROOT = 'https://haozeke.github.io/vangrail/'
  IMAGE = "#{ROOT}docs/assets/preview.png".freeze
  SUMMARY = 'Test input rules, check retrieved documents and handle results with vangrail, ' \
            'a Ruby library that runs inside your application.'
  TITLE = 'vangrail | Input and output checks in Ruby'

  def initialize
    @urls = []
  end

  def annotate(file, page)
    relative = file.delete_prefix('doc/')
    home = relative == 'index.html'
    url = home ? ROOT : ROOT + relative.split('/').map { |part| CGI.escapeURIComponent(part) }.join('/')
    title = home ? TITLE : page_title(page)
    summary = home ? SUMMARY : "#{title}. #{SUMMARY}"

    page.sub!(/<html\b(?![^>]*\blang=)/i, '<html lang="en"')
    page.sub!(/<title>.*?<\/title>/mi, "<title>#{TITLE}</title>") if home
    tags = preview(url, CGI.escapeHTML(title), CGI.escapeHTML(summary))
    tags += software_record if home
    @urls << url
    tags
  end

  def write
    entries = @urls.sort.map { |url| "  <url><loc>#{CGI.escapeHTML(url)}</loc></url>" }
    File.write('doc/sitemap.xml', <<~XML)
      <?xml version="1.0" encoding="UTF-8"?>
      <urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
      #{entries.join("\n")}
      </urlset>
    XML
    File.write('doc/robots.txt', "User-agent: *\nAllow: /\nContent-Signal: search=yes, ai-input=yes, ai-train=yes\n\nSitemap: #{ROOT}sitemap.xml\n")
    File.write('doc/llms.txt', <<~TEXT)
      # vangrail

      > #{SUMMARY}

      - [Manual](#{ROOT})
      - [Test an input rule](#{ROOT}first-input.html)
      - [API index](#{ROOT}_index.html)
      - [Source](https://github.com/HaoZeke/vangrail)
    TEXT
    if File.directory?('docs/well-known')
      FileUtils.rm_rf('doc/.well-known')
      FileUtils.cp_r('docs/well-known', 'doc/.well-known')
    end
    FileUtils.touch('doc/.nojekyll')
  end

  private

  def page_title(page)
    text = page[/<title>(.*?)<\/title>/mi, 1]
    raise 'Missing manual page title' if text.to_s.strip.empty?

    CGI.unescapeHTML(text.split.join(' '))
  end

  def preview(url, title, description)
    <<~HTML
      <link rel="canonical" href="#{url}">
      <meta name="description" content="#{description}">
      <meta property="og:type" content="website">
      <meta property="og:title" content="#{title}">
      <meta property="og:description" content="#{description}">
      <meta property="og:url" content="#{url}">
      <meta property="og:image" content="#{IMAGE}">
      <meta name="twitter:card" content="summary_large_image">
      <meta name="twitter:image" content="#{IMAGE}">
    HTML
  end

  def software_record
    data = {
      '@context' => 'https://schema.org', '@type' => 'SoftwareSourceCode',
      'name' => 'vangrail', 'description' => SUMMARY, 'url' => ROOT,
      'codeRepository' => 'https://github.com/HaoZeke/vangrail',
      'programmingLanguage' => 'Ruby', 'image' => IMAGE
    }
    %(<script type="application/ld+json">#{JSON.generate(data)}</script>\n)
  end
end
