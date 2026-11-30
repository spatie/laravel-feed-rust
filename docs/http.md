---
title: HTTP integration
weight: 5
---

Register feeds on the framework's `Router`, in the application's existing web middleware group. The loader runs once per GET or HEAD request and can query a database or service asynchronously. It returns `laravel::Result<Vec<T>>`, where `T` is a `FeedItem` or an application model implementing `Feedable`.

This self-contained example creates an application and sends a request through its real router and middleware:

```rust
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use laravel::{Application, config::Env, testing::MakesHttpRequests};
use spatie_feed::{Feed, FeedItem, register_feed};

async fn posts() -> laravel::Result<Vec<FeedItem>> {
    Ok(vec![FeedItem::new(
        42, "A post", "2026-11-30T12:00:00+01:00[Europe/Brussels]".parse().map_err(|error| laravel::Error::new(500, error))?,
        "/42-a-post", "<p>The complete post.</p>", "Freek Van der Herten",
    ).author_email("freek@spatie.be")])
}

let mut feed = Feed::new("My blog", "https://example.com/feed")?;
feed.description = "All posts".into();
feed.language = "en-US".into();

let app = Application::configure()
    // This example uses an isolated test environment. Real applications use their own config.
    .replace_env(Env::from_iter([
        ("APP_KEY", "01234567890123456789012345678901"),
        ("APP_ENV", "testing"),
        ("SESSION_DRIVER", "memory"),
    ]))
    .with_routing(move |routing, _| {
        routing.web(move |router| {
            register_feed(router, "/feed", feed, posts);
        });
    })
    .create();

# tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(async {
app.get("/feed").await
    .assert_ok()
    .assert_header("content-type", "application/xml;charset=UTF-8")
    .assert_see("https://example.com/42");
# });
# Ok(())
# }
```

Repeat registration for each feed using its own metadata, self URL and loader. A loader can capture a clonable repository or use the framework's current request context. Query errors retain their framework status; rendering errors become HTTP 500 responses, not empty successful feeds. The helper returns `&mut Route` for ordinary middleware configuration.

Use the native `router.prefix("/syndication").group(|router| { ... })` to register several feeds below a shared prefix. Set each feed's absolute self URL to the full public URL, including that prefix. The package does not maintain a separate route registry.

An error-only loader needs an explicit item type, such as `Err::<Vec<FeedItem>, _>(error)`, so Rust can infer which feedable type it returns.

For handlers that need extractors, register a normal async handler on `router.get` and return `feed.items(entries).to_response().map_err(|error| laravel::Error::new(500, error))`. Do not create another router or convert a feed into a JSON response wrapper.

## Publication feeds

The application owns the query. For the blog feeds, select `published = true`, exclude archived posts, order by publication date descending and ID descending for ties, and limit to 20. Add the `php` tag filter for the PHP feed and `original_content = true` for originals. Feed rendering does not apply these filters.

Use the numeric post ID as entry ID, the post's canonical URL as link, and publication date as timestamp. Pass the prepared full HTML with tracking parameters, tweet markup and conditional read-more link already included. Keep those application-specific transformations outside the feed serializer.

Register the all-posts, PHP and originals loaders at `/feed`, `/feed/php` and `/feed/originals`. Use the corresponding absolute URL for each feed's self ID. Add response caching in the application's middleware when needed; the package does not cache or share loaded entries between requests.
