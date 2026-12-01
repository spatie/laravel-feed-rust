//! Actual framework routing, middleware, responses, and loopback HTTP traffic.

use std::sync::{Arc, RwLock};

use laravel::{Application, config::Env, testing::MakesHttpRequests};
use roxmltree::Document;
use spatie_feed::{Feed, FeedItem, Format, register_feed};

fn item(id: u64) -> FeedItem {
    FeedItem::new(
        id,
        format!("Post {id} & Rust"),
        "2026-11-30T12:01:02+01:00[+01:00]".parse().unwrap(),
        format!("/{id}-post"),
        "<p>Full HTML & links</p><a href='https://example.com?utm_source=freek.dev&utm_medium=feed'>Read more</a>",
        "Freek Van der Herten",
    ).author_email("freek@spatie.be")
}

fn app(items: Arc<RwLock<Vec<FeedItem>>>) -> Application {
    Application::configure()
        .replace_env(Env::from_iter([
            ("APP_KEY", "01234567890123456789012345678901"),
            ("APP_URL", "http://127.0.0.1"),
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "false"),
            ("SESSION_DRIVER", "memory"),
        ]))
        .with_routing(move |routing, _| {
            routing.web(move |router| {
                for (path, title, description, format, selected) in [
                    (
                        "/feed",
                        "freek.dev - all blogposts",
                        "All blogposts on freek.dev",
                        Format::Atom,
                        None,
                    ),
                    (
                        "/feed/php",
                        "freek.dev - all PHP blogposts",
                        "All PHP blogposts on freek.dev",
                        Format::Atom,
                        Some(2),
                    ),
                    (
                        "/feed/originals",
                        "freek.dev - all originally written blogposts",
                        "All originally written blogposts on freek.dev",
                        Format::Atom,
                        Some(3),
                    ),
                    ("/feed.rss", "RSS", "RSS", Format::Rss, None),
                    ("/feed.json", "JSON", "JSON", Format::Json, None),
                ] {
                    let mut feed = Feed::new(title, &format!("https://freek.dev{path}")).unwrap();
                    feed.description = description.into();
                    feed.language = "en-US".into();
                    feed.format = format;
                    let items = Arc::clone(&items);
                    register_feed(router, path, feed, move || {
                        let items = items
                            .read()
                            .unwrap()
                            .iter()
                            .filter(|item| selected.is_none_or(|id| item.id == id.to_string()))
                            .cloned()
                            .collect();
                        async move { Ok(items) }
                    });
                }
                register_feed(
                    router,
                    "/feed-unavailable",
                    Feed::new("Unavailable", "https://freek.dev/feed-unavailable").unwrap(),
                    || async {
                        Err::<Vec<FeedItem>, _>(laravel::Error::new(
                            503,
                            std::io::Error::other("database unavailable"),
                        ))
                    },
                );
            });
        })
        .create()
}

#[laravel::test]
#[expect(
    clippy::too_many_lines,
    reason = "keep loopback setup, response assertions and graceful shutdown in one scenario"
)]
async fn three_blog_feeds_serve_their_metadata_entries_and_full_html_over_http() {
    let app = app(Arc::new(RwLock::new(vec![item(3), item(2), item(1)])));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (shutdown, done) = tokio::sync::oneshot::channel::<()>();
    let server = tokio::spawn(async move {
        axum::serve(listener, app.into_router())
            .with_graceful_shutdown(async {
                let _ = done.await;
            })
            .await
            .unwrap();
    });
    let client = reqwest::Client::new();
    for (path, title, ids) in [
        (
            "/feed",
            "freek.dev - all blogposts",
            vec![
                "https://freek.dev/3",
                "https://freek.dev/2",
                "https://freek.dev/1",
            ],
        ),
        (
            "/feed/php",
            "freek.dev - all PHP blogposts",
            vec!["https://freek.dev/2"],
        ),
        (
            "/feed/originals",
            "freek.dev - all originally written blogposts",
            vec!["https://freek.dev/3"],
        ),
    ] {
        let response = client
            .get(format!("http://{address}{path}"))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
        assert_eq!(
            response.headers()["content-type"],
            "application/xml;charset=UTF-8"
        );
        let body = response.text().await.unwrap();
        let document = Document::parse(&body).unwrap();
        let root = document.root_element();
        assert_eq!(
            root.children()
                .find(|node| node.has_tag_name("title"))
                .unwrap()
                .text(),
            Some(title)
        );
        assert_eq!(
            root.children()
                .find(|node| node.has_tag_name("id"))
                .unwrap()
                .text(),
            Some(format!("https://freek.dev{path}").as_str())
        );
        let entries: Vec<_> = root
            .children()
            .filter(|node| node.has_tag_name("entry"))
            .collect();
        let actual_ids: Vec<_> = entries
            .iter()
            .map(|entry| {
                entry
                    .children()
                    .find(|node| node.has_tag_name("id"))
                    .unwrap()
                    .text()
                    .unwrap()
            })
            .collect();
        assert_eq!(actual_ids, ids);
        for entry in entries {
            assert_eq!(
                entry
                    .children()
                    .find(|node| node.has_tag_name("summary"))
                    .unwrap()
                    .text(),
                Some(item(1).summary.as_str())
            );
            assert_eq!(
                entry
                    .children()
                    .find(|node| node.has_tag_name("updated"))
                    .unwrap()
                    .text(),
                Some("2026-11-30T12:01:02+01:00")
            );
        }
        let response = client
            .head(format!("http://{address}{path}"))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
        assert_eq!(
            response.headers()["content-type"],
            "application/xml;charset=UTF-8"
        );
        assert_eq!(response.text().await.unwrap(), "");
    }
    for (path, mime) in [
        ("/feed.rss", "application/xml;charset=UTF-8"),
        ("/feed.json", "application/json;charset=UTF-8"),
    ] {
        let response = client
            .get(format!("http://{address}{path}"))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
        assert_eq!(response.headers()["content-type"], mime);
        let body = response.text().await.unwrap();
        if path.ends_with("json") {
            let json: serde_json::Value = serde_json::from_str(&body).unwrap();
            assert_eq!(json["items"].as_array().unwrap().len(), 3);
        } else {
            assert_eq!(
                Document::parse(&body)
                    .unwrap()
                    .root_element()
                    .tag_name()
                    .name(),
                "rss"
            );
        }
    }
    shutdown.send(()).unwrap();
    server.await.unwrap();
}

#[laravel::test]
async fn loaders_refresh_per_request_and_failures_do_not_become_successful_feeds() {
    let items = Arc::new(RwLock::new(vec![item(1)]));
    let app = app(Arc::clone(&items));
    app.get("/feed")
        .await
        .assert_ok()
        .assert_see("https://freek.dev/1");
    *items.write().unwrap() = vec![item(9)];
    app.get("/feed")
        .await
        .assert_ok()
        .assert_see("https://freek.dev/9")
        .assert_dont_see("https://freek.dev/1");
    items.write().unwrap()[0].summary.push('\0');
    app.get("/feed").await.assert_status(500);
    app.get("/feed-unavailable").await.assert_status(503);
    app.post("/feed").await.assert_status(405);
    app.get("/feed/unknown").await.assert_status(404);
}
