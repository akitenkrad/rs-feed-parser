# Documents for developers

## cargo-make commands

|Command|Description|
|--|---|
|`cargo make ci` | Run everything CI runs. Use this before pushing. |
|`cargo make test` | Run unit and integration tests using nextest. |
|`cargo make doctest` | Run doctests (nextest does not run these). |
|`cargo make fmt` | Format the source. |
|`cargo make fmt-check` | Verify formatting without rewriting files. |
|`cargo make lint` | Run clippy, treating warnings as errors. |

## Raw cargo commands

These are the exact commands CI runs; all three must pass before pushing.

|Command|Description|
|--|---|
|`cargo fmt --all --check` | Verify formatting. |
|`cargo clippy --all-targets --all-features -- -D warnings` | Lint, treating warnings as errors. |
|`cargo test --all-features` | Run unit tests, integration tests and doctests. |

## Layout

|Path|Contents|
|--|---|
|`src/parsers/{rss1,rss2,atom}/` | One parser per feed format, each with its unit tests. |
|`src/parsers/internal.rs` | Helpers shared by the three parsers (HTML escaping, entry deserialization). |
|`src/parsers/errors.rs` | `ParseError` and `ParseResult`. |
|`tests/error_handling.rs` | Integration tests asserting that malformed input errors instead of panicking. |

## Minimum supported Rust version

The crate declares `rust-version = "1.85"`, the floor imposed by edition 2024.
The `msrv` CI job builds against exactly that toolchain on every push.

### Policy: the MSRV stays put

**The MSRV is pinned to whatever the current edition requires, and is not raised
just because time has passed.** Chasing stable would mean a bump, a CI edit and a
release note every few months, none of which helps anyone; leaving the floor
alone means it quietly grows more compatible instead.

Raise it only when one of these is true:

1. The crate moves to a newer edition.
2. A language feature or `std` API is worth the cost — an explicit judgement
   call, not a default. Precedent: let-chains (Rust 1.88) were rejected in
   `src/parsers/internal.rs` in favour of nested `if let`, because saving four
   lines did not justify three releases of MSRV.
3. A dependency raises its own MSRV above ours and cannot be pinned back. The
   effective MSRV is the maximum across this crate and every dependency, so
   check `rust-version` before adding one. As of feed-parser 2.0.0 the highest
   is quick-xml at 1.79, comfortably below our floor.

### A bump is a minor release, not a major one

Because `rust-version` is declared and edition 2024 selects the MSRV-aware
resolver (v3), a user on an older toolchain resolves to the last release that
still supports them rather than hitting a build failure. An MSRV bump therefore
degrades gracefully and does not need a major version. Note it in the README
release notes so the change is discoverable.

### When you do change it

Update these together — they are the declaration and its proof, and are
meaningless apart:

- `rust-version` in `Cargo.toml`
- the toolchain and job name in the `msrv` job of `.github/workflows/unit_test.yml`

Never take "it compiles on my machine" as evidence. A current rustc accepts old
and new features alike, so it cannot detect an MSRV violation; only the `msrv`
job can. To check locally: `rustup toolchain install 1.85 && cargo +1.85 build
--all-features`.

## Releasing

1. Bump `version` in `Cargo.toml` and add an entry to the README release notes.
2. Push a `v*` tag; `.github/workflows/release.yml` runs the tests and publishes.
   This needs a `CARGO_REGISTRY_TOKEN` repository secret.
