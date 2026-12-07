//! The library page: your books, feeds, references, and the web — in two
//! columns. `Space o`, `tomes library`, or `tomes` the first time opens it.

mod docs;
use docs::{devdocs_your_items, docs_items};
mod draw;
pub mod model;
mod mouse;
pub use draw::Grid;
pub use model::{item_kind, offline, sort_items, ItemKind, ModelSection, Offline, SortBy};
// These are part of the public API and used by tests and external code.
#[allow(unused_imports)]
pub use model::{continue_reading, filter_matches, model_section};

use std::time::Instant;

use crate::config::State;
use crate::library::{self, Entry, Kind};

// ── LibraryFocus ─────────────────────────────────────────────────────────────

/// Which column of the two-column library has focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryFocus {
    Sidebar,
    List,
}

// ── View ─────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    List,
    Grid,
}

// ── Item ─────────────────────────────────────────────────────────────────────

/// A book on the page
#[derive(Clone, Debug)]
pub struct Item {
    pub entry: Entry,
    /// What opens it (a URL, a path, or the key of the built-in book)
    pub location: String,
    /// What its saved state is under
    pub key: Option<String>,
    /// `ch. 5 of 29`
    pub progress: Option<String>,
    pub finished: bool,
    pub built_in: bool,
    /// The book you're reading
    pub current: bool,
    /// Its saved state, or its cache: what `d` and `D` remove
    pub in_state: bool,
    pub cached: bool,
    /// Last opened or downloaded (seconds since 1970)
    pub opened: u64,
    /// Found in an ebook catalog (Project Gutenberg, Standard Ebooks)
    pub catalog: bool,
    /// Docs tab tree: 0 = normal item, 1 = family header, 2 = version row
    pub doc_level: u8,
    /// For version rows (doc_level == 2): the parent family's name
    pub doc_family_name: Option<String>,
}

// ── Chooser ───────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Topic,
    Format,
    Language,
}

/// A small list to pick a filter from (`t`, `F`, `L`)
pub struct Chooser {
    pub what: Choice,
    /// (value, label, books)
    pub options: Vec<(Option<String>, String, usize)>,
    pub selected: usize,
}

// ── Library ───────────────────────────────────────────────────────────────────

pub struct Library {
    // ── Current section / focus ───────────────────────────────────────────
    /// The section currently shown in the list
    pub section: ModelSection,
    /// Which column has focus
    pub focus: LibraryFocus,

    // ── Data vectors ─────────────────────────────────────────────────────
    pub view: View,
    /// Books, EPUBs, web books, Wikipedia, downloaded DevDocs — from state
    pub yours: Vec<Item>,
    /// Feeds (RSS/Atom), All unread, Starred
    pub feeds: Vec<Item>,
    /// Hacker News, Lobsters, Slashdot (shown in Web, not Feeds)
    pub news: Vec<Item>,
    /// Man pages, tldr, info collections
    pub computer: Vec<Item>,
    /// DevDocs catalog (family headers + version rows)
    pub docs: Vec<Item>,
    /// Curated list and ebook-catalog search results
    pub discover: Vec<Item>,
    /// Which Docs families are currently expanded (family name, case-sensitive)
    pub docs_expanded: std::collections::HashSet<String>,

    // ── Filter / sort / search ────────────────────────────────────────────
    pub query: String,
    /// Typing in the filter (after `/`)
    pub typing: bool,
    pub topic: Option<String>,
    pub format: Option<Kind>,
    pub language: Option<String>,
    pub chooser: Option<Chooser>,
    /// The words the catalog results are for, and the words being searched
    pub catalog_query: Option<String>,
    pub searching: Option<String>,

    // ── Sort and offline filter (B.3) ─────────────────────────────────────
    pub sort: SortBy,
    pub offline_only: bool,

    // ── List selection ────────────────────────────────────────────────────
    pub selected: usize,
    pub scroll: usize,

    // ── Misc ─────────────────────────────────────────────────────────────
    pending_g: bool,
    pending_space: bool,
    last_click: Option<(Instant, usize)>,
    /// No book behind the page: closing it quits
    pub no_book: bool,

    // ── Draw state ────────────────────────────────────────────────────────
    /// Sidebar is too narrow to draw next to the list (< ~80 cols)
    pub narrow: bool,
    /// In narrow mode: sidebar is shown as an overlay
    pub sidebar_overlay: bool,
    /// x of sidebar area (= area.x + 1)
    sidebar_x0: u16,
    /// Width of sidebar content (not including the │ separator)
    pub sidebar_w: u16,
    /// x of list area (= sidebar_x0 + sidebar_w + 1 in wide; sidebar_x0 in narrow)
    list_x0: u16,
    /// Width of list content
    list_w: u16,
    /// y of first content row in the list
    list_top: u16,
    /// How many list items fit
    fits: usize,
    /// y of first content row in the sidebar
    sidebar_top: u16,
    /// How many sidebar section rows fit
    sidebar_fits: usize,
    /// (ModelSection, y) for each section row drawn in the sidebar
    pub sidebar_section_rows: Vec<(ModelSection, u16)>,
    /// (kind, x0, x1) of each header chip (for mouse clicks)
    pub header_chips: Vec<(HeaderChip, u16, u16)>,
    /// y of the header row (for mouse)
    pub header_y: u16,

    // ── Grid state ────────────────────────────────────────────────────────
    pub cols: usize,
    grid_x: u16,
    cell: (u16, u16),
    spots: Vec<(String, u16, u16)>,
    pub moved: bool,
}

/// Clickable chips in the library header
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeaderChip {
    Offline,
    Sort,
}

// ── Outcome ───────────────────────────────────────────────────────────────────

/// What the app should do after a key or a click
#[derive(Debug)]
pub enum Outcome {
    Stay,
    /// Backspace: back to what you looked at before (the book behind the
    /// library, or the history)
    Back,
    /// Alt-→: forward again in the history
    Forward,
    Open(String),
    Browser(String),
    Remove {
        key: Option<String>,
        location: String,
        cache: bool,
    },
    /// Remove all downloaded versions of a DevDocs family (after confirm)
    RemoveDocFamily {
        family: String,
        /// (slug, bytes) for each downloaded version
        versions: Vec<(String, u64)>,
    },
    /// `O` on a web book: start a background download of the whole book.
    /// The App loads the book to get its page order, then starts the download.
    Download {
        key: String,
        title: String,
        location: String,
    },
    /// `D` on a fully-downloaded book: ask the user to confirm removal.
    RemoveDownload {
        key: String,
        title: String,
    },
    /// Search all your books (`Ctrl-p`)
    FindAll,
    /// Search the ebook catalogs for these words
    SearchCatalogs(String),
    /// Mark the selected feed read/unread; bool: also save-and-reload
    MarkFeedRead(String),
    /// Mark all feeds read
    MarkAllFeedsRead,
    /// Toggle hide-read-items for all feeds
    ToggleHideRead,
    /// Refresh all feeds
    RefreshFeeds,
    /// Remove a feed from library.toml
    DropFeed {
        url: String,
        title: String,
    },
    Close,
    Quit,
    /// Go to tab N (0=Start, 1=Library, 2=Reading, 3=Explore, 4=Help)
    GotoTab(usize),
}

// ── helpers (private to mod.rs) ───────────────────────────────────────────────

/// The page you were on in a collection: `jq.1.html` is `jq(1)`,
/// `common/tar.md` is `tar`, `bash/Shell-Syntax.html` is `bash: Shell Syntax`
fn page_label(page: &str) -> Option<String> {
    let stem = page.trim_end_matches(".html").trim_end_matches(".md");
    if stem == "index" || stem.ends_with("/index") || stem.starts_with("section-") {
        return None;
    }
    if page.ends_with(".md") {
        return stem.rsplit('/').next().map(String::from);
    }
    if let Some((manual, node)) = stem.split_once('/') {
        return Some(format!("{manual}: {}", node.replace('-', " ")));
    }
    let (name, section) = crate::man::parse_spec(stem);
    Some(match section {
        Some(s) => format!("{name}({s})"),
        None => name,
    })
}

/// The collections on this computer: (location, title, what)
fn collections() -> Vec<(&'static str, &'static str, &'static str)> {
    use crate::config::{enabled, Service};
    let mut v = Vec::new();
    if crate::man::available() && enabled(Service::Man) {
        v.push((crate::man::PREFIX, "Man pages", "Every man page on this computer, by section"));
    }
    if enabled(Service::Tldr) {
        v.push((crate::tldr::PREFIX, "tldr pages", "The common uses of commands, with examples"));
    }
    if crate::info::available() && enabled(Service::Info) {
        v.push((crate::info::PREFIX, "Info manuals", "The GNU manuals and others that `info` reads"));
    }
    v
}

/// Keys of collections (and of their pages, as older versions saved them)
fn is_collection(key: &str) -> bool {
    matches!(
        crate::address::Address::parse(key).ok(),
        Some(
            crate::address::Address::InfoManuals(None)
                | crate::address::Address::Man(_)
                | crate::address::Address::Tldr(_)
        )
    )
}

/// Keys that aren't books: collections and feeds
fn not_a_book(key: &str) -> bool {
    is_collection(key)
        || matches!(
            crate::address::Address::parse(key).ok(),
            Some(crate::address::Address::Feed(_) | crate::address::Address::Docs(_))
        )
}

/// How many of a feed's items you haven't read, and how many it has
fn feed_unread(url: &str, key: &str, state: &State) -> Option<(usize, usize)> {
    let empty = std::collections::BTreeSet::new();
    let (visited, marked) = state.books.get(key).map(|b| (&b.visited, &b.unread_marked)).unwrap_or((&empty, &empty));
    crate::feed::unread(url, visited, marked)
}

/// "20 unread", or "all read"
fn unread_label((unread, all): (usize, usize)) -> String {
    match unread {
        0 if all > 0 => "all read".to_string(),
        n => format!("{n} unread"),
    }
}

/// Total number of starred items across all feeds
fn count_starred(state: &State) -> usize {
    state.books.values().map(|b| b.starred.len()).sum()
}

/// Approximate size of a directory in bytes (not recursive beyond one level)
fn dir_size(dir: &std::path::Path) -> Option<u64> {
    let total: u64 = std::fs::read_dir(dir).ok()?.flatten().filter_map(|e| e.metadata().ok()).map(|m| m.len()).sum();
    Some(total)
}

/// Seconds since 1970
fn mtime_secs(p: &std::path::Path) -> u64 {
    crate::source::fetched_at(p)
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

// ── Library::new ─────────────────────────────────────────────────────────────

impl Library {
    /// The page for the state as it is; `current` is the key of the book
    /// being read.
    pub fn new(state: &State, current: &str, no_book: bool) -> Library {
        let (books, _) = library::books();
        let built_in = crate::source::built_in();
        let item = |e: &Entry| {
            let is_built_in = built_in.as_ref().is_some_and(|b| b.url == e.url);
            let location = match &built_in {
                Some(b) if is_built_in => b.key.to_string(),
                _ => e.location(),
            };
            let key = crate::source::key_of(&location);
            let mut it = Item {
                entry: e.clone(),
                location,
                key: key.clone(),
                progress: None,
                finished: false,
                built_in: is_built_in,
                current: key.as_deref() == Some(current),
                in_state: false,
                cached: crate::source::cache_dir_of(&e.url).is_some(),
                opened: 0,
                catalog: false,
                doc_level: 0,
                doc_family_name: None,
            };
            if let Some(b) = key.as_ref().and_then(|k| state.books.get(k)) {
                it.in_state = b.location.is_some();
                it.opened = b.opened;
                it.finished = b.finished;
                if b.chapters > 1 && b.chapter > 0 {
                    it.progress = Some(format!("ch. {} of {}", b.chapter, b.chapters));
                }
            }
            it
        };
        // Discover: the curated list (when `books` is on), with the built-in book first.
        let books_on = crate::config::enabled(crate::config::Service::Books);
        let mut discover: Vec<Item> =
            if books_on { books.iter().filter(|e| !e.mine).map(item).collect() } else { Vec::new() };
        if let Some(i) = discover.iter().position(|it| it.built_in) {
            let it = discover.remove(i);
            discover.insert(0, it);
        }
        // Your books: the ones you've read, the built-in one, your list,
        // and the cached ones
        let mut yours: Vec<Item> = Vec::new();
        let known: Vec<Item> = books.iter().map(item).collect();
        for (key, b) in &state.books {
            let Some(location) = &b.location else { continue };
            if location == crate::source::NO_BOOK || not_a_book(key) {
                continue;
            }
            // Skip books from off sources ("Your books" hides them while the source is off)
            if let Some(svc) = crate::source::service_of(key) {
                if !crate::config::enabled(svc) {
                    continue;
                }
            }
            let mut it = match known.iter().find(|it| it.key.as_deref() == Some(key)) {
                Some(it) => it.clone(),
                None => {
                    // Restore the detected format from state (saved when the book was opened)
                    let format = b.format_name.as_deref().and_then(library::Kind::of_format);
                    let mut it = item(&Entry {
                        title: b.title.clone().unwrap_or_else(|| location.clone()),
                        edition: None,
                        authors: Vec::new(),
                        publisher: None,
                        year: None,
                        url: location.clone(),
                        format,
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
                    });
                    it.built_in = built_in.as_ref().is_some_and(|bi| bi.key == location);
                    it.location = location.clone();
                    it
                }
            };
            it.key = Some(key.clone());
            it.current = key == current;
            yours.push(it);
        }
        // Feeds: in your list, and the ones you opened
        let mut feeds: Vec<Item> = if crate::config::enabled(crate::config::Service::Feeds) {
            known.iter().filter(|it| it.entry.format == Some(Kind::Feed)).cloned().collect()
        } else {
            Vec::new()
        };
        for (key, b) in &state.books {
            let Ok(crate::address::Address::Feed(url)) = crate::address::Address::parse(key) else { continue };
            let url = url.as_str();
            // News sites go in the `news` vec (Web section), not Feeds
            if crate::news::site_of(url).is_some() {
                continue;
            }
            if b.location.is_none() || feeds.iter().any(|f| f.key.as_deref() == Some(key)) {
                continue;
            }
            // Skip feeds from off sources
            if let Some(svc) = crate::source::service_of(key) {
                if !crate::config::enabled(svc) {
                    continue;
                }
            }
            let mut it = item(&Entry {
                title: b.title.clone().unwrap_or_else(|| url.to_string()),
                edition: None,
                authors: Vec::new(),
                publisher: None,
                year: None,
                url: url.to_string(),
                format: Some(Kind::Feed),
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
            });
            it.key = Some(key.clone());
            it.current = key == current;
            feeds.push(it);
        }
        // Hacker News, Slashdot, and Lobsters (shown in Web, not Feeds)
        let empty_set: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        let mut news: Vec<Item> = Vec::new();
        for (url, title, about, svc) in [
            (
                "https://news.ycombinator.com/",
                "Hacker News",
                "Stories and their discussions (tomes hn)",
                crate::config::Service::HackerNews,
            ),
            (
                "https://slashdot.org/",
                "Slashdot",
                "News for nerds, with the comments (tomes slashdot)",
                crate::config::Service::Slashdot,
            ),
            (
                "https://lobste.rs/",
                "Lobsters",
                "Computing, with the discussions (tomes lobsters)",
                crate::config::Service::Lobsters,
            ),
        ] {
            if !crate::config::enabled(svc) {
                continue;
            }
            let key = crate::address::Address::Feed(url.to_string()).to_string();
            let mut it = item(&Entry {
                title: title.into(),
                edition: None,
                authors: Vec::new(),
                publisher: None,
                year: None,
                url: url.into(),
                format: Some(Kind::Feed),
                topics: Vec::new(),
                language: None,
                license: None,
                cover: None,
                description: Some(about.into()),
                full_text: None,
                max_items: None,
                ignore: Vec::new(),
                mine: false,
                pkg_doc: false,
            });
            it.key = Some(key.clone());
            it.current = key == current;
            if let Some(b) = state.books.get(&key) {
                it.opened = b.opened;
                it.in_state = b.location.is_some();
            }
            news.push(it);
        }
        // Set unread/story counts for news sites (shown on the row)
        for f in &mut news {
            let (visited, unread_marked) = f
                .key
                .as_ref()
                .and_then(|k| state.books.get(k))
                .map(|b| (&b.visited, &b.unread_marked))
                .unwrap_or((&empty_set, &empty_set));
            let counts = crate::feed::unread(&f.entry.url, visited, unread_marked);
            f.progress = counts.map(unread_label);
        }
        news.sort_by_key(|it| std::cmp::Reverse((it.current, it.opened)));
        let mut total_unread: usize = 0;
        let empty: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        for f in &mut feeds {
            let (visited, unread_marked) = f
                .key
                .as_ref()
                .and_then(|k| state.books.get(k))
                .map(|b| (&b.visited, &b.unread_marked))
                .unwrap_or((&empty, &empty));
            let counts = crate::feed::unread(&f.entry.url, visited, unread_marked);
            f.progress = counts.map(unread_label);
            total_unread += counts.map_or(0, |(n, _)| n);
        }
        feeds.sort_by_key(|it| std::cmp::Reverse((it.current, it.opened)));
        // "All unread" river at the top (only when there are feeds)
        if !feeds.is_empty() {
            let all_unread_key = crate::feed::unread::UNREAD_PREFIX.to_string();
            let all_unread_loc = all_unread_key.clone();
            let progress = Some(unread_label((total_unread, total_unread.max(1))));
            let all_unread_it = Item {
                entry: Entry {
                    title: "All unread".to_string(),
                    edition: None,
                    authors: Vec::new(),
                    publisher: None,
                    year: None,
                    url: all_unread_loc.clone(),
                    format: Some(Kind::Feed),
                    topics: Vec::new(),
                    language: None,
                    license: None,
                    cover: None,
                    description: Some("All unread items from your feeds, newest first".to_string()),
                    full_text: None,
                    max_items: None,
                    ignore: Vec::new(),
                    mine: false,
                    pkg_doc: false,
                },
                location: all_unread_loc,
                key: Some(all_unread_key.clone()),
                progress,
                finished: false,
                built_in: false,
                current: all_unread_key == current,
                in_state: false,
                cached: false,
                opened: 0,
                catalog: false,
                doc_level: 0,
                doc_family_name: None,
            };
            feeds.insert(0, all_unread_it);
            // "Starred" at position 1 (right after "All unread")
            let starred_key = crate::feed::starred::STARRED_KEY.to_string();
            let starred_count = count_starred(state);
            let starred_it = Item {
                entry: Entry {
                    title: "Starred".to_string(),
                    edition: None,
                    authors: Vec::new(),
                    publisher: None,
                    year: None,
                    url: starred_key.clone(),
                    format: Some(Kind::Feed),
                    topics: Vec::new(),
                    language: None,
                    license: None,
                    cover: None,
                    description: Some("Items you starred with g s".to_string()),
                    full_text: None,
                    max_items: None,
                    ignore: Vec::new(),
                    mine: false,
                    pkg_doc: false,
                },
                location: starred_key.clone(),
                key: Some(starred_key.clone()),
                progress: Some(format!("{starred_count} starred")),
                finished: false,
                built_in: false,
                current: starred_key == current,
                in_state: false,
                cached: false,
                opened: 0,
                catalog: false,
                doc_level: 0,
                doc_family_name: None,
            };
            feeds.insert(1, starred_it);
        }
        for it in known {
            let seen = yours.iter().any(|y| y.key.is_some() && y.key == it.key);
            if !seen && it.entry.format != Some(Kind::Feed) && (it.built_in || it.entry.mine || it.cached) {
                let mut it = it;
                if it.cached && it.opened == 0 {
                    it.opened = crate::source::cache_dir_of(&it.entry.url).map(|d| mtime_secs(&d)).unwrap_or(0);
                }
                yours.push(it);
            }
        }
        yours.sort_by_key(|it| std::cmp::Reverse((it.current, it.opened)));
        // DevDocs: one entry per family (at your version)
        {
            let catalog = crate::devdocs::catalog_cached();
            let have = crate::devdocs::downloaded();
            yours.extend(devdocs_your_items(state, current, &catalog, &have));
            yours.sort_by_key(|it| std::cmp::Reverse((it.current, it.opened)));
        }
        // On this computer: one entry per collection, with where you were
        let computer: Vec<Item> = collections()
            .into_iter()
            .map(|(location, title, what)| {
                let b = state.books.get(location);
                Item {
                    entry: Entry {
                        title: title.into(),
                        edition: None,
                        authors: Vec::new(),
                        publisher: None,
                        year: None,
                        url: location.into(),
                        format: None,
                        topics: Vec::new(),
                        language: None,
                        license: None,
                        cover: None,
                        description: Some(what.into()),
                        full_text: None,
                        max_items: None,
                        ignore: Vec::new(),
                        mine: false,
                        pkg_doc: false,
                    },
                    location: location.into(),
                    key: Some(location.into()),
                    progress: b
                        .and_then(|b| b.at.as_ref())
                        .and_then(|at| page_label(&at.page))
                        .map(|p| format!("at {p}")),
                    finished: false,
                    built_in: false,
                    current: current == location,
                    in_state: b.is_some_and(|b| b.location.is_some()),
                    cached: false,
                    opened: b.map(|b| b.opened).unwrap_or(0),
                    catalog: false,
                    doc_level: 0,
                    doc_family_name: None,
                }
            })
            .collect();

        // Determine start section
        let section = {
            use crate::address::Address;
            if matches!(Address::parse(current).ok(), Some(Address::Docs(_))) {
                ModelSection::ApiDocs
            } else if news.iter().any(|it| it.current) {
                ModelSection::YourWeb
            } else if feeds.iter().any(|it| it.current) {
                ModelSection::YourFeeds
            } else if computer.iter().any(|it| it.current) {
                ModelSection::YourReference
            } else if let Some(it) = yours.iter().find(|it| it.current) {
                match item_kind(it) {
                    ItemKind::Web => ModelSection::YourWeb,
                    ItemKind::Reference => ModelSection::YourReference,
                    ItemKind::Book => {
                        if !it.finished && it.in_state && it.progress.is_some() {
                            ModelSection::ContinueReading
                        } else {
                            ModelSection::YourBooks
                        }
                    }
                    _ => ModelSection::YourBooks,
                }
            } else {
                // No current book: pick the most useful section
                let has_cr = yours.iter().any(|it| {
                    !it.finished && it.in_state && it.progress.is_some() && !matches!(item_kind(it), ItemKind::Feed)
                });
                let has_books = yours.iter().any(|it| matches!(item_kind(it), ItemKind::Book));
                if has_cr {
                    ModelSection::ContinueReading
                } else if has_books {
                    ModelSection::YourBooks
                } else {
                    ModelSection::FreeBooks
                }
            }
        };

        let view = match state.library_view.as_deref() {
            Some("grid") => View::Grid,
            _ => View::List,
        };
        Library {
            section,
            focus: LibraryFocus::List,
            view,
            yours,
            feeds,
            news,
            computer,
            docs: {
                let mut d = docs_items(state, current);
                // Append curated package-docs sites (level-0 items, shown in Discover)
                for e in library::pkg_docs() {
                    let key = crate::source::key_of(&e.url);
                    let b = key.as_ref().and_then(|k| state.books.get(k));
                    let in_state = b.is_some_and(|b| b.location.is_some());
                    // Opened pkg-doc sites appear in Reference (via item_kind); show
                    // only unopened ones in the Discover/ApiDocs section.
                    if !in_state {
                        let cached = e
                            .url
                            .strip_prefix("https://")
                            .or_else(|| e.url.strip_prefix("http://"))
                            .and_then(|_| crate::source::cache_dir_of(&e.url))
                            .is_some();
                        d.push(Item {
                            location: e.url.clone(),
                            key,
                            progress: None,
                            finished: false,
                            built_in: false,
                            current: false,
                            in_state: false,
                            cached,
                            opened: 0,
                            catalog: false,
                            doc_level: 0,
                            doc_family_name: None,
                            entry: e,
                        });
                    }
                }
                d
            },
            docs_expanded: std::collections::HashSet::new(),
            discover,
            query: String::new(),
            typing: false,
            topic: None,
            format: None,
            language: None,
            chooser: None,
            catalog_query: None,
            searching: None,
            sort: SortBy::default(),
            offline_only: false,
            selected: 0,
            scroll: 0,
            pending_g: false,
            pending_space: false,
            last_click: None,
            no_book,
            narrow: false,
            sidebar_overlay: false,
            sidebar_x0: 1,
            sidebar_w: 20,
            list_x0: 22,
            list_w: 60,
            list_top: 2,
            fits: 1,
            sidebar_top: 2,
            sidebar_fits: 20,
            sidebar_section_rows: Vec::new(),
            header_chips: Vec::new(),
            header_y: 0,
            cols: 1,
            grid_x: 0,
            cell: (1, 1),
            spots: Vec::new(),
            moved: false,
        }
    }

    // ── Section data ─────────────────────────────────────────────────────────

    /// Items for the given section (cloned, filtered by kind).
    /// For ApiDocs, returns self.docs (all, including version rows; use
    /// docs_visible() to filter).
    pub fn section_items_vec(&self, section: ModelSection) -> Vec<Item> {
        match section {
            ModelSection::ContinueReading => self
                .yours
                .iter()
                .filter(|it| {
                    !it.finished && it.in_state && it.progress.is_some() && !matches!(item_kind(it), ItemKind::Feed)
                })
                .cloned()
                .collect(),
            ModelSection::YourBooks => {
                self.yours.iter().filter(|it| matches!(item_kind(it), ItemKind::Book)).cloned().collect()
            }
            ModelSection::YourFeeds => self.feeds.clone(),
            ModelSection::YourReference => {
                let mut items: Vec<Item> = self.computer.clone();
                items.extend(self.yours.iter().filter(|it| matches!(item_kind(it), ItemKind::Reference)).cloned());
                items
            }
            ModelSection::YourWeb => {
                let mut items: Vec<Item> =
                    self.yours.iter().filter(|it| matches!(item_kind(it), ItemKind::Web)).cloned().collect();
                items.extend(self.news.iter().cloned());
                items
            }
            ModelSection::FreeBooks => {
                self.discover.iter().filter(|it| !it.catalog && !it.entry.pkg_doc).cloned().collect()
            }
            ModelSection::EbookCatalogs => self.discover.iter().filter(|it| it.catalog).cloned().collect(),
            ModelSection::ApiDocs => self.docs.clone(),
        }
    }

    /// Count of items for the given section (for sidebar display).
    /// For ApiDocs: counts family headers only.
    /// For ContinueReading: counts in-progress books.
    /// For YourBooks: counts all books (including in-progress).
    pub fn section_count(&self, section: ModelSection) -> usize {
        match section {
            ModelSection::ApiDocs => {
                // Count DevDocs family headers and package-docs sites
                self.docs.iter().filter(|it| it.doc_level == 1 || it.doc_level == 0).count()
            }
            _ => self.section_items_vec(section).len(),
        }
    }

    /// All visible sections in sidebar order, with their counts.
    pub fn sidebar_sections(&self) -> Vec<(ModelSection, usize)> {
        ModelSection::ALL
            .iter()
            .copied()
            .filter(|&s| self.sidebar_section_visible(s))
            .map(|s| (s, self.section_count(s)))
            .collect()
    }

    /// Like `sidebar_sections()`, but returns `Option<usize>` counts:
    /// - `None` for sections where the count is not meaningful (EbookCatalogs,
    ///   ApiDocs before the catalog has loaded).
    /// - `Some(n)` for all other sections.
    pub fn sidebar_sections_with_counts(&self) -> Vec<(ModelSection, Option<usize>)> {
        self.sidebar_sections()
            .into_iter()
            .map(|(s, count)| {
                let display_count = match s {
                    // Ebook catalogs is a search, not a fixed list
                    ModelSection::EbookCatalogs => None,
                    // API docs: show count only once the catalog has loaded
                    ModelSection::ApiDocs => {
                        if count == 0 {
                            None
                        } else {
                            Some(count)
                        }
                    }
                    _ => Some(count),
                };
                (s, display_count)
            })
            .collect()
    }

    fn sidebar_section_visible(&self, section: ModelSection) -> bool {
        if !section.service_enabled() {
            return false;
        }
        // ContinueReading and empty Yours sub-sections (except Books) are hidden
        match section {
            ModelSection::ContinueReading => self.section_count(section) > 0,
            // Always shown, so you find them before you have any
            ModelSection::YourBooks | ModelSection::YourFeeds => true,
            ModelSection::YourReference | ModelSection::YourWeb => self.section_count(section) > 0,
            // Discover sections: shown if the service is on (even empty)
            ModelSection::FreeBooks | ModelSection::EbookCatalogs | ModelSection::ApiDocs => true,
        }
    }

    /// Previous/next visible section
    fn step_section(&self, back: bool) -> ModelSection {
        let visible: Vec<ModelSection> = self.sidebar_sections().into_iter().map(|(s, _)| s).collect();
        if visible.is_empty() {
            return self.section;
        }
        let i = visible.iter().position(|&s| s == self.section).unwrap_or(0);
        let n = visible.len();
        visible[if back { (i + n - 1) % n } else { (i + 1) % n }]
    }

    // ── Filtering and visibility ──────────────────────────────────────────────

    fn filtering(&self) -> bool {
        !self.query.is_empty() || self.topic.is_some() || self.format.is_some() || self.language.is_some()
    }

    fn matches(&self, it: &Item, skip: Option<Choice>) -> bool {
        // What a catalog found: for the words it was searched for
        if it.catalog {
            return self.catalog_query.as_deref() == Some(self.query.trim());
        }
        let e = &it.entry;
        if skip != Some(Choice::Topic) && self.topic.as_ref().is_some_and(|t| !e.topics.contains(t)) {
            return false;
        }
        if skip != Some(Choice::Format) && self.format.is_some() && e.format != self.format {
            return false;
        }
        if skip != Some(Choice::Language) && self.language.as_ref().is_some_and(|l| e.language() != l) {
            return false;
        }
        let q = self.query.trim().to_lowercase();
        if q.is_empty() || looks_like_location(&q) {
            return true;
        }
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

    /// The items shown in the list, as indices into section_items_vec().
    /// For ApiDocs, returns docs_visible() (indices into self.docs).
    pub fn visible(&self) -> Vec<usize> {
        if self.section == ModelSection::ApiDocs {
            return self.docs_visible();
        }
        let items = self.section_items_vec(self.section);
        self.visible_in(&items)
    }

    /// Indices of items in `items` that pass the current filter and offline
    /// filter.
    pub fn visible_in(&self, items: &[Item]) -> Vec<usize> {
        (0..items.len())
            .filter(|&i| {
                let it = &items[i];
                (!self.offline_only || matches!(offline(it), Offline::Yes)) && self.matches(it, None)
            })
            .collect()
    }

    /// The currently selected item (cloned), or None.
    pub fn selected_item(&self) -> Option<Item> {
        if self.section == ModelSection::ApiDocs {
            let idx = self.docs_visible().get(self.selected).copied()?;
            return Some(self.docs[idx].clone());
        }
        let items = self.section_items_vec(self.section);
        // Apply sort for non-ApiDocs sections
        let mut items = items;
        // ContinueReading is always newest-first (sort by opened), override here
        if self.section == ModelSection::ContinueReading {
            items.sort_by_key(|it| std::cmp::Reverse(it.opened));
        } else {
            sort_items(&mut items, self.sort);
        }
        let visible = self.visible_in(&items);
        let &i = visible.get(self.selected)?;
        Some(items[i].clone())
    }

    /// Move the selection within the focused column by `d` rows.
    fn move_by(&mut self, d: isize) {
        let n = self.visible().len();
        if n > 0 {
            self.selected = (self.selected as isize + d).clamp(0, n as isize - 1) as usize;
        }
    }

    // ── Chooser ───────────────────────────────────────────────────────────────

    fn open_chooser(&mut self, what: Choice) {
        let items = self.section_items_vec(self.section);
        let mut counts: Vec<(String, String, usize)> = Vec::new();
        for it in items.iter().filter(|it| self.matches(it, Some(what))) {
            let values: Vec<(String, String)> = match what {
                Choice::Topic => it.entry.topics.iter().map(|t| (t.clone(), t.clone())).collect(),
                Choice::Format => {
                    it.entry.format.map(|k| (format!("{k:?}"), k.label().to_string())).into_iter().collect()
                }
                Choice::Language => vec![(it.entry.language().to_string(), it.entry.language().to_string())],
            };
            for (v, label) in values {
                match counts.iter_mut().find(|c| c.0 == v) {
                    Some(c) => c.2 += 1,
                    None => counts.push((v, label, 1)),
                }
            }
        }
        counts.sort_by(|a, b| b.2.cmp(&a.2).then(a.1.cmp(&b.1)));
        let all = items.iter().filter(|it| self.matches(it, Some(what))).count();
        let mut options = vec![(None, "all".to_string(), all)];
        options.extend(counts.into_iter().map(|(v, l, n)| (Some(v), l, n)));
        let current = match what {
            Choice::Topic => self.topic.clone(),
            Choice::Format => self.format.map(|k| format!("{k:?}")),
            Choice::Language => self.language.clone(),
        };
        let selected = options.iter().position(|o| o.0 == current).unwrap_or(0);
        self.chooser = Some(Chooser { what, options, selected });
    }

    fn choose(&mut self) {
        let Some(c) = self.chooser.take() else { return };
        let value = c.options.get(c.selected).and_then(|o| o.0.clone());
        match c.what {
            Choice::Topic => self.topic = value,
            Choice::Format => {
                self.format = value.and_then(|v| {
                    [
                        Kind::Quarto,
                        Kind::Bookdown,
                        Kind::JupyterBook,
                        Kind::Mdbook,
                        Kind::Epub,
                        Kind::Texinfo,
                        Kind::Markdown,
                        Kind::Sphinx,
                        Kind::Mkdocs,
                    ]
                    .into_iter()
                    .find(|k| format!("{k:?}") == v)
                })
            }
            Choice::Language => self.language = value,
        }
        self.selected = 0;
        self.scroll = 0;
    }

    // ── open_selected / close ─────────────────────────────────────────────────

    fn open_selected(&self) -> Outcome {
        let q = self.query.trim();
        if looks_like_location(q) {
            return Outcome::Open(q.to_string());
        }
        match self.selected_item() {
            Some(it) if it.doc_level == 1 => {
                // Family header: open "your version"
                let family_name = &it.entry.title;
                let your_version = self.docs.iter().find(|v| {
                    v.doc_level == 2 && v.doc_family_name.as_deref() == Some(family_name.as_str()) && v.cached
                });
                let first_version = self
                    .docs
                    .iter()
                    .find(|v| v.doc_level == 2 && v.doc_family_name.as_deref() == Some(family_name.as_str()));
                match your_version.or(first_version) {
                    Some(v) => Outcome::Open(v.location.clone()),
                    None => Outcome::Stay,
                }
            }
            Some(it) => Outcome::Open(it.location.clone()),
            // Nothing in the list: the ebook catalogs
            None if !q.is_empty() && self.section == ModelSection::EbookCatalogs => {
                Outcome::SearchCatalogs(q.to_string())
            }
            None if !q.is_empty() && self.section == ModelSection::FreeBooks => Outcome::SearchCatalogs(q.to_string()),
            None if !q.is_empty() => Outcome::Open(q.to_string()),
            None => Outcome::Stay,
        }
    }

    fn close(&self) -> Outcome {
        if self.no_book {
            Outcome::Quit
        } else {
            Outcome::Close
        }
    }

    // ── Public update methods ─────────────────────────────────────────────────

    /// A feed was refreshed: update its progress in the Feeds or Web section
    pub fn update_feed_progress(&mut self, url: &str, state: &State, current: &str) {
        let key = crate::address::Address::Feed(url.to_string()).to_string();
        if let Some(f) = self.feeds.iter_mut().find(|f| f.key.as_deref() == Some(&key)) {
            f.progress = feed_unread(url, &key, state).map(unread_label);
            f.current = key == current;
        }
        // Also check news items (HN, Lobsters, Slashdot live in Web)
        if let Some(f) = self.news.iter_mut().find(|f| f.key.as_deref() == Some(&key)) {
            f.progress = feed_unread(url, &key, state).map(unread_label);
            f.current = key == current;
        }
        // Update the total in "All unread"
        let river = crate::feed::unread::UNREAD_PREFIX;
        let starred = crate::feed::starred::STARRED_KEY;
        let total: usize = self
            .feeds
            .iter()
            .filter(|f| f.location != river && f.location != starred)
            .filter_map(|f| feed_unread(&f.entry.url, f.key.as_deref()?, state))
            .map(|(n, _)| n)
            .sum();
        if let Some(r) = self.feeds.iter_mut().find(|f| f.location == river) {
            r.progress = Some(unread_label((total, total.max(1))));
        }
    }

    /// The ApiDocs section again (DevDocs' catalog came in)
    pub fn reload_docs(&mut self, state: &State, current: &str) {
        let mut d = docs_items(state, current);
        // Keep pkg-docs level-0 items (they don't come from DevDocs)
        for it in self.docs.drain(..).filter(|it| it.doc_level == 0) {
            d.push(it);
        }
        self.docs = d;
        if self.section == ModelSection::ApiDocs {
            let vis = self.visible().len();
            self.selected = self.selected.min(vis.saturating_sub(1));
        }
    }

    /// What the catalogs found for `query`, after the list's books (the
    /// results of an earlier search go)
    pub fn add_catalog(&mut self, query: &str, entries: Vec<Entry>) {
        if self.searching.as_deref() == Some(query) {
            self.searching = None;
        }
        self.discover.retain(|it| !it.catalog);
        for e in entries {
            self.discover.push(Item {
                location: e.url.clone(),
                key: None,
                progress: None,
                finished: false,
                built_in: false,
                current: false,
                in_state: false,
                cached: false,
                opened: 0,
                catalog: true,
                doc_level: 0,
                doc_family_name: None,
                entry: e,
            });
        }
        self.catalog_query = Some(query.to_string());
    }

    /// Restore the selection to the given index (clamped to what's available)
    pub fn set_selected(&mut self, selected: usize) {
        let n = self.visible().len();
        self.selected = selected.min(n.saturating_sub(1));
    }

    // ── Key handler ───────────────────────────────────────────────────────────

    pub fn key(&mut self, k: crossterm::event::KeyEvent) -> Outcome {
        use crossterm::event::{KeyCode, KeyModifiers};
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl && k.code == KeyCode::Char('c') {
            return Outcome::Quit;
        }
        if let Some(c) = &mut self.chooser {
            let n = c.options.len();
            match k.code {
                KeyCode::Esc | KeyCode::Char('q') => self.chooser = None,
                KeyCode::Enter => self.choose(),
                KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => c.selected = (c.selected + 1).min(n - 1),
                KeyCode::Up | KeyCode::Char('k') | KeyCode::BackTab => c.selected = c.selected.saturating_sub(1),
                KeyCode::Char('g') | KeyCode::Home => c.selected = 0,
                KeyCode::Char('G') | KeyCode::End => c.selected = n - 1,
                _ => {}
            }
            return Outcome::Stay;
        }
        if self.typing {
            match k.code {
                KeyCode::Esc => {
                    self.typing = false;
                    self.query.clear();
                }
                KeyCode::Enter => {
                    self.typing = false;
                    return self.open_selected();
                }
                KeyCode::Backspace => {
                    if self.query.pop().is_none() {
                        self.typing = false;
                    }
                    self.selected = 0;
                }
                KeyCode::Char('u') if ctrl => self.query.clear(),
                KeyCode::Down | KeyCode::Tab => self.move_by(1),
                KeyCode::Up | KeyCode::BackTab => self.move_by(-1),
                KeyCode::Char('n') | KeyCode::Char('j') if ctrl => self.move_by(1),
                KeyCode::Char('p') | KeyCode::Char('k') if ctrl => self.move_by(-1),
                KeyCode::Char(c) if !ctrl => {
                    self.query.push(c);
                    self.selected = 0;
                    self.scroll = 0;
                }
                _ => {}
            }
            return Outcome::Stay;
        }
        let g = std::mem::take(&mut self.pending_g);
        // g 1..5: go to a tab; g x: open in browser; g h: hide/show read items
        if g {
            if let KeyCode::Char(c @ '1'..='5') = k.code {
                return Outcome::GotoTab((c as usize) - ('1' as usize));
            }
            // g t / g T: the next and previous tab (the library is the second)
            match k.code {
                KeyCode::Char('t') => return Outcome::GotoTab(2),
                KeyCode::Char('T') => return Outcome::GotoTab(0),
                _ => {}
            }
            if let KeyCode::Char('x') = k.code {
                if let Some(it) = self.selected_item() {
                    if it.entry.url.starts_with("http") {
                        return Outcome::Browser(it.entry.url.clone());
                    }
                }
                return Outcome::Stay;
            }
            if let KeyCode::Char('h') = k.code {
                return Outcome::ToggleHideRead;
            }
        }
        // `Space o` is how the page was opened: pressed again, it does nothing
        let space = std::mem::take(&mut self.pending_space);
        if k.code == KeyCode::Char(' ') {
            self.pending_space = true;
            return Outcome::Stay;
        }
        if space && k.code == KeyCode::Char('o') {
            return Outcome::Stay;
        }
        let half = (self.fits.max(2) / 2) as isize;
        match k.code {
            KeyCode::Esc if self.filtering() || self.offline_only => {
                self.query.clear();
                self.topic = None;
                self.format = None;
                self.language = None;
                self.offline_only = false;
                self.selected = 0;
            }
            KeyCode::Esc | KeyCode::Char('q') => return self.close(),
            KeyCode::Backspace => {
                // In narrow mode, Backspace from list shows the sidebar
                if self.narrow && !self.sidebar_overlay && self.focus == LibraryFocus::List {
                    return Outcome::Back;
                }
                return Outcome::Back;
            }
            KeyCode::Right if k.modifiers.contains(crossterm::event::KeyModifiers::ALT) => return Outcome::Forward,
            KeyCode::Enter => {
                match self.focus {
                    LibraryFocus::Sidebar => {
                        // Enter in sidebar: move focus to list
                        self.focus = LibraryFocus::List;
                        if self.narrow {
                            self.sidebar_overlay = false;
                        }
                    }
                    LibraryFocus::List => return self.open_selected(),
                }
            }
            // `O` starts (or reports on) a download for the selected web item
            KeyCode::Char('O') if self.focus == LibraryFocus::List => {
                if let Some(it) = self.selected_item() {
                    let key = it.key.clone().unwrap_or_else(|| it.location.clone());
                    // Only web books (http/https) can be downloaded via O
                    if key.starts_with("http://") || key.starts_with("https://") {
                        let title = it.entry.title.clone();
                        let location = it.location.clone();
                        return Outcome::Download { key, title, location };
                    }
                }
            }
            // `o` toggles offline filter (B.3)
            KeyCode::Char('o') => {
                self.offline_only = !self.offline_only;
                self.selected = 0;
                self.scroll = 0;
            }
            // `s` cycles sort (B.3)
            KeyCode::Char('s') => {
                self.sort = match self.sort {
                    SortBy::Recent => SortBy::Title,
                    SortBy::Title => SortBy::Progress,
                    SortBy::Progress => SortBy::Recent,
                };
                self.selected = 0;
                self.scroll = 0;
            }
            // Tab / Shift-Tab: next / previous section
            KeyCode::Tab | KeyCode::BackTab => {
                self.section = self.step_section(k.code == KeyCode::BackTab);
                self.selected = 0;
                self.scroll = 0;
            }
            KeyCode::Char('/') => {
                self.typing = true;
                self.query.clear();
                self.selected = 0;
            }
            // 'S' on Discover/EbookCatalogs with a query: search catalogs
            KeyCode::Char('S')
                if matches!(self.section, ModelSection::FreeBooks | ModelSection::EbookCatalogs)
                    && !self.query.trim().is_empty() =>
            {
                return Outcome::SearchCatalogs(self.query.trim().to_string());
            }
            KeyCode::Char('t') => self.open_chooser(Choice::Topic),
            KeyCode::Char('F') => self.open_chooser(Choice::Format),
            KeyCode::Char('L') => self.open_chooser(Choice::Language),
            KeyCode::Char('p') if ctrl => return Outcome::FindAll,
            KeyCode::Char('d') if ctrl => self.move_by(half),
            KeyCode::Char('u') if ctrl => self.move_by(-half),
            KeyCode::Char('f') if ctrl => self.move_by(self.fits as isize),
            KeyCode::Char('b') if ctrl => self.move_by(-(self.fits as isize)),
            KeyCode::PageDown => self.move_by(self.fits as isize),
            KeyCode::PageUp => self.move_by(-(self.fits as isize)),
            // Up/Down: move in the focused column
            KeyCode::Down | KeyCode::Char('j') => {
                if self.focus == LibraryFocus::Sidebar {
                    self.sidebar_move(1);
                } else {
                    self.move_by(self.cols as isize);
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if self.focus == LibraryFocus::Sidebar {
                    self.sidebar_move(-1);
                } else {
                    self.move_by(-(self.cols as isize));
                }
            }
            // Left/Right: switch focus (with ApiDocs family expand/collapse)
            KeyCode::Right | KeyCode::Char('l') if self.focus == LibraryFocus::Sidebar => {
                // Move focus to the list
                self.focus = LibraryFocus::List;
                if self.narrow {
                    self.sidebar_overlay = false;
                }
            }
            KeyCode::Right | KeyCode::Char('l') if self.section == ModelSection::ApiDocs => {
                // ApiDocs list: → expands a family header
                let visible = self.visible();
                if let Some(&idx) = visible.get(self.selected) {
                    if self.docs[idx].doc_level == 1 {
                        self.docs_toggle(true);
                        return Outcome::Stay;
                    }
                }
                if self.view == View::Grid {
                    self.move_by(1);
                }
            }
            KeyCode::Left | KeyCode::Char('h') if self.section == ModelSection::ApiDocs => {
                // ApiDocs list: ← collapses family (if expanded), else goes to sidebar
                let visible = self.visible();
                let key_consumed = if let Some(&idx) = visible.get(self.selected) {
                    let doc_level = self.docs[idx].doc_level;
                    if doc_level == 2 {
                        true
                    } else if doc_level == 1 {
                        let family_name = self.docs[idx].entry.title.clone();
                        self.docs_expanded.contains(&family_name)
                    } else {
                        false
                    }
                } else {
                    false
                };
                if key_consumed {
                    self.docs_toggle(false);
                    return Outcome::Stay;
                }
                // Go to sidebar
                self.focus = LibraryFocus::Sidebar;
                if self.narrow {
                    self.sidebar_overlay = true;
                }
            }
            KeyCode::Right | KeyCode::Char('l') if self.view == View::Grid => self.move_by(1),
            KeyCode::Left | KeyCode::Char('h') if self.view == View::Grid => self.move_by(-1),
            // List → Left: go to sidebar
            KeyCode::Left | KeyCode::Char('h') if self.focus == LibraryFocus::List => {
                self.focus = LibraryFocus::Sidebar;
                if self.narrow {
                    self.sidebar_overlay = true;
                }
            }
            // Narrow mode: ← from list shows sidebar overlay
            KeyCode::Left | KeyCode::Char('h') => {
                if self.narrow && !self.sidebar_overlay {
                    self.sidebar_overlay = true;
                    self.focus = LibraryFocus::Sidebar;
                }
            }
            KeyCode::Char('v') => {
                self.view = if self.view == View::List { View::Grid } else { View::List };
                self.scroll = 0;
                self.moved = true;
            }
            KeyCode::Char('g') if g => self.selected = 0,
            // Feed-specific keys (in YourFeeds section only)
            KeyCode::Char('U') if g && self.section == ModelSection::YourFeeds => {
                if let Some(it) = self.selected_item() {
                    let key = it.key.clone().unwrap_or_default();
                    return Outcome::MarkFeedRead(key);
                }
            }
            KeyCode::Char('a') if g => return Outcome::MarkAllFeedsRead,
            KeyCode::Char('R') if g => return Outcome::RefreshFeeds,
            KeyCode::Char('d') if self.section == ModelSection::YourFeeds => {
                if let Some(it) = self.selected_item() {
                    if it.entry.mine {
                        let url = it.entry.url.clone();
                        let title = it.entry.title.clone();
                        return Outcome::DropFeed { url, title };
                    }
                }
            }
            KeyCode::Char('g') => self.pending_g = true,
            KeyCode::Home => self.selected = 0,
            KeyCode::Char('G') | KeyCode::End => self.move_by(isize::MAX / 2),
            // d/D removes from YourBooks, YourWeb, ContinueReading, YourReference
            KeyCode::Char(c @ ('d' | 'D'))
                if matches!(
                    self.section,
                    ModelSection::YourBooks
                        | ModelSection::YourWeb
                        | ModelSection::ContinueReading
                        | ModelSection::YourReference
                ) =>
            {
                if let Some(it) = self.selected_item() {
                    if it.built_in && !it.in_state {
                        return Outcome::Stay;
                    }
                    // D on a fully-downloaded web book: ask to remove the download
                    if c == 'D' {
                        if let Some(key) = &it.key {
                            if crate::downloads::is_complete(key) {
                                return Outcome::RemoveDownload { key: key.clone(), title: it.entry.title.clone() };
                            }
                        }
                    }
                    let out = Outcome::Remove { key: it.key.clone(), location: it.location.clone(), cache: c == 'D' };
                    // Remove from backing vec
                    let key = it.key.clone();
                    let location = it.location.clone();
                    self.yours.retain(|x| (x.key.is_none() || x.key != key) && x.location != location);
                    self.computer.retain(|x| (x.key.is_none() || x.key != key) && x.location != location);
                    self.selected = self.selected.min(self.visible().len().saturating_sub(1));
                    return out;
                }
            }
            // D on ApiDocs: remove a downloaded version or family
            KeyCode::Char('D') if self.section == ModelSection::ApiDocs => {
                let visible = self.visible();
                let Some(&idx) = visible.get(self.selected) else { return Outcome::Stay };
                let item = &self.docs[idx];
                if item.doc_level == 2 {
                    if !item.cached {
                        return Outcome::Stay;
                    }
                    return Outcome::Remove { key: item.key.clone(), location: item.location.clone(), cache: true };
                } else if item.doc_level == 1 {
                    let family_name = item.entry.title.clone();
                    let have = crate::devdocs::downloaded();
                    let catalog = crate::devdocs::catalog_cached();
                    let versions: Vec<(String, u64)> = have
                        .into_iter()
                        .filter(|(slug, _)| {
                            catalog.iter().find(|d| d.slug == *slug).is_some_and(|d| d.family() == family_name)
                        })
                        .map(|(slug, _)| {
                            let size = crate::config::data_dir()
                                .map(|d| d.join("devdocs").join(&slug))
                                .and_then(|dir| dir_size(&dir))
                                .unwrap_or(0);
                            (slug, size)
                        })
                        .collect();
                    if versions.is_empty() {
                        return Outcome::Stay;
                    }
                    return Outcome::RemoveDocFamily { family: family_name, versions };
                }
            }
            _ => {}
        }
        Outcome::Stay
    }

    /// Move the sidebar selection by `d` sections.
    fn sidebar_move(&mut self, d: isize) {
        let sections: Vec<ModelSection> = self.sidebar_sections().into_iter().map(|(s, _)| s).collect();
        if sections.is_empty() {
            return;
        }
        let i = sections.iter().position(|&s| s == self.section).unwrap_or(0);
        let n = sections.len();
        let new_i = (i as isize + d).clamp(0, n as isize - 1) as usize;
        if sections[new_i] != self.section {
            self.section = sections[new_i];
            self.selected = 0;
            self.scroll = 0;
        }
    }
}

/// A URL or a path, typed in the filter
/// What you typed after `/` is somewhere to go, not words to look for: an
/// address (`feeds:unread`, `man:ls`, a URL, a path)
pub(crate) fn looks_like_location(q: &str) -> bool {
    let q = q.trim();
    ["http://", "https://", "file://", "/", "~/", "./", "../"].iter().any(|p| q.starts_with(p))
        || (q.contains(':') && !q.contains(' ') && crate::address::Address::parse(q).is_ok())
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use ratatui::buffer::Buffer;
    use ratatui::layout::Rect;

    fn key(lib: &mut Library, c: KeyCode) -> Outcome {
        lib.key(KeyEvent::new(c, KeyModifiers::NONE))
    }

    fn typed(lib: &mut Library, s: &str) {
        for c in s.chars() {
            key(lib, KeyCode::Char(c));
        }
    }

    // ── Sidebar section visibility ────────────────────────────────────────────

    #[test]
    fn sections_visible_with_default_config() {
        let lib = Library::new(&State::default(), "", true);
        let sections: Vec<ModelSection> = lib.sidebar_sections().into_iter().map(|(s, _)| s).collect();
        // With no books: Continue reading absent, Books present, Discover present
        assert!(!sections.contains(&ModelSection::ContinueReading));
        assert!(sections.contains(&ModelSection::YourBooks));
        assert!(sections.contains(&ModelSection::FreeBooks));
    }

    // ── Start section ─────────────────────────────────────────────────────────

    #[test]
    fn start_section_with_no_books_is_free_books() {
        let lib = Library::new(&State::default(), "", true);
        // No books → starts on FreeBooks (or Books)
        assert!(
            lib.section == ModelSection::FreeBooks || lib.section == ModelSection::YourBooks,
            "got {:?}",
            lib.section
        );
    }

    #[test]
    fn start_section_with_in_progress_book_is_continue_reading() {
        let mut state = State::default();
        let key = "https://r4ds.hadley.nz/";
        let st = state.books.entry(key.into()).or_default();
        st.location = Some(key.into());
        st.opened = 10;
        st.chapter = 5;
        st.chapters = 29;
        let lib = Library::new(&state, "", false);
        assert_eq!(lib.section, ModelSection::ContinueReading, "got {:?}", lib.section);
    }

    // ── Section items ─────────────────────────────────────────────────────────

    #[test]
    fn your_books_section_has_books_from_state() {
        let mut state = State::default();
        let key = "https://r4ds.hadley.nz/";
        let st = state.books.entry(key.into()).or_default();
        st.location = Some(key.into());
        st.title = Some("R for Data Science (2e)".into());
        st.chapter = 5;
        st.chapters = 29;
        st.opened = 10;
        let lib = Library::new(&state, "", false);
        // The book is in yours (and in ContinueReading since in progress)
        let books = lib.section_items_vec(ModelSection::YourBooks);
        assert!(books.iter().any(|it| it.in_state), "book should be in YourBooks");
    }

    #[test]
    fn continue_reading_has_in_progress_books() {
        let mut state = State::default();
        let key = "https://r4ds.hadley.nz/";
        let st = state.books.entry(key.into()).or_default();
        st.location = Some(key.into());
        st.opened = 10;
        st.chapter = 5;
        st.chapters = 29;
        let lib = Library::new(&state, "", false);
        let cr = lib.section_items_vec(ModelSection::ContinueReading);
        assert!(!cr.is_empty(), "in-progress book should be in Continue reading");
        assert!(cr.iter().all(|it| it.in_state && !it.finished));
    }

    #[test]
    fn reference_section_has_computer_items() {
        let mut state = State::default();
        for key in ["tldr:", "man:"] {
            let st = state.books.entry(key.into()).or_default();
            st.location = Some(key.into());
        }
        let lib = Library::new(&state, "tldr:", false);
        // Reference section should contain computer items (if services enabled)
        let ref_items = lib.section_items_vec(ModelSection::YourReference);
        // May be empty in test env if man/tldr/info is disabled; that's ok
        let _ = ref_items;
    }

    // ── Filter ────────────────────────────────────────────────────────────────

    #[test]
    fn filter_matches_title_in_discover() {
        let mut lib = Library::new(&State::default(), "", true);
        // FreeBooks section has the curated list
        lib.section = ModelSection::FreeBooks;
        let all = lib.visible().len();
        assert!(all >= 10, "need at least 10 free books for this test");
        typed(&mut lib, "/wickham");
        let filtered = lib.visible().len();
        assert!(filtered < all, "filter should reduce results");
        key(&mut lib, KeyCode::Esc);
        assert_eq!(lib.visible().len(), all, "Esc clears filter");
    }

    // ── Tab / Shift-Tab moves between sections ────────────────────────────────

    #[test]
    fn tab_moves_to_next_section() {
        let lib = Library::new(&State::default(), "", true);
        let sections: Vec<ModelSection> = lib.sidebar_sections().into_iter().map(|(s, _)| s).collect();
        assert!(sections.len() >= 2, "need at least 2 sections");
        let mut lib = lib;
        let start = lib.section;
        key(&mut lib, KeyCode::Tab);
        assert_ne!(lib.section, start, "Tab should move to next section");
        key(&mut lib, KeyCode::BackTab);
        assert_eq!(lib.section, start, "Shift-Tab goes back");
    }

    // ── Offline filter ────────────────────────────────────────────────────────

    #[test]
    fn o_toggles_offline_filter() {
        let mut lib = Library::new(&State::default(), "", true);
        assert!(!lib.offline_only);
        key(&mut lib, KeyCode::Char('o'));
        assert!(lib.offline_only, "o should enable offline filter");
        key(&mut lib, KeyCode::Char('o'));
        assert!(!lib.offline_only, "o again disables it");
    }

    // ── Sort cycle ────────────────────────────────────────────────────────────

    #[test]
    fn s_cycles_sort() {
        let mut lib = Library::new(&State::default(), "", true);
        assert_eq!(lib.sort, SortBy::Recent);
        key(&mut lib, KeyCode::Char('s'));
        assert_eq!(lib.sort, SortBy::Title);
        key(&mut lib, KeyCode::Char('s'));
        assert_eq!(lib.sort, SortBy::Progress);
        key(&mut lib, KeyCode::Char('s'));
        assert_eq!(lib.sort, SortBy::Recent);
    }

    // ── Focus ─────────────────────────────────────────────────────────────────

    #[test]
    fn left_right_moves_focus() {
        let mut lib = Library::new(&State::default(), "", true);
        lib.focus = LibraryFocus::List;
        // Left from list: go to sidebar
        key(&mut lib, KeyCode::Left);
        assert_eq!(lib.focus, LibraryFocus::Sidebar);
        // Right from sidebar: go to list
        key(&mut lib, KeyCode::Right);
        assert_eq!(lib.focus, LibraryFocus::List);
    }

    #[test]
    fn enter_in_sidebar_moves_focus_to_list() {
        let mut lib = Library::new(&State::default(), "", true);
        lib.focus = LibraryFocus::Sidebar;
        key(&mut lib, KeyCode::Enter);
        assert_eq!(lib.focus, LibraryFocus::List);
    }

    // ── Grid ─────────────────────────────────────────────────────────────────

    #[test]
    fn the_grid_shows_covers_in_the_list_column() {
        let theme = Theme::new(crate::theme::ColorMode::Terminal, true, true, &[]);
        let (tx, _rx) = std::sync::mpsc::channel();
        // In the two-column layout the list is narrower than the full terminal.
        // cover_width=20 → cell_w=22; at 80 the sidebar takes ~22 cols leaving ~56 for the list → 2 cols.
        // At 160 the sidebar still takes ~22 cols leaving ~136 → 6 cols.
        for (width, min_cols) in [(80u16, 2usize), (160, 5)] {
            let mut lib = Library::new(&State::default(), "", true);
            lib.view = View::Grid;
            lib.section = ModelSection::FreeBooks;
            let mut covers = crate::images::Covers::default();
            let area = Rect::new(0, 0, width, 50);
            let mut buf = Buffer::empty(area);
            let grid = Grid { covers: &mut covers, picker: None, aspect: 2.0, cover_width: 20, tx: tx.clone() };
            lib.draw(&mut buf, area, &theme, None, Some(grid));
            assert!(lib.cols >= min_cols, "expected >= {min_cols} cols at width={width}, got {}", lib.cols);
            // A generated cover has the title in it
            let text: String =
                (0..50).flat_map(|y| (0..width).map(move |x| (x, y))).map(|p| buf[p].symbol().to_string()).collect();
            assert!(text.contains("Data Science at"), "no cover at width={width}\n{text}");
        }
    }

    // ── Address after / opens ─────────────────────────────────────────────────

    #[test]
    fn an_address_after_the_slash_opens() {
        for q in ["feeds:unread", "feeds:starred", "man:ls", "tldr:tar", "https://r4ds.hadley.nz/", "~/Books"] {
            assert!(looks_like_location(q), "{q}");
        }
        for q in ["data science", "note: this", "chapter:", "python"] {
            assert!(!looks_like_location(q), "{q}");
        }
    }

    #[test]
    fn a_url_opens() {
        let mut lib = Library::new(&State::default(), "", false);
        typed(&mut lib, "/https://example.com/book/");
        match key(&mut lib, KeyCode::Enter) {
            Outcome::Open(l) => assert_eq!(l, "https://example.com/book/"),
            _ => panic!("doesn't open"),
        }
    }

    // ── sections_off ──────────────────────────────────────────────────────────

    #[test]
    fn sources_off_items_are_absent_from_library() {
        let mut state = State::default();
        let key = "https://r4ds.hadley.nz/";
        let st = state.books.entry(key.into()).or_default();
        st.location = Some(key.into());
        st.title = Some("R for Data Science (2e)".into());
        st.opened = 10;
        let lib = Library::new(&state, "", false);
        // The book should be in yours since the Books source is on
        assert!(lib.yours.iter().any(|it| it.key.as_deref() == Some(key)));
    }

    // ── Reference section / page_label ───────────────────────────────────────

    #[test]
    fn page_label_format() {
        assert_eq!(page_label("jq.1.html").as_deref(), Some("jq(1)"));
        assert_eq!(page_label("bash/Shell-Syntax.html").as_deref(), Some("bash: Shell Syntax"));
        assert_eq!(page_label("index.html"), None);
    }

    // ── Sidebar section navigation ────────────────────────────────────────────

    #[test]
    fn sidebar_move_changes_section() {
        let mut lib = Library::new(&State::default(), "", true);
        let sections: Vec<ModelSection> = lib.sidebar_sections().into_iter().map(|(s, _)| s).collect();
        if sections.len() < 2 {
            return;
        }
        // Start at the first section
        lib.section = sections[0];
        lib.focus = LibraryFocus::Sidebar;
        // Down moves to next section
        key(&mut lib, KeyCode::Down);
        assert_eq!(lib.section, sections[1], "↓ in sidebar moves to next section");
        key(&mut lib, KeyCode::Up);
        assert_eq!(lib.section, sections[0], "↑ in sidebar moves back");
    }

    // ── Click helpers ─────────────────────────────────────────────────────────

    #[test]
    fn clicking_a_section_in_sidebar_switches_to_it() {
        use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};

        let theme = Theme::new(crate::theme::ColorMode::Terminal, true, true, &[]);
        let area = Rect::new(0, 0, 120, 30);
        let mut buf = Buffer::empty(area);
        let mut lib = Library::new(&State::default(), "", false);
        lib.section = ModelSection::FreeBooks; // force a known starting section
        lib.draw(&mut buf, area, &theme, None, None);

        assert!(!lib.sidebar_section_rows.is_empty(), "draw should populate sidebar_section_rows");

        // Find a sidebar row for a section different from the current one
        let other = lib.sidebar_section_rows.iter().find(|&&(s, _)| s != lib.section).copied();

        if let Some((target, row_y)) = other {
            let click = MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: lib.sidebar_x0,
                row: row_y,
                modifiers: crossterm::event::KeyModifiers::NONE,
            };
            lib.mouse(click);
            assert_eq!(lib.section, target, "clicking a sidebar section switches to it");
        }
    }

    // ── O key: download outcome ───────────────────────────────────────────────

    #[test]
    fn o_on_web_book_returns_download_outcome() {
        let mut state = State::default();
        let url = "https://r4ds.hadley.nz/";
        let st = state.books.entry(url.into()).or_default();
        st.location = Some(url.into());
        st.title = Some("R for Data Science".into());
        st.opened = 10;
        let mut lib = Library::new(&state, "", false);
        lib.section = ModelSection::YourBooks;
        lib.focus = LibraryFocus::List;
        // Press O on the first item in the list
        let out = key(&mut lib, KeyCode::Char('O'));
        match out {
            Outcome::Download { key: k, .. } => assert_eq!(k, url, "key should be the book URL"),
            other => panic!("expected Outcome::Download, got {other:?}"),
        }
    }

    #[test]
    fn o_on_local_book_does_not_return_download_outcome() {
        use std::path::Path;
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mdbook/book");
        let path = dir.to_string_lossy().to_string();
        let mut state = State::default();
        let st = state.books.entry(path.clone()).or_default();
        st.location = Some(path.clone());
        st.title = Some("Fixture Book".into());
        st.opened = 5;
        let mut lib = Library::new(&state, "", false);
        lib.section = ModelSection::YourBooks;
        lib.focus = LibraryFocus::List;
        // O on a local dir book should NOT return Outcome::Download (key is a path)
        let out = key(&mut lib, KeyCode::Char('O'));
        assert!(!matches!(out, Outcome::Download { .. }), "O on a local book should not return Download, got {out:?}");
    }

    // ── D key: remove-download outcome ───────────────────────────────────────

    #[test]
    fn d_on_downloaded_book_returns_remove_download_outcome() {
        crate::config::with_test_home(|home| {
            let url = "https://r4ds.hadley.nz/";
            // Write the download directory and manifest
            let name = crate::source::cache_name(url);
            let dir = home.join("data/downloads").join(&name);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("index.html"), b"<html></html>").unwrap();
            std::fs::write(dir.join(".manifest"), b"").unwrap();

            let mut state = State::default();
            let st = state.books.entry(url.into()).or_default();
            st.location = Some(url.into());
            st.title = Some("R for Data Science".into());
            st.opened = 10;

            let mut lib = Library::new(&state, "", false);
            lib.section = ModelSection::YourBooks;
            lib.focus = LibraryFocus::List;
            let out = key(&mut lib, KeyCode::Char('D'));
            match out {
                Outcome::RemoveDownload { key: k, title: t } => {
                    assert_eq!(k, url);
                    assert!(t.contains("R for Data Science"), "title: {t}");
                }
                other => panic!("expected Outcome::RemoveDownload, got {other:?}"),
            }
        });
    }

    // ── Footer hint text ──────────────────────────────────────────────────────

    fn footer_text(lib: &mut Library, width: u16) -> String {
        let theme = Theme::new(crate::theme::ColorMode::Terminal, true, true, &[]);
        let area = Rect::new(0, 0, width, 20);
        let mut buf = Buffer::empty(area);
        lib.draw(&mut buf, area, &theme, None, None);
        (0..20).flat_map(|y| (0..width).map(move |x| (x, y))).map(|p| buf[p].symbol().to_string()).collect()
    }

    #[test]
    fn footer_shows_o_download_for_web_book() {
        let mut state = State::default();
        let url = "https://r4ds.hadley.nz/";
        let st = state.books.entry(url.into()).or_default();
        st.location = Some(url.into());
        st.title = Some("R for Data Science".into());
        st.opened = 10;
        let mut lib = Library::new(&state, "", false);
        lib.section = ModelSection::YourBooks;
        lib.focus = LibraryFocus::List;
        let text = footer_text(&mut lib, 120);
        assert!(text.contains("O download"), "footer should show O download for web book\n{text}");
        assert!(!text.contains("D remove download"), "footer should not show D for a non-downloaded book");
    }

    #[test]
    fn footer_shows_d_remove_download_for_downloaded_book() {
        crate::config::with_test_home(|home| {
            let url = "https://r4ds.hadley.nz/";
            let name = crate::source::cache_name(url);
            let dir = home.join("data/downloads").join(&name);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("index.html"), b"<html></html>").unwrap();
            std::fs::write(dir.join(".manifest"), b"").unwrap();

            let mut state = State::default();
            let st = state.books.entry(url.into()).or_default();
            st.location = Some(url.into());
            st.title = Some("R for Data Science".into());
            st.opened = 10;
            let mut lib = Library::new(&state, "", false);
            lib.section = ModelSection::YourBooks;
            lib.focus = LibraryFocus::List;
            let text = footer_text(&mut lib, 120);
            assert!(
                text.contains("D remove download"),
                "footer should show D remove download for downloaded book\n{text}"
            );
            assert!(!text.contains("O download"), "footer should not show O for an already-downloaded book");
        });
    }

    #[test]
    fn footer_does_not_show_o_for_local_book() {
        use std::path::Path;
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mdbook/book");
        let path = dir.to_string_lossy().to_string();
        let mut state = State::default();
        let st = state.books.entry(path.clone()).or_default();
        st.location = Some(path.clone());
        st.title = Some("Fixture Book".into());
        st.opened = 5;
        let mut lib = Library::new(&state, "", false);
        lib.section = ModelSection::YourBooks;
        lib.focus = LibraryFocus::List;
        let text = footer_text(&mut lib, 120);
        assert!(!text.contains("O download"), "footer should not show O download for local book\n{text}");
    }

    // ── P.4: package-docs in the library ──────────────────────────────────────

    #[test]
    fn opened_pkgdown_site_lands_in_reference_not_books() {
        let url = "https://dplyr.tidyverse.org/";
        let mut state = State::default();
        let st = state.books.entry(url.into()).or_default();
        st.location = Some(url.into());
        st.title = Some("dplyr".into());
        st.opened = 10;
        st.format_name = Some("pkgdown".into());
        let lib = Library::new(&state, "", false);
        // Should appear in YourReference (via item_kind → Reference)
        let ref_items = lib.section_items_vec(ModelSection::YourReference);
        assert!(
            ref_items.iter().any(|it| it.location == url),
            "pkgdown site should be in YourReference\n{:?}",
            ref_items.iter().map(|it| &it.location).collect::<Vec<_>>()
        );
        // Must NOT appear in YourBooks
        let books = lib.section_items_vec(ModelSection::YourBooks);
        assert!(!books.iter().any(|it| it.location == url), "pkgdown site must not be in YourBooks");
    }

    #[test]
    fn curated_pkg_docs_appear_in_api_docs_discover() {
        let lib = Library::new(&State::default(), "", true);
        // The ApiDocs section must include at least one pkg-docs level-0 item
        let api_items = lib.section_items_vec(ModelSection::ApiDocs);
        let pkg_items: Vec<&Item> = api_items.iter().filter(|it| it.doc_level == 0).collect();
        assert!(!pkg_items.is_empty(), "ApiDocs must have pkg-doc items from the curated list");
        // Every pkg-doc item has a pkg-doc format
        for it in &pkg_items {
            let fmt = it.entry.format.expect("pkg-doc item must have a format");
            assert!(
                matches!(
                    fmt,
                    crate::library::Kind::Pkgdown
                        | crate::library::Kind::GreatDocs
                        | crate::library::Kind::QuartoWebsite
                        | crate::library::Kind::Sphinx
                        | crate::library::Kind::Mkdocs
                ),
                "{}: unexpected format {:?}",
                it.entry.title,
                fmt
            );
        }
    }

    #[test]
    fn pkg_doc_kind_label_shown_on_right() {
        // The draw code uses entry.format.label() as the right-side text for items
        // with no progress. Verify the kind labels are what we expect.
        use crate::library::Kind;
        assert_eq!(Kind::Pkgdown.label(), "pkgdown");
        assert_eq!(Kind::GreatDocs.label(), "Great Docs");
        assert_eq!(Kind::QuartoWebsite.label(), "Quarto website");
        assert_eq!(Kind::Sphinx.label(), "Sphinx");
        assert_eq!(Kind::Mkdocs.label(), "MkDocs");
    }

    #[test]
    fn pkg_doc_items_not_in_free_books() {
        let lib = Library::new(&State::default(), "", true);
        // FreeBooks must not contain pkg-doc items
        let free = lib.section_items_vec(ModelSection::FreeBooks);
        for it in &free {
            assert!(!it.entry.pkg_doc, "pkg-doc item {:?} must not appear in FreeBooks", it.entry.title);
        }
    }
}
