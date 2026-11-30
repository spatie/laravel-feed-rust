---
title: Customization
weight: 6
---

## Convert application models

Implement `Feedable` on your model, or on a reference if conversion should borrow it. Models keep their own database connection, casts, relationships and query options. There is no package model or job to subclass.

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
let feed = Feed::new("Articles", "https://example.com/feed")?.feedables(articles);
# assert!(feed.render()?.contains("<id>https://example.com/release</id>"));
# assert_eq!(feed.items[0].summary, "<p>Ready.</p>");
# Ok(())
# }
```

`register_feed` also accepts a loader returning `laravel::Result<Vec<Article>>`. Capture query arguments in the loader closure; use an ordinary native handler when it needs request extractors. Conversion is synchronous. Keep fallible loading and asynchronous work in the loader, where errors retain their framework status.

## Use typed configuration

`Feed` is cloneable and can be stored directly as a native config section. For several feeds, define an application-owned section containing them. Set defaults and environment values through `with_config`, then read the section when registering routes.

```rust
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use laravel::{Application, config::Env};
use spatie_feed::{Feed, Format, register_feed};

let app = Application::configure()
    # .replace_env(Env::from_iter([("APP_KEY", "01234567890123456789012345678901"), ("APP_ENV", "testing"), ("SESSION_DRIVER", "memory"), ("FEED_TITLE", "Editorial news")]))
    .with_config(|config, env| {
        let title = env.get::<String>("FEED_TITLE").unwrap_or_else(|| "News".into());
        let mut feed = Feed::new(title, "https://example.com/syndication/news").unwrap();
        feed.format = Format::Rss;
        config.set(feed);
    })
    .with_routing(|routing, config| {
        let feed = config.section::<Feed>().clone();
        routing.web(move |router| {
            router.prefix("/syndication").group(|router| {
                register_feed(router, "/news", feed, || async { Ok(Vec::<spatie_feed::FeedItem>::new()) });
            });
        });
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

Set `feed.view = Some("feeds.news".into())` to render an application template instead of the built-in serializer. Use the framework's view directories, namespaces, embedded templates and engine registration. With the framework's `minijinja` feature enabled, `feeds.news` resolves to `resources/views/feeds/news.html`.

The view receives:

- `meta` with `id`, `link`, `home_page_url`, `title`, `description`, `language`, `image` and `updated`.
- `items` in their original order, with `id`, `link`, `title`, `summary`, `updated`, `author_name`, `author_email`, `categories`, `image` and `enclosure`.
- `enclosure` contains `url`, `mime_type` and `length`, or is null when absent.
- `stylesheet`, the configured optional stylesheet string.

Entry and image URLs are resolved before rendering. Dates use the selected format: RFC 2822 for RSS, RFC 3339 for Atom and JSON. Empty Atom feeds still need `feed.updated`. Other absent values are null. Full HTML summaries remain unescaped data; the template controls how to encode them for its output format.

For example, an application-specific XML template can use normal template escaping:

```html
<news title="{{ meta.title }}">
{% for item in items %}
  <article id="{{ item.id }}">{{ item.summary }}</article>
{% endfor %}
</news>
```

The response keeps the selected feed format's Content-Type unless `feed.content_type` overrides it. Native view errors become `Error::View` and produce HTTP 500 responses. Custom views require an active application scope, such as a route handler or `#[laravel::test(app = create)]`.

## Include discovery links in views

Call `discovery_links([&atom, &rss, &json])?`, then pass the result to a native view with `.with_html("feed_links", laravel::view::Html::raw(links))`. In a MiniJinja layout, insert `{{ feed_links }}` inside the head. `with_html` marks the already-escaped link markup as trusted; passing it as ordinary string data would escape the tags again.

See [usage](usage.md) for per-feed media type overrides and XML stylesheets.
