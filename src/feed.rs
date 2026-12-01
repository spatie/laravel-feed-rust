use std::borrow::Cow;

use laravel::http::Response;
use laravel::time::ZonedDateTime;
use url::Url;

use crate::{Error, FeedItem, Feedable, Format, render, views};

/// Feed metadata and entries. Entries are never sorted, truncated, or deduplicated.
#[derive(Clone, Debug)]
#[must_use]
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
    /// Optional native view name. Its template engine is selected by the application.
    pub view: Option<String>,
    /// Response content type override, including any desired charset.
    pub content_type: Option<String>,
    /// Discovery link media type override.
    pub discovery_type: Option<String>,
    /// Optional XML stylesheet URL. The application serves the stylesheet itself.
    pub stylesheet: Option<String>,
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
            view: None,
            content_type: None,
            discovery_type: None,
            stylesheet: None,
        })
    }

    /// Set the feed description as plain text.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// Set the language tag, such as `en-US`.
    pub fn language(mut self, language: impl Into<String>) -> Self {
        self.language = language.into();
        self
    }

    /// Select the output format. Defaults to [`Format::Atom`].
    pub fn format(mut self, format: Format) -> Self {
        self.format = format;
        self
    }

    /// Replace entries or application models, retaining their order and duplicates.
    pub fn items<T: Feedable>(mut self, items: impl IntoIterator<Item = T>) -> Self {
        self.items = items.into_iter().map(Feedable::into_feed_item).collect();
        self
    }

    /// Render the selected format. Empty feeds have no invented update timestamp.
    ///
    /// # Errors
    /// Returns an error for invalid URLs or characters that XML 1.0 cannot represent.
    /// Empty Atom feeds return [`Error::MissingUpdated`] unless `updated` is supplied.
    /// Custom views propagate native view errors.
    ///
    /// # Panics
    /// Custom views require an active framework application scope.
    pub fn render(&self) -> Result<String, Error> {
        check_web_url(&self.url)?;
        check_web_url(&self.home_page_url)?;
        match &self.view {
            Some(name) => views::render(self, name),
            None => render::render(self),
        }
    }

    /// Build a real framework response with the selected format's content type.
    ///
    /// # Errors
    /// Returns the same errors as [`Self::render`].
    pub fn to_response(&self) -> Result<Response, Error> {
        Ok(Response::new(self.render()?).with_header(
            "content-type",
            self.content_type
                .as_deref()
                .unwrap_or(self.format.content_type()),
        ))
    }

    /// Render an HTML discovery link with escaped title and URL attributes.
    ///
    /// # Errors
    /// Returns an error for characters XML/HTML attributes cannot represent.
    pub fn discovery_link(&self) -> Result<String, Error> {
        Ok(format!(
            "<link rel=\"alternate\" type=\"{}\" href=\"{}\" title=\"{}\">",
            render::escape(
                self.discovery_type
                    .as_deref()
                    .unwrap_or(self.format.discovery_type())
            )?,
            render::escape(self.url.as_str())?,
            render::escape(&self.title)?,
        ))
    }

    pub(crate) fn latest_item_updated(&self) -> Option<&ZonedDateTime> {
        self.items
            .iter()
            .max_by_key(|item| item.updated.timestamp())
            .map(|item| &item.updated)
    }

    pub(crate) fn resolve<'a>(&self, value: &'a str) -> Result<Cow<'a, str>, Error> {
        if Url::parse(value).is_ok() {
            return Ok(Cow::Borrowed(value));
        }
        Ok(Cow::Owned(self.home_page_url.join(value)?.into()))
    }
}

/// Render discovery links for several feeds in their supplied order, without loading entries.
/// Insert the result with native [`laravel::view::View::with_html`].
///
/// # Errors
/// Returns an error for unrepresentable XML/HTML attribute characters.
pub fn discovery_links<'a>(feeds: impl IntoIterator<Item = &'a Feed>) -> Result<String, Error> {
    feeds
        .into_iter()
        .map(Feed::discovery_link)
        .collect::<Result<Vec<_>, _>>()
        .map(|links| links.join("\n"))
}

fn check_web_url(url: &Url) -> Result<(), Error> {
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return Err(Error::InvalidScheme);
    }
    Ok(())
}
