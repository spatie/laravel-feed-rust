//! Application-owned models, configuration, routes, templates, and discovery.
//! Adapted from `FeedTest` and `ResolveFeedItemsTest` in spatie/laravel-feed at
//! 6862606950b3bab428a1ff92bcb1b78eef5aab4a, using typed loaders instead of resolver strings.

use laravel::{Application, config::Env, testing::MakesHttpRequests};
use roxmltree::Document;
use spatie_feed::{
    Enclosure, Error, Feed, FeedItem, Feedable, Format, discovery_links, register_feed,
};
use spatie_package_tools::Package;

/// Application-owned feed route used to check named URL generation.
///
/// # Errors
/// Returns feed construction, timestamp or rendering errors.
pub async fn show() -> laravel::Result<laravel::http::Response> {
    Ok(Feed::new("Spatie news", "https://spatie.be/feed")?
        .items([FeedItem::new(
            "news",
            "News",
            "2026-01-02T03:04:05+01:00[Europe/Brussels]".parse()?,
            "https://spatie.be/blog/news",
            "<p>News</p>",
            "Spatie",
        )])
        .to_response()?)
}

#[laravel::test]
async fn application_owned_handler_has_a_route_identity_and_native_head_discovery() {
    use laravel::{
        head::{Feed as HeadFeed, Head, Link},
        prelude::route,
    };
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_config(|config, _| {
            config.app.url = "https://spatie.be".into();
        })
        .with_views(|views, _| {
            views.namespace("test", laravel::embed!("tests/views"));
        })
        .with_head(|head, _| {
            head.defaults(
                Head::new()
                    .feed(HeadFeed::atom("https://spatie.be/feed").title("Spatie & news"))
                    .feed(HeadFeed::rss("https://spatie.be/feed.rss").title("Spatie RSS"))
                    .link(
                        Link::new("alternate", "https://spatie.be/feed.json")
                            .attr("type", Format::Json.discovery_type())
                            .attr("title", "Spatie JSON"),
                    ),
            );
        })
        .with_routing(|routing, _| {
            routing.web(|router| {
                router.get("/feed", show);
                router.view("/", "test::head");
            });
        })
        .create();
    app.scope(async || {
        assert_eq!(route!(show).unwrap(), "https://spatie.be/feed");
        app.get("/feed")
            .await
            .assert_ok()
            .assert_see("https://spatie.be/blog/news");
        let response = app.get("/").await;
        response
            .assert_ok()
            .assert_head()
            .link("alternate", "https://spatie.be/feed");
        let body = response.text();
        for (url, mime) in [
            ("/feed", "application/atom+xml"),
            ("/feed.rss", "application/rss+xml"),
            ("/feed.json", "application/feed+json"),
        ] {
            assert!(body.contains(&format!("href=\"https://spatie.be{url}\"")));
            assert!(body.contains(&format!("type=\"{mime}\"")));
        }
        assert!(body.contains("Spatie &amp; news"));
    })
    .await;
}

struct Article {
    slug: &'static str,
    author: &'static str,
}

impl Feedable for Article {
    fn into_feed_item(self) -> FeedItem {
        (&self).into_feed_item()
    }
}

impl Feedable for &Article {
    fn into_feed_item(self) -> FeedItem {
        let mut item = FeedItem::new(
            self.slug,
            "Custom <article>",
            "2026-01-02T03:04:05+01:00[Europe/Brussels]"
                .parse()
                .unwrap(),
            format!("articles/{}", self.slug),
            "<p>Model-owned HTML</p>",
            self.author,
        )
        .author_email("writer@example.com");
        item.categories = vec!["Rust & feeds".into(), "News".into()];
        item.image = Some("images/article.png".into());
        item.enclosure = Some(Enclosure {
            url: "audio/article.mp3".into(),
            mime_type: "audio/mpeg".into(),
            length: 123,
        });
        item
    }
}

#[test]
fn borrowed_models_replace_entries_without_sorting_or_deduplicating() {
    let first = Article {
        slug: "first",
        author: "One",
    };
    let second = Article {
        slug: "second",
        author: "Two",
    };
    let feed = Feed::new("Articles", "https://example.com/feed")
        .unwrap()
        .items([&second])
        .items([&first, &second, &first]);
    let output = feed.render().unwrap();
    let xml = Document::parse(&output).unwrap();
    let ids: Vec<_> = xml
        .root_element()
        .children()
        .filter(|node| node.has_tag_name("entry"))
        .map(|entry| {
            entry
                .children()
                .find(|node| node.has_tag_name("id"))
                .unwrap()
                .text()
                .unwrap()
        })
        .collect();
    assert_eq!(
        ids,
        [
            "https://example.com/first",
            "https://example.com/second",
            "https://example.com/first",
        ]
    );
    assert_eq!(first.slug, "first");
}

fn create() -> Application {
    Application::configure()
        .replace_env(Env::from_iter([
            ("APP_KEY", "01234567890123456789012345678901"),
            ("APP_ENV", "testing"),
            ("SESSION_DRIVER", "memory"),
            ("FEED_TITLE", "Configured & custom"),
        ]))
        .with_config(|config, env| {
            let mut feed = config.section::<Feed>().clone();
            if let Some(title) = env.get::<String>("FEED_TITLE") {
                feed.title = title;
            }
            feed.home_page_url = "https://example.com/blog/".parse().unwrap();
            feed.description = "Configured description".into();
            feed.image = Some("logo.png".into());
            config.set(feed);
        })
        .with_views(|views, _| {
            views.namespace("test", laravel::embed!("tests/views"));
        })
        .with_providers(|providers| {
            providers.add(
                Package::new("feed")
                    .config_defaults(
                        Feed::new("Default title", "https://example.com/syndication/articles")
                            .unwrap()
                            .description("Package description")
                            .language("nl-BE"),
                    )
                    .routes(|routing, config| {
                        let feed = config.section::<Feed>().clone();
                        routing.web(move |router| {
                            router.prefix("/syndication").group(|router| {
                                register_feed(router, "/articles", feed.clone(), || async {
                                    Ok(vec![Article {
                                        slug: "custom-model",
                                        author: "Application author",
                                    }])
                                });
                                let mut custom = feed.clone();
                                custom.view = Some("test::custom".into());
                                custom.format = Format::Rss;
                                custom.content_type =
                                    Some("application/custom+xml;charset=UTF-8".into());
                                register_feed(router, "/custom", custom, || async {
                                    Ok(vec![Article {
                                        slug: "custom-view",
                                        author: "Template author",
                                    }])
                                });
                                let mut missing = feed.clone();
                                missing.view = Some("test::missing".into());
                                register_feed(router, "/missing-view", missing, || async {
                                    Ok(vec![Article {
                                        slug: "missing",
                                        author: "Author",
                                    }])
                                });
                            });
                            router.get("/links", move || {
                                let mut rss =
                                    Feed::new("RSS", "https://example.com/syndication/rss")
                                        .unwrap();
                                rss.format = Format::Rss;
                                let mut json =
                                    Feed::new("JSON", "https://example.com/syndication/json")
                                        .unwrap();
                                json.format = Format::Json;
                                let links = discovery_links([&feed, &rss, &json]).unwrap();
                                async move {
                                    laravel::view::view("test::links", ())
                                        .with_html("feed_links", laravel::view::Html::raw(links))
                                }
                            });
                        });
                    }),
            );
        })
        .create()
}

#[laravel::test(app = create)]
async fn configured_prefixed_route_converts_the_application_model(app: Application) {
    let response = app.get("/syndication/articles").await;
    response
        .assert_ok()
        .assert_header("content-type", "application/xml;charset=UTF-8");
    let body = response.text();
    let xml = Document::parse(&body).unwrap();
    let text = |tag| {
        xml.descendants()
            .find(|node| node.has_tag_name(tag))
            .unwrap()
            .text()
            .unwrap()
    };
    assert_eq!(text("title"), "Configured & custom");
    assert_eq!(text("subtitle"), "Configured description");
    assert_eq!(
        xml.root_element()
            .attribute(("http://www.w3.org/XML/1998/namespace", "lang")),
        Some("nl-BE"),
    );
    assert_eq!(text("logo"), "https://example.com/blog/logo.png");
    assert_eq!(text("name"), "Application author");
    assert!(
        xml.descendants()
            .any(|node| node.text() == Some("https://example.com/blog/custom-model"))
    );
    assert!(xml.descendants().any(
        |node| node.attribute("href") == Some("https://example.com/blog/articles/custom-model")
    ));
    assert_eq!(text("summary"), "<p>Model-owned HTML</p>");
    app.get("/articles").await.assert_not_found();
}

#[laravel::test(app = create)]
async fn custom_native_view_receives_resolved_metadata_and_items(app: Application) {
    let response = app.get("/syndication/custom").await;
    response
        .assert_ok()
        .assert_header("content-type", "application/custom+xml;charset=UTF-8");
    let body = response.text();
    let xml = Document::parse(&body).unwrap();
    let root = xml.root_element();
    assert_eq!(root.tag_name().name(), "custom-feed");
    assert_eq!(root.attribute("title"), Some("Configured & custom"));
    assert_eq!(
        root.attribute("updated"),
        Some("Fri, 2 Jan 2026 03:04:05 +0100")
    );
    let article = root.first_element_child().unwrap();
    assert_eq!(
        article.attribute("id"),
        Some("https://example.com/blog/custom-view")
    );
    assert_eq!(article.attribute("author"), Some("Template author"));
    assert_eq!(article.attribute("email"), Some("writer@example.com"));
    assert_eq!(
        article.attribute("image"),
        Some("https://example.com/blog/images/article.png")
    );
    assert_eq!(
        article.attribute("audio"),
        Some("https://example.com/blog/audio/article.mp3")
    );
    assert_eq!(article.attribute("length"), Some("123"));
    assert_eq!(article.attribute("category"), Some("Rust & feeds"));
    assert_eq!(article.text(), Some("<p>Model-owned HTML</p>"));
}

#[laravel::test(app = create)]
async fn missing_custom_view_is_a_native_error_and_http_failure(app: Application) {
    let mut feed = app.config().section::<Feed>().clone().items([Article {
        slug: "missing",
        author: "Author",
    }]);
    feed.view = Some("test::missing".into());
    assert!(matches!(feed.render(), Err(Error::View(_))));
    app.get("/syndication/missing-view")
        .await
        .assert_status(500);
}

#[laravel::test(app = create)]
async fn all_feed_links_render_as_native_view_markup(app: Application) {
    let response = app.get("/links").await;
    response.assert_ok();
    assert_eq!(
        response.text().trim(),
        concat!(
            "<head><link rel=\"alternate\" type=\"application/atom+xml\" href=\"https://example.com/syndication/articles\" title=\"Configured &amp; custom\">\n",
            "<link rel=\"alternate\" type=\"application/rss+xml\" href=\"https://example.com/syndication/rss\" title=\"RSS\">\n",
            "<link rel=\"alternate\" type=\"application/feed+json\" href=\"https://example.com/syndication/json\" title=\"JSON\"></head>",
        )
    );
}
