# Generate Atom, RSS and JSON feeds

[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/laravel-feed-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/laravel-feed-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/laravel-feed-rust/blob/main/LICENSE.md)

Build Atom 1.0, RSS 2.0 and JSON Feed 1.1 documents, or serve them through framework routes with an async item loader. IDs, timestamps, entry order and full HTML content stay under the application's control.

Including:

- Application-owned models through `Feedable`.
- Native route groups, typed configuration and per-request loaders.
- Custom framework views and response/discovery media types per feed.
- Discovery links for several feeds and optional XML stylesheets.

This package is private and has `publish = false`. Do not publish it or disclose its framework integration without approval.

## Support us

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

Requires Rust 1.99 or newer and `laravel-rust =0.1.0`. Use a path dependency from a neighboring application:

```toml
[dependencies]
spatie-laravel-feed = { path = "../laravel-feed-rust" }
```

## Usage

```rust
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use spatie_feed::{Feed, FeedItem};

let item = FeedItem::new(
    42,
    "A new post",
    "2026-11-30T12:00:00+01:00[Europe/Brussels]".parse()?,
    "/42-a-new-post",
    "<p>The complete post, including its links.</p>",
    "Freek Van der Herten",
).author_email("freek@spatie.be");

let mut feed = Feed::new("My blog", "https://example.com/feed")?;
feed.language = "en-US".into();
feed.description = "All posts on my blog".into();
let xml = feed.items([item]).render()?;
# assert!(xml.contains("<id>https://example.com/42</id>"));
# assert!(xml.contains("&lt;p&gt;The complete post"));
# Ok(())
# }
```

See the [usage guide](docs/usage.md) for formats, URLs, escaping and errors, [HTTP integration](docs/http.md) for executable route registration, and [customization](docs/customization.md) for models, typed configuration and views.

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

See [all quality checks](https://github.com/spatie/laravel-feed-rust/blob/main/docs/testing.md). The README and Markdown guides are tested by rustdoc, including setup on hidden `# ` lines.

## Changelog

See [CHANGELOG.md](https://github.com/spatie/laravel-feed-rust/blob/main/CHANGELOG.md).

## Contributing

See [CONTRIBUTING.md](https://github.com/spatie/laravel-feed-rust/blob/main/CONTRIBUTING.md) and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

Using an AI coding agent? Load Apollo's [rust-best-practices skill](https://github.com/apollographql/skills/tree/main/skills/rust-best-practices) when writing or reviewing code in this package.

## Security Vulnerabilities

Report vulnerabilities privately using the instructions in [SECURITY.md](https://github.com/spatie/laravel-feed-rust/blob/main/SECURITY.md).

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [The original feed package contributors](https://github.com/spatie/laravel-feed/graphs/contributors)
- [All contributors](https://github.com/spatie/laravel-feed-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/laravel-feed-rust/blob/main/LICENSE.md).
