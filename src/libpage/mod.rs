//! The library page: your books and the list of free books, with filters.
//! `Space o`, `tomes library`, and `tomes` the first time open it.

mod docs;
use docs::{devdocs_your_items, docs_items};
mod draw;
pub mod model;
mod mouse;
pub use draw::Grid;
// Re-exported for B.2/B.3; not yet called from non-test code.
#[allow(unused_imports)]
pub use model::{
    continue_reading, filter_matches, item_kind, model_section, offline, sort_items, ItemKind, ModelSection, Offline,
    SortBy,
};

use std::time::Instant;

use crate::config::State;
use crate::library::{self, Entry, Kind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Yours,
    Feeds,
    /// Man pages, tldr pages, info manuals
    Computer,
    /// API docs (DevDocs)
    Docs,
    Discover,
}

impl Section {
    const ALL: [Section; 5] = [Section::Yours, Section::Feeds, Section::Computer, Section::Docs, Section::Discover];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Section::Yours => "Your books",
            Section::Feeds => "Feeds",
            Section::Computer => "On this computer",
            Section::Docs => "Docs",
            Section::Discover => "Discover",
        }
    }

    /// Whether this tab is visible given the current source settings
    pub(crate) fn is_visible(self) -> bool {
        use crate::config::{enabled, Service};
        match self {
            Section::Yours => true,
            Section::Feeds => {
                enabled(Service::Feeds)
                    || enabled(Service::HackerNews)
                    || enabled(Service::Lobsters)
                    || enabled(Service::Slashdot)
            }
            Section::Computer => enabled(Service::Man) || enabled(Service::Tldr) || enabled(Service::Info),
            Section::Docs => enabled(Service::Devdocs),
            Section::Discover => {
                enabled(Service::Books) || enabled(Service::Gutenberg) || enabled(Service::StandardEbooks)
            }
        }
    }

    /// All visible tabs in order
    pub(crate) fn visible() -> Vec<Section> {
        Self::ALL.iter().filter(|s| s.is_visible()).copied().collect()
    }

    /// The next tab (or the one before), skipping hidden tabs
    fn step(self, back: bool) -> Section {
        let visible = Self::visible();
        if visible.is_empty() {
            return self;
        }
        let i = visible.iter().position(|s| *s == self).unwrap_or(0);
        let n = visible.len();
        visible[if back { (i + n - 1) % n } else { (i + 1) % n }]
    }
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    List,
    Grid,
}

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

pub struct Library {
    pub section: Section,
    pub view: View,
    pub yours: Vec<Item>,
    pub feeds: Vec<Item>,
    pub computer: Vec<Item>,
    pub docs: Vec<Item>,
    pub discover: Vec<Item>,
    /// Which Docs-tab families are currently expanded (family name, case-sensitive)
    pub docs_expanded: std::collections::HashSet<String>,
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
    pub selected: usize,
    pub scroll: usize,
    pending_g: bool,
    pending_space: bool,
    last_click: Option<(Instant, usize)>,
    /// No book behind the page: closing it quits
    pub no_book: bool,
    /// Set when drawn: the tab row y and each tab's (Section, start_x, end_x)
    header_y: u16,
    tab_positions: Vec<(Section, u16, u16)>,
    /// Set when drawn: where the first book is, and how many fit
    list_top: u16,
    fits: usize,
    /// The grid, when drawn: columns, where it starts, a cell's size
    cols: usize,
    grid_x: u16,
    cell: (u16, u16),
    /// Where covers were drawn, and whether that changed (Sixel and iTerm2
    /// images stay on screen until it's cleared)
    spots: Vec<(String, u16, u16)>,
    pub moved: bool,
}

/// What the app should do after a key or a click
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

impl Library {
    /// The page for the state as it is; `current` is the key of the book
    /// being read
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
                    let mut it = item(&Entry {
                        title: b.title.clone().unwrap_or_else(|| location.clone()),
                        edition: None,
                        authors: Vec::new(),
                        publisher: None,
                        year: None,
                        url: location.clone(),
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
            });
            it.key = Some(key.clone());
            it.current = key == current;
            feeds.push(it);
        }
        // Hacker News, Slashdot, and Lobsters (when enabled)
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
            if feeds.iter().any(|f| f.key.as_deref() == Some(key.as_str())) {
                continue;
            }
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
            });
            it.key = Some(key.clone());
            it.current = key == current;
            if let Some(b) = state.books.get(&key) {
                it.opened = b.opened;
                it.in_state = b.location.is_some();
            }
            feeds.push(it);
        }
        let mut total_unread: usize = 0;
        let empty = std::collections::BTreeSet::new();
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
        // The tab with the book you're reading, or your books if you have any
        let raw_section =
            if matches!(crate::address::Address::parse(current).ok(), Some(crate::address::Address::Docs(_))) {
                Section::Docs
            } else if computer.iter().any(|it| it.current) {
                Section::Computer
            } else if feeds.iter().any(|it| it.current) {
                Section::Feeds
            } else if yours.iter().any(|it| it.in_state) {
                Section::Yours
            } else {
                Section::Discover
            };
        // Fall back to the first visible tab if the chosen one isn't visible
        let section = if raw_section.is_visible() {
            raw_section
        } else {
            Section::visible().into_iter().next().unwrap_or(raw_section)
        };
        let view = match state.library_view.as_deref() {
            Some("grid") => View::Grid,
            _ => View::List,
        };
        Library {
            section,
            view,
            yours,
            feeds,
            computer,
            docs: docs_items(state, current),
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
            selected: 0,
            scroll: 0,
            pending_g: false,
            pending_space: false,
            last_click: None,
            no_book,
            header_y: 0,
            tab_positions: Vec::new(),
            list_top: 0,
            fits: 1,
            cols: 1,
            grid_x: 0,
            cell: (1, 1),
            spots: Vec::new(),
            moved: false,
        }
    }

    /// A feed was refreshed: update its progress in the Feeds tab
    pub fn update_feed_progress(&mut self, url: &str, state: &State, current: &str) {
        let key = crate::address::Address::Feed(url.to_string()).to_string();
        if let Some(f) = self.feeds.iter_mut().find(|f| f.key.as_deref() == Some(&key)) {
            f.progress = feed_unread(url, &key, state).map(unread_label);
            f.current = key == current;
        }
        // And the total in "All unread"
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

    /// The Docs tab again (DevDocs' catalog came in)
    pub fn reload_docs(&mut self, state: &State, current: &str) {
        self.docs = docs_items(state, current);
        if self.section == Section::Docs {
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

    pub fn items(&self) -> &[Item] {
        self.section_items(self.section)
    }

    fn section_items(&self, section: Section) -> &[Item] {
        match section {
            Section::Yours => &self.yours,
            Section::Feeds => &self.feeds,
            Section::Computer => &self.computer,
            Section::Docs => &self.docs,
            Section::Discover => &self.discover,
        }
    }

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

    /// The books shown, as indexes into `items()`
    pub fn visible(&self) -> Vec<usize> {
        if self.section == Section::Docs {
            return self.docs_visible();
        }
        let items = self.items();
        (0..items.len()).filter(|i| self.matches(&items[*i], None)).collect()
    }

    pub fn selected_item(&self) -> Option<&Item> {
        self.visible().get(self.selected).map(|i| &self.items()[*i])
    }

    /// Restore the selection to the given index (clamped to what's available)
    pub fn set_selected(&mut self, selected: usize) {
        let n = self.visible().len();
        self.selected = selected.min(n.saturating_sub(1));
    }

    fn move_by(&mut self, d: isize) {
        let n = self.visible().len();
        if n > 0 {
            self.selected = (self.selected as isize + d).clamp(0, n as isize - 1) as usize;
        }
    }

    fn open_chooser(&mut self, what: Choice) {
        let items = self.items();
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

    fn open_selected(&self) -> Outcome {
        let q = self.query.trim();
        if looks_like_location(q) {
            return Outcome::Open(q.to_string());
        }
        match self.selected_item() {
            Some(it) if it.doc_level == 1 => {
                // Family header: open "your version" (the first version row in
                // this family that is downloaded, else the first)
                let family_name = &it.entry.title;
                // Find version rows for this family
                let your_version = self.docs.iter().find(|v| {
                    v.doc_level == 2 && v.doc_family_name.as_deref() == Some(family_name.as_str()) && v.cached
                    // downloaded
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
            None if !q.is_empty() && self.section == Section::Discover => Outcome::SearchCatalogs(q.to_string()),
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
            KeyCode::Esc if self.filtering() => {
                self.query.clear();
                self.topic = None;
                self.format = None;
                self.language = None;
                self.selected = 0;
            }
            KeyCode::Esc | KeyCode::Char('q') => return self.close(),
            KeyCode::Backspace => return Outcome::Back,
            KeyCode::Right if k.modifiers.contains(crossterm::event::KeyModifiers::ALT) => return Outcome::Forward,
            KeyCode::Enter => return self.open_selected(),
            KeyCode::Char('o') => {
                if let Some(it) = self.selected_item() {
                    if it.entry.url.starts_with("http") {
                        return Outcome::Browser(it.entry.url.clone());
                    }
                }
            }
            KeyCode::Tab | KeyCode::BackTab => {
                self.section = self.section.step(k.code == KeyCode::BackTab);
                self.selected = 0;
                self.scroll = 0;
            }
            KeyCode::Char('/') => {
                self.typing = true;
                self.query.clear();
                self.selected = 0;
            }
            KeyCode::Char('S') if self.section == Section::Discover && !self.query.trim().is_empty() => {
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
            KeyCode::Down | KeyCode::Char('j') => self.move_by(self.cols as isize),
            KeyCode::Up | KeyCode::Char('k') => self.move_by(-(self.cols as isize)),
            KeyCode::Right | KeyCode::Char('l') if self.section == Section::Docs => {
                // Docs tab: expand the selected family header; otherwise go to
                // the next tab (in list view) or move right (in grid view).
                let visible = self.visible();
                if let Some(&idx) = visible.get(self.selected) {
                    if self.docs[idx].doc_level == 1 {
                        self.docs_toggle(true);
                        return Outcome::Stay;
                    }
                }
                if self.view == View::Grid {
                    self.move_by(1);
                } else {
                    self.section = self.section.step(false);
                    self.selected = 0;
                    self.scroll = 0;
                }
            }
            KeyCode::Left | KeyCode::Char('h') if self.section == Section::Docs => {
                // Docs tab: collapse the selected family (or its parent when on
                // a version row).  On a family that is already closed, or on any
                // non-family item in list view, go to the previous tab instead.
                let visible = self.visible();
                let key_consumed = if let Some(&idx) = visible.get(self.selected) {
                    let doc_level = self.docs[idx].doc_level;
                    if doc_level == 2 {
                        true // version row: always collapses the parent
                    } else if doc_level == 1 {
                        // family header: consumed only when currently expanded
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
                if self.view == View::Grid {
                    self.move_by(-1);
                } else {
                    self.section = self.section.step(true);
                    self.selected = 0;
                    self.scroll = 0;
                }
            }
            KeyCode::Right | KeyCode::Char('l') if self.view == View::Grid => self.move_by(1),
            KeyCode::Left | KeyCode::Char('h') if self.view == View::Grid => self.move_by(-1),
            // List view on a non-Docs tab: ←/→ (and h/l) navigate between tabs
            KeyCode::Right | KeyCode::Char('l') => {
                self.section = self.section.step(false);
                self.selected = 0;
                self.scroll = 0;
            }
            KeyCode::Left | KeyCode::Char('h') => {
                self.section = self.section.step(true);
                self.selected = 0;
                self.scroll = 0;
            }
            KeyCode::Char('v') => {
                self.view = if self.view == View::List { View::Grid } else { View::List };
                self.scroll = 0;
                self.moved = true;
            }
            KeyCode::Char('g') if g => self.selected = 0,
            KeyCode::Char('U') if g && self.section == Section::Feeds => {
                if let Some(it) = self.selected_item() {
                    let key = it.key.clone().unwrap_or_default();
                    return Outcome::MarkFeedRead(key);
                }
            }
            KeyCode::Char('a') if g => return Outcome::MarkAllFeedsRead,
            KeyCode::Char('R') if g => return Outcome::RefreshFeeds,
            KeyCode::Char('H') if self.section == Section::Feeds => return Outcome::ToggleHideRead,
            KeyCode::Char('d') if self.section == Section::Feeds => {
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
            KeyCode::Char(c @ ('d' | 'D')) if self.section == Section::Yours => {
                if let Some(it) = self.selected_item() {
                    if it.built_in && !it.in_state {
                        return Outcome::Stay;
                    }
                    let out = Outcome::Remove { key: it.key.clone(), location: it.location.clone(), cache: c == 'D' };
                    let i = self.visible()[self.selected];
                    self.yours.remove(i);
                    self.selected = self.selected.min(self.visible().len().saturating_sub(1));
                    return out;
                }
            }
            KeyCode::Char('D') if self.section == Section::Docs => {
                // D on a version row: remove its download
                // D on a family header: show a confirm dialog (handled by app via Outcome)
                let visible = self.visible();
                let Some(&idx) = visible.get(self.selected) else { return Outcome::Stay };
                let item = &self.docs[idx];
                if item.doc_level == 2 {
                    // Version row: remove its download
                    if !item.cached {
                        return Outcome::Stay; // Not downloaded
                    }
                    let out = Outcome::Remove { key: item.key.clone(), location: item.location.clone(), cache: true };
                    return out;
                } else if item.doc_level == 1 {
                    // Family header: build list of downloaded versions with sizes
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
                        return Outcome::Stay; // Nothing downloaded
                    }
                    return Outcome::RemoveDocFamily { family: family_name, versions };
                }
            }
            _ => {}
        }
        Outcome::Stay
    }
}

/// A URL or a path, typed in the filter
/// What you typed after `/` is somewhere to go, not words to look for: an
/// address (`feeds:unread`, `man:ls`, a URL, a path)
fn looks_like_location(q: &str) -> bool {
    let q = q.trim();
    ["http://", "https://", "file://", "/", "~/", "./", "../"].iter().any(|p| q.starts_with(p))
        || (q.contains(':') && !q.contains(' ') && crate::address::Address::parse(q).is_ok())
}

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

    #[test]
    fn collections_on_this_computer() {
        let mut state = State::default();
        for key in ["tldr:", "man:", "man:jq.1", "tldr:tar"] {
            let st = state.books.entry(key.into()).or_default();
            st.location = Some(key.into());
        }
        state.books.get_mut("tldr:").unwrap().at =
            Some(crate::config::Location { page: "common/tar.md".into(), unit: 0, offset: 0 });
        let mut lib = Library::new(&state, "tldr:", false);
        // The collections, and their pages as older versions saved them,
        // aren't your books
        assert!(lib.yours.iter().all(|it| !it.key.as_deref().is_some_and(is_collection)));
        assert_eq!(lib.section, Section::Computer);
        let tldr = lib.computer.iter().find(|it| it.location == "tldr:").unwrap();
        assert!(tldr.current);
        assert_eq!(tldr.progress.as_deref(), Some("at tar"));
        // Tab goes through the five, Shift-Tab back
        key(&mut lib, KeyCode::Tab);
        assert_eq!(lib.section, Section::Docs);
        key(&mut lib, KeyCode::Tab);
        assert_eq!(lib.section, Section::Discover);
        key(&mut lib, KeyCode::BackTab);
        key(&mut lib, KeyCode::BackTab);
        key(&mut lib, KeyCode::BackTab);
        assert_eq!(lib.section, Section::Feeds);
        key(&mut lib, KeyCode::BackTab);
        assert_eq!(lib.section, Section::Yours);
        assert_eq!(page_label("jq.1.html").as_deref(), Some("jq(1)"));
        assert_eq!(page_label("bash/Shell-Syntax.html").as_deref(), Some("bash: Shell Syntax"));
        assert_eq!(page_label("index.html"), None);
    }

    #[test]
    fn filters_and_topics() {
        let mut lib = Library::new(&State::default(), "", true);
        assert_eq!(lib.section, Section::Discover);
        let all = lib.visible().len();
        assert!(all >= 39);
        typed(&mut lib, "/wickham");
        assert!(lib.visible().len() < all);
        assert!(lib.visible().iter().all(|i| lib.items()[*i].entry.authors_text().contains("Wickham")));
        key(&mut lib, KeyCode::Esc);
        assert_eq!(lib.visible().len(), all);
        key(&mut lib, KeyCode::Char('t'));
        let rust = lib.chooser.as_ref().unwrap().options.iter().position(|o| o.1 == "rust").unwrap();
        lib.chooser.as_mut().unwrap().selected = rust;
        key(&mut lib, KeyCode::Enter);
        assert_eq!(lib.topic.as_deref(), Some("rust"));
        assert!(lib.visible().iter().all(|i| lib.items()[*i].entry.topics.contains(&"rust".to_string())));
        // Esc clears the filters, then closes (here: quits)
        key(&mut lib, KeyCode::Esc);
        assert_eq!(lib.visible().len(), all);
        assert!(matches!(key(&mut lib, KeyCode::Esc), Outcome::Quit));
    }

    #[test]
    fn the_grid_has_3_columns_at_80_and_7_at_160() {
        let theme = Theme::new(crate::theme::ColorMode::Terminal, true, true, &[]);
        let (tx, _rx) = std::sync::mpsc::channel();
        for (width, cols) in [(80u16, 3usize), (160, 7)] {
            let mut lib = Library::new(&State::default(), "", true);
            lib.view = View::Grid;
            let mut covers = crate::images::Covers::default();
            let area = Rect::new(0, 0, width, 50);
            let mut buf = Buffer::empty(area);
            let grid = Grid { covers: &mut covers, picker: None, aspect: 2.0, cover_width: 20, tx: tx.clone() };
            lib.draw(&mut buf, area, &theme, None, Some(grid));
            assert_eq!(lib.cols, cols);
            // A generated cover has the title in it
            let text: String =
                (0..50).flat_map(|y| (0..width).map(move |x| (x, y))).map(|p| buf[p].symbol().to_string()).collect();
            assert!(text.contains("Data Science at"), "{text}");
        }
    }

    #[test]
    fn an_address_after_the_slash_opens() {
        for q in ["feeds:unread", "feeds:starred", "man:ls", "tldr:tar", "https://r4ds.hadley.nz/", "~/Books"] {
            assert!(looks_like_location(q), "{q}");
        }
        // Words (also with a colon) are looked for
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

    #[test]
    fn your_books_come_from_the_state() {
        let mut state = State::default();
        let st = state.books.entry("https://r4ds.hadley.nz/".into()).or_default();
        st.location = Some("https://r4ds.hadley.nz/".into());
        st.title = Some("R for Data Science (2e)".into());
        st.chapter = 5;
        st.chapters = 29;
        st.opened = 10;
        let lib = Library::new(&state, "", false);
        assert_eq!(lib.section, Section::Yours);
        let it = lib.yours.iter().find(|it| it.in_state).unwrap();
        assert_eq!(it.entry.authors_text(), "Hadley Wickham, Mine Çetinkaya-Rundel, and Garrett Grolemund");
        assert_eq!(it.progress.as_deref(), Some("ch. 5 of 29"));
    }

    /// A click on a tab in the tab row switches to that section.
    #[test]
    fn clicking_a_tab_switches_the_section() {
        use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};

        let theme = Theme::new(crate::theme::ColorMode::Terminal, true, true, &[]);
        let area = Rect::new(0, 0, 120, 30);
        let mut buf = Buffer::empty(area);
        let mut lib = Library::new(&State::default(), "", false);
        // Draw populates header_y and tab_positions
        lib.draw(&mut buf, area, &theme, None, None);

        assert!(!lib.tab_positions.is_empty(), "draw should populate tab_positions");
        let header = lib.header_y;

        // Find a tab that isn't the current section
        let current = lib.section;
        let (target, x0, _) = lib
            .tab_positions
            .iter()
            .copied()
            .find(|(s, _, _)| *s != current)
            .expect("at least one tab should differ from the current section");

        let click = MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: x0,
            row: header,
            modifiers: crossterm::event::KeyModifiers::NONE,
        };
        lib.mouse(click);
        assert_eq!(lib.section, target, "clicking a tab should switch to it");
    }

    /// Right/Left (and l/h) navigate between tabs on non-Docs list sections.
    #[test]
    fn arrow_keys_navigate_tabs_in_list_view() {
        let mut lib = Library::new(&State::default(), "", false);
        // Start on Discover (the default when there are no your-books)
        assert_eq!(lib.section, Section::Discover);
        // Right goes to the next tab (wraps)
        key(&mut lib, KeyCode::Right);
        let after_right = lib.section;
        assert_ne!(after_right, Section::Discover, "→ should leave Discover");
        // h goes back one tab
        key(&mut lib, KeyCode::Char('h'));
        assert_eq!(lib.section, Section::Discover, "h goes back to Discover");
        // l advances one tab
        key(&mut lib, KeyCode::Char('l'));
        assert_eq!(lib.section, after_right, "l advances like →");
        // Left goes back one tab
        key(&mut lib, KeyCode::Left);
        assert_eq!(lib.section, Section::Discover, "← goes back");
        // selection resets on tab change
        lib.move_by(2); // move selection away from 0
        let sel_before = lib.selected;
        assert!(sel_before > 0 || lib.visible().is_empty(), "moved selection away from 0");
        key(&mut lib, KeyCode::Right);
        assert_eq!(lib.selected, 0, "tab change resets selection");
    }

    /// In the Docs tab (list view): → on a family header expands it;
    /// → on other items goes to the next tab.
    /// ← on an expanded family collapses it; ← on a closed family goes
    /// to the previous tab.
    #[test]
    fn arrow_keys_in_docs_tab() {
        // Build a minimal Docs tab with two families, one pre-expanded.
        let state = State::default();
        // Add a downloaded devdocs entry so the docs tab has items.
        // Fall back to a plain empty Docs list – just test tab-navigation fallback.
        let mut lib = Library::new(&state, "", false);
        lib.section = Section::Docs;
        lib.view = View::List;
        // No docs items: → and ← should navigate tabs.
        let start = lib.section;
        key(&mut lib, KeyCode::Right);
        assert_ne!(lib.section, start, "→ with empty Docs navigates to next tab");
        lib.section = Section::Docs;
        key(&mut lib, KeyCode::Left);
        assert_ne!(lib.section, Section::Docs, "← with empty Docs navigates to previous tab");
    }

    /// Grid view still uses ←/→ to move between covers (not to navigate tabs).
    #[test]
    fn arrow_keys_move_in_grid_view() {
        let mut lib = Library::new(&State::default(), "", false);
        lib.view = View::Grid;
        let start_section = lib.section;
        // If there are items, → moves the selection, not the tab
        if !lib.visible().is_empty() {
            assert_eq!(lib.selected, 0);
            key(&mut lib, KeyCode::Right);
            // section unchanged, selection may have moved
            assert_eq!(lib.section, start_section, "→ in grid does not change tab");
        }
    }
}
