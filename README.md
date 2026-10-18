# nu_plugin_feeds

A simple [Nushell](https://www.nushell.sh) plugin that parses RSS and Atom
feeds into structured data, built on the [`rss`](https://crates.io/crates/rss)
and [`atom_syndication`](https://crates.io/crates/atom_syndication) crates.

It follows the structure of
[`nu_plugin_example`](https://github.com/nushell/nushell/tree/main/crates/nu_plugin_example)
and the [plugin chapter](https://www.nushell.sh/contributor-book/plugins.html)
of the contributor book.

## Command

### `from rss`

Takes RSS XML as a string on the pipeline and returns a record:

| column            | type   | notes                          |
|-------------------|--------|--------------------------------|
| `title`           | string | channel title                  |
| `link`            | string | channel link                   |
| `description`     | string | channel description            |
| `language`        | string | or `null`                      |
| `last_build_date` | date   | or `null` (string if unparsable) |
| `pub_date`        | date   | or `null` (string if unparsable) |
| `generator`       | string | or `null`                      |
| `items`           | table  | one row per feed item          |

Each row in `items` has: `title`, `link`, `description`, `author`,
`pub_date` (date), `guid`, `categories`, `enclosure` (`{url, type, length}`
or `null` — the audio/video file of a podcast episode).

`pub_date` and `last_build_date` are parsed into real Nushell date values, so
they sort and filter as dates. If a feed uses a date format that cannot be
parsed, the original string is kept instead.

### `from atom`

Takes Atom XML as a string on the pipeline and returns a record:

| column      | type   | notes                              |
|-------------|--------|------------------------------------|
| `title`     | string | feed title                         |
| `id`        | string | feed id                            |
| `updated`   | date   | real Nushell date value            |
| `subtitle`  | string | or `null`                          |
| `generator` | string | or `null`                          |
| `links`     | list   | link hrefs                         |
| `authors`   | list   | author names                       |
| `entries`   | table  | one row per feed entry             |

Each row in `entries` has: `title`, `id`, `updated` (date), `published`
(date or `null`), `summary`, `content`, `links`, `authors`, `categories`.

## Build & install

This plugin is considered **feature complete**. Building from source is fast
enough (a release build takes less than a second) that I do not publish any
releases or prebuilt binaries — just clone and `cargo build --release`.

```nu
cargo build --release
plugin add ./target/release/nu_plugin_feeds
plugin use feeds
```

### Rebuild after every Nushell upgrade

A plugin binary only talks to the Nushell version it was built against — this
one currently targets **0.116.0** (see `Cargo.toml`). After upgrading Nushell,
rebuild and `plugin add` again.

Skipping that fails in a way worth knowing about: `plugin list` keeps showing
the plugin as `loaded`, because the registry caches its signatures, and the
mismatch only surfaces when a command is actually called. Anything that wraps
`from rss` in a `try` or `do --ignore-errors` will therefore go quietly empty
rather than report an error.

## Usage

```nu
# Fetch and parse a feed (use --raw so http get does not auto-parse the XML)
http get --raw https://hnrss.org/frontpage | from rss | get items | select title link

# Parse a local file
open feed.xml | from rss

# Atom feeds work the same way; dates come back as real Nushell date values
http get --raw https://blog.rust-lang.org/feed.xml | from atom | get entries | select title updated
```
