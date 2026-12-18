---
title: Customization
weight: 6
---

## Convert application models

- Implement `Feedable` on a model to move its fields into an entry, or on a reference to keep the model available.
- Models keep their own database connection and query options. There is no package model or job to subclass.

```rust
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use laravel::time::ZonedDateTime;
use spatie_feed::{Feed, FeedItem, Feedable};

struct Article {
    slug: String,
    title: String,
    html: String,
    published_at: ZonedDateTime,
}

impl Feedable for Article {
    fn into_feed_item(self) -> FeedItem {
        FeedItem::new(
            &self.slug, self.title, self.published_at,
            format!("/articles/{}", self.slug), self.html, "Editorial team",
        )
    }
}

# let articles = vec![Article { slug: "release".into(), title: "Release".into(), html: "<p>Ready.</p>".into(), published_at: "2026-01-02T03:04:05+01:00[Europe/Brussels]".parse()? }];
let feed = Feed::new("Articles", "https://example.com/feed")?.items(articles);
# assert!(feed.render()?.contains("<id>https://example.com/release</id>"));
# assert_eq!(feed.items[0].summary, "<p>Ready.</p>");
# Ok(())
# }
```

- `items` and `register_feed` both accept models implementing `Feedable`.
- Conversion is synchronous. Keep fallible or asynchronous work in the loader, where errors retain their framework status.
- Capture query arguments in the loader closure. Use an ordinary native handler when it needs request extractors.

## Register a named application handler

Use a public application-owned handler when links should resolve through `route!`. Keep queries and entry conversion in your application; `register_feed` remains convenient for explicit URLs and captured loaders.

```rust
use laravel::{Application, http::Response, prelude::route};
use spatie_feed::{Feed, FeedItem};

pub async fn show() -> laravel::Result<Response> {
    // Load published articles here and convert them with Feedable.
    let items = vec![FeedItem::new(
        "release", "Package news",
        "2026-01-02T03:04:05+01:00[Europe/Brussels]".parse()?,
        "https://spatie.be/blog/release", "<p>Our latest release.</p>", "Spatie",
    )];
    Ok(Feed::new("Spatie news", "https://spatie.be/feed")?
        .items(items)
        .to_response()?)
}

# fn main() -> laravel::Result<()> {
let app = Application::configure()
    # .for_testing(env!("CARGO_MANIFEST_DIR"))
    .with_config(|config, _| { config.app.url = "https://spatie.be".into(); })
    .with_routing(|routing, _| {
        routing.web(|router| { router.get("/feed", show); });
    })
    .create();
# tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(app.scope(async || {
let feed_url = route!(show)?;
# assert_eq!(feed_url, "https://spatie.be/feed");
# use laravel::testing::MakesHttpRequests;
# app.get("/feed").await.assert_ok().assert_see("https://spatie.be/blog/release");
# Ok::<(), laravel::Error>(())
# }))?;
# Ok(())
# }
```

## Use typed configuration

- Store `Feed` directly as a native config section. For several feeds, define an application-owned section containing them.
- Group defaults and routes with `spatie_package_tools::Package`. Application configuration overrides package defaults before routes register.
- Add `spatie-laravel-package-tools = ">=0.1.10, <1.0"` to your dependencies for this example. Use `Feed` as the provider identity marker; providers for unrelated feeds should use distinct application-owned marker types.

```rust
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use laravel::Application;
use spatie_feed::{Feed, FeedItem, Format, register_feed};
use spatie_package_tools::Package;

let defaults = Feed::new("News", "https://example.com/syndication/news")?
    .format(Format::Rss)
    .language("en-US");
let app = Application::configure()
    # .for_testing(env!("CARGO_MANIFEST_DIR"))
    # .with_env("FEED_TITLE", "Editorial news")
    .with_config(|config, env| {
        if let Some(title) = env.get::<String>("FEED_TITLE") {
            let mut feed = config.section::<Feed>().clone();
            feed.title = title;
            config.set(feed);
        }
    })
    .with_providers(move |providers| {
        providers.add(Package::<Feed>::new("news-feed")
            .config_defaults(defaults)
            .routes(|routing, config| {
                let feed = config.section::<Feed>().clone();
                routing.web(move |router| {
                    router.prefix("/syndication").group(|router| {
                        register_feed(router, "/news", feed, || async {
                            Ok(Vec::<FeedItem>::new())
                        });
                    });
                });
            }));
    })
    .create();
# use laravel::testing::MakesHttpRequests;
# tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(async {
# app.get("/syndication/news").await.assert_ok().assert_see("Editorial news");
# });
# Ok(())
# }
```

## Render a custom native view

- Set `feed.view = Some("feeds.news".into())` to render an application template instead of the built-in serializer.
- Use native view directories, namespaces, embedded templates and engines. With `minijinja` enabled, `feeds.news` resolves to `resources/views/feeds/news.html`.

The view receives:

- `meta` with `id`, `link`, `home_page_url`, `title`, `description`, `language`, `image` and `updated`.
- `items` in their original order, with `id`, `link`, `title`, `summary`, `updated`, `author_name`, `author_email`, `categories`, `image` and `enclosure`.
- `enclosure` contains `url`, `mime_type` and `length`, or is null when absent.
- `stylesheet`, the configured optional stylesheet string.

- Entry and image URLs resolve before rendering.
- Dates use RFC 2822 for RSS, RFC 3339 for Atom and JSON. Empty Atom feeds still need `feed.updated`.
- Other absent values are null. HTML summaries remain unescaped data; the template controls their encoding.

For example, an application-specific XML template can use normal template escaping:

```html
<news title="{{ meta.title }}">
{% for item in items %}
  <article id="{{ item.id }}">{{ item.summary }}</article>
{% endfor %}
</news>
```

- The response keeps the format's Content-Type unless `feed.content_type` overrides it.
- Native view errors become `Error::View` and produce HTTP 500 responses.
- Custom views require an active application scope, such as a route handler or `#[laravel::test(app = create)]`.

## Include discovery links in views

- Prefer native head metadata for layouts shared by views and Inertia. RSS and Atom use Laravel's typed helpers; JSON Feed and custom media types use `Link`:

```rust
use laravel::{Application, head::{Feed as HeadFeed, Head, Link}};
use spatie_feed::{Feed, Format};
# fn main() -> Result<(), spatie_feed::Error> {
let rss = Feed::new("Spatie news", "https://spatie.be/feed")?.format(Format::Rss);
let json = Feed::new("Spatie JSON", "https://spatie.be/feed.json")?.format(Format::Json);

let app = Application::configure()
    # .for_testing(env!("CARGO_MANIFEST_DIR"))
    .with_head(move |head, _| {
        head.defaults(Head::new()
            .feed(HeadFeed::rss(rss.url.as_str()).title(&rss.title))
            .link(Link::new("alternate", json.url.as_str())
                .attr("type", json.discovery_type.as_deref()
                    .unwrap_or(json.format.discovery_type()))
                .attr("title", &json.title)));
    })
    .create();
# let _ = app;
# Ok(())
# }
```

- Render `{{ head() }}` in a native view's `<head>`, or `{{ inertia_head }}` in an Inertia root view. For a custom RSS/Atom discovery type, use `Link` in the same way as JSON Feed.
- For standalone markup, keep using the raw HTML helpers:
- Call `discovery_links([&atom, &rss, &json])?` and pass the result to a native view with `.with_html("feed_links", laravel::view::Html::raw(links))`.
- Insert `{{ feed_links }}` inside a MiniJinja layout's head. `with_html` marks the escaped markup as trusted; ordinary string data would escape the tags again.
- See [usage](usage.md) for media type overrides and XML stylesheets.
