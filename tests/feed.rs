//! Feed rendering contracts, inspected with independent XML and JSON parsers.

use roxmltree::{Document, Node};
use spatie_feed::{Enclosure, Error, Feed, FeedItem, Format};

const HTML: &str = "<p>Rust & PHP ]]> 🦀</p>\r\n<a href='https://example.com/?x=1&utm_source=freek.dev&utm_medium=feed'>Read more</a>";

fn item() -> FeedItem {
    FeedItem::new(
        42,
        "Rust & <PHP> \"quoted\" ]]> Zoë",
        "2026-11-29T23:15:07+01:00[+01:00]".parse().unwrap(),
        "/42-rust-and-php?x=1&y=2",
        HTML,
        "Freek Van der Herten",
    )
    .author_email("freek@spatie.be")
    .categories(["PHP & Rust", "\"XML\" <tags>"])
    .enclosure(Enclosure {
        url: "/episode.mp3?a=1&b=2".into(),
        mime_type: "audio/mpeg".into(),
        length: 789,
    })
    .image("/image.png")
}

fn feed() -> Feed {
    let mut feed = Feed::new("Blog & \"news\"", "https://freek.dev/feed")
        .unwrap()
        .language("en-US")
        .description("All <blogposts> & links");
    feed.image = Some("/logo.png?a=1&b=2".into());
    feed.items([item()])
}

fn text<'a>(parent: Node<'a, '_>, name: &str) -> &'a str {
    parent
        .children()
        .find(|node| node.has_tag_name(name))
        .unwrap()
        .text()
        .unwrap_or("")
}

#[test]
fn atom_preserves_entry_identity_full_html_authors_and_timestamps() {
    let output = feed().render().unwrap();
    let document = Document::parse(&output).unwrap();
    let root = document.root_element();
    assert_eq!(
        root.tag_name().namespace(),
        Some("http://www.w3.org/2005/Atom")
    );
    assert_eq!(
        root.attribute(("http://www.w3.org/XML/1998/namespace", "lang")),
        Some("en-US")
    );
    assert_eq!(text(root, "id"), "https://freek.dev/feed");
    assert_eq!(text(root, "title"), "Blog & \"news\"");
    assert_eq!(text(root, "subtitle"), "All <blogposts> & links");
    assert_eq!(text(root, "updated"), "2026-11-29T23:15:07+01:00");
    assert_eq!(text(root, "logo"), "https://freek.dev/logo.png?a=1&b=2");
    let entry = root
        .children()
        .find(|node| node.has_tag_name("entry"))
        .unwrap();
    assert_eq!(text(entry, "id"), "https://freek.dev/42");
    assert_eq!(text(entry, "title"), "Rust & <PHP> \"quoted\" ]]> Zoë");
    assert_eq!(text(entry, "summary"), HTML);
    assert_eq!(text(entry, "updated"), "2026-11-29T23:15:07+01:00");
    let author = entry
        .children()
        .find(|node| node.has_tag_name("author"))
        .unwrap();
    assert_eq!(text(author, "name"), "Freek Van der Herten");
    assert_eq!(text(author, "email"), "freek@spatie.be");
    let alternate = entry
        .children()
        .find(|node| node.attribute("rel") == Some("alternate"))
        .unwrap();
    assert_eq!(
        alternate.attribute("href"),
        Some("https://freek.dev/42-rust-and-php?x=1&y=2")
    );
    let enclosure = entry
        .children()
        .find(|node| node.attribute("rel") == Some("enclosure"))
        .unwrap();
    assert_eq!(
        enclosure.attribute("href"),
        Some("https://freek.dev/episode.mp3?a=1&b=2")
    );
    assert_eq!(enclosure.attribute("type"), Some("audio/mpeg"));
    assert_eq!(enclosure.attribute("length"), Some("789"));
    let categories: Vec<_> = entry
        .children()
        .filter(|node| node.has_tag_name("category"))
        .map(|node| node.attribute("term").unwrap())
        .collect();
    assert_eq!(categories, ["PHP & Rust", "\"XML\" <tags>"]);
}

#[test]
fn latest_feed_timestamp_compares_instants_without_reordering_entries() {
    let mut first = item();
    first.id = "urn:post:first".into();
    first.updated = "2026-11-30T00:30:00+02:00[+02:00]".parse().unwrap();
    let mut second = item();
    second.id = "urn:post:second".into();
    second.updated = "2026-11-29T23:00:00+00:00[UTC]".parse().unwrap();
    let mut feed = feed().items([first, second]);
    feed.updated = Some("2030-01-01T00:00:00+00:00[UTC]".parse().unwrap());
    let output = feed.render().unwrap();
    let document = Document::parse(&output).unwrap();
    let root = document.root_element();
    assert_eq!(text(root, "updated"), "2026-11-29T23:00:00+00:00");
    let ids: Vec<_> = root
        .children()
        .filter(|node| node.has_tag_name("entry"))
        .map(|entry| text(entry, "id"))
        .collect();
    assert_eq!(ids, ["urn:post:first", "urn:post:second"]);
}

#[test]
fn rss_includes_stable_ids_html_categories_and_attachments() {
    let mut feed = feed();
    feed.format = Format::Rss;
    let output = feed.render().unwrap();
    let document = Document::parse(&output).unwrap();
    let channel = document.root_element().first_element_child().unwrap();
    assert_eq!(text(channel, "pubDate"), "Sun, 29 Nov 2026 23:15:07 +0100");
    let entry = channel
        .children()
        .find(|node| node.has_tag_name("item"))
        .unwrap();
    assert_eq!(text(entry, "guid"), "https://freek.dev/42");
    assert_eq!(text(entry, "description"), HTML);
    assert_eq!(
        text(entry, "author"),
        "Freek Van der Herten <freek@spatie.be>"
    );
    assert_eq!(
        text(entry, "link"),
        "https://freek.dev/42-rust-and-php?x=1&y=2"
    );
    let enclosure = entry
        .children()
        .find(|node| node.has_tag_name("enclosure"))
        .unwrap();
    assert_eq!(
        enclosure.attribute("url"),
        Some("https://freek.dev/episode.mp3?a=1&b=2")
    );
    assert_eq!(enclosure.attribute("length"), Some("789"));
}

const XML_TEXT: &str = "before ]]> middle ]]> &gt; & <tag> \"quoted\" 'apostrophe'\r\n\t Zoë 🦀";

fn feed_with_xml_text() -> Feed {
    let mut feed = Feed::new(XML_TEXT, "https://freek.dev/feed?first=1&second=2")
        .unwrap()
        .description(XML_TEXT)
        .language(XML_TEXT)
        .items([FeedItem {
            id: "urn:post:]]>&literal=&gt;".into(),
            title: XML_TEXT.into(),
            link: "https://freek.dev/post?first=3&second=4".into(),
            summary: XML_TEXT.into(),
            author_name: XML_TEXT.into(),
            author_email: Some(XML_TEXT.into()),
            categories: vec![XML_TEXT.into(), "second ]]> &gt;".into()],
            enclosure: Some(Enclosure {
                url: "https://freek.dev/audio.mp3?first=5&second=6".into(),
                mime_type: XML_TEXT.into(),
                length: 789,
            }),
            ..item()
        }]);
    feed.image = Some("https://freek.dev/logo.png?width=100&height=200".into());
    feed
}

#[test]
fn atom_round_trips_cdata_terminators_and_entities_in_all_user_text_fields() {
    let output = feed_with_xml_text().render().unwrap();
    let document = Document::parse(&output).unwrap();
    let root = document.root_element();
    assert_eq!(text(root, "title"), XML_TEXT);
    assert_eq!(text(root, "subtitle"), XML_TEXT);
    assert_eq!(text(root, "id"), "https://freek.dev/feed?first=1&second=2");
    assert_eq!(
        text(root, "logo"),
        "https://freek.dev/logo.png?width=100&height=200"
    );
    assert_eq!(
        root.attribute(("http://www.w3.org/XML/1998/namespace", "lang")),
        Some(XML_TEXT)
    );
    let self_link = root
        .children()
        .find(|node| node.attribute("rel") == Some("self"))
        .unwrap();
    assert_eq!(
        self_link.attribute("href"),
        Some("https://freek.dev/feed?first=1&second=2")
    );
    let entry = root
        .children()
        .find(|node| node.has_tag_name("entry"))
        .unwrap();
    assert_eq!(text(entry, "title"), XML_TEXT);
    assert_eq!(text(entry, "summary"), XML_TEXT);
    assert_eq!(text(entry, "id"), "urn:post:]]>&literal=&gt;");
    let author = entry
        .children()
        .find(|node| node.has_tag_name("author"))
        .unwrap();
    assert_eq!(text(author, "name"), XML_TEXT);
    assert_eq!(text(author, "email"), XML_TEXT);
    let alternate = entry
        .children()
        .find(|node| node.attribute("rel") == Some("alternate"))
        .unwrap();
    assert_eq!(
        alternate.attribute("href"),
        Some("https://freek.dev/post?first=3&second=4")
    );
    let enclosure = entry
        .children()
        .find(|node| node.attribute("rel") == Some("enclosure"))
        .unwrap();
    assert_eq!(enclosure.attribute("type"), Some(XML_TEXT));
    assert_eq!(
        enclosure.attribute("href"),
        Some("https://freek.dev/audio.mp3?first=5&second=6")
    );
    let categories: Vec<_> = entry
        .children()
        .filter(|node| node.has_tag_name("category"))
        .map(|node| node.attribute("term").unwrap())
        .collect();
    assert_eq!(categories, [XML_TEXT, "second ]]> &gt;"]);
}

#[test]
fn rss_round_trips_cdata_terminators_and_entities_in_all_user_text_fields() {
    let output = feed_with_xml_text().format(Format::Rss).render().unwrap();
    let document = Document::parse(&output).unwrap();
    let channel = document.root_element().first_element_child().unwrap();
    assert_eq!(text(channel, "title"), XML_TEXT);
    assert_eq!(text(channel, "description"), XML_TEXT);
    assert_eq!(text(channel, "language"), XML_TEXT);
    let self_link = channel
        .children()
        .find(|node| node.attribute("rel") == Some("self"))
        .unwrap();
    assert_eq!(
        self_link.attribute("href"),
        Some("https://freek.dev/feed?first=1&second=2")
    );
    let link = channel
        .children()
        .find(|node| node.has_tag_name("link") && node.tag_name().namespace().is_none())
        .unwrap();
    assert_eq!(link.text(), Some("https://freek.dev/feed?first=1&second=2"));
    let image = channel
        .children()
        .find(|node| node.has_tag_name("image"))
        .unwrap();
    assert_eq!(
        text(image, "url"),
        "https://freek.dev/logo.png?width=100&height=200"
    );
    assert_eq!(text(image, "title"), XML_TEXT);
    assert_eq!(
        text(image, "link"),
        "https://freek.dev/feed?first=1&second=2"
    );
    let entry = channel
        .children()
        .find(|node| node.has_tag_name("item"))
        .unwrap();
    assert_eq!(text(entry, "title"), XML_TEXT);
    assert_eq!(text(entry, "description"), XML_TEXT);
    assert_eq!(text(entry, "guid"), "urn:post:]]>&literal=&gt;");
    assert_eq!(text(entry, "author"), format!("{XML_TEXT} <{XML_TEXT}>"));
    assert_eq!(
        text(entry, "link"),
        "https://freek.dev/post?first=3&second=4"
    );
    let categories: Vec<_> = entry
        .children()
        .filter(|node| node.has_tag_name("category"))
        .map(|node| node.text().unwrap())
        .collect();
    assert_eq!(categories, [XML_TEXT, "second ]]> &gt;"]);
    let enclosure = entry
        .children()
        .find(|node| node.has_tag_name("enclosure"))
        .unwrap();
    assert_eq!(enclosure.attribute("type"), Some(XML_TEXT));
    assert_eq!(
        enclosure.attribute("url"),
        Some("https://freek.dev/audio.mp3?first=5&second=6")
    );
}

#[test]
fn json_feed_escapes_all_values_and_retains_html_without_html_entity_encoding() {
    let mut feed = feed();
    feed.format = Format::Json;
    feed.items.push(item());
    let output: serde_json::Value = serde_json::from_str(&feed.render().unwrap()).unwrap();
    assert_eq!(output["version"], "https://jsonfeed.org/version/1.1");
    assert_eq!(output["title"], "Blog & \"news\"");
    assert_eq!(output["description"], "All <blogposts> & links");
    assert_eq!(output["authors"].as_array().unwrap().len(), 1);
    assert_eq!(output["items"].as_array().unwrap().len(), 2);
    assert_eq!(output["items"][0]["id"], "https://freek.dev/42");
    assert_eq!(output["items"][0]["content_html"], HTML);
    assert_eq!(output["items"][0]["tags"][1], "\"XML\" <tags>");
    assert_eq!(output["items"][0]["image"], "https://freek.dev/image.png");
    assert_eq!(output["items"][0]["attachments"][0]["size_in_bytes"], 789);
    assert_eq!(
        output["items"][0]["date_modified"],
        "2026-11-29T23:15:07+01:00"
    );
    assert!(output["items"][0].get("summary").is_none());
}

#[test]
fn empty_atom_requires_an_explicit_updated_timestamp_while_other_formats_do_not() {
    let mut feed = feed().items(Vec::<FeedItem>::new());
    assert!(matches!(feed.render(), Err(Error::MissingUpdated)));
    assert!(matches!(feed.to_response(), Err(Error::MissingUpdated)));
    feed.updated = Some("2025-04-03T02:01:09+02:00[+02:00]".parse().unwrap());
    let output = feed.render().unwrap();
    let document = Document::parse(&output).unwrap();
    let root = document.root_element();
    assert!(root.has_tag_name(("http://www.w3.org/2005/Atom", "feed")));
    for required in ["id", "title", "updated"] {
        assert_eq!(
            root.children()
                .filter(|node| node.has_tag_name(("http://www.w3.org/2005/Atom", required)))
                .count(),
            1
        );
    }
    assert_eq!(text(root, "id"), "https://freek.dev/feed");
    assert_eq!(text(root, "title"), "Blog & \"news\"");
    assert_eq!(text(root, "updated"), "2025-04-03T02:01:09+02:00");
    assert!(!root.children().any(|node| node.has_tag_name("entry")));

    feed.updated = None;
    feed.format = Format::Rss;
    let output = feed.render().unwrap();
    let document = Document::parse(&output).unwrap();
    assert!(
        !document
            .descendants()
            .any(|node| node.has_tag_name("pubDate"))
    );
    feed.format = Format::Json;
    let output: serde_json::Value = serde_json::from_str(&feed.render().unwrap()).unwrap();
    assert_eq!(output["items"], serde_json::json!([]));
}

#[test]
fn xml_rejects_forbidden_characters_instead_of_corrupting_content() {
    let mut feed = feed();
    feed.items[0].summary = "before\0after".into();
    assert!(matches!(feed.render(), Err(Error::InvalidXmlCharacter(0))));
    feed.items[0].summary = "allowed\t\n\r".into();
    feed.items[0].author_name = "bad\u{fffe}".into();
    assert!(matches!(
        feed.render(),
        Err(Error::InvalidXmlCharacter(0xfffe))
    ));
}

#[test]
fn absolute_ids_stay_opaque_and_relative_urls_use_the_explicit_application_base() {
    let mut feed = feed();
    feed.home_page_url = "https://example.com/blog/".parse().unwrap();
    feed.items[0].id = "tag:freek.dev,2026:42".into();
    feed.items[0].link = "42-post".into();
    let output = feed.render().unwrap();
    let document = Document::parse(&output).unwrap();
    assert!(
        document
            .descendants()
            .any(|node| node.has_tag_name("id") && node.text() == Some("tag:freek.dev,2026:42"))
    );
    assert!(
        document
            .descendants()
            .any(|node| node.attribute("href") == Some("https://example.com/blog/42-post"))
    );
    assert!(Feed::new("bad", "file:///feed").is_err());
    assert!(Feed::new("bad", "/feed").is_err());
}

#[test]
fn discovery_links_escape_attributes_and_use_format_specific_media_types() {
    let mut feed = feed();
    for (format, mime) in [
        (Format::Atom, "application/atom+xml"),
        (Format::Rss, "application/rss+xml"),
        (Format::Json, "application/feed+json"),
    ] {
        feed.format = format;
        assert_eq!(
            feed.discovery_link().unwrap(),
            format!(
                "<link rel=\"alternate\" type=\"{mime}\" href=\"https://freek.dev/feed\" title=\"Blog &amp; &quot;news&quot;\">"
            )
        );
    }
    feed.discovery_type = Some("application/custom+xml; title=\"alternate\"".into());
    assert!(
        feed.discovery_link()
            .unwrap()
            .contains("type=\"application/custom+xml; title=&quot;alternate&quot;\"")
    );
    feed.discovery_type = Some("invalid\0type".into());
    assert!(matches!(
        feed.discovery_link(),
        Err(Error::InvalidXmlCharacter(0))
    ));
}

#[test]
fn stylesheets_are_opt_in_xml_processing_instructions_not_json_fields() {
    let mut feed = feed();
    assert!(!feed.render().unwrap().contains("xml-stylesheet"));
    feed.stylesheet = Some("/feed.xsl?theme=light&title=\"News\"".into());
    for format in [Format::Atom, Format::Rss] {
        feed.format = format;
        let output = feed.render().unwrap();
        let xml = Document::parse(&output).unwrap();
        let stylesheet = xml.root().children().find_map(|node| node.pi()).unwrap();
        assert_eq!(stylesheet.target, "xml-stylesheet");
        assert_eq!(
            stylesheet.value,
            Some(
                "href=\"https://freek.dev/feed.xsl?theme=light&amp;title=%22News%22\" type=\"text/xsl\""
            )
        );
    }
    feed.format = Format::Json;
    let json: serde_json::Value = serde_json::from_str(&feed.render().unwrap()).unwrap();
    assert!(json.get("stylesheet").is_none());
    feed.format = Format::Atom;
    feed.stylesheet = Some("https://example.com/\0invalid.xsl".into());
    assert!(matches!(feed.render(), Err(Error::InvalidXmlCharacter(0))));
}
