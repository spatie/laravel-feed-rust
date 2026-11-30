---
title: Usage
weight: 4
---

## Create entries and choose a format

Supply a stable ID, title, timestamp, canonical link, full HTML and author name. Optional fields are public so applications can populate them from their own models.

```rust
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use spatie_feed::{Enclosure, Feed, FeedItem, Format};

let mut item = FeedItem::new(
    42, "A conversation", "2026-11-30T09:00:00+01:00[Europe/Brussels]".parse()?,
    "/42-a-conversation", "<p>Listen & enjoy.</p>", "Freek",
).author_email("freek@spatie.be");
item.categories = vec!["Rust".into(), "Podcasts".into()];
item.enclosure = Some(Enclosure {
    url: "/audio/42.mp3".into(),
    mime_type: "audio/mpeg".into(),
    length: 123456,
});

let mut feed = Feed::new("Conversations", "https://example.com/feed")?.items([item]);
feed.format = Format::Rss;
let rss = feed.render()?;
# assert!(rss.contains("<guid isPermaLink=\"false\">https://example.com/42</guid>"));
# assert!(rss.contains("length=\"123456\""));

feed.format = Format::Json;
let json = feed.render()?;
# let parsed: serde_json::Value = serde_json::from_str(&json)?;
# assert_eq!(parsed["items"][0]["content_html"], "<p>Listen & enjoy.</p>");
# assert_eq!(parsed["items"][0]["attachments"][0]["size_in_bytes"], 123456);
# Ok(())
# }
```

`Format::Atom` is the default. Atom and RSS use `application/xml;charset=UTF-8` responses; JSON uses `application/json;charset=UTF-8`. Discovery links use `application/atom+xml`, `application/rss+xml` and `application/feed+json` respectively.

Atom puts full HTML in `summary type="html"`, RSS in `description`, and JSON Feed in `content_html`. Pass raw rendered HTML, not XML-escaped strings. JSON Feed omits the optional plain-text `summary` rather than putting HTML there. Enclosures include URL, MIME type and byte length. Atom emits `rel="enclosure"`; RSS includes a stable non-permalink `guid`. JSON Feed supports optional entry images and distinct feed authors by name.

## URLs, order and timestamps

`Feed::new` requires an absolute HTTP(S) self URL. It supplies both Atom feed ID and self link. Numeric or relative entry IDs resolve against the origin, so ID `42` in `https://example.com/feed/php` becomes `https://example.com/42`. Absolute IDs such as `urn:post:42` remain unchanged. Links and image/enclosure paths use the same base.

For an application under a URL prefix, set `feed.home_page_url = "https://example.com/blog/".parse()?`. A trailing slash makes relative paths resolve under `/blog/`; paths beginning with `/` still resolve at the host root.

Entries retain the exact order, count and duplicates supplied by the caller. The feed update timestamp is the maximum entry timestamp by instant, without reordering entries. Timestamps use whole-second RFC 3339 with the supplied UTC offset, or RFC 2822 for RSS. Choose the publication date when that is the entry's feed timestamp. The package does not infer dates from content changes.

Entry timestamps use `laravel::time::ZonedDateTime`, the framework's native date type. String inputs need a zone annotation such as `[Europe/Brussels]`, `[UTC]` or `[+01:00]`. Only the offset is emitted in feeds; zone annotations are not part of RFC 3339 output.

An empty Atom feed requires an explicit `feed.updated = Some(updated)` using a caller-owned `ZonedDateTime`, such as the collection's last publication/removal timestamp. Without it, `render()` and `to_response()` return `Error::MissingUpdated`; registered HTTP routes return 500 rather than a successful invalid feed. No clock-based or fabricated blog timestamp is supplied. Nonempty Atom feeds always derive `updated` from their latest entry, even when `feed.updated` is set. Empty RSS and JSON feeds do not require this field.

## Escaping and errors

XML text and attribute values are escaped, including HTML and `]]>`. Parsing a summary restores the original HTML, including CR/LF, tabs and UTM query strings. XML 1.0 forbidden control characters cause `Error::InvalidXmlCharacter`; they are never silently deleted. JSON strings use JSON escaping, not HTML entities. Full HTML is not sanitized: applications must supply content safe for their audience.

`render()` and `to_response()` return typed errors. A malformed URL produces `Error::Url`, and a non-HTTP(S) feed/home URL produces `Error::InvalidScheme`. A date outside RSS's supported range produces `Error::Timestamp`. Relative URLs follow standard URL joining, not string concatenation.

## Discovery links

```rust
# fn main() -> Result<(), spatie_feed::Error> {
use spatie_feed::Feed;

let feed = Feed::new("Posts & links", "https://example.com/feed")?;
let link = feed.discovery_link()?;
# assert_eq!(link, "<link rel=\"alternate\" type=\"application/atom+xml\" href=\"https://example.com/feed\" title=\"Posts &amp; links\">");
# Ok(())
# }
```

Insert the returned link into the page's head as already-escaped markup, using the native view's `with_html` method. Use `discovery_links([&atom, &rss, &json])` for several feeds. Links are produced in the supplied order without loading entries.

`feed.discovery_type` overrides a link's media type. `feed.content_type` overrides the response's complete Content-Type header, including its charset. Both default to `None`, which selects the format's media type. Discovery attributes are escaped, including a custom type's quotes. The native response rejects invalid header values instead of sending them.

Set `feed.stylesheet = Some("/feed.xsl".into())` to emit an XML stylesheet processing instruction in Atom or RSS. The URL resolves against `home_page_url`. JSON output ignores this option. The application must serve the stylesheet; no vendor asset is inserted or published automatically.
