<h1 align="center">
  <img src="docs/assets/vangrail-mark.jpg" width="420" alt="vangrail: a W-beam crash barrier">
</h1>

<p align="center">
  <img src="docs/assets/vangrail-icon.jpg" width="96" alt="vangrail icon: the beam end and amber lamp">
</p>

# vangrail

*Dutch for the steel barrier at the edge of a road. It does not stop you
driving; it stops one bad moment becoming a worse one.*

vangrail is guardrails that run inside a Ruby process. Input, context, and
output rails, against any OpenAI-compatible endpoint, with no Python service
in the path and nothing outside the standard library at runtime.

- **Documentation:** https://haozeke.github.io/vangrail/
- **Tutorial:** [Stop an injected instruction in ten minutes](https://haozeke.github.io/vangrail/tutorials/first-rails.html)
- **Source:** https://github.com/HaoZeke/vangrail
- **RubyGems:** https://rubygems.org/gems/vangrail
- **API:** https://haozeke.github.io/vangrail/api/
- **Contributing:** [CONTRIBUTING.md](CONTRIBUTING.md)
- **Changelog:** [CHANGELOG.md](CHANGELOG.md)
- **Releases:** [RELEASING.md](https://github.com/stackhands/.github/blob/main/RELEASING.md)

It provides:

- a rail protocol: one object, one method, three statuses (`passed` /
  `modified` / `blocked`) plus `certain?`
- three sides: the question, the retrieved documents, and the model's answer
- deterministic rails that need no network
- model-backed rails that call a local proxy first, then whatever endpoint
  you name
- provenance-labelled values and a locked plan for monitored tool calls
- versioned score providers for optional encoder, embedding, and judge readers
- checksum-verified joint-risk and evaluation artifacts
- a Colang 1.0 rail-flow subset executed in process

Detection and authority are separate. A risk result may restrict an explicit
tool grant, but it cannot create one. Heavy readers remain optional processes
or endpoints; the core gem does not gain their runtime dependencies. The
optional `vangrail-native` gem accelerates the hashed linear kernel without
changing the Ruby fallback.

## Install

Ruby 3.2 or newer. There is no bundle.

```bash
gem install vangrail
```

That installs the complete enforcement plane and Ruby risk kernels with zero
runtime gem dependencies. Native linear scoring is a separate gem, `vangrail-native`.
RubyGems does not have it, so build it from a clone:

```bash
gem build vangrail-native.gemspec
gem install vangrail-native-*.gem
```

Encoder, embedding, and judge runtimes are not gem dependencies. Connect them
as optional bounded-command or endpoint readers; an unconfigured reader reports
abstention. See [Detection is not authority](https://haozeke.github.io/vangrail/explanation/two-planes.html).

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

| I want to… | Go here |
|---|---|
| Learn the three sides by running five short programs | [Tutorial](https://haozeke.github.io/vangrail/tutorials/first-rails.html) |
| Point the model rails at a local proxy | [llmlite](https://haozeke.github.io/vangrail/howto/using-llmlite.html) |
| Name any other endpoint | [Choosing an endpoint](https://haozeke.github.io/vangrail/howto/choosing-an-endpoint.html) |
| Screen retrieved documents | [Screening](https://haozeke.github.io/vangrail/howto/screening-documents.html) |
| Enforce arguments, sinks, confirmation, and use counts | [Enforce tool calls](https://haozeke.github.io/vangrail/howto/enforcing-tool-calls.html) |
| Understand optional readers and joint risk | [Detection is not authority](https://haozeke.github.io/vangrail/explanation/two-planes.html) |
| Look up a variable or a rail | [Environment](https://haozeke.github.io/vangrail/reference/environment.html), [rails](https://haozeke.github.io/vangrail/reference/rails.html) |
| Read why `certain?` exists | [Three statuses](https://haozeke.github.io/vangrail/explanation/three-statuses.html) |
| Read what this does not do | [Coverage](https://haozeke.github.io/vangrail/explanation/coverage.html) |

The [explanations in the manual](https://haozeke.github.io/vangrail/#explanation) have the
evidence, the measurements and the reading list.

## Tests

```bash
gem install minitest
rake test
```

Stdlib minitest, one process, no bundle, no outbound network. A single file
is `ruby -Ilib test/test_engine.rb`.

## License

MIT. See [LICENSE](LICENSE).
