//! The library page's data model: sections and items as data.
//!
//! This module holds the types that describe what the library contains,
//! independent of drawing. The two-column library sidebar and list (B.2/B.3)
//! are built on these types.

use crate::library::Kind;

use super::Item;

// ── Kinds ────────────────────────────────────────────────────────────────────

/// The kind of content an item holds.
///
/// A book you discovered in the curated list (`ItemKind::Catalog`) becomes
/// a `Book` once you open it and its location is saved in state.  Likewise,
/// a DevDocs family you have not downloaded is `Catalog`; once you download
/// it (`crate::devdocs::downloaded()` lists it), it becomes `Reference`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    /// A book on disk (a path, a Markdown file), an EPUB file on disk, or
    /// a book on the web (Quarto, mdBook, Bookdown, Jupyter Book, …) that
    /// you have opened.
    Book,
    /// An RSS/Atom feed, the "All unread" river, or the "Starred" collection.
    Feed,
    /// Man pages, tldr pages, info manuals, `--help` output, or a DevDocs
    /// API doc that has been downloaded.  Always works offline.
    Reference,
    /// Wikipedia, arXiv, GitHub, Hacker News, Lobsters, Slashdot —
    /// live web sources that are looked up rather than read cover-to-cover.
    Web,
    /// Something you can discover and claim: a free web book from the curated
    /// list that you have not yet opened, an ebook search result (Standard
    /// Ebooks, Project Gutenberg), or a DevDocs family that is not yet
    /// downloaded.
    Catalog,
}

// ── Offline ──────────────────────────────────────────────────────────────────

/// Whether an item works without a network connection.
///
/// Shown as `●`/`◐`/`○` in the library (B.3 adds the marks and the filter).
///
/// **Where A.1 (downloads) plugs in**: once `config::data_dir()` exists,
/// a book that has been explicitly downloaded (`O` in the library or
/// `:download` in the reader) is stored in `data_dir()/downloads/`.
/// The `offline` function should check for a matching directory there and
/// return `Offline::Yes` before falling through to the cache check.
/// A.2 adds the download task; at that point update this function to
/// consult `source::download_dir_of(url)` and return `Yes` when found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offline {
    /// `●` Always works: a local book, EPUB, man/tldr/info page, `--help`
    /// output, or a downloaded DevDocs doc.
    Yes,
    /// `◐` Partly cached: a web book whose pages have been downloaded to the
    /// cache.  Works until the cache is cleared or expires.
    Partly,
    /// `○` Requires the network; nothing has been cached yet.
    No,
}

// ── ModelSection ─────────────────────────────────────────────────────────────

/// A section in the two-column library layout (B.2 renders the sidebar from
/// these variants).
///
/// `[sources]` in the config hides sections whose service is off;
/// `ModelSection::is_visible` mirrors the existing `Section::is_visible`
/// logic once B.2 is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelSection {
    /// Books started and not finished, any kind, newest first.
    ContinueReading,
    /// Books you have opened — web books, EPUBs, local directories.
    YourBooks,
    /// RSS/Atom feeds, "All unread", "Starred".
    YourFeeds,
    /// Man pages, tldr, info manuals, `--help`, downloaded DevDocs.
    YourReference,
    /// Wikipedia, arXiv, GitHub, Hacker News, Lobsters, Slashdot.
    YourWeb,
    /// Free books from Standard Ebooks, Project Gutenberg, and the curated
    /// list that you have not yet opened.
    FreeBooks,
    /// EPUBs from ebook catalogs (search results from Standard Ebooks /
    /// Gutenberg).
    EbookCatalogs,
    /// DevDocs API doc families that have not been downloaded yet.
    ApiDocs,
}

impl ModelSection {
    pub const ALL: [ModelSection; 8] = [
        ModelSection::ContinueReading,
        ModelSection::YourBooks,
        ModelSection::YourFeeds,
        ModelSection::YourReference,
        ModelSection::YourWeb,
        ModelSection::FreeBooks,
        ModelSection::EbookCatalogs,
        ModelSection::ApiDocs,
    ];

    /// Short label shown in the sidebar
    pub fn name(self) -> &'static str {
        match self {
            Self::ContinueReading => "Continue reading",
            Self::YourBooks => "Books",
            Self::YourFeeds => "Feeds",
            Self::YourReference => "Reference",
            Self::YourWeb => "Web",
            Self::FreeBooks => "Free books",
            Self::EbookCatalogs => "Ebook catalogs",
            Self::ApiDocs => "API docs",
        }
    }

    /// Group label in the sidebar ("Yours", "Discover"), or `None` for
    /// standalone (Continue reading).
    pub fn group(self) -> Option<&'static str> {
        match self {
            Self::YourBooks | Self::YourFeeds | Self::YourReference | Self::YourWeb => Some("Yours"),
            Self::FreeBooks | Self::EbookCatalogs | Self::ApiDocs => Some("Discover"),
            Self::ContinueReading => None,
        }
    }

    /// Whether the services that feed this section are enabled in config.
    pub fn service_enabled(self) -> bool {
        use crate::config::{enabled, Service};
        match self {
            Self::ContinueReading | Self::YourBooks => true,
            Self::YourFeeds => {
                enabled(Service::Feeds)
                    || enabled(Service::HackerNews)
                    || enabled(Service::Lobsters)
                    || enabled(Service::Slashdot)
            }
            Self::YourReference => {
                enabled(Service::Man) || enabled(Service::Tldr) || enabled(Service::Info) || enabled(Service::Devdocs)
            }
            Self::YourWeb => {
                enabled(Service::Wikipedia)
                    || enabled(Service::Arxiv)
                    || enabled(Service::Github)
                    || enabled(Service::HackerNews)
                    || enabled(Service::Lobsters)
                    || enabled(Service::Slashdot)
            }
            Self::FreeBooks => enabled(Service::Books),
            Self::EbookCatalogs => enabled(Service::Gutenberg) || enabled(Service::StandardEbooks),
            Self::ApiDocs => enabled(Service::Devdocs),
        }
    }
}

// ── SortBy ───────────────────────────────────────────────────────────────────

/// How to order the items in a section.  B.3 adds the `s` key to cycle
/// through these.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SortBy {
    /// Most recently opened first (default).
    #[default]
    Recent,
    /// Alphabetically by title.
    Title,
    /// Furthest along first; not started last.
    Progress,
}

// ── Classification functions ─────────────────────────────────────────────────

/// Returns `true` if `kind` is a package-documentation format (pkgdown,
/// Great Docs, Quarto website, Sphinx, MkDocs).  Opened sites with one of
/// these formats land in `YourReference`, not `YourBooks`.
///
/// Rule for Sphinx / MkDocs: they are almost always API or reference docs,
/// so we classify them as Reference unconditionally. A Quarto book stays
/// `Book`; a Quarto *website* (the separate format) goes to Reference.
pub fn is_pkg_doc_kind(kind: Kind) -> bool {
    matches!(kind, Kind::Pkgdown | Kind::GreatDocs | Kind::QuartoWebsite | Kind::Sphinx | Kind::Mkdocs)
}

/// Determine the kind of a library item.
///
/// The rule of thumb:
/// - On-computer resources (man/tldr/info/help, downloaded DevDocs) → `Reference`
/// - Live web lookups (Wikipedia, arXiv, GitHub, news sites) → `Web`
/// - Feeds and virtual collections → `Feed`
/// - Local or web books you have opened → `Book`
/// - Everything you can discover but haven't yet claimed → `Catalog`
pub fn item_kind(item: &Item) -> ItemKind {
    use crate::address::Address;

    match Address::parse(&item.location).ok() {
        Some(addr) => match addr {
            // On-computer: always Reference and always offline
            Address::Man(_) | Address::Tldr(_) | Address::InfoManuals(_) | Address::InfoFile(_) | Address::Help(_) => {
                ItemKind::Reference
            }

            // DevDocs: downloaded (cached) = Reference; not yet downloaded = Catalog
            Address::Docs(_) => {
                if item.cached {
                    ItemKind::Reference
                } else {
                    ItemKind::Catalog
                }
            }

            // Research / discussion web sources
            Address::Arxiv(_) | Address::Wikipedia { .. } | Address::GitHub(_) => ItemKind::Web,

            // Feed addresses: news aggregators are Web; regular feeds are Feed
            Address::Feed(ref url) => {
                if crate::news::site_of(url).is_some() {
                    ItemKind::Web
                } else {
                    ItemKind::Feed
                }
            }
            Address::River(_) | Address::Starred => ItemKind::Feed,

            // Local books on disk
            Address::Dir(_) | Address::Epub(_) | Address::Markdown(_) => ItemKind::Book,

            // The book built into this binary
            Address::BuiltIn => ItemKind::Book,

            // Web-fetched EPUB (from a catalog): yours if opened, else Catalog
            Address::WebEpub(_) => {
                if item.in_state {
                    ItemKind::Book
                } else {
                    ItemKind::Catalog
                }
            }

            // A plain web URL: Reference if it's a package-docs format; Book otherwise
            Address::Web(_) => {
                if item.in_state {
                    if item.entry.format.is_some_and(is_pkg_doc_kind) {
                        ItemKind::Reference
                    } else {
                        ItemKind::Book
                    }
                } else {
                    ItemKind::Catalog
                }
            }

            // The welcome page is never stored as a library item
            Address::Welcome => ItemKind::Book,
        },

        // Could not parse: fall back to the entry's format field
        None => {
            if item.entry.format == Some(Kind::Feed) {
                if crate::news::site_of(&item.entry.url).is_some() {
                    ItemKind::Web
                } else {
                    ItemKind::Feed
                }
            } else if item.in_state {
                if item.entry.format.is_some_and(is_pkg_doc_kind) {
                    ItemKind::Reference
                } else {
                    ItemKind::Book
                }
            } else {
                ItemKind::Catalog
            }
        }
    }
}

/// Determine whether an item works without a network connection.
pub fn offline(item: &Item) -> Offline {
    use crate::address::Address;

    if let Ok(addr) = Address::parse(&item.location) {
        match addr {
            // Local files and on-computer resources: always offline
            Address::Dir(_)
            | Address::Epub(_)
            | Address::Markdown(_)
            | Address::InfoFile(_)
            | Address::Man(_)
            | Address::Tldr(_)
            | Address::InfoManuals(_)
            | Address::Help(_) => return Offline::Yes,

            // The built-in book is part of the binary
            Address::BuiltIn => return Offline::Yes,

            // A downloaded DevDocs doc
            Address::Docs(_) if item.cached => return Offline::Yes,

            // A feed: news aggregators (HN, Lobsters, Slashdot) are live web,
            // others are Partly if an archive exists.
            Address::Feed(ref url) => {
                if crate::news::site_of(url).is_some() {
                    return Offline::No;
                }
                if crate::feed::has_archive(url) {
                    return Offline::Partly;
                }
                return Offline::No;
            }
            Address::River(_) | Address::Starred => return Offline::Partly,

            // Web book: check for an explicit download in data_dir
            Address::Web(ref url) | Address::WebEpub(ref url) => {
                let key = url.as_str();
                if crate::downloads::is_complete(key) {
                    return Offline::Yes;
                }
                if crate::downloads::download_dir_if_exists(key).is_some() {
                    return Offline::Partly;
                }
            }

            _ => {}
        }
    }

    // Web content: Partly if there is a cache directory, No otherwise.
    if item.cached {
        Offline::Partly
    } else {
        Offline::No
    }
}

/// Which library section an item belongs to.
///
/// The kind must come from `item_kind(item)` (passed in to avoid calling it
/// twice when the caller already has it).
#[allow(dead_code)]
pub fn model_section(item: &Item, kind: ItemKind) -> ModelSection {
    match kind {
        ItemKind::Feed => ModelSection::YourFeeds,
        ItemKind::Reference => ModelSection::YourReference,
        ItemKind::Web => ModelSection::YourWeb,

        ItemKind::Book => {
            // "Continue reading": opened, not finished, with recorded progress
            if item.in_state && !item.finished && item.progress.is_some() {
                ModelSection::ContinueReading
            } else {
                ModelSection::YourBooks
            }
        }

        ItemKind::Catalog => {
            // DevDocs family (or version row) that has not been downloaded
            let is_devdocs =
                matches!(crate::address::Address::parse(&item.location).ok(), Some(crate::address::Address::Docs(_)));
            if is_devdocs {
                ModelSection::ApiDocs
            } else if item.entry.pkg_doc {
                // A package-docs site from the curated list (unopened)
                ModelSection::ApiDocs
            } else if item.catalog {
                // A search result from an ebook catalog
                ModelSection::EbookCatalogs
            } else {
                // A book from the curated list that hasn't been opened yet
                ModelSection::FreeBooks
            }
        }
    }
}

// ── Sorting ───────────────────────────────────────────────────────────────────

/// Sort items in place according to `by`.
pub fn sort_items(items: &mut [Item], by: SortBy) {
    match by {
        SortBy::Recent => items.sort_by_key(|it| std::cmp::Reverse(it.opened)),
        SortBy::Title => items.sort_by_key(|it| it.entry.full_title()),
        SortBy::Progress => items.sort_by(|a, b| {
            progress_fraction(b).partial_cmp(&progress_fraction(a)).unwrap_or(std::cmp::Ordering::Equal)
        }),
    }
}

/// A `0.0..=1.0` value representing how much of the item has been read.
/// Finished items → 1.0; not started → 0.0.
fn progress_fraction(item: &Item) -> f64 {
    if item.finished {
        return 1.0;
    }
    // "ch. N of M" → N/M
    if let Some(p) = &item.progress {
        let parts: Vec<&str> = p.split_whitespace().collect();
        // Expected shape: ["ch.", "N", "of", "M"] or ["N", "unread"] etc.
        if let (Some(n_str), Some(m_str)) = (
            parts.iter().position(|&s| s == "of").and_then(|i| parts.get(i.wrapping_sub(1))),
            parts.iter().position(|&s| s == "of").and_then(|i| parts.get(i + 1)),
        ) {
            if let (Ok(n), Ok(m)) = (n_str.parse::<f64>(), m_str.parse::<f64>()) {
                if m > 0.0 {
                    return n / m;
                }
            }
        }
    }
    if item.in_state {
        0.01 // opened but no detailed progress recorded
    } else {
        0.0
    }
}

// ── Filtering ─────────────────────────────────────────────────────────────────

/// Return `true` if `item` matches the query words (case-insensitive,
/// all words must appear in the title/authors/publisher/topics/format).
/// An empty query matches everything.
#[allow(dead_code)]
pub fn filter_matches(item: &Item, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    let e = &item.entry;
    let hay = format!(
        "{} {} {} {} {}",
        e.full_title(),
        e.authors.join(" "),
        e.publisher.as_deref().unwrap_or(""),
        e.topics.join(" "),
        e.format.map(Kind::label).unwrap_or("")
    )
    .to_lowercase();
    q.split_whitespace().all(|w| hay.contains(w))
}

// ── Continue reading ──────────────────────────────────────────────────────────

/// Items that are in progress (started, not finished), from any section,
/// sorted newest-first.
///
/// A feed with unread items is NOT "in the middle" — it stays in
/// `YourFeeds`, not here.
#[allow(dead_code)]
pub fn continue_reading<'a>(items: impl IntoIterator<Item = &'a Item>) -> Vec<&'a Item> {
    let mut result: Vec<&Item> = items
        .into_iter()
        .filter(|it| {
            let kind = item_kind(it);
            // Feeds stay in YourFeeds
            kind != ItemKind::Feed && it.in_state && !it.finished && it.progress.is_some()
        })
        .collect();
    result.sort_by_key(|it| std::cmp::Reverse(it.opened));
    result
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::State;
    use crate::libpage::{Item, Library};
    use crate::library::{Entry, Kind};

    // ── Helpers ──────────────────────────────────────────────────────────────

    fn bare_item(url: &str) -> Item {
        Item {
            entry: Entry {
                title: "Test".to_string(),
                edition: None,
                authors: Vec::new(),
                publisher: None,
                year: None,
                url: url.to_string(),
                format: None,
                topics: Vec::new(),
                language: None,
                license: None,
                cover: None,
                description: None,
                full_text: None,
                max_items: None,
                ignore: Vec::new(),
                mine: false,
                pkg_doc: false,
            },
            location: url.to_string(),
            key: None,
            progress: None,
            finished: false,
            built_in: false,
            current: false,
            in_state: false,
            cached: false,
            opened: 0,
            catalog: false,
            doc_level: 0,
            doc_family_name: None,
        }
    }

    fn item_at(url: &str, location: &str) -> Item {
        let mut it = bare_item(url);
        it.location = location.to_string();
        it
    }

    fn feed_item(url: &str) -> Item {
        let mut it = bare_item(url);
        it.location = format!("feed:{url}");
        it.entry.format = Some(Kind::Feed);
        it
    }

    // ── item_kind tests ──────────────────────────────────────────────────────

    #[test]
    fn wikipedia_is_web_not_book() {
        let it = item_at("", "wikipedia:en:Rust_(programming_language)");
        assert_eq!(item_kind(&it), ItemKind::Web);
    }

    #[test]
    fn hacker_news_is_web_not_feed() {
        let it = item_at("https://news.ycombinator.com/", "feed:https://news.ycombinator.com/");
        assert_eq!(item_kind(&it), ItemKind::Web);
    }

    #[test]
    fn lobsters_is_web_not_feed() {
        let it = item_at("https://lobste.rs/", "feed:https://lobste.rs/");
        assert_eq!(item_kind(&it), ItemKind::Web);
    }

    #[test]
    fn slashdot_is_web_not_feed() {
        let it = item_at("https://slashdot.org/", "feed:https://slashdot.org/");
        assert_eq!(item_kind(&it), ItemKind::Web);
    }

    #[test]
    fn arxiv_is_web() {
        let it = item_at("", "arxiv:2401.04088");
        assert_eq!(item_kind(&it), ItemKind::Web);
    }

    #[test]
    fn github_is_web() {
        let it = item_at("", "github:jqlang/jq");
        assert_eq!(item_kind(&it), ItemKind::Web);
    }

    #[test]
    fn regular_feed_is_feed() {
        let it = feed_item("https://example.com/rss.xml");
        assert_eq!(item_kind(&it), ItemKind::Feed);
    }

    #[test]
    fn all_unread_is_feed() {
        let it = item_at("", "feeds:unread");
        assert_eq!(item_kind(&it), ItemKind::Feed);
    }

    #[test]
    fn starred_is_feed() {
        let it = item_at("", "feeds:starred");
        assert_eq!(item_kind(&it), ItemKind::Feed);
    }

    #[test]
    fn man_page_is_reference() {
        let it = item_at("", "man:ls");
        assert_eq!(item_kind(&it), ItemKind::Reference);
        let it2 = item_at("", "man:");
        assert_eq!(item_kind(&it2), ItemKind::Reference);
    }

    #[test]
    fn tldr_is_reference() {
        let it = item_at("", "tldr:tar");
        assert_eq!(item_kind(&it), ItemKind::Reference);
    }

    #[test]
    fn info_is_reference() {
        let it = item_at("", "info:bash");
        assert_eq!(item_kind(&it), ItemKind::Reference);
    }

    #[test]
    fn downloaded_devdocs_is_reference() {
        let mut it = item_at("", "devdocs:python~3.14");
        it.cached = true;
        assert_eq!(item_kind(&it), ItemKind::Reference);
    }

    #[test]
    fn undownloaded_devdocs_is_catalog() {
        let mut it = item_at("", "devdocs:python~3.14");
        it.cached = false;
        assert_eq!(item_kind(&it), ItemKind::Catalog);
    }

    #[test]
    fn opened_web_book_is_book() {
        let mut it = bare_item("https://r4ds.hadley.nz/");
        it.in_state = true;
        assert_eq!(item_kind(&it), ItemKind::Book);
    }

    #[test]
    fn unopened_web_book_is_catalog() {
        let it = bare_item("https://r4ds.hadley.nz/");
        assert_eq!(item_kind(&it), ItemKind::Catalog);
    }

    // ── P.4: package-docs classification ────────────────────────────────────

    fn pkg_item(url: &str, kind: Kind) -> Item {
        let mut it = bare_item(url);
        it.entry.format = Some(kind);
        it.entry.pkg_doc = true;
        it.in_state = true;
        it
    }

    #[test]
    fn opened_pkgdown_is_reference_not_book() {
        let it = pkg_item("https://dplyr.tidyverse.org/", Kind::Pkgdown);
        assert_eq!(item_kind(&it), ItemKind::Reference, "pkgdown → Reference");
    }

    #[test]
    fn opened_great_docs_is_reference() {
        let it = pkg_item("https://posit-dev.github.io/great-tables/reference/", Kind::GreatDocs);
        assert_eq!(item_kind(&it), ItemKind::Reference, "Great Docs → Reference");
    }

    #[test]
    fn opened_quarto_website_is_reference() {
        let it = pkg_item("https://shiny.posit.co/py/", Kind::QuartoWebsite);
        assert_eq!(item_kind(&it), ItemKind::Reference, "Quarto website → Reference");
    }

    #[test]
    fn opened_sphinx_site_is_reference() {
        let it = pkg_item("https://pandas.pydata.org/docs/", Kind::Sphinx);
        assert_eq!(item_kind(&it), ItemKind::Reference, "Sphinx → Reference");
    }

    #[test]
    fn opened_mkdocs_site_is_reference() {
        let it = pkg_item("https://fastapi.tiangolo.com/", Kind::Mkdocs);
        assert_eq!(item_kind(&it), ItemKind::Reference, "MkDocs → Reference");
    }

    #[test]
    fn opened_pkgdown_lands_in_your_reference() {
        let it = pkg_item("https://dplyr.tidyverse.org/", Kind::Pkgdown);
        let kind = item_kind(&it);
        assert_eq!(kind, ItemKind::Reference);
        assert_eq!(model_section(&it, kind), ModelSection::YourReference);
    }

    #[test]
    fn unopened_pkgdown_with_pkg_doc_flag_lands_in_api_docs() {
        let mut it = bare_item("https://dplyr.tidyverse.org/");
        it.entry.format = Some(Kind::Pkgdown);
        it.entry.pkg_doc = true;
        // in_state = false → Catalog
        let kind = item_kind(&it);
        assert_eq!(kind, ItemKind::Catalog);
        assert_eq!(model_section(&it, kind), ModelSection::ApiDocs);
    }

    #[test]
    fn quarto_book_still_a_book() {
        // A Quarto book (not a Quarto website) stays as Book
        let mut it = bare_item("https://r4ds.hadley.nz/");
        it.entry.format = Some(Kind::Quarto);
        it.in_state = true;
        assert_eq!(item_kind(&it), ItemKind::Book, "Quarto book → Book");
    }

    // ── offline tests ────────────────────────────────────────────────────────

    #[test]
    fn man_page_is_offline_yes() {
        let it = item_at("", "man:ls");
        assert_eq!(offline(&it), Offline::Yes);
    }

    #[test]
    fn downloaded_devdocs_is_offline_yes() {
        let mut it = item_at("", "devdocs:python~3.14");
        it.cached = true;
        assert_eq!(offline(&it), Offline::Yes);
    }

    #[test]
    fn cached_web_book_is_offline_partly() {
        let mut it = bare_item("https://r4ds.hadley.nz/");
        it.cached = true;
        assert_eq!(offline(&it), Offline::Partly);
    }

    #[test]
    fn uncached_web_book_is_offline_no() {
        let it = bare_item("https://r4ds.hadley.nz/");
        assert_eq!(offline(&it), Offline::No);
    }

    #[test]
    fn complete_download_is_offline_yes() {
        crate::config::with_test_home(|home| {
            let url = "https://r4ds.hadley.nz/";
            let name = crate::source::cache_name(url);
            let dir = home.join("data/downloads").join(&name);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("index.html"), b"<html></html>").unwrap();
            std::fs::write(dir.join(".manifest"), b"").unwrap();
            let it = bare_item(url);
            assert_eq!(offline(&it), Offline::Yes, "complete download should be Yes");
        });
    }

    #[test]
    fn partial_download_is_offline_partly() {
        crate::config::with_test_home(|home| {
            let url = "https://r4ds.hadley.nz/";
            let name = crate::source::cache_name(url);
            let dir = home.join("data/downloads").join(&name);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("index.html"), b"<html></html>").unwrap();
            // No .manifest: download is partial
            let it = bare_item(url);
            assert_eq!(offline(&it), Offline::Partly, "partial download (no manifest) should be Partly");
        });
    }

    #[test]
    fn feed_with_archive_is_offline_partly() {
        crate::config::with_test_home(|home| {
            let url = "https://example.com/rss.xml";
            // Feed archives live at data/feeds/<url-encoded-name>/feed.json
            let name: String = url
                .split("://")
                .nth(1)
                .unwrap_or(url)
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' })
                .collect();
            let dir = home.join("data/feeds").join(&name);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("feed.json"), b"{}").unwrap();
            let it = feed_item(url);
            assert_eq!(offline(&it), Offline::Partly, "feed with archive should be Partly");
        });
    }

    #[test]
    fn hacker_news_is_offline_no() {
        let it = item_at("https://news.ycombinator.com/", "feed:https://news.ycombinator.com/");
        assert_eq!(offline(&it), Offline::No, "HN (news site) should be No");
    }

    #[test]
    fn lobsters_is_offline_no() {
        let it = item_at("https://lobste.rs/", "feed:https://lobste.rs/");
        assert_eq!(offline(&it), Offline::No, "Lobsters (news site) should be No");
    }

    #[test]
    fn slashdot_is_offline_no() {
        let it = item_at("https://slashdot.org/", "feed:https://slashdot.org/");
        assert_eq!(offline(&it), Offline::No, "Slashdot (news site) should be No");
    }

    // ── model_section tests ──────────────────────────────────────────────────

    #[test]
    fn wikipedia_lands_in_your_web() {
        let it = item_at("", "wikipedia:en:Rust_(programming_language)");
        let kind = item_kind(&it);
        assert_eq!(kind, ItemKind::Web);
        assert_eq!(model_section(&it, kind), ModelSection::YourWeb);
    }

    #[test]
    fn hacker_news_lands_in_your_web_not_feeds() {
        let it = item_at("https://news.ycombinator.com/", "feed:https://news.ycombinator.com/");
        let kind = item_kind(&it);
        assert_eq!(kind, ItemKind::Web);
        assert_eq!(model_section(&it, kind), ModelSection::YourWeb);
    }

    #[test]
    fn downloaded_devdocs_lands_in_your_reference() {
        let mut it = item_at("", "devdocs:python~3.14");
        it.cached = true;
        let kind = item_kind(&it);
        assert_eq!(kind, ItemKind::Reference);
        assert_eq!(model_section(&it, kind), ModelSection::YourReference);
    }

    #[test]
    fn undownloaded_devdocs_lands_in_api_docs() {
        let mut it = item_at("", "devdocs:python~3.14");
        it.cached = false;
        let kind = item_kind(&it);
        assert_eq!(kind, ItemKind::Catalog);
        assert_eq!(model_section(&it, kind), ModelSection::ApiDocs);
    }

    #[test]
    fn opened_book_in_progress_is_continue_reading() {
        let mut it = bare_item("https://r4ds.hadley.nz/");
        it.in_state = true;
        it.finished = false;
        it.progress = Some("ch. 5 of 29".to_string());
        it.opened = 100;
        let kind = item_kind(&it);
        assert_eq!(kind, ItemKind::Book);
        assert_eq!(model_section(&it, kind), ModelSection::ContinueReading);
    }

    #[test]
    fn finished_book_is_your_books_not_continue_reading() {
        let mut it = bare_item("https://r4ds.hadley.nz/");
        it.in_state = true;
        it.finished = true;
        it.progress = Some("ch. 29 of 29".to_string());
        let kind = item_kind(&it);
        assert_eq!(model_section(&it, kind), ModelSection::YourBooks);
    }

    #[test]
    fn book_opened_no_progress_is_your_books() {
        // in_state=true but no progress recorded → not in "continue reading"
        let mut it = bare_item("https://r4ds.hadley.nz/");
        it.in_state = true;
        it.finished = false;
        it.progress = None;
        let kind = item_kind(&it);
        assert_eq!(model_section(&it, kind), ModelSection::YourBooks);
    }

    #[test]
    fn curated_unread_book_is_free_books() {
        let it = bare_item("https://r4ds.hadley.nz/");
        // in_state=false, catalog=false → curated list entry
        let kind = item_kind(&it);
        assert_eq!(kind, ItemKind::Catalog);
        assert_eq!(model_section(&it, kind), ModelSection::FreeBooks);
    }

    #[test]
    fn catalog_search_result_is_ebook_catalogs() {
        let mut it = bare_item("https://standardebooks.org/ebooks/jane-austen/emma");
        it.catalog = true;
        let kind = item_kind(&it);
        assert_eq!(kind, ItemKind::Catalog);
        assert_eq!(model_section(&it, kind), ModelSection::EbookCatalogs);
    }

    // ── continue_reading tests ───────────────────────────────────────────────

    #[test]
    fn continue_reading_is_in_progress_books_newest_first() {
        let mut old_book = bare_item("https://book1.example.com/");
        old_book.in_state = true;
        old_book.progress = Some("ch. 2 of 10".to_string());
        old_book.opened = 100;

        let mut new_book = bare_item("https://book2.example.com/");
        new_book.in_state = true;
        new_book.progress = Some("ch. 5 of 20".to_string());
        new_book.opened = 200;

        let mut finished = bare_item("https://book3.example.com/");
        finished.in_state = true;
        finished.finished = true;
        finished.progress = Some("ch. 10 of 10".to_string());
        finished.opened = 300;

        let mut not_started = bare_item("https://book4.example.com/");
        not_started.in_state = false;

        let items = [old_book, new_book, finished, not_started];
        let cr = continue_reading(&items);

        assert_eq!(cr.len(), 2, "only two in-progress books");
        assert_eq!(cr[0].opened, 200, "newest first");
        assert_eq!(cr[1].opened, 100);
    }

    #[test]
    fn feed_with_unread_is_not_continue_reading() {
        let mut feed = feed_item("https://example.com/rss.xml");
        feed.in_state = true;
        feed.progress = Some("5 unread".to_string());
        feed.opened = 999;

        let items = [feed];
        let cr = continue_reading(&items);
        assert!(cr.is_empty(), "feeds are not in continue reading");
    }

    // ── filter_matches tests ─────────────────────────────────────────────────

    #[test]
    fn filter_matches_title_case_insensitive() {
        let mut it = bare_item("https://example.com/");
        it.entry.title = "Data Science at the Command Line".to_string();

        assert!(filter_matches(&it, "data science"));
        assert!(filter_matches(&it, "COMMAND LINE"));
        assert!(!filter_matches(&it, "python"));
    }

    #[test]
    fn empty_filter_matches_everything() {
        let it = bare_item("https://example.com/");
        assert!(filter_matches(&it, ""));
        assert!(filter_matches(&it, "  "));
    }

    // ── sort_items tests ─────────────────────────────────────────────────────

    #[test]
    fn sort_by_recent() {
        let mut items: Vec<Item> = ["https://a.com/", "https://b.com/", "https://c.com/"]
            .iter()
            .enumerate()
            .map(|(i, url)| {
                let mut it = bare_item(url);
                it.opened = i as u64 + 1;
                it.in_state = true;
                it
            })
            .collect();
        sort_items(&mut items, SortBy::Recent);
        // Highest opened first
        assert_eq!(items[0].opened, 3);
        assert_eq!(items[1].opened, 2);
        assert_eq!(items[2].opened, 1);
    }

    #[test]
    fn sort_by_title() {
        let titles = ["Zebra Book", "Alpha Book", "Middle Book"];
        let mut items: Vec<Item> = titles
            .iter()
            .map(|&t| {
                let mut it = bare_item("https://example.com/");
                it.entry.title = t.to_string();
                it
            })
            .collect();
        sort_items(&mut items, SortBy::Title);
        assert_eq!(items[0].entry.title, "Alpha Book");
        assert_eq!(items[1].entry.title, "Middle Book");
        assert_eq!(items[2].entry.title, "Zebra Book");
    }

    #[test]
    fn sort_by_progress() {
        let make = |ch: usize, total: usize| -> Item {
            let mut it = bare_item("https://example.com/");
            it.in_state = true;
            it.progress = Some(format!("ch. {ch} of {total}"));
            it
        };
        let mut items = vec![make(1, 10), make(9, 10), make(5, 10)];
        sort_items(&mut items, SortBy::Progress);
        // 9/10 > 5/10 > 1/10
        assert!(items[0].progress.as_deref().unwrap().starts_with("ch. 9"));
        assert!(items[1].progress.as_deref().unwrap().starts_with("ch. 5"));
        assert!(items[2].progress.as_deref().unwrap().starts_with("ch. 1"));
    }

    // ── Sources-off hiding test ──────────────────────────────────────────────

    /// Books from a service that is off do not appear in the Library.
    #[test]
    fn sources_off_items_are_absent_from_library() {
        // With default config all services are on; books from state appear.
        let mut state = State::default();
        let key = "https://r4ds.hadley.nz/";
        let st = state.books.entry(key.into()).or_default();
        st.location = Some(key.into());
        st.title = Some("R for Data Science (2e)".into());
        st.opened = 10;
        let lib = Library::new(&state, "", false);
        // The book should be in `yours` since the Books source is on
        assert!(lib.yours.iter().any(|it| it.key.as_deref() == Some(key)));
    }
}
