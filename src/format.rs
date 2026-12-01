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
    #[must_use]
    pub const fn content_type(self) -> &'static str {
        match self {
            Self::Atom | Self::Rss => "application/xml;charset=UTF-8",
            Self::Json => "application/json;charset=UTF-8",
        }
    }

    /// Media type for an HTML discovery link.
    #[must_use]
    pub const fn discovery_type(self) -> &'static str {
        match self {
            Self::Atom => "application/atom+xml",
            Self::Rss => "application/rss+xml",
            Self::Json => "application/feed+json",
        }
    }
}
