//! The library: good books that are free to read online, from `library.toml`.
//!
//! Three lists, merged in this order (a later entry with the same URL
//! replaces an earlier one):
//!
//! 1. the copy built into the program (`library.toml` in the repository);
//! 2. the latest one from the website, fetched in the background at most
//!    once every `cache_days`, and cached;
//! 3. yours: `library.toml` next to `config.toml`, for private books, local
//!    paths, and EPUBs you bought.

use std::path::PathBuf;
use std::time::Duration;

use serde::Deserialize;

/// The list built into the program
pub const BUILT_IN: &str = include_str!("../library.toml");

/// The built-in curated list of package documentation sites
pub const BUILT_IN_PKG_DOCS: &str = include_str!("../pkg-docs.toml");

/// Where the latest list is (`library_url` in the configuration changes it)
pub const DEFAULT_URL: &str = "https://tomes.jeroenjanssens.com/library.toml";

/// The version of the list's format that this program reads
const VERSION: u32 = 2;

/// How a book is made
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Quarto,
    Bookdown,
    JupyterBook,
    Mdbook,
    Epub,
    Texinfo,
    Markdown,
    Info,
    Feed,
    Sphinx,
    Mkdocs,
    Pkgdown,
    GreatDocs,
    QuartoWebsite,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Quarto => "Quarto",
            Kind::Bookdown => "bookdown",
            Kind::JupyterBook => "Jupyter Book",
            Kind::Mdbook => "mdBook",
            Kind::Epub => "EPUB",
            Kind::Texinfo => "Texinfo",
            Kind::Markdown => "Markdown",
            Kind::Info => "Info",
            Kind::Feed => "Feed",
            Kind::Sphinx => "Sphinx",
            Kind::Mkdocs => "MkDocs",
            Kind::Pkgdown => "pkgdown",
            Kind::GreatDocs => "Great Docs",
            Kind::QuartoWebsite => "Quarto website",
        }
    }

    /// The kind of a detected format, from `Format::name()`
    /// (`"bookdown (GitBook)"` is bookdown)
    pub fn of_format(name: &str) -> Option<Kind> {
        let n = name.to_lowercase();
        [
            Kind::Quarto,
            Kind::Bookdown,
            Kind::JupyterBook,
            Kind::Mdbook,
            Kind::Epub,
            Kind::Texinfo,
            Kind::Markdown,
            Kind::Info,
            Kind::Feed,
            Kind::Sphinx,
            Kind::Mkdocs,
            Kind::Pkgdown,
            Kind::GreatDocs,
            Kind::QuartoWebsite,
        ]
        .into_iter()
        .find(|k| n.starts_with(&k.label().to_lowercase()))
    }
}

/// A book in the list
#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
pub struct Entry {
    pub title: String,
    /// `"2e"`
    pub edition: Option<String>,
    #[serde(default)]
    pub authors: Vec<String>,
    /// Of the printed edition
    pub publisher: Option<String>,
    pub year: Option<u32>,
    /// A URL; in your own list also a path or a `file://` URL
    pub url: String,
    pub format: Option<Kind>,
    #[serde(default)]
    pub topics: Vec<String>,
    /// An ISO 639-1 code (default `en`)
    pub language: Option<String>,
    pub license: Option<String>,
    pub cover: Option<String>,
    pub description: Option<String>,
    /// A feed's items open as their full article
    pub full_text: Option<bool>,
    /// Maximum items to keep for a feed (default 1 000)
    pub max_items: Option<usize>,
    /// Items to ignore: `title:word`, `author:name`, or plain text (matches title)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ignore: Vec<String>,
    /// From your own `library.toml`
    #[serde(skip)]
    pub mine: bool,
    /// From `pkg-docs.toml`: a package documentation site, not a book
    #[serde(skip)]
    pub pkg_doc: bool,
}

#[allow(dead_code)]
impl Entry {
    /// The title with the edition: `R for Data Science (2e)`
    pub fn full_title(&self) -> String {
        match &self.edition {
            Some(e) => format!("{} ({e})", self.title),
            None => self.title.clone(),
        }
    }

    /// `A`, `A and B`, `A, B, and C`
    pub fn authors_text(&self) -> String {
        match self.authors.as_slice() {
            [] => String::new(),
            [a] => a.clone(),
            [a, b] => format!("{a} and {b}"),
            [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
        }
    }

    pub fn language(&self) -> &str {
        self.language.as_deref().unwrap_or("en")
    }

    /// Where to open it: the URL, or a path (`file://` taken off); a feed's
    /// with `feed:` before it
    pub fn location(&self) -> String {
        if self.format == Some(Kind::Feed) {
            return crate::address::Address::Feed(self.url.clone()).to_string();
        }
        let u = self.url.strip_prefix("file://").unwrap_or(&self.url);
        u.to_string()
    }
}

/// A feed in a list (`[[feed]]`): read into an `Entry` with `format =
/// Kind::Feed` (its tags are the entry's topics)
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FeedEntry {
    title: String,
    url: String,
    #[serde(default)]
    tags: Vec<String>,
    full_text: Option<bool>,
    max_items: Option<usize>,
    description: Option<String>,
    cover: Option<String>,
    #[serde(default)]
    ignore: Vec<String>,
}

impl From<FeedEntry> for Entry {
    fn from(f: FeedEntry) -> Entry {
        Entry {
            title: f.title,
            edition: None,
            authors: Vec::new(),
            publisher: None,
            year: None,
            url: f.url,
            format: Some(Kind::Feed),
            topics: f.tags,
            language: None,
            license: None,
            cover: f.cover,
            description: f.description,
            full_text: f.full_text,
            max_items: f.max_items,
            ignore: f.ignore,
            mine: false,
            pkg_doc: false,
        }
    }
}

/// A package-documentation site in `pkg-docs.toml` (`[[pkg]]`): converted
/// to an `Entry` with `pkg_doc = true`.  Requires only `title`, `url`, and
/// `format`; authors are not needed for package docs.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PkgEntry {
    title: String,
    url: String,
    format: Kind,
    description: Option<String>,
}

impl From<PkgEntry> for Entry {
    fn from(p: PkgEntry) -> Entry {
        Entry {
            title: p.title,
            edition: None,
            authors: Vec::new(),
            publisher: None,
            year: None,
            url: p.url,
            format: Some(p.format),
            topics: Vec::new(),
            language: Some("en".to_string()),
            license: None,
            cover: None,
            description: p.description,
            full_text: None,
            max_items: None,
            ignore: Vec::new(),
            mine: false,
            pkg_doc: true,
        }
    }
}

/// A list as read from a file: its entries, and what was wrong with it
#[derive(Default)]
pub struct List {
    pub version: u32,
    pub topics: Vec<String>,
    /// The books, then the feeds (`format = Kind::Feed`)
    pub books: Vec<Entry>,
    pub warnings: Vec<String>,
}

/// Read a list. An entry with an error is left out (with a warning); the
/// rest is kept.
pub fn parse(text: &str, name: &str) -> List {
    let mut list = List::default();
    let table: toml::Table = match toml::from_str(text) {
        Ok(t) => t,
        Err(e) => {
            list.warnings.push(format!("{name}: {}", e.message()));
            return list;
        }
    };
    list.version = match table.get("version") {
        None => VERSION,
        Some(v) => v.as_integer().map(|v| v as u32).unwrap_or(0),
    };
    if let Some(t) = table.get("topics").and_then(|t| t.as_array()) {
        list.topics = t.iter().filter_map(|t| t.as_str().map(String::from)).collect();
    }
    let books = match table.get("book") {
        None => &Vec::new(),
        Some(toml::Value::Array(a)) => a,
        Some(_) => {
            list.warnings.push(format!("{name}: `book` must be a list of [[book]] tables"));
            return list;
        }
    };
    for (i, b) in books.iter().enumerate() {
        let title = b.get("title").and_then(|t| t.as_str()).map(|t| format!(" ({t:?})")).unwrap_or_default();
        if b.get("format").and_then(|f| f.as_str()) == Some("feed") {
            list.warnings.push(format!("{name}: book {}{title}: a feed is a [[feed]], not a [[book]]", i + 1));
            continue;
        }
        match Entry::deserialize(b.clone()) {
            Ok(e) if e.title.is_empty() || e.url.is_empty() || e.authors.is_empty() => {
                list.warnings.push(format!("{name}: book {}{title}: title, authors, and url can't be empty", i + 1))
            }
            Ok(e) => list.books.push(e),
            Err(e) => list.warnings.push(format!("{name}: book {}{title}: {}", i + 1, e.message())),
        }
    }
    let feeds = match table.get("feed") {
        None => &Vec::new(),
        Some(toml::Value::Array(a)) => a,
        Some(_) => {
            list.warnings.push(format!("{name}: `feed` must be a list of [[feed]] tables"));
            return list;
        }
    };
    for (i, f) in feeds.iter().enumerate() {
        let title = f.get("title").and_then(|t| t.as_str()).map(|t| format!(" ({t:?})")).unwrap_or_default();
        match FeedEntry::deserialize(f.clone()) {
            Ok(e) if e.title.is_empty() || e.url.is_empty() => {
                list.warnings.push(format!("{name}: feed {}{title}: title and url can't be empty", i + 1))
            }
            Ok(e) => list.books.push(e.into()),
            Err(e) => list.warnings.push(format!("{name}: feed {}{title}: {}", i + 1, e.message())),
        }
    }
    list
}

/// Your own list: `library.toml` next to `config.toml` (`tomes feeds --import`
/// adds to it)
pub fn user_path() -> Option<PathBuf> {
    crate::config::config_path().and_then(|p| p.parent().map(|d| d.join("library.toml")))
}

/// Where the list from the website is cached
fn cache_path() -> Option<PathBuf> {
    crate::config::cache_dir().map(|d| d.join("library.toml"))
}

/// The list from the website, if it was fetched and has a version this
/// program reads
fn cached() -> Option<List> {
    let text = std::fs::read_to_string(cache_path()?).ok()?;
    let list = parse(&text, "library.toml from the web");
    (list.version == VERSION && !list.books.is_empty()).then_some(list)
}

/// Every book and feed: the built-in list, the one from the website, and
/// yours. The warnings are about your list.
pub fn books() -> (Vec<Entry>, Vec<String>) {
    let mut books: Vec<Entry> = Vec::new();
    let add = |books: &mut Vec<Entry>, e: Entry| {
        let key = e.url.trim_end_matches('/').to_string();
        match books.iter_mut().find(|b| b.url.trim_end_matches('/') == key) {
            Some(b) => *b = e,
            None => books.push(e),
        }
    };
    let base = cached().unwrap_or_else(|| parse(BUILT_IN, "library.toml"));
    // A script as a feed comes only from your own list
    for e in base.books.into_iter().filter(|e| !e.url.starts_with(crate::feed::EXEC_PREFIX)) {
        add(&mut books, e);
    }
    let mut warnings = Vec::new();
    if let Some(path) = user_path() {
        if let Ok(text) = std::fs::read_to_string(&path) {
            let list = parse(&text, &path.display().to_string());
            warnings = list.warnings;
            if list.version != VERSION {
                warnings.push(format!("{}: version {} isn't known (2 is)", path.display(), list.version));
            }
            for mut e in list.books {
                e.mine = true;
                add(&mut books, e);
            }
        }
    }
    (books, warnings)
}

/// Whether a book or feed is in your own library.toml
pub fn in_your_list(url: &str) -> bool {
    books().0.iter().any(|e| e.mine && e.url == url)
}

/// Parse a `pkg-docs.toml` file: a list of `[[pkg]]` tables, each with
/// `title`, `url`, `format`, and optionally `description`.
pub fn parse_pkg_docs(text: &str, name: &str) -> (Vec<Entry>, Vec<String>) {
    let mut entries = Vec::new();
    let mut warnings = Vec::new();
    let table: toml::Table = match toml::from_str(text) {
        Ok(t) => t,
        Err(e) => {
            warnings.push(format!("{name}: {}", e.message()));
            return (entries, warnings);
        }
    };
    let pkgs = match table.get("pkg") {
        None => return (entries, warnings),
        Some(toml::Value::Array(a)) => a,
        Some(_) => {
            warnings.push(format!("{name}: `pkg` must be a list of [[pkg]] tables"));
            return (entries, warnings);
        }
    };
    for (i, p) in pkgs.iter().enumerate() {
        let title = p.get("title").and_then(|t| t.as_str()).map(|t| format!(" ({t:?})")).unwrap_or_default();
        match PkgEntry::deserialize(p.clone()) {
            Ok(e) if e.title.is_empty() || e.url.is_empty() => {
                warnings.push(format!("{name}: pkg {}{title}: title and url can't be empty", i + 1));
            }
            Ok(e) => entries.push(e.into()),
            Err(e) => warnings.push(format!("{name}: pkg {}{title}: {}", i + 1, e.message())),
        }
    }
    (entries, warnings)
}

/// The built-in curated package documentation sites.
pub fn pkg_docs() -> Vec<Entry> {
    parse_pkg_docs(BUILT_IN_PKG_DOCS, "pkg-docs.toml").0
}

/// Fetch the list from the website in the background, when the cached copy
/// is older than `days` (or missing). `url` empty: never.
pub fn refresh_in_background(url: &str, days: u64) {
    let Some(path) = cache_path() else { return };
    if url.is_empty() {
        return;
    }
    let fresh = std::fs::metadata(&path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|age| days > 0 && age < Duration::from_secs(days * 86400));
    if fresh {
        return;
    }
    let url = url.to_string();
    let _ = crate::tasks::spawn(move |cancel| {
        let Ok(data) = crate::net::get(&url, &cancel) else { return };
        if cancel.is_cancelled() {
            return;
        }
        let Ok(text) = String::from_utf8(data) else { return };
        let list = parse(&text, "library.toml from the web");
        if list.version != VERSION || list.books.is_empty() {
            return;
        }
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = path.with_extension("toml.tmp");
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(tmp, &path);
        }
    });
}

/// What's wrong with a book in the list: it doesn't open, has no outline,
/// is made differently than listed, or its cover doesn't load. Errors
/// first, then warnings (`false`).
pub fn check(e: &Entry) -> Vec<(bool, String)> {
    let mut problems = Vec::new();
    match crate::source::open_location(&e.location()).and_then(crate::book::Book::open) {
        Err(err) => problems.push((true, format!("doesn't open: {err}"))),
        Ok(book) => {
            let chapters = book.info.chapters.iter().filter(|c| !c.is_part).count();
            if chapters < 2 {
                problems.push((true, format!("no outline ({chapters} chapter)")));
            }
            let found = Kind::of_format(book.format.name());
            if e.format.is_some() && found != e.format {
                let listed = e.format.map(Kind::label).unwrap_or("-");
                problems.push((false, format!("listed as {listed}, but tomes reads it as {}", book.format.name())));
            }
        }
    }
    if let Some(cover) = &e.cover {
        match crate::source::http_get(cover) {
            Err(err) => problems.push((true, format!("the cover doesn't load: {err}"))),
            Ok(data) if image::guess_format(&data).is_err() => problems.push((true, "the cover isn't an image".into())),
            Ok(data) if data.len() > COVER_LIMIT => problems.push((
                false,
                format!(
                    "the cover is {:.1} MB (more than {} MB isn't shown)",
                    data.len() as f64 / 1e6,
                    COVER_LIMIT / 1_000_000
                ),
            )),
            Ok(_) => {}
        }
    }
    problems
}

/// Covers larger than this aren't shown
pub const COVER_LIMIT: usize = 8_000_000;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_list_is_valid() {
        let list = parse(BUILT_IN, "library.toml");
        assert!(list.warnings.is_empty(), "{:?}", list.warnings);
        assert_eq!(list.version, VERSION);
        assert!(list.books.len() >= 39);
        let mut urls = std::collections::HashSet::new();
        for b in &list.books {
            assert!(b.url.starts_with("https://"), "{}: {}", b.title, b.url);
            assert!(urls.insert(b.url.trim_end_matches('/')), "{}: listed twice", b.url);
            assert!(b.format.is_some(), "{}: no format", b.title);
            assert!(!b.topics.is_empty(), "{}: no topics", b.title);
            for t in &b.topics {
                assert!(list.topics.contains(t), "{}: unknown topic {t}", b.title);
            }
            if let Some(c) = &b.cover {
                assert!(c.starts_with("https://"), "{}: cover {c}", b.title);
            }
            assert!(b.language().len() == 2, "{}: language", b.title);
        }
    }

    #[test]
    fn a_bad_entry_is_left_out_with_a_warning() {
        let list = parse(
            r#"
version = 2

[[book]]
title = "Good"
authors = ["A"]
url = "~/books/good"

[[book]]
title = "No URL"
authors = ["B"]

[[book]]
title = "Bad format"
authors = ["C"]
url = "https://x.org/"
format = "pdf"
"#,
            "mine",
        );
        assert_eq!(list.books.len(), 1);
        assert_eq!(list.warnings.len(), 2);
        assert!(list.warnings[0].contains("\"No URL\"") && list.warnings[0].contains("url"), "{}", list.warnings[0]);
        assert!(list.warnings[1].contains("pdf"), "{}", list.warnings[1]);
    }

    #[test]
    fn parses_feed_entries() {
        let list = parse(
            r#"
version = 2

[[book]]
title = "R for Data Science"
authors = ["Hadley Wickham"]
url = "https://r4ds.hadley.nz/"
format = "quarto"
topics = ["r"]

[[feed]]
title = "Julia Evans"
url = "https://jvns.ca/atom.xml"

[[feed]]
title = "The Guardian: Science"
url = "https://www.theguardian.com/science/rss"
tags = ["news", "science"]
full_text = true
description = "Science news."
"#,
            "test",
        );
        assert!(list.warnings.is_empty(), "{:?}", list.warnings);
        // The books, then the feeds
        assert_eq!(list.books.len(), 3);
        let (book, feeds) = (&list.books[0], &list.books[1..]);
        assert_eq!(book.format, Some(Kind::Quarto));
        assert!(feeds.iter().all(|f| f.format == Some(Kind::Feed)));
        assert_eq!(feeds[0].title, "Julia Evans");
        assert_eq!(feeds[0].location(), "feed:https://jvns.ca/atom.xml");
        assert!(feeds[0].topics.is_empty());
        // Tags are the topics
        assert_eq!(feeds[1].topics, vec!["news", "science"]);
        assert_eq!(feeds[1].full_text, Some(true));
        assert_eq!(feeds[1].description.as_deref(), Some("Science news."));
    }

    #[test]
    fn a_feed_as_a_book_is_left_out_with_a_warning() {
        let list = parse(
            r#"
version = 2

[[book]]
title = "A Feed"
url = "https://example.com/rss"
format = "feed"
"#,
            "mine",
        );
        assert_eq!(list.warnings.len(), 1);
        assert!(list.warnings[0].contains("[[feed]]"), "{}", list.warnings[0]);
        assert!(list.books.is_empty());
    }

    #[test]
    fn titles_authors_and_kinds() {
        let list = parse(BUILT_IN, "library.toml");
        let r4ds = list.books.iter().find(|b| b.url == "https://r4ds.hadley.nz/").unwrap();
        assert_eq!(r4ds.full_title(), "R for Data Science (2e)");
        assert_eq!(r4ds.authors_text(), "Hadley Wickham, Mine Çetinkaya-Rundel, and Garrett Grolemund");
        assert_eq!(Kind::of_format("bookdown (GitBook)"), Some(Kind::Bookdown));
        assert_eq!(Kind::of_format("Jupyter Book"), Some(Kind::JupyterBook));
        assert_eq!(Kind::of_format("HTML"), None);
    }

    #[test]
    fn feed_max_items_is_parsed() {
        let list = parse(
            r#"
version = 2

[[feed]]
title = "Example"
url = "https://example.com/feed"
max_items = 50
"#,
            "test",
        );
        assert!(list.warnings.is_empty(), "{:?}", list.warnings);
        assert_eq!(list.books.len(), 1);
        assert_eq!(list.books[0].max_items, Some(50));
    }

    // ── P.4: pkg-docs list ───────────────────────────────────────────────────

    #[test]
    fn the_built_in_pkg_docs_list_is_valid() {
        let (entries, warnings) = parse_pkg_docs(BUILT_IN_PKG_DOCS, "pkg-docs.toml");
        assert!(warnings.is_empty(), "{:?}", warnings);
        assert!(!entries.is_empty(), "pkg-docs.toml has at least one entry");
        let mut urls = std::collections::HashSet::new();
        for e in &entries {
            assert!(!e.title.is_empty(), "empty title");
            assert!(e.url.starts_with("https://"), "{}: url must start with https://", e.title);
            assert!(urls.insert(e.url.trim_end_matches('/')), "{}: listed twice", e.title);
            assert!(e.format.is_some(), "{}: no format", e.title);
            // Every pkg-doc entry must have a pkg-doc format (not a book format)
            let fmt = e.format.unwrap();
            assert!(
                matches!(fmt, Kind::Pkgdown | Kind::GreatDocs | Kind::QuartoWebsite | Kind::Sphinx | Kind::Mkdocs),
                "{}: format {:?} is not a pkg-doc kind",
                e.title,
                fmt,
            );
            assert!(e.pkg_doc, "{}: pkg_doc flag must be true", e.title);
        }
    }

    #[test]
    fn pkg_docs_list_covers_r_and_python() {
        let (entries, _) = parse_pkg_docs(BUILT_IN_PKG_DOCS, "pkg-docs.toml");
        let titles: Vec<&str> = entries.iter().map(|e| e.title.as_str()).collect();
        // R packages
        assert!(titles.contains(&"dplyr"), "dplyr missing");
        assert!(titles.contains(&"ggplot2"), "ggplot2 missing");
        // Python packages
        assert!(titles.contains(&"FastAPI"), "FastAPI missing");
        assert!(titles.contains(&"Polars"), "Polars missing");
    }

    #[test]
    fn parse_pkg_docs_parses_well_formed_entry() {
        let (entries, warnings) = parse_pkg_docs(
            r#"
[[pkg]]
title = "dplyr"
url = "https://dplyr.tidyverse.org/"
format = "pkgdown"
description = "A grammar of data manipulation."
"#,
            "test",
        );
        assert!(warnings.is_empty(), "{:?}", warnings);
        assert_eq!(entries.len(), 1);
        let e = &entries[0];
        assert_eq!(e.title, "dplyr");
        assert_eq!(e.format, Some(Kind::Pkgdown));
        assert!(e.pkg_doc);
        assert_eq!(e.description.as_deref(), Some("A grammar of data manipulation."));
    }
}
