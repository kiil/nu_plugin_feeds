use nu_plugin::{serve_plugin, EngineInterface, EvaluatedCall, MsgPackSerializer, Plugin, PluginCommand};
use nu_protocol::{
    record, Category, Example, IntoValue, LabeledError, PipelineData, Signature, Span, Type, Value,
};
use rss::{Channel, Item};
use atom_syndication::{Entry, Feed, Link, Person};

/// The plugin itself. It only needs to advertise its version and its commands.
struct FeedsPlugin;

impl Plugin for FeedsPlugin {
    fn version(&self) -> String {
        env!("CARGO_PKG_VERSION").into()
    }

    fn commands(&self) -> Vec<Box<dyn PluginCommand<Plugin = Self>>> {
        vec![Box::new(FromRss), Box::new(FromAtom)]
    }
}

/// `from rss` — parse an RSS feed (as a string) into structured Nushell data.
struct FromRss;

impl PluginCommand for FromRss {
    type Plugin = FeedsPlugin;

    fn name(&self) -> &str {
        "from rss"
    }

    fn description(&self) -> &str {
        "Parse an RSS feed from a string into a structured record."
    }

    fn signature(&self) -> Signature {
        Signature::build(self.name())
            .input_output_type(Type::String, Type::record())
            .category(Category::Formats)
    }

    fn examples(&self) -> Vec<Example<'_>> {
        vec![
            Example {
                example: "http get https://example.com/feed.xml | from rss",
                description: "Fetch a feed and parse it into a record with an `items` table",
                result: None,
            },
            Example {
                example: "open feed.xml | from rss | get items | select title link",
                description: "List the title and link of every item in a local feed",
                result: None,
            },
        ]
    }

    fn run(
        &self,
        _plugin: &Self::Plugin,
        _engine: &EngineInterface,
        call: &EvaluatedCall,
        input: PipelineData,
    ) -> Result<PipelineData, LabeledError> {
        let span = input.span().unwrap_or(call.head);
        let content = input.into_value(span)?.into_string()?;

        let channel = Channel::read_from(content.as_bytes()).map_err(|err| {
            LabeledError::new("Could not parse RSS feed")
                .with_label(err.to_string(), span)
        })?;

        Ok(PipelineData::value(channel_to_value(channel, span), None))
    }
}

/// `from atom` — parse an Atom feed (as a string) into structured Nushell data.
struct FromAtom;

impl PluginCommand for FromAtom {
    type Plugin = FeedsPlugin;

    fn name(&self) -> &str {
        "from atom"
    }

    fn description(&self) -> &str {
        "Parse an Atom feed from a string into a structured record."
    }

    fn signature(&self) -> Signature {
        Signature::build(self.name())
            .input_output_type(Type::String, Type::record())
            .category(Category::Formats)
    }

    fn examples(&self) -> Vec<Example<'_>> {
        vec![
            Example {
                example: "http get --raw https://example.com/atom.xml | from atom",
                description: "Fetch an Atom feed and parse it into a record with an `entries` table",
                result: None,
            },
            Example {
                example: "open feed.atom | from atom | get entries | select title updated",
                description: "List the title and update time of every entry in a local feed",
                result: None,
            },
        ]
    }

    fn run(
        &self,
        _plugin: &Self::Plugin,
        _engine: &EngineInterface,
        call: &EvaluatedCall,
        input: PipelineData,
    ) -> Result<PipelineData, LabeledError> {
        let span = input.span().unwrap_or(call.head);
        let content = input.into_value(span)?.into_string()?;

        let feed = Feed::read_from(content.as_bytes()).map_err(|err| {
            LabeledError::new("Could not parse Atom feed")
                .with_label(err.to_string(), span)
        })?;

        Ok(PipelineData::value(feed_to_value(feed, span), None))
    }
}

fn feed_to_value(feed: Feed, span: Span) -> Value {
    let entries: Vec<Value> = feed
        .entries
        .into_iter()
        .map(|entry| entry_to_value(entry, span))
        .collect();

    Value::record(
        record! {
            "title" => Value::string(feed.title.value, span),
            "id" => Value::string(feed.id, span),
            "updated" => feed.updated.into_value(span),
            "subtitle" => opt_string(feed.subtitle.map(|t| t.value), span),
            "generator" => opt_string(feed.generator.map(|g| g.value), span),
            "links" => links_to_value(feed.links, span),
            "authors" => persons_to_value(feed.authors, span),
            "entries" => Value::list(entries, span),
        },
        span,
    )
}

fn entry_to_value(entry: Entry, span: Span) -> Value {
    let categories: Vec<Value> = entry
        .categories
        .into_iter()
        .map(|c| Value::string(c.term, span))
        .collect();

    let published = match entry.published {
        Some(dt) => dt.into_value(span),
        None => Value::nothing(span),
    };

    Value::record(
        record! {
            "title" => Value::string(entry.title.value, span),
            "id" => Value::string(entry.id, span),
            "updated" => entry.updated.into_value(span),
            "published" => published,
            "summary" => opt_string(entry.summary.map(|t| t.value), span),
            "content" => opt_string(entry.content.and_then(|c| c.value), span),
            "links" => links_to_value(entry.links, span),
            "authors" => persons_to_value(entry.authors, span),
            "categories" => Value::list(categories, span),
        },
        span,
    )
}

fn links_to_value(links: Vec<Link>, span: Span) -> Value {
    let links: Vec<Value> = links
        .into_iter()
        .map(|link| Value::string(link.href, span))
        .collect();
    Value::list(links, span)
}

fn persons_to_value(persons: Vec<Person>, span: Span) -> Value {
    let persons: Vec<Value> = persons
        .into_iter()
        .map(|person| Value::string(person.name, span))
        .collect();
    Value::list(persons, span)
}

fn channel_to_value(channel: Channel, span: Span) -> Value {
    let items: Vec<Value> = channel
        .items
        .into_iter()
        .map(|item| item_to_value(item, span))
        .collect();

    Value::record(
        record! {
            "title" => Value::string(channel.title, span),
            "link" => Value::string(channel.link, span),
            "description" => Value::string(channel.description, span),
            "language" => opt_string(channel.language, span),
            "last_build_date" => opt_date(channel.last_build_date, span),
            "pub_date" => opt_date(channel.pub_date, span),
            "generator" => opt_string(channel.generator, span),
            "items" => Value::list(items, span),
        },
        span,
    )
}

fn item_to_value(item: Item, span: Span) -> Value {
    let categories: Vec<Value> = item
        .categories
        .into_iter()
        .map(|c| Value::string(c.name, span))
        .collect();

    Value::record(
        record! {
            "title" => opt_string(item.title, span),
            "link" => opt_string(item.link, span),
            "description" => opt_string(item.description, span),
            "author" => opt_string(item.author, span),
            "pub_date" => opt_date(item.pub_date, span),
            "guid" => opt_string(item.guid.map(|g| g.value), span),
            "categories" => Value::list(categories, span),
            "enclosure" => match item.enclosure {
                Some(e) => Value::record(
                    record! {
                        "url" => Value::string(e.url, span),
                        "type" => Value::string(e.mime_type, span),
                        "length" => match e.length.parse::<i64>() {
                            Ok(n) => Value::filesize(n, span),
                            Err(_) => Value::string(e.length, span),
                        },
                    },
                    span,
                ),
                None => Value::nothing(span),
            },
        },
        span,
    )
}

fn opt_string(value: Option<String>, span: Span) -> Value {
    match value {
        Some(s) => Value::string(s, span),
        None => Value::nothing(span),
    }
}

/// Parse an optional feed date string (RFC 2822 / RFC 3339) into a Nushell
/// date value, leniently. Falls back to the original string if it cannot be
/// parsed, and to `null` if absent.
fn opt_date(value: Option<String>, span: Span) -> Value {
    match value {
        Some(s) => match diligent_date_parser::parse_date(&s) {
            Some(dt) => dt.into_value(span),
            None => Value::string(s, span),
        },
        None => Value::nothing(span),
    }
}

fn main() {
    serve_plugin(&FeedsPlugin, MsgPackSerializer);
}
