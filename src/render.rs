use std::{borrow::Cow, fmt::Write};

use laravel::time::{ZonedDateTime, fmt::rfc2822};
use serde_json::{Value, json};

use crate::{Error, Feed, Format};

pub(crate) fn escape(value: &str) -> Result<String, Error> {
    let mut output = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            '\'' => output.push_str("&apos;"),
            '\r' => output.push_str("&#13;"),
            '\n' => output.push_str("&#10;"),
            '\t' => output.push_str("&#9;"),
            '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}' => {
                output.push(character);
            }
            other => return Err(Error::InvalidXmlCharacter(u32::from(other))),
        }
    }
    Ok(output)
}

fn element(output: &mut String, name: &str, value: &str) -> Result<(), Error> {
    let _ = writeln!(output, "<{name}>{}</{name}>", escape(value)?);
    Ok(())
}

pub(crate) fn timestamp(updated: &ZonedDateTime) -> String {
    updated.strftime("%Y-%m-%dT%H:%M:%S%:z").to_string()
}

fn declaration(feed: &Feed) -> Result<String, Error> {
    let mut output = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    if let Some(stylesheet) = &feed.stylesheet {
        let _ = writeln!(
            output,
            "<?xml-stylesheet href=\"{}\" type=\"text/xsl\"?>",
            escape(&feed.resolve(stylesheet)?)?,
        );
    }
    Ok(output)
}

pub(crate) fn render(feed: &Feed) -> Result<String, Error> {
    match feed.format {
        Format::Atom => atom(feed),
        Format::Rss => rss(feed),
        Format::Json => json_feed(feed),
    }
}

fn atom(feed: &Feed) -> Result<String, Error> {
    let updated = feed
        .latest_item_updated()
        .or(feed.updated.as_ref())
        .ok_or(Error::MissingUpdated)?;
    let mut output = declaration(feed)?;
    let _ = writeln!(
        output,
        "<feed xmlns=\"http://www.w3.org/2005/Atom\" xml:lang=\"{}\">",
        escape(&feed.language)?
    );
    element(&mut output, "id", feed.url.as_str())?;
    let _ = writeln!(
        output,
        "<link href=\"{}\" rel=\"self\"/>",
        escape(feed.url.as_str())?
    );
    element(&mut output, "title", &feed.title)?;
    element(&mut output, "subtitle", &feed.description)?;
    if let Some(image) = &feed.image {
        element(&mut output, "logo", &feed.resolve(image)?)?;
    }
    element(&mut output, "updated", &timestamp(updated))?;
    for item in &feed.items {
        output.push_str("<entry>\n");
        element(&mut output, "title", &item.title)?;
        let _ = writeln!(
            output,
            "<link rel=\"alternate\" href=\"{}\"/>",
            escape(&feed.resolve(&item.link)?)?
        );
        element(&mut output, "id", &feed.resolve(&item.id)?)?;
        output.push_str("<author>\n");
        element(&mut output, "name", &item.author_name)?;
        if let Some(email) = &item.author_email {
            element(&mut output, "email", email)?;
        }
        output.push_str("</author>\n<summary type=\"html\">");
        output.push_str(&escape(&item.summary)?);
        output.push_str("</summary>\n");
        if let Some(enclosure) = &item.enclosure {
            let _ = writeln!(
                output,
                "<link rel=\"enclosure\" href=\"{}\" length=\"{}\" type=\"{}\"/>",
                escape(&feed.resolve(&enclosure.url)?)?,
                enclosure.length,
                escape(&enclosure.mime_type)?
            );
        }
        for category in &item.categories {
            let _ = writeln!(output, "<category term=\"{}\"/>", escape(category)?);
        }
        element(&mut output, "updated", &timestamp(&item.updated))?;
        output.push_str("</entry>\n");
    }
    output.push_str("</feed>\n");
    Ok(output)
}

fn rss(feed: &Feed) -> Result<String, Error> {
    let mut output = declaration(feed)?;
    output.push_str("<rss version=\"2.0\" xmlns:atom=\"http://www.w3.org/2005/Atom\"><channel>\n");
    let _ = writeln!(
        output,
        "<atom:link href=\"{}\" rel=\"self\" type=\"application/rss+xml\"/>",
        escape(feed.url.as_str())?
    );
    element(&mut output, "title", &feed.title)?;
    element(&mut output, "link", feed.url.as_str())?;
    element(&mut output, "description", &feed.description)?;
    element(&mut output, "language", &feed.language)?;
    if let Some(image) = &feed.image {
        output.push_str("<image>\n");
        element(&mut output, "url", &feed.resolve(image)?)?;
        element(&mut output, "title", &feed.title)?;
        element(&mut output, "link", feed.url.as_str())?;
        output.push_str("</image>\n");
    }
    if let Some(updated) = feed.latest_item_updated() {
        element(&mut output, "pubDate", &rfc2822::to_string(updated)?)?;
    }
    for item in &feed.items {
        output.push_str("<item>\n");
        element(&mut output, "title", &item.title)?;
        element(&mut output, "link", &feed.resolve(&item.link)?)?;
        let _ = writeln!(
            output,
            "<guid isPermaLink=\"false\">{}</guid>",
            escape(&feed.resolve(&item.id)?)?
        );
        element(&mut output, "description", &item.summary)?;
        let author = match &item.author_email {
            Some(email) => Cow::Owned(format!("{} <{email}>", item.author_name)),
            None => Cow::Borrowed(item.author_name.as_str()),
        };
        element(&mut output, "author", &author)?;
        element(&mut output, "pubDate", &rfc2822::to_string(&item.updated)?)?;
        for category in &item.categories {
            element(&mut output, "category", category)?;
        }
        if let Some(enclosure) = &item.enclosure {
            let _ = writeln!(
                output,
                "<enclosure url=\"{}\" length=\"{}\" type=\"{}\"/>",
                escape(&feed.resolve(&enclosure.url)?)?,
                enclosure.length,
                escape(&enclosure.mime_type)?
            );
        }
        output.push_str("</item>\n");
    }
    output.push_str("</channel></rss>\n");
    Ok(output)
}

fn json_feed(feed: &Feed) -> Result<String, Error> {
    let mut authors = Vec::new();
    let mut items = Vec::with_capacity(feed.items.len());
    for item in &feed.items {
        let author = json!({"name": item.author_name});
        let mut entry = json!({
            "id": feed.resolve(&item.id)?, "title": item.title,
            "url": feed.resolve(&item.link)?, "content_html": item.summary,
            "date_published": timestamp(&item.updated), "date_modified": timestamp(&item.updated),
            "authors": [author], "tags": item.categories,
        });
        if !authors.contains(&author) {
            authors.push(author);
        }
        if let Some(image) = &item.image {
            entry["image"] = Value::String(feed.resolve(image)?.into_owned());
        }
        if let Some(enclosure) = &item.enclosure {
            entry["attachments"] = json!([{
                "url": feed.resolve(&enclosure.url)?, "mime_type": enclosure.mime_type,
                "size_in_bytes": enclosure.length,
            }]);
        }
        items.push(entry);
    }
    let mut document = json!({
        "version": "https://jsonfeed.org/version/1.1", "title": feed.title,
        "home_page_url": feed.home_page_url.as_str(), "feed_url": feed.url.as_str(),
        "authors": authors, "items": items,
    });
    if !feed.description.is_empty() {
        document["description"] = Value::String(feed.description.clone());
    }
    if !feed.language.is_empty() {
        document["language"] = Value::String(feed.language.clone());
    }
    if let Some(image) = &feed.image {
        document["icon"] = Value::String(feed.resolve(image)?.into_owned());
    }
    Ok(document.to_string())
}
