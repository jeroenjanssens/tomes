//! The library page: your books and the list of free books, with filters.
//! `Space o`, `tomes library`, and `tomes` the first time open it.

use std::time::Instant;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style as TStyle};
use unicode_width::UnicodeWidthStr;

use crate::config::State;
use crate::library::{self, Entry, Kind};
use crate::style::Element;
use crate::theme::Theme;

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

    fn name(self) -> &'static str {
        match self {
            Section::Yours => "Your books",
            Section::Feeds => "Feeds",
            Section::Computer => "On this computer",
            Section::Docs => "Docs",
            Section::Discover => "Discover",
        }
    }

    /// The next tab (or the one before)
    fn step(self, back: bool) -> Section {
        let i = Self::ALL.iter().position(|s| *s == self).unwrap_or(0);
        let n = Self::ALL.len();
        Self::ALL[if back { (i + n - 1) % n } else { (i + 1) % n }]
    }
}

/// The collections on this computer: (location, title, what)
fn collections() -> Vec<(&'static str, &'static str, &'static str)> {
    let mut v = Vec::new();
    if crate::man::available() {
        v.push((crate::man::PREFIX, "Man pages", "Every man page on this computer, by section"));
    }
    v.push((crate::tldr::PREFIX, "tldr pages", "The common uses of commands, with examples"));
    if crate::info::available() {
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

/// The Docs tab: the API docs you downloaded, then all of DevDocs
fn docs_items(state: &State, current: &str) -> Vec<Item> {
    // From the cache: the reader downloads a newer one on a thread
    let catalog = crate::devdocs::catalog_cached();
    let have = crate::devdocs::downloaded();
    let item = |slug: &str, title: String, about: String, size: Option<u64>| {
        let location = format!("{}{slug}", crate::devdocs::PREFIX);
        let b = state.books.get(&location);
        let at = b.and_then(|b| b.at.as_ref()).and_then(|at| page_label(&at.page)).map(|p| format!("at {p}"));
        Item {
            entry: Entry {
                title,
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
                description: Some(about),
                full_text: None,
                mine: false,
            },
            key: Some(location.clone()),
            progress: at.or_else(|| size.map(|s| format!("{:.0} MB", (s as f64 / 1e6).max(1.0)))),
            finished: false,
            built_in: false,
            current: current == location,
            in_state: b.is_some_and(|b| b.location.is_some()),
            cached: size.is_none(),
            opened: b.map(|b| b.opened).unwrap_or(0),
            catalog: false,
            location,
        }
    };
    let mut items: Vec<Item> =
        have.iter().map(|(s, t)| item(s, t.clone(), format!("{s} · downloaded, works offline"), None)).collect();
    items.sort_by_key(|it| std::cmp::Reverse((it.current, it.opened)));
    for d in catalog.iter().filter(|d| !have.iter().any(|(s, _)| *s == d.slug)) {
        items.push(item(&d.slug, d.title(), format!("{} · Enter downloads it", d.slug), Some(d.db_size)));
    }
    items
}

/// Keys of collections (and of their pages, as older versions saved them)
fn is_collection(key: &str) -> bool {
    key == crate::info::PREFIX || key.starts_with(crate::man::PREFIX) || key.starts_with(crate::tldr::PREFIX)
}

/// Keys that aren't books: collections and feeds
fn not_a_book(key: &str) -> bool {
    is_collection(key) || key.starts_with(crate::feed::PREFIX) || key.starts_with(crate::devdocs::PREFIX)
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
    Open(String),
    Browser(String),
    Remove {
        key: Option<String>,
        location: String,
        cache: bool,
    },
    /// Search all your books (`Ctrl-p`)
    FindAll,
    /// Search the ebook catalogs for these words
    SearchCatalogs(String),
    Close,
    Quit,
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
        // Discover: the list, with the book built into this program first
        let mut discover: Vec<Item> = books.iter().filter(|e| !e.mine).map(item).collect();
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
        let mut feeds: Vec<Item> = known.iter().filter(|it| it.entry.format == Some(Kind::Feed)).cloned().collect();
        for (key, b) in &state.books {
            let Some(url) = key.strip_prefix(crate::feed::PREFIX) else { continue };
            if b.location.is_none() || feeds.iter().any(|f| f.key.as_deref() == Some(key)) {
                continue;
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
                mine: false,
            });
            it.key = Some(key.clone());
            it.current = key == current;
            feeds.push(it);
        }
        // Hacker News and Slashdot are always there
        for (url, title, about) in [
            ("https://news.ycombinator.com/", "Hacker News", "Stories and their discussions (tomes hn)"),
            ("https://slashdot.org/", "Slashdot", "News for nerds, with the comments (tomes slashdot)"),
            ("https://lobste.rs/", "Lobsters", "Computing, with the discussions (tomes lobsters)"),
        ] {
            let key = format!("{}{url}", crate::feed::PREFIX);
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
        for f in &mut feeds {
            let visited =
                f.key.as_ref().and_then(|k| state.books.get(k)).map(|b| b.visited.clone()).unwrap_or_default();
            f.progress = crate::feed::unread(&f.entry.url, &visited).map(|(n, all)| match n {
                0 if all > 0 => "all read".to_string(),
                n => format!("{n} unread"),
            });
        }
        feeds.sort_by_key(|it| std::cmp::Reverse((it.current, it.opened)));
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
                }
            })
            .collect();
        // The tab with the book you're reading, or your books if you have any
        let section = if current.starts_with(crate::devdocs::PREFIX) {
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
            list_top: 0,
            fits: 1,
            cols: 1,
            grid_x: 0,
            cell: (1, 1),
            spots: Vec::new(),
            moved: false,
        }
    }

    /// The Docs tab again (DevDocs' catalog came in)
    pub fn reload_docs(&mut self, state: &State, current: &str) {
        self.docs = docs_items(state, current);
        if self.section == Section::Docs {
            self.selected = self.selected.min(self.docs.len().saturating_sub(1));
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
        let items = self.items();
        (0..items.len()).filter(|i| self.matches(&items[*i], None)).collect()
    }

    pub fn selected_item(&self) -> Option<&Item> {
        self.visible().get(self.selected).map(|i| &self.items()[*i])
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
            KeyCode::Right | KeyCode::Char('l') if self.view == View::Grid => self.move_by(1),
            KeyCode::Left | KeyCode::Char('h') if self.view == View::Grid => self.move_by(-1),
            KeyCode::Char('v') => {
                self.view = if self.view == View::List { View::Grid } else { View::List };
                self.scroll = 0;
                self.moved = true;
            }
            KeyCode::Char('g') if g => self.selected = 0,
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
            _ => {}
        }
        Outcome::Stay
    }

    pub fn mouse(&mut self, m: crossterm::event::MouseEvent) -> Outcome {
        use crossterm::event::{MouseButton, MouseEventKind};
        match m.kind {
            MouseEventKind::ScrollDown => self.move_by(self.cols as isize),
            MouseEventKind::ScrollUp => self.move_by(-(self.cols as isize)),
            MouseEventKind::Down(MouseButton::Left) => {
                if self.chooser.is_some() {
                    self.chooser = None;
                    return Outcome::Stay;
                }
                if m.row < self.list_top {
                    return Outcome::Stay;
                }
                let row = if self.cols > 1 || self.view == View::Grid && self.cell.0 > 1 {
                    let (cw, ch) = self.cell;
                    if m.column < self.grid_x || (m.column - self.grid_x) / cw >= self.cols as u16 {
                        return Outcome::Stay;
                    }
                    let (c, r) = ((m.column - self.grid_x) / cw, (m.row - self.list_top) / ch);
                    (self.scroll + r as usize) * self.cols + c as usize
                } else {
                    if (m.row - self.list_top) as usize / 2 >= self.fits {
                        return Outcome::Stay;
                    }
                    self.scroll + ((m.row - self.list_top) / 2) as usize
                };
                if row >= self.visible().len() {
                    return Outcome::Stay;
                }
                let double = self.last_click.is_some_and(|(t, r)| r == row && t.elapsed().as_millis() < 400);
                self.selected = row;
                self.last_click = Some((Instant::now(), row));
                if double {
                    return self.open_selected();
                }
            }
            _ => {}
        }
        Outcome::Stay
    }

    /// Draw the page over the whole screen
    pub fn draw(&mut self, buf: &mut Buffer, area: Rect, theme: &Theme, toast: Option<&str>, grid: Option<Grid>) {
        let base = theme.base();
        let dim = base.patch(theme.dim());
        let accent = base.fg(theme.accent());
        let x0 = area.x + 1;
        let w = area.width.saturating_sub(2);
        if area.height < 6 || w < 20 {
            return;
        }
        // The tabs
        let mut x = put(buf, x0, area.y, w, "Library  ", accent.add_modifier(Modifier::BOLD));
        for s in Section::ALL {
            let (name, n) = (s.name(), self.section_items(s).len());
            let st = if s == self.section { base.add_modifier(Modifier::BOLD | Modifier::UNDERLINED) } else { dim };
            x = put(buf, x, area.y, (x0 + w).saturating_sub(x), &format!("{name} ({n})"), st);
            x = put(buf, x, area.y, (x0 + w).saturating_sub(x), "   ", base);
        }
        // The filters
        let y = area.y + 1;
        let mut x = x0;
        if self.typing || !self.query.is_empty() {
            x = put(buf, x, y, w, "/ ", accent.add_modifier(Modifier::BOLD));
            x = put(buf, x, y, (x0 + w).saturating_sub(x), &self.query, base);
            if self.typing {
                x = put(buf, x, y, 1, "▏", accent);
            }
            x = put(buf, x, y, 3, "   ", base);
        }
        let chips: Vec<String> = [
            self.topic.as_ref().map(|t| format!("topic: {t}")),
            self.format.map(|k| format!("format: {}", k.label())),
            self.language.as_ref().map(|l| format!("language: {l}")),
        ]
        .into_iter()
        .flatten()
        .collect();
        for c in &chips {
            x = put(buf, x, y, (x0 + w).saturating_sub(x), &format!("[{c}]"), accent);
            x = put(buf, x, y, 1, " ", base);
        }
        if !self.typing && self.query.is_empty() && chips.is_empty() {
            put(buf, x, y, w, "/ filter, or type a URL or a path · t topic · F format · L language", dim);
        } else if !self.typing {
            put(buf, x, y, (x0 + w).saturating_sub(x), "  Esc clears", dim);
        }
        put(buf, area.x, area.y + 2, area.width, &"─".repeat(area.width as usize), base.patch(theme.border()));

        // The books
        let visible = self.visible();
        let top = area.y + 3;
        let bottom = area.y + area.height - 1;
        let grid = grid.filter(|g| self.view == View::Grid && w >= g.cover_width.max(8) + 2);
        if let Some(g) = grid {
            self.draw_grid(buf, theme, Rect { x: x0, y: top, width: w, height: bottom - top }, &visible, g);
        } else {
            self.cols = 1;
            self.draw_list(buf, area, theme, &visible);
        }
        if visible.is_empty() {
            let msg = if looks_like_location(self.query.trim()) {
                "Enter opens it".to_string()
            } else if let Some(q) = &self.searching {
                format!("Searching Project Gutenberg and Standard Ebooks for {q:?} …")
            } else if self.section == Section::Discover && !self.query.trim().is_empty() {
                "No books match. Enter searches Project Gutenberg and Standard Ebooks.".to_string()
            } else if self.filtering() {
                "No books match. Esc clears the filters.".to_string()
            } else if self.section == Section::Yours {
                "No books yet. Tab shows the list of free books; / and a URL or a path opens any book.".to_string()
            } else if self.section == Section::Computer {
                "No man pages or info manuals found.".to_string()
            } else if self.section == Section::Docs {
                "No API docs: DevDocs can't be reached (offline?)".to_string()
            } else if self.section == Section::Feeds {
                "No feeds yet. Open one with / and its address, or add it to your books.toml (format = \"feed\")."
                    .to_string()
            } else {
                "No books in the list.".to_string()
            };
            put(buf, x0 + 2, top + 1, w.saturating_sub(2), &msg, dim);
        }
        self.draw_footer(buf, area, theme, toast, visible.len());
        if let Some(c) = &self.chooser {
            draw_chooser(buf, area, theme, c);
        }
    }

    fn draw_list(&mut self, buf: &mut Buffer, area: Rect, theme: &Theme, visible: &[usize]) {
        let base = theme.base();
        let x0 = area.x + 1;
        let w = area.width.saturating_sub(2);
        let top = area.y + 3;
        let bottom = area.y + area.height - 1;
        self.list_top = top;
        self.fits = ((bottom - top) / 2).max(1) as usize;
        if self.selected >= visible.len() {
            self.selected = visible.len().saturating_sub(1);
        }
        if self.selected < self.scroll {
            self.scroll = self.selected;
        }
        if self.selected >= self.scroll + self.fits {
            self.scroll = self.selected + 1 - self.fits;
        }
        let items = self.items();
        for (row, i) in visible.iter().skip(self.scroll).take(self.fits).enumerate() {
            let it = &items[*i];
            let y = top + 2 * row as u16;
            let sel = self.scroll + row == self.selected;
            let mut st = base;
            if sel {
                st = st.patch(theme.el(Element::PopupSelected));
                for k in 0..2 {
                    put(buf, area.x, y + k, area.width, &" ".repeat(area.width as usize), st);
                }
            }
            let icon = if it.current {
                "▶"
            } else if it.finished {
                "✓"
            } else if it.in_state {
                "↺"
            } else {
                "◇"
            };
            let x = put(buf, x0, y, 2, icon, st.fg(theme.accent()));
            let right = if it.built_in {
                "in this program".to_string()
            } else if let Some(p) = &it.progress {
                p.clone()
            } else {
                it.entry.format.map(|k| k.label().to_string()).unwrap_or_default()
            };
            let rw = right.width() as u16;
            let tw = (x0 + w).saturating_sub(x + 1 + rw + 2) as usize;
            put(buf, x + 1, y, tw as u16, &truncate(&it.entry.full_title(), tw), st.add_modifier(Modifier::BOLD));
            put(buf, (x0 + w).saturating_sub(rw), y, rw, &right, st.patch(theme.dim()));
            let mut detail = Vec::new();
            let authors = it.entry.authors_text();
            if !authors.is_empty() {
                detail.push(authors);
            }
            detail.extend(it.entry.publisher.clone());
            if let Some(year) = it.entry.year {
                detail.push(year.to_string());
            }
            if self.section == Section::Discover && !it.entry.topics.is_empty() {
                detail.push(it.entry.topics.join(", "));
            }
            if detail.is_empty() {
                let about = matches!(self.section, Section::Computer | Section::Feeds | Section::Docs);
                let url = it.location.strip_prefix(crate::feed::PREFIX).unwrap_or(&it.location).to_string();
                detail.push(it.entry.description.clone().filter(|_| about).unwrap_or(url));
            }
            let dw = w.saturating_sub(3) as usize;
            put(buf, x0 + 3, y + 1, dw as u16, &truncate(&detail.join(" · "), dw), st.patch(theme.dim()));
        }
    }

    fn draw_footer(&self, buf: &mut Buffer, area: Rect, theme: &Theme, toast: Option<&str>, shown: usize) {
        let dim = theme.base().patch(theme.dim());
        let x0 = area.x + 1;
        let w = area.width.saturating_sub(2);
        let bottom = area.y + area.height - 1;
        let footer = match toast {
            Some(t) => t.to_string(),
            None => {
                let close = if self.no_book { "q quit" } else { "q back to the book" };
                let remove = if self.section == Section::Yours { " · d remove" } else { "" };
                let other = self.section.step(false).name();
                let view = if self.view == View::List { "grid" } else { "list" };
                if let Some(q) = &self.searching {
                    format!("Searching Project Gutenberg and Standard Ebooks for {q:?} …")
                } else if self.section == Section::Discover && !self.query.trim().is_empty() {
                    format!("Enter open · S search Gutenberg and Standard Ebooks · Tab {other} · {close}")
                } else {
                    format!("Enter open · Ctrl-p search your books · Tab {other} · v {view}{remove} · {close}")
                }
            }
        };
        let count = format!("{shown} of {}", self.items().len());
        put(buf, x0, bottom, w.saturating_sub(count.width() as u16 + 2), &footer, dim);
        put(buf, (x0 + w).saturating_sub(count.width() as u16), bottom, count.width() as u16, &count, dim);
    }

    fn draw_grid(&mut self, buf: &mut Buffer, theme: &Theme, area: Rect, visible: &[usize], g: Grid) {
        let base = theme.base();
        let cw = g.cover_width.max(8).min(area.width.saturating_sub(2));
        let cover_rows = ((cw as f32 * 1.5 / g.aspect.max(0.5)).round() as u16).max(4);
        let (cell_w, cell_h) = (cw + 2, cover_rows + 4);
        let cols = (area.width / cell_w).max(1);
        let rows = (area.height / cell_h).max(1);
        let gx = area.x + (area.width - cols * cell_w) / 2;
        self.cols = cols as usize;
        self.fits = (rows * cols) as usize;
        self.list_top = area.y;
        self.grid_x = gx;
        self.cell = (cell_w, cell_h);
        // Scroll by rows
        let sel_row = self.selected / self.cols;
        if sel_row < self.scroll {
            self.scroll = sel_row;
        }
        if sel_row >= self.scroll + rows as usize {
            self.scroll = sel_row + 1 - rows as usize;
        }
        if self.selected >= visible.len() {
            self.selected = visible.len().saturating_sub(1);
        }
        let first = self.scroll * self.cols;
        let items = self.items().to_vec();
        let mut spots = Vec::new();
        let covers = g.covers;
        for (n, i) in visible.iter().enumerate().skip(first).take(self.fits + self.fits) {
            let it = &items[*i];
            let key = crate::images::Covers::key(it.entry.cover.as_deref(), &it.location);
            if g.picker.is_some() && covers.get(&key).is_none() {
                let tx = g.tx.clone();
                covers.request(it.entry.cover.as_deref(), &it.location, move |k, img| {
                    let _ = tx.send(crate::app::Msg::Cover(k, img));
                });
            }
            // Only the ones on the screen are drawn; the next screen is fetched
            if n >= first + self.fits {
                continue;
            }
            let pos = (n - first) as u16;
            let x = gx + (pos % cols) * cell_w;
            let y = area.y + (pos / cols) * cell_h;
            let cover = Rect { x: x + 1, y: y + 1, width: cw, height: cover_rows };
            let mut drawn = false;
            if let (Some(picker), Some(Some(_))) = (g.picker, covers.get(&key)) {
                if let Some((proto, fc, fr)) = covers.protocol(picker, &key, cw, cover_rows) {
                    let r = Rect { x: cover.x + (cw - fc) / 2, y: cover.y + (cover_rows - fr), width: fc, height: fr };
                    ratatui::widgets::Widget::render(ratatui_image::Image::new(proto), r, buf);
                    spots.push((key.clone(), r.x, r.y));
                    drawn = true;
                }
            }
            if !drawn {
                generated_cover(buf, cover, theme, &it.entry);
            }
            let sel = first + pos as usize == self.selected;
            let selected = theme.props(Element::LibrarySelected);
            let tst = if sel {
                base.patch(theme.el(Element::LibraryTitle)).patch(theme.line_style(selected.border_color))
            } else {
                base.patch(theme.el(Element::LibraryTitle))
            };
            let title = truncate(&it.entry.full_title(), cw as usize);
            put(buf, x + 1, y + 1 + cover_rows, cw, &title, tst);
            let below = if it.built_in {
                "in this program".to_string()
            } else if let Some(p) = &it.progress {
                if it.finished {
                    format!("✓ {p}")
                } else {
                    p.clone()
                }
            } else {
                it.entry.authors_text()
            };
            put(buf, x + 1, y + 2 + cover_rows, cw, &truncate(&below, cw as usize), base.patch(theme.dim()));
            if sel {
                use ratatui::widgets::{Block, Borders, Widget};
                let r = Rect { x, y, width: cell_w, height: cell_h.min(area.y + area.height - y) };
                Block::default()
                    .borders(Borders::ALL)
                    .border_set(crate::ui::border_set(selected.border))
                    .border_style(base.patch(theme.line_style(selected.border_color)))
                    .render(r, buf);
            }
        }
        if spots != self.spots {
            self.spots = spots;
            self.moved = true;
        }
    }
}

/// A cover for a book without one: a box in a color from its title, with
/// the title and the authors
fn generated_cover(buf: &mut Buffer, r: Rect, theme: &Theme, e: &Entry) {
    let colors = [1u8, 2, 3, 4, 5, 6];
    let h = e.title.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    let bg = theme.ansi(colors[(h % colors.len() as u32) as usize]);
    let fg = if theme.dark { theme.ansi(0) } else { theme.ansi(15) };
    let st = TStyle::default().bg(bg).fg(fg);
    for y in r.y..r.y + r.height {
        put(buf, r.x, y, r.width, &" ".repeat(r.width as usize), st);
    }
    let inner = r.width.saturating_sub(2) as usize;
    let title = wrap(&e.full_title(), inner);
    let authors = wrap(&e.authors_text(), inner);
    let mut y = r.y + r.height / 4;
    for l in title.iter().take((r.height / 2) as usize) {
        let pad = (r.width as usize - l.width()) / 2;
        put(buf, r.x + pad as u16, y, r.width, l, st.add_modifier(Modifier::BOLD));
        y += 1;
    }
    y += 1;
    for l in authors.iter() {
        if y >= r.y + r.height - 1 {
            break;
        }
        let pad = (r.width as usize - l.width()) / 2;
        put(buf, r.x + pad as u16, y, r.width, l, st);
        y += 1;
    }
}

/// Words in lines of at most `w` columns
fn wrap(s: &str, w: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in s.split_whitespace() {
        let word = truncate(word, w);
        if !line.is_empty() && line.width() + 1 + word.width() > w {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(&word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// What the grid needs to draw covers
pub struct Grid<'a> {
    pub covers: &'a mut crate::images::Covers,
    /// `None`: no images (generated covers)
    pub picker: Option<&'a ratatui_image::picker::Picker>,
    /// Height of a cell divided by its width
    pub aspect: f32,
    pub cover_width: u16,
    pub tx: std::sync::mpsc::Sender<crate::app::Msg>,
}

fn draw_chooser(buf: &mut Buffer, area: Rect, theme: &Theme, c: &Chooser) {
    use ratatui::widgets::{Block, BorderType, Borders, Clear, Widget};
    let title = match c.what {
        Choice::Topic => " Topic ",
        Choice::Format => " Format ",
        Choice::Language => " Language ",
    };
    let lw = c.options.iter().map(|o| o.1.width() + 6).max().unwrap_or(10).max(20) as u16;
    let w = (lw + 4).min(area.width);
    let h = (c.options.len() as u16 + 2).min(area.height.saturating_sub(2));
    let rect = Rect { x: area.x + (area.width - w) / 2, y: area.y + (area.height - h) / 3, width: w, height: h };
    Clear.render(rect, buf);
    let base = theme.base();
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(base.fg(theme.accent()))
        .title(ratatui::text::Span::styled(title, base.fg(theme.accent()).add_modifier(Modifier::BOLD)))
        .style(base);
    let inner = block.inner(rect);
    block.render(rect, buf);
    let rows = inner.height as usize;
    let scroll = c.selected.saturating_sub(rows.saturating_sub(1));
    for (row, (_, label, n)) in c.options.iter().enumerate().skip(scroll).take(rows) {
        let y = inner.y + (row - scroll) as u16;
        let mut st = base;
        if row == c.selected {
            st = st.patch(theme.el(Element::PopupSelected));
            put(buf, inner.x, y, inner.width, &" ".repeat(inner.width as usize), st);
        }
        put(buf, inner.x + 1, y, inner.width.saturating_sub(2), label, st);
        let count = n.to_string();
        put(
            buf,
            inner.x + inner.width.saturating_sub(count.len() as u16 + 1),
            y,
            count.len() as u16,
            &count,
            st.patch(theme.dim()),
        );
    }
}

/// A URL or a path, typed in the filter
fn looks_like_location(q: &str) -> bool {
    ["http://", "https://", "file://", "/", "~/", "./", "../"].iter().any(|p| q.starts_with(p))
}

fn put(buf: &mut Buffer, x: u16, y: u16, max_w: u16, text: &str, style: TStyle) -> u16 {
    if max_w == 0 {
        return x;
    }
    buf.set_stringn(x, y, text, max_w as usize, style).0
}

fn truncate(s: &str, w: usize) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    if s.width() <= w {
        return s.to_string();
    }
    let mut out = String::new();
    let mut cw = 0;
    for g in s.graphemes(true) {
        let gw = g.width();
        if cw + gw + 1 > w {
            break;
        }
        out.push_str(g);
        cw += gw;
    }
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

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
}
