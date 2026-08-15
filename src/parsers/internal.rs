//! Helpers shared by the RSS 1.0, RSS 2.0 and Atom parsers.

use crate::parsers::{
    Feed,
    errors::{ParseError, ParseResult},
};
use quick_xml::DeError;
use quick_xml::de::from_str;
use regex::Regex;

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
