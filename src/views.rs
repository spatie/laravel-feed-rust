use laravel::time::fmt::rfc2822;
use laravel::view::{data, view};
use serde_json::{Value, json};

use crate::{Error, Feed, Format, render::timestamp};

pub(crate) fn render(feed: &Feed, name: &str) -> Result<String, Error> {
    let date = |updated: &laravel::time::ZonedDateTime| -> Result<String, Error> {
        match feed.format {
            Format::Rss => Ok(rfc2822::to_string(updated)?),
            _ => Ok(timestamp(updated)),
        }
    };
    let updated = feed
        .items
        .iter()
        .max_by_key(|item| item.updated.timestamp())
        .map(|item| &item.updated)
        .or(feed.updated.as_ref());
    if feed.format == Format::Atom && updated.is_none() {
        return Err(Error::MissingUpdated);
    }
    let meta = json!({
        "id": feed.url.as_str(), "link": feed.url.as_str(),
        "home_page_url": feed.home_page_url.as_str(), "title": feed.title,
        "description": feed.description, "language": feed.language,
        "image": feed.image.as_ref().map(|image| feed.resolve(image)).transpose()?,
        "updated": updated.map(date).transpose()?,
    });
    let items = feed
        .items
        .iter()
        .map(|item| -> Result<Value, Error> {
            Ok(json!({
                "id": feed.resolve(&item.id)?, "link": feed.resolve(&item.link)?,
                "title": item.title, "summary": item.summary, "updated": date(&item.updated)?,
                "author_name": item.author_name, "author_email": item.author_email,
                "categories": item.categories,
                "image": item.image.as_ref().map(|image| feed.resolve(image)).transpose()?,
                "enclosure": item.enclosure.as_ref().map(|enclosure| -> Result<Value, Error> {
                    Ok(json!({"url": feed.resolve(&enclosure.url)?,
                        "mime_type": enclosure.mime_type, "length": enclosure.length}))
                }).transpose()?,
            }))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(view(
        name,
        data! { meta, items, stylesheet => feed.stylesheet.clone() },
    )
    .render()
    .map_err(Error::View)?
    .as_str()
    .to_owned())
}
