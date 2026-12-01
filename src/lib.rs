#![doc = include_str!("../README.md")]

mod error;
mod feed;
mod format;
mod item;
mod render;
mod routing;
mod views;

pub use error::Error;
pub use feed::{Feed, discovery_links};
pub use format::Format;
pub use item::{Enclosure, FeedItem, Feedable};
pub use routing::register_feed;

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
