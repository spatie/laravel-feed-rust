# Generate Atom, RSS and JSON feeds

Build Atom 1.0, RSS 2.0 and JSON Feed 1.1 documents, or serve them through application routes. Use your own models as feed items and customize the rendered views.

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
);

let xml = Feed::new("My blog", "https://example.com/feed")?
    .language("en-US")
    .items([item])
    .render()?;
# assert!(xml.contains("<id>https://example.com/42</id>"));
# Ok(())
# }
```

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-feed-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/laravel-feed-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/laravel-feed-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-laravel-feed
```

## Testing

Create integration applications with `Application::configure().for_testing(...)`. Add scenario settings with `with_env` or `with_envs`; `replace_env` would discard the isolated test defaults.

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [The original feed package contributors](https://github.com/spatie/laravel-feed/graphs/contributors)
- [All Contributors](https://github.com/spatie/laravel-feed-rust/graphs/contributors)

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
