use laravel::time::ZonedDateTime;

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
#[must_use]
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
    #[expect(
        clippy::needless_pass_by_value,
        reason = "accept numeric IDs and string slices without requiring a borrow"
    )]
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
    pub fn author_email(mut self, email: impl Into<String>) -> Self {
        self.author_email = Some(email.into());
        self
    }

    /// Replace category terms, retaining their order and duplicates.
    pub fn categories(mut self, categories: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.categories = categories.into_iter().map(Into::into).collect();
        self
    }

    /// Set a downloadable attachment, including its media type and byte length.
    pub fn enclosure(mut self, enclosure: Enclosure) -> Self {
        self.enclosure = Some(enclosure);
        self
    }

    /// Set the entry image URL for JSON Feed.
    pub fn image(mut self, image: impl Into<String>) -> Self {
        self.image = Some(image.into());
        self
    }
}

/// Converts an application-owned model into a feed entry without constraining its storage.
/// Implement this on a model or on a reference to one when it must remain available.
pub trait Feedable {
    /// Convert this value into a fully populated entry.
    fn into_feed_item(self) -> FeedItem;
}

impl Feedable for FeedItem {
    fn into_feed_item(self) -> FeedItem {
        self
    }
}
