# feed-parser

[![Unit Test](https://github.com/akitenkrad/rs-feed-parser/actions/workflows/unit_test.yml/badge.svg)](https://github.com/akitenkrad/rs-feed-parser/actions/workflows/unit_test.yml)
[![crates.io](https://img.shields.io/crates/v/feed-parser.svg)](https://crates.io/crates/feed-parser)
[![docs.rs](https://docs.rs/feed-parser/badge.svg)](https://docs.rs/feed-parser)

This module contains various parsers used in the feed-parser library.

The parsers module provides functionality to parse different types of
feed formats, such as RSS and Atom. Each parser is responsible for
handling the specific details of its respective feed format, ensuring
that the feed data is correctly interpreted and converted into a
standardized format for further processing.

## Quick Start

```rust
use feed_parser::parsers::{Feed, rss2};

let rss_data = r#"
<rss version="2.0">
    <channel>
        <title>RSS Title</title>
        <link>http://www.example.com/main.html</link>
        <description>This is an example of an RSS feed</description>
        <item>
            <title>Item 1</title>
            <link>http://www.example.com/item1.html</link>
            <description>Item 1 description</description>
            <pubDate>2024-01-01T23:59:02Z</pubDate>
        </item>
    </channel>
</rss>
"#;
let feeds: Vec<Feed> = rss2::parse(rss_data).unwrap();
assert_eq!(feeds[0].title, "Item 1");
assert_eq!(feeds[0].link, "http://www.example.com/item1.html");
assert_eq!(feeds[0].description.clone().unwrap(), "Item 1 description");
```

## Modules

- `rss1`: Contains the RSS1.0 parser implementation.
- `rss2`: Contains the RSS2.0 parser implementation.
- `atom`: Contains the Atom parser implementation.

## Error Handling

Every parser returns `ParseResult<Vec<Feed>>`, so malformed input is reported
rather than panicking.

```rust
use feed_parser::parsers::{errors::ParseError, rss2};

let rss_data = r#"
<rss version="2.0">
    <channel>
        <item><description>no title here</description></item>
    </channel>
</rss>
"#;
match rss2::parse(rss_data) {
    Err(ParseError::MissingField(field)) => assert_eq!(field, "title"),
    other => panic!("expected a MissingField error, got {other:?}"),
}
```

`ParseError` is `#[non_exhaustive]`, so `match` expressions over it need a
wildcard arm.

## Minimum Supported Rust Version

This crate requires **Rust 1.85** or newer, the floor imposed by edition 2024.
The MSRV is not raised on a schedule, and any future bump will ship in a minor
release and be listed in the notes below. See
[docs/README.md](docs/README.md#minimum-supported-rust-version) for the policy.

## Release Notes

- v2.0.0
  - **Malformed feeds no longer panic.** The parsers previously called
    `unwrap()` / `assert!` on untrusted input; an `<item>` missing a required
    field would abort the process. All such paths now return `ParseError`.
  - Reworked `ParseError`: added `DeserializeError`, `Utf8Error` and `IoError`,
    removed the never-constructed `DateParseError`, and marked the enum
    `#[non_exhaustive]`. `InvalidFeedFormat` and `MissingField` are now
    actually returned.
  - Dropped the unused `anyhow`, `chrono`, `reqwest`, `tokio` and `tokio-test`
    dependencies, and upgraded `quick-xml` to 0.41.
  - Raised the edition to 2024 (MSRV 1.85).
  - Fixed the `repository` URL, which pointed at a non-existent repository.
- v1.0.12
  - Added the `ParseError` and `ParseResult` types.
- v1.0.11
  - Made it possible to parse HTML in `<title></title>` and `<description></description>` sections.

### Migrating from 1.x

`parse` keeps its signature, so code that calls `.unwrap()` on the result still
compiles. Two changes need attention:

- Input that used to panic now returns `Err`, so error branches may be reached
  for the first time.
- `match` expressions over `ParseError` need a wildcard arm, and
  `DateParseError` no longer exists.

## [For developers documents](docs/README.md)
