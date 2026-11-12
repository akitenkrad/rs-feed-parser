use crate::parsers::{
    Feed,
    errors::{ParseError, ParseResult},
    internal::{TextRun, compile_tag_patterns, deserialize_feed, escape_inline_html},
};
use core::str;
use quick_xml::Reader;
use quick_xml::Writer;
use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
use regex::Regex;
use std::io::Cursor;
use std::sync::LazyLock;

#[cfg(test)]
mod tests;

/// Elements whose content may contain unescaped HTML.
static HTML_BEARING_TAGS: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    compile_tag_patterns(&["title", "description", "summary", "content", "other"])
});

/// Parses an RSS 2.0 document into one [`Feed`] per `<item>`.
///
/// # Errors
///
/// Returns [`ParseError::XmlParseError`] if the document is not well-formed XML,
/// [`ParseError::MissingField`] if an item lacks a required field, and
/// [`ParseError::InvalidFeedFormat`] if an item is never closed.
pub fn parse(text: &str) -> ParseResult<Vec<Feed>> {
    let text = escape_inline_html(text, &HTML_BEARING_TAGS);

    let mut reader = Reader::from_str(&text);

    let mut feeds = Vec::new();
    let mut writer = Writer::new(Cursor::new(Vec::new()));
    // Character data is buffered rather than written straight through; see
    // `TextRun` for why the reader's own `trim_text` cannot be used here.
    let mut run = TextRun::default();
    let mut creators = Vec::new();
    let mut parsing = false;
    loop {
        match reader.read_event()? {
            Event::Start(e) => {
                run.flush(&mut writer)?;
                if parsing {
                    if e.name().as_ref() == b"dc:creator" {
                        continue;
                    } else if e.name().as_ref() == b"dc:date" {
                        writer.write_event(Event::Start(BytesStart::new("date")))?;
                    } else if e.name().as_ref() == b"pubDate" {
                        writer.write_event(Event::Start(BytesStart::new("publish_date")))?;
                    } else {
                        writer.write_event(Event::Start(e.clone()))?;
                    }
                }
                if e.name().as_ref() == b"item" {
                    creators.clear();
                    writer.write_event(Event::Start(BytesStart::new("item")))?;
                    parsing = true;
                }
            }
            Event::End(e) => {
                if parsing && e.name().as_ref() == b"dc:creator" {
                    collect_creator(&mut run, &mut creators)?;
                } else if parsing && e.name().as_ref() == b"item" {
                    run.flush(&mut writer)?;
                    write_creator(&mut writer, &creators)?;
                    writer.write_event(Event::End(BytesEnd::new("item")))?;
                    let feed_text = writer.into_inner().into_inner();
                    feeds.push(deserialize_feed(str::from_utf8(&feed_text)?)?);

                    writer = Writer::new(Cursor::new(Vec::new()));
                    parsing = false;
                } else if parsing {
                    run.flush(&mut writer)?;
                    if e.name().as_ref() == b"dc:date" {
                        writer.write_event(Event::End(BytesEnd::new("date")))?;
                    } else if e.name().as_ref() == b"pubDate" {
                        writer.write_event(Event::End(BytesEnd::new("publish_date")))?;
                    } else {
                        writer.write_event(Event::End(e))?;
                    }
                }
            }
            Event::Text(e) => {
                if parsing {
                    run.push(Event::Text(e));
                }
            }
            Event::CData(e) => {
                if parsing {
                    run.push(Event::CData(e));
                }
            }
            // quick-xml reports entity references as their own event. Dropping
            // them would silently delete every escaped character in the entry.
            Event::GeneralRef(e) => {
                if parsing {
                    run.push(Event::GeneralRef(e));
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }

    if parsing {
        return Err(ParseError::InvalidFeedFormat(
            "reached end of document inside an unclosed <item> element".to_string(),
        ));
    }

    Ok(feeds)
}

fn collect_creator(run: &mut TextRun<'_>, creators: &mut Vec<String>) -> ParseResult<()> {
    let mut writer = Writer::new(Cursor::new(Vec::new()));
    writer.write_event(Event::Start(BytesStart::new("creator")))?;
    run.flush(&mut writer)?;
    writer.write_event(Event::End(BytesEnd::new("creator")))?;

    let creator_xml = writer.into_inner().into_inner();
    let creator = quick_xml::de::from_str::<String>(str::from_utf8(&creator_xml)?)?;
    if !creator.trim().is_empty() {
        creators.push(creator);
    }
    Ok(())
}

fn write_creator(writer: &mut Writer<Cursor<Vec<u8>>>, creators: &[String]) -> ParseResult<()> {
    if creators.is_empty() {
        return Ok(());
    }

    let creator = creators.join(", ");
    writer.write_event(Event::Start(BytesStart::new("creator")))?;
    writer.write_event(Event::Text(BytesText::new(&creator)))?;
    writer.write_event(Event::End(BytesEnd::new("creator")))?;
    Ok(())
}
