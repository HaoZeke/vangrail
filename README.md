<p align="center">
  <img src="docs/assets/vangrail-mark.jpg" width="420" alt="vangrail: a W-beam crash barrier">
</p>

<p align="center">
  <img src="docs/assets/vangrail-icon.jpg" width="96" alt="vangrail icon: the beam end and amber lamp">
</p>

# Vangrail

*Vangrail is Dutch for the steel barrier at the edge of a road, built to keep
driving going while keeping one bad moment from becoming a worse one.* The Ruby
gem puts that barrier inside a Ruby process, guarding inputs, retrieved
documents, and outputs against any OpenAI-compatible endpoint with no Python
service in the path and nothing outside the standard library at runtime.

Vangrail documentation, tutorial, source, and package links:

- **Vangrail documentation:** [docs/orgmode/index.org](docs/orgmode/index.org)
- **Tutorial:** [Stop an injected instruction in ten minutes](docs/orgmode/tutorials/first-rails.org)
- **Source:** https://github.com/HaoZeke/vangrail
- **RubyGems:** https://rubygems.org/gems/vangrail
- **API reference:** https://haozeke.github.io/vangrail/
- [CONTRIBUTING.md](CONTRIBUTING.md)
- [CHANGELOG.md](CHANGELOG.md)

The Ruby gem provides:

- a rail protocol: one object, one method, three statuses (`passed` /
  `modified` / `blocked`) plus `certain?`
- three sides: the question, the retrieved documents, and the model's answer
- deterministic rails that need no network
- model-backed rails that call a local proxy first, then whatever endpoint
  you name
- provenance-labeled values and a locked plan for monitored tool calls
- versioned score providers for optional encoder, embedding, and judge readers
- checksum-verified joint-risk and evaluation artifacts
- a Colang 1.0 rail-flow subset executed in process

Detection and authority are separate. A risk result may only restrict an
explicit tool grant; authority comes strictly from the plan. Heavy readers
remain optional processes or endpoints, keeping the core gem free of their
runtime dependencies. The optional `vangrail-native` gem accelerates the hashed
linear kernel without changing the Ruby fallback.

## Install

Ruby 3.2 or newer, with no bundle.

```bash
gem install vangrail
```

That installs the complete enforcement plane and Ruby risk kernels with zero
runtime gem dependencies. Native linear scoring is a separate package:

```bash
gem install vangrail-native
```

Encoder, embedding, and judge runtimes are not gem dependencies. Connect them
as optional bounded-command or endpoint readers; an unconfigured reader reports
abstention. See [Detection is not authority](docs/orgmode/explanation/two-planes.org).

From a clone:

```bash
git clone https://github.com/HaoZeke/vangrail.git
cd vangrail
ruby -Ilib -e 'require "vangrail"; puts Vangrail::VERSION'
```

## Quickstart

No API key. The deterministic rails run; model-backed ones report themselves
missing rather than pretending they ran.

```ruby
require 'vangrail'

engine = Vangrail.from_env
puts engine.describe

engine.check_input('How do I submit a GPU job?').passed?   # => true
answer = engine.check_output('Set api_key=sk-live-9c2f1 in the file.')
answer.modified?   # => true
answer.content     # => "Set api_key=[redacted] in the file."
```

A custom rail is the same protocol as the built-in ones:

```ruby
class TicketRail < Vangrail::Rail
  def decide(text, _context)
    return pass if text.match?(/EINF-\d+/)

    block(reason: 'no ticket id')
  end
end
```

## Next

| Task | Page |
|---|---|
| Learn the three sides by running five short programs | [Tutorial](docs/orgmode/tutorials/first-rails.org) |
| Point the model rails at a local proxy | [llmlite](docs/orgmode/howto/using-llmlite.org) |
| Name any other endpoint | [Choosing an endpoint](docs/orgmode/howto/choosing-an-endpoint.org) |
| Screen retrieved documents | [Screening](docs/orgmode/howto/screening-documents.org) |
| Enforce arguments, sinks, confirmation, and use counts | [Enforce tool calls](docs/orgmode/howto/enforcing-tool-calls.org) |
| Understand optional readers and joint risk | [Detection is not authority](docs/orgmode/explanation/two-planes.org) |
| Look up a variable or a rail | [Environment](docs/orgmode/reference/environment.org), [rails](docs/orgmode/reference/rails.org) |
| Read why `certain?` exists | [Three statuses](docs/orgmode/explanation/three-statuses.org) |
| Read scope and boundaries | [Coverage](docs/orgmode/explanation/coverage.org) |

The long argument (evidence, measurements, reading list) lives under
[docs/orgmode/explanation/](docs/orgmode/explanation/three-statuses.org),
not on this page.

## Tests

```bash
gem install minitest
rake test
```

Stdlib minitest, one process, no bundle, no outbound network. A single file
is `ruby -Ilib test/test_engine.rb`.

## License

Massachusetts Institute of Technology (MIT) License. See [LICENSE](LICENSE).
