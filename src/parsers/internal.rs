//! Helpers shared by the RSS 1.0, RSS 2.0 and Atom parsers.

use crate::parsers::{
    Feed,
    errors::{ParseError, ParseResult},
};
use core::str;
use quick_xml::DeError;
use quick_xml::Writer;
use quick_xml::de::from_str;
use quick_xml::events::{BytesText, Event};
use regex::Regex;
use std::io::Cursor;

/// The run of text-like events between two element boundaries.
///
/// quick-xml splits character data at entity references, so a single text node
/// arrives as several events. Trimming each of them individually — which is what
/// the reader's `trim_text` option does — would eat any space sitting next to an
/// escaped character, turning `1.85 &lt;b&gt;` into `1.85<b>`. Buffering the run
/// and trimming only its outer edges reproduces the intent of `trim_text`:
/// indentation around an element disappears, interior spacing survives.
#[derive(Default)]
pub(crate) struct TextRun<'a> {
    events: Vec<Event<'a>>,
}

impl<'a> TextRun<'a> {
    pub(crate) fn push(&mut self, event: Event<'a>) {
        self.events.push(event);
    }

    /// Writes the buffered run and clears it.
    ///
    /// Only `Text` events at the very start and end of the run are trimmed;
    /// `CData` is written verbatim, since its content is literal by definition.
    pub(crate) fn flush(&mut self, writer: &mut Writer<Cursor<Vec<u8>>>) -> ParseResult<()> {
        let last = self.events.len().saturating_sub(1);
        for (i, event) in self.events.drain(..).enumerate() {
            match event {
                Event::Text(t) if i == 0 || i == last => {
                    // The reader hands back the escaped form, so re-wrap it as
                    // escaped rather than letting `BytesText::new` escape twice.
                    let raw = str::from_utf8(&t)?;
                    let trimmed = match (i == 0, i == last) {
                        (true, true) => raw.trim(),
                        (true, false) => raw.trim_start(),
                        _ => raw.trim_end(),
                    };
                    if !trimmed.is_empty() {
                        writer.write_event(Event::Text(BytesText::from_escaped(trimmed)))?;
                    }
                }
                other => writer.write_event(other)?,
            }
        }
        Ok(())
    }
}

/// Compiles one `<tag>…</tag>` capture pattern per tag name.
///
/// Call this once per parser from a `LazyLock` so the patterns are not
/// recompiled on every `parse` call.
pub(crate) fn compile_tag_patterns(tags: &[&'static str]) -> Vec<(&'static str, Regex)> {
    tags.iter()
        .map(|tag| {
            let re = Regex::new(&format!(r"<{tag}>(?<content>.*?)</{tag}>"))
                .expect("tag names are hard-coded identifiers, so the pattern always compiles");
            (*tag, re)
        })
        .collect()
}

/// Escapes the raw HTML that feeds routinely embed unescaped in text-bearing
/// elements, so the XML reader sees text instead of nested markup.
pub(crate) fn escape_inline_html(text: &str, patterns: &[(&'static str, Regex)]) -> String {
    let mut text = text.to_string();
    for (tag, re) in patterns {
        text = re
            .replace_all(&text, |caps: &regex::Captures| {
                let content = html_escape::encode_text(&caps["content"]);
                format!("<{tag}>{content}</{tag}>")
            })
            .to_string();
    }
    text
}

/// Deserializes one normalized entry into a [`Feed`].
///
/// Serde reports an absent required field as an opaque custom error; this maps
/// that case onto [`ParseError::MissingField`] so callers can act on it.
pub(crate) fn deserialize_feed(xml: &str) -> ParseResult<Feed> {
    from_str::<Feed>(xml).map_err(|e| {
        if let DeError::Custom(msg) = &e {
            if let Some(field) = msg.strip_prefix("missing field ") {
                return ParseError::MissingField(field.trim_matches('`').to_string());
            }
        }
        ParseError::DeserializeError(e)
    })
}
