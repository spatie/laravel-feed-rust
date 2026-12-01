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
    /// The application's custom view could not be rendered.
    #[error("could not render feed view: {0}")]
    View(laravel::Error),
}
