//! The welcome page (`tomes:welcome`): a one-page guide for new users.
//!
//! Built as the model directly (like man pages and feeds), so links,
//! search, Backspace, and the outline work as anywhere.

pub const KEY: &str = "tomes:welcome";

use crate::config::{enabled, Service, State};
use crate::keys::{Action, Keymap};
use crate::model::build::{dim, linked, PageBuilder};
use crate::model::{Block, Run, Style};
use crate::source::Source;

// ─────────────────────────────────────────────────── data captured at open time

/// A recent book for the Continue section
pub struct BookEntry {
    pub title: String,
    pub location: String,
}

/// The six key bindings shown in "Keys to know"
pub struct WelcomeKeys {
    pub which_key: String, // "Space" or ","
    pub outline: String,   // e.g. "Space E"
    pub library: String,   // e.g. "Space o"
    pub search: String,    // e.g. "Ctrl-p"
    pub all_keys: String,  // e.g. "?"
    pub back: String,      // e.g. "Backspace"
}

impl WelcomeKeys {
    pub fn from_keymap(keymap: &Keymap) -> Self {
        let first = |a: Action| -> String { keymap.keys_for(a).into_iter().next().unwrap_or_else(|| "(none)".into()) };
        // The leader is "Space" (vim) or "," (less); derive from the map.
        let leader =
            if keymap.map.keys().any(|k| k.starts_with("space ")) { "Space".to_string() } else { ",".to_string() };
        // For Back, prefer "Backspace" if bound — it's more memorable for new users
        // than shorter alternatives like "Ctrl-o"
        let back_keys = keymap.keys_for(Action::Back);
        let back = back_keys
            .iter()
            .find(|k| k.as_str() == "Backspace")
            .or_else(|| back_keys.first())
            .cloned()
            .unwrap_or_else(|| "(none)".into());
        WelcomeKeys {
            which_key: leader,
            outline: first(Action::FocusSidebar),
            library: first(Action::OpenBook),
            search: first(Action::Find),
            all_keys: first(Action::Commands),
            back,
        }
    }
}

// ─────────────────────────────────────────────────── service-driven Try links

/// One "Try" link
pub struct TryLink {
    pub label: String,
    pub location: String,
    pub hint: String,
}

/// The Try links for the services that are on
pub fn try_links() -> Vec<TryLink> {
    let mut out = Vec::new();
    if enabled(Service::HackerNews) {
        out.push(TryLink {
            label: "Hacker News".into(),
            location: "https://news.ycombinator.com/".into(),
            hint: "stories and discussions".into(),
        });
    }
    if enabled(Service::Man) {
        out.push(TryLink { label: "man ls".into(), location: "man:ls".into(), hint: "man page for ls".into() });
    }
    if enabled(Service::Tldr) {
        out.push(TryLink { label: "tldr tar".into(), location: "tldr:tar".into(), hint: "common uses of tar".into() });
    }
    if enabled(Service::Wikipedia) {
        out.push(TryLink {
            label: "Wikipedia: Unix".into(),
            location: "wikipedia:en:Unix".into(),
            hint: "Wikipedia article".into(),
        });
    }
    if enabled(Service::Books) {
        out.push(TryLink {
            label: "R for Data Science".into(),
            location: "https://r4ds.hadley.nz/".into(),
            hint: "free book".into(),
        });
    }
    out
}

// ─────────────────────────────────────────────────── source

/// The source for `tomes:welcome`.
///
/// Captures a snapshot of recent books and key bindings at the moment it is
/// created; built fresh each time `open_welcome_page` is called.
pub struct WelcomeSource {
    pub(crate) recent: Vec<BookEntry>,
    pub(crate) keys: WelcomeKeys,
    pub(crate) config_path: String,
}

impl WelcomeSource {
    pub fn new(state: &State, keymap: &Keymap) -> Self {
        let config_path =
            crate::config::config_path().map(|p| p.display().to_string()).unwrap_or_else(|| "config.toml".into());

        // Collect recent books (last 5), companion book first
        let built_in_key = crate::source::built_in().map(|b| b.key.to_string());
        let companion_entry = built_in_key.as_ref().and_then(|bk| {
            state.books.get(bk).and_then(|b| {
                let title = b.title.clone()?;
                let location = b.location.clone()?;
                Some(BookEntry { title, location })
            })
        });

        let mut recent: Vec<(u64, BookEntry)> = state
            .books
            .iter()
            .filter(|(key, b)| {
                // Skip internal / non-book keys
                if *key == crate::source::NO_BOOK || key.starts_with("tomes:") {
                    return false;
                }
                // Skip entries without a usable title and location
                if b.title.as_ref().is_none_or(|t| t.trim().is_empty()) || b.location.is_none() {
                    return false;
                }
                // Skip the companion book; it's prepended separately
                if built_in_key.as_deref() == Some(key.as_str()) {
                    return false;
                }
                true
            })
            .filter_map(|(_, b)| {
                let title = b.title.clone()?;
                let location = b.location.clone()?;
                Some((b.opened, BookEntry { title, location }))
            })
            .collect();

        recent.sort_by_key(|a| std::cmp::Reverse(a.0));
        let mut recent: Vec<BookEntry> = recent.into_iter().take(5).map(|(_, e)| e).collect();

        // Companion book first
        if let Some(c) = companion_entry {
            recent.insert(0, c);
            recent.truncate(5);
        }

        WelcomeSource { recent, keys: WelcomeKeys::from_keymap(keymap), config_path }
    }

    pub(crate) fn build_page(&self) -> crate::model::Page {
        let app_name = crate::config::app_name();
        let title = format!("{app_name} · a terminal reader for books, articles, and docs");

        let mut b = PageBuilder::new("index.html");

        // ── Title ────────────────────────────────────────────────────────────
        b = b.h(1, &title);

        // ── Continue ─────────────────────────────────────────────────────────
        if !self.recent.is_empty() {
            b = b.h(2, "Continue");
            let mut continue_items: Vec<Vec<Block>> = Vec::new();
            for e in &self.recent {
                let idx = b.external(&e.location);
                let run = linked(&e.title, idx);
                continue_items.push(vec![Block::Para(vec![run])]);
            }
            b = b.list(false, continue_items);
        }

        // ── Keys to know ─────────────────────────────────────────────────────
        b = b.h(2, "Keys to know");
        let keys = [
            (format!("{} (wait)", self.keys.which_key), "every key that follows it, as you type"),
            (self.keys.outline.clone(), "the outline"),
            (self.keys.library.clone(), "the library: your books, free books"),
            (self.keys.search.clone(), "search the book, your library, or the web"),
            (self.keys.all_keys.clone(), "every key on one page"),
            (self.keys.back.clone(), "back"),
        ];
        let cell =
            |runs: Vec<Run>| crate::model::Cell { runs, align: crate::model::Align::Left, colspan: 1, header: false };
        let rows = keys
            .iter()
            .map(|(k, what)| {
                vec![
                    cell(vec![Run::styled(k, Style { code: true, ..Style::default() })]),
                    cell(vec![Run::plain(*what)]),
                ]
            })
            .collect();
        let table = crate::model::Table { caption: Vec::new(), header_rows: 0, rows, collapsed: false };
        b = b.push(Block::Table(table));

        // ── Try ──────────────────────────────────────────────────────────────
        let links = try_links();
        if !links.is_empty() {
            b = b.h(2, "Try");
            let mut try_items: Vec<Vec<Block>> = Vec::new();
            for l in &links {
                let idx = b.external(&l.location);
                let link_run = linked(&l.label, idx);
                let hint_run = dim(format!("  — {}", l.hint));
                try_items.push(vec![Block::Para(vec![link_run, hint_run])]);
            }
            b = b.list(false, try_items);
        }

        // ── Settings ─────────────────────────────────────────────────────────
        b = b.rule();
        b = b.para(vec![
            dim("Your settings: "),
            Run::styled(&self.config_path, Style { code: true, dim: true, ..Style::default() }),
        ]);

        b.build()
    }
}

impl Source for WelcomeSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        // `Book::open` calls `read` to get HTML for format detection and
        // book-info extraction. Return minimal HTML; the real content comes
        // from `page()` below.
        (path == "index.html").then(|| {
            let app_name = crate::config::app_name();
            format!(
                "<html><head><title>{app_name}</title></head>\
                 <body><main><h1>{app_name}</h1></main></body></html>"
            )
            .into_bytes()
        })
    }

    fn key(&self) -> String {
        KEY.to_string()
    }

    fn page(&self, path: &str) -> Option<crate::model::Page> {
        (path == "index.html").then(|| self.build_page())
    }
}

// ─────────────────────────────────────────────────── unit tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{BookState, State};
    use crate::keys::Keymap;
    use std::collections::HashMap;

    fn default_keymap() -> Keymap {
        Keymap::new("vim", &HashMap::new()).0
    }

    fn state_with_books(books: &[(&str, &str, &str, u64)]) -> State {
        // (key, title, location, opened)
        let mut state = State::default();
        for (key, title, location, opened) in books {
            let b = BookState {
                title: Some(title.to_string()),
                location: Some(location.to_string()),
                opened: *opened,
                ..Default::default()
            };
            state.books.insert(key.to_string(), b);
        }
        state
    }

    fn blocks_text(blocks: &[Block]) -> String {
        blocks
            .iter()
            .flat_map(|b| match b {
                Block::Heading { runs, .. } => runs.iter().map(|r| r.text.clone()).collect::<Vec<_>>(),
                Block::Para(runs) => runs.iter().map(|r| r.text.clone()).collect::<Vec<_>>(),
                Block::List { items, .. } => items
                    .iter()
                    .flat_map(|i| {
                        i.iter()
                            .flat_map(|b| match b {
                                Block::Para(runs) => runs.iter().map(|r| r.text.clone()).collect::<Vec<_>>(),
                                _ => vec![],
                            })
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>(),
                Block::Table(t) => {
                    t.rows.iter().flatten().flat_map(|c| c.runs.iter().map(|r| r.text.clone())).collect()
                }
                Block::DefList(entries) => entries
                    .iter()
                    .flat_map(|(term, body)| {
                        let mut v: Vec<String> = term.iter().map(|r| r.text.clone()).collect();
                        v.extend(body.iter().flat_map(|b| match b {
                            Block::Para(runs) => runs.iter().map(|r| r.text.clone()).collect::<Vec<_>>(),
                            _ => vec![],
                        }));
                        v
                    })
                    .collect::<Vec<_>>(),
                _ => vec![],
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    #[test]
    fn continue_shows_recent_books() {
        crate::config::with_test_home(|_| {
            let state = state_with_books(&[
                ("https://r4ds.hadley.nz/", "R for Data Science", "https://r4ds.hadley.nz/", 1000),
                ("https://rust-book.cs.brown.edu/", "The Rust Book", "https://rust-book.cs.brown.edu/", 2000),
            ]);
            let km = default_keymap();
            let src = WelcomeSource::new(&state, &km);
            let page = src.build_page();
            let text = blocks_text(&page.blocks);
            assert!(text.contains("Continue"), "Continue heading missing");
            assert!(text.contains("Rust Book"), "Recent book missing; text: {text}");
            assert!(text.contains("R for Data Science"), "Second book missing; text: {text}");
        });
    }

    #[test]
    fn recent_books_sorted_newest_first() {
        crate::config::with_test_home(|_| {
            let state = state_with_books(&[
                ("https://a.example.com/", "Book A", "https://a.example.com/", 1000),
                ("https://b.example.com/", "Book B", "https://b.example.com/", 3000),
                ("https://c.example.com/", "Book C", "https://c.example.com/", 2000),
            ]);
            let km = default_keymap();
            let src = WelcomeSource::new(&state, &km);
            // B opened last → first in list
            assert_eq!(src.recent[0].title, "Book B");
            assert_eq!(src.recent[1].title, "Book C");
            assert_eq!(src.recent[2].title, "Book A");
        });
    }

    #[test]
    fn continue_empty_when_no_books() {
        crate::config::with_test_home(|_| {
            let state = State::default();
            let km = default_keymap();
            let src = WelcomeSource::new(&state, &km);
            let page = src.build_page();
            let has_continue = page.blocks.iter().any(|b| {
                matches!(b, Block::Heading { runs, .. }
                    if runs.iter().any(|r| r.text == "Continue"))
            });
            assert!(!has_continue, "Continue should not appear with no books");
        });
    }

    #[test]
    fn keys_show_in_page() {
        crate::config::with_test_home(|_| {
            let state = State::default();
            let km = default_keymap();
            let src = WelcomeSource::new(&state, &km);
            let page = src.build_page();
            let keys: Vec<String> = page
                .blocks
                .iter()
                .flat_map(|b| match b {
                    // The keys' column
                    Block::Table(t) => t.rows.iter().flat_map(|r| r[0].runs.iter().map(|r| r.text.clone())).collect(),
                    _ => vec![],
                })
                .collect();
            assert!(keys.iter().any(|k| k.contains("Space")), "Space leader missing; got: {keys:?}");
            assert!(keys.iter().any(|k| k.contains("Ctrl-p")), "Ctrl-p missing; got: {keys:?}");
            assert!(keys.iter().any(|k| k == "Backspace"), "Backspace missing; got: {keys:?}");
            assert!(keys.iter().any(|k| k == "?"), "? missing; got: {keys:?}");
        });
    }

    #[test]
    fn remapped_key_shows_in_page() {
        crate::config::with_test_home(|_| {
            use crate::keys::KeyValue;
            let extra: HashMap<String, KeyValue> =
                [("back".to_string(), KeyValue::Many(vec!["ctrl-b".to_string()]))].into_iter().collect();
            let km = Keymap::new("vim", &extra).0;
            let state = State::default();
            let src = WelcomeSource::new(&state, &km);
            let page = src.build_page();
            let keys: Vec<String> = page
                .blocks
                .iter()
                .flat_map(|b| match b {
                    // The keys' column
                    Block::Table(t) => t.rows.iter().flat_map(|r| r[0].runs.iter().map(|r| r.text.clone())).collect(),
                    _ => vec![],
                })
                .collect();
            // The first key for Back should now be Ctrl-b, not Backspace
            assert!(keys.iter().any(|k| k.contains("Ctrl-b")), "remapped key missing; got: {keys:?}");
        });
    }

    #[test]
    fn try_excludes_off_sources() {
        crate::config::with_test_home(|_| {
            use crate::config::Sources;
            use crate::env;
            let sources = Sources { include: None, exclude: vec![Service::HackerNews] };
            let _guard = env::set_test_env(env::Env::new(7, &sources));
            let links = try_links();
            assert!(
                !links.iter().any(|l| l.label.contains("Hacker")),
                "HN should not appear when off; got: {:?}",
                links.iter().map(|l| &l.label).collect::<Vec<_>>()
            );
        });
    }

    #[test]
    fn source_key_is_welcome() {
        crate::config::with_test_home(|_| {
            let state = State::default();
            let km = default_keymap();
            let src = WelcomeSource::new(&state, &km);
            assert_eq!(src.key(), KEY);
        });
    }

    #[test]
    fn start_welcome_config_roundtrip() {
        use crate::config::Start;
        let cfg: crate::config::Config = toml::from_str("start = \"welcome\"\n").unwrap();
        assert_eq!(cfg.start, Start::Welcome);
    }
}
