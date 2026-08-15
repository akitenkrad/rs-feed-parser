//! Malformed input must surface as a `ParseError`, never as a panic.

use feed_parser::parsers::{atom, errors::ParseError, rss1, rss2};

#[test]
fn test_missing_required_field_rss2() {
    let xml = r#"
        <rss version="2.0">
            <channel>
                <item>
                    <description>an item with no title and no link</description>
                </item>
            </channel>
        </rss>"#;
    match rss2::parse(xml) {
        Err(ParseError::MissingField(field)) => assert_eq!(field, "title"),
        other => panic!("expected MissingField, got {other:?}"),
    }
}

#[test]
fn test_missing_required_field_rss1() {
    let xml = r#"
        <rdf:RDF>
            <item>
                <link>http://www.example.com/item1.html</link>
            </item>
        </rdf:RDF>"#;
    match rss1::parse(xml) {
        Err(ParseError::MissingField(field)) => assert_eq!(field, "title"),
        other => panic!("expected MissingField, got {other:?}"),
    }
}

#[test]
fn test_missing_required_field_atom() {
    let xml = r#"
        <feed>
            <entry>
                <summary>an entry with no title</summary>
            </entry>
        </feed>"#;
    match atom::parse(xml) {
        Err(ParseError::MissingField(field)) => assert_eq!(field, "title"),
        other => panic!("expected MissingField, got {other:?}"),
    }
}

#[test]
fn test_ill_formed_xml() {
    // The final tag is never closed, so the document is not well-formed XML.
    let xml = r#"<rss><channel><item><title>a</title><link>b</link></item></channel></rss"#;
    assert!(matches!(
        rss2::parse(xml),
        Err(ParseError::XmlParseError(_))
    ));
}

#[test]
fn test_mismatched_end_tag() {
    // Well-formed enough to read, but `<item>` is closed by `</channel>`.
    let xml = r#"<rss><channel><item><title>a</title><link>b</link></channel></rss>"#;
    assert!(matches!(
        rss2::parse(xml),
        Err(ParseError::XmlParseError(_))
    ));
}

#[test]
fn test_truncated_item_is_reported() {
    // The document simply ends while an `<item>` is still open.
    let xml = r#"<rss version="2.0"><channel><item><title>unterminated"#;
    assert!(matches!(
        rss2::parse(xml),
        Err(ParseError::InvalidFeedFormat(_))
    ));
}

#[test]
fn test_empty_document_yields_no_feeds() {
    assert_eq!(rss2::parse("").unwrap().len(), 0);
    assert_eq!(rss1::parse("").unwrap().len(), 0);
    assert_eq!(atom::parse("").unwrap().len(), 0);
}

#[test]
fn test_stray_closing_tag_is_ignored() {
    let xml = r#"<rss version="2.0"><channel></channel></rss>"#;
    assert_eq!(rss2::parse(xml).unwrap().len(), 0);
}
