#![doc = include_str!("../README.md")]

mod render;

use std::future::Future;

use laravel::http::Response;
use laravel::routing::{Route, Router};
use laravel::time::ZonedDateTime;
use url::Url;

/// A rendering or feed URL error. Invalid XML characters are rejected, never silently removed.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A URL could not be parsed or resolved.
    #[error("invalid feed URL: {0}")]
    Url(#[from] url::ParseError),
    /// Feed and home page URLs must use HTTP or HTTPS.
    #[error("feed and home page URLs must use HTTP or HTTPS")]
    InvalidScheme,
    /// XML 1.0 cannot represent this character.
    #[error("XML 1.0 cannot represent character U+{0:04X}")]
    InvalidXmlCharacter(u32),
    /// A timestamp cannot be represented in the selected format.
    #[error("invalid feed timestamp: {0}")]
    Timestamp(#[from] laravel::time::Error),
    /// An empty Atom feed needs an explicit feed-level update timestamp.
    #[error("an empty Atom feed requires a caller-supplied feed.updated timestamp")]
    MissingUpdated,
}

/// Supported syndication formats.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Format {
    /// Atom 1.0, the default.
    #[default]
    Atom,
    /// RSS 2.0.
    Rss,
    /// JSON Feed 1.1.
    Json,
}

impl Format {
    /// HTTP response content type, including the UTF-8 charset.
    pub const fn content_type(self) -> &'static str {
        match self {
            Self::Atom | Self::Rss => "application/xml;charset=UTF-8",
            Self::Json => "application/json;charset=UTF-8",
        }
    }

    /// Media type for an HTML discovery link.
    pub const fn discovery_type(self) -> &'static str {
        match self {
            Self::Atom => "application/atom+xml",
            Self::Rss => "application/rss+xml",
            Self::Json => "application/feed+json",
        }
    }
}

/// A downloadable audio, video, or other attachment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enclosure {
    /// Absolute URL or a path relative to the home page URL.
    pub url: String,
    /// Media type, such as `audio/mpeg`.
    pub mime_type: String,
    /// Attachment size in bytes.
    pub length: u64,
}

/// A feed entry. Its summary contains full HTML, not pre-escaped XML.
#[derive(Clone, Debug)]
pub struct FeedItem {
    /// Stable identifier. Relative IDs resolve against the home page URL.
    pub id: String,
    /// Entry title as text.
    pub title: String,
    /// Entry timestamp, retaining its UTC offset and whole-second precision in output.
    pub updated: ZonedDateTime,
    /// Canonical entry URL, absolute or relative to the home page URL.
    pub link: String,
    /// Full rendered HTML. The renderer neither sanitizes nor rewrites links.
    pub summary: String,
    /// Author's display name.
    pub author_name: String,
    /// Optional author email.
    pub author_email: Option<String>,
    /// Category terms in their supplied order.
    pub categories: Vec<String>,
    /// Optional downloadable attachment.
    pub enclosure: Option<Enclosure>,
    /// Optional entry image for JSON Feed.
    pub image: Option<String>,
}

impl FeedItem {
    /// Create an entry with all required fields. Numeric IDs can be passed directly.
    pub fn new(
        id: impl ToString,
        title: impl Into<String>,
        updated: ZonedDateTime,
        link: impl Into<String>,
        summary: impl Into<String>,
        author_name: impl Into<String>,
    ) -> Self {
        Self {
            id: id.to_string(),
            title: title.into(),
            updated,
            link: link.into(),
            summary: summary.into(),
            author_name: author_name.into(),
            author_email: None,
            categories: Vec::new(),
            enclosure: None,
            image: None,
        }
    }

    /// Set the author's email address.
    #[must_use]
    pub fn author_email(mut self, email: impl Into<String>) -> Self {
        self.author_email = Some(email.into());
        self
    }
}

/// Feed metadata and entries. Entries are never sorted, truncated, or deduplicated.
#[derive(Clone, Debug)]
pub struct Feed {
    /// Feed title as text.
    pub title: String,
    /// Absolute self URL and stable feed ID.
    pub url: Url,
    /// Base URL for relative entry IDs and links.
    pub home_page_url: Url,
    /// Feed description as text.
    pub description: String,
    /// Language tag, such as `en-US`.
    pub language: String,
    /// Optional feed image URL.
    pub image: Option<String>,
    /// Output format, defaulting to Atom.
    pub format: Format,
    /// Entries in output order.
    pub items: Vec<FeedItem>,
    /// Update timestamp for an empty Atom feed. Nonempty feeds use their latest entry instead.
    pub updated: Option<ZonedDateTime>,
}

impl Feed {
    /// Create an Atom feed. Relative entry URLs resolve against the self URL's origin.
    /// Set `home_page_url` explicitly when an application lives under a URL prefix.
    ///
    /// # Errors
    /// Returns an error for an invalid or non-HTTP(S) self URL.
    pub fn new(title: impl Into<String>, url: &str) -> Result<Self, Error> {
        let url = Url::parse(url)?;
        check_web_url(&url)?;
        let home_page_url = Url::parse(&format!("{}/", url.origin().ascii_serialization()))?;
        Ok(Self {
            title: title.into(),
            url,
            home_page_url,
            description: String::new(),
            language: String::new(),
            image: None,
            format: Format::Atom,
            items: Vec::new(),
            updated: None,
        })
    }

    /// Replace entries, retaining the iterator's order.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = FeedItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// Render the selected format. Empty feeds have no invented update timestamp.
    ///
    /// # Errors
    /// Returns an error for invalid URLs or characters that XML 1.0 cannot represent.
    /// Empty Atom feeds return [`Error::MissingUpdated`] unless `updated` is supplied.
    pub fn render(&self) -> Result<String, Error> {
        check_web_url(&self.url)?;
        check_web_url(&self.home_page_url)?;
        render::render(self)
    }

    /// Build a real framework response with the selected format's content type.
    ///
    /// # Errors
    /// Returns the same errors as [`Self::render`].
    pub fn to_response(&self) -> Result<Response, Error> {
        Ok(Response::new(self.render()?).with_header("content-type", self.format.content_type()))
    }

    /// Render an HTML discovery link with escaped title and URL attributes.
    ///
    /// # Errors
    /// Returns an error for characters XML/HTML attributes cannot represent.
    pub fn discovery_link(&self) -> Result<String, Error> {
        Ok(format!(
            "<link rel=\"alternate\" type=\"{}\" href=\"{}\" title=\"{}\">",
            self.format.discovery_type(),
            render::escape(self.url.as_str())?,
            render::escape(&self.title)?,
        ))
    }

    fn resolve(&self, value: &str) -> Result<String, Error> {
        if Url::parse(value).is_ok() {
            return Ok(value.to_owned());
        }
        Ok(self.home_page_url.join(value)?.into())
    }
}

/// Register GET and HEAD on the real framework router. The async loader runs per request;
/// query filtering, ordering, limits, and HTML preparation belong to the application.
/// Loader errors propagate unchanged; rendering errors become HTTP 500 errors.
pub fn register_feed<'a, F, Fut>(
    router: &'a mut Router,
    path: &str,
    feed: Feed,
    loader: F,
) -> &'a mut Route
where
    F: Fn() -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = laravel::Result<Vec<FeedItem>>> + Send + 'static,
{
    router.get(path, move || {
        let feed = feed.clone();
        let items = loader();
        async move {
            feed.items(items.await?)
                .to_response()
                .map_err(|error| laravel::Error::new(500, error))
        }
    })
}

fn check_web_url(url: &Url) -> Result<(), Error> {
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return Err(Error::InvalidScheme);
    }
    Ok(())
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
