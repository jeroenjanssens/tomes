//! The Explore page (`tomes:explore`): things to read that you haven't.
//!
//! Opens at once with no network on the first frame. What's known from
//! the state (curated books not yet opened, feeds with unread items,
//! static Wikipedia links) shows immediately. Network content (HN and
//! Lobsters top stories) is fetched in the background and fills in when
//! ready.

pub const KEY: &str = "tomes:explore";

use crate::config::{enabled, BookState, Service, State};
use crate::feed;
use crate::library;
use crate::model::build::{dim, linked, PageBuilder};
use crate::model::{Block, Run};
use crate::source::Source;

// ─────────────────────────────────────────────── data types

/// A story from HN or Lobsters, fetched in the background.
#[derive(Clone, Debug)]
pub struct StoryLink {
    pub title: String,
    pub url: String,
    /// "Hacker News" or "Lobsters"
    pub source: String,
}

/// A book from the curated list that hasn't been opened yet
struct BookLink {
    title: String,
    url: String,
    authors: String,
}

/// A feed with unread items
struct FeedLink {
    title: String,
    url: String,
    unread: usize,
    total: usize,
}

// ─────────────────────────────────────────────── collecting offline data

/// Books from the curated list not yet opened (up to `limit`).
fn unoopened_books(state: &State, limit: usize) -> Vec<BookLink> {
    let (all, _) = library::books();
    all.into_iter()
        .filter(|e| {
            // Only real books (not feeds)
            matches!(
                e.format,
                None | Some(library::Kind::Quarto)
                    | Some(library::Kind::Bookdown)
                    | Some(library::Kind::JupyterBook)
                    | Some(library::Kind::Mdbook)
                    | Some(library::Kind::Epub)
                    | Some(library::Kind::Markdown)
                    | Some(library::Kind::Sphinx)
                    | Some(library::Kind::Mkdocs)
                    | Some(library::Kind::Pkgdown)
            )
        })
        .filter(|e| {
            // Not yet opened: either not in state, or opened == 0
            let key = crate::source::key_of_address(&e.url).unwrap_or_else(|| e.url.clone());
            state.books.get(&key).map(|b: &BookState| b.opened == 0).unwrap_or(true)
        })
        .take(limit)
        .map(|e| BookLink { title: e.full_title(), url: e.location(), authors: e.authors_text() })
        .collect()
}

/// Feeds (from the library) that have unread items, based on cached state.
fn feeds_with_unread(state: &State) -> Vec<FeedLink> {
    let (all, _) = library::books();
    let mut out = Vec::new();
    for e in &all {
        if e.format != Some(library::Kind::Feed) {
            continue;
        }
        let feed_key = crate::address::Address::Feed(e.url.clone()).to_string();
        let st = state.books.get(&feed_key);
        let visited = st.map(|b: &BookState| &b.visited).cloned().unwrap_or_default();
        let unread_marked = st.map(|b: &BookState| &b.unread_marked).cloned().unwrap_or_default();
        if let Some((unread, total)) = feed::unread(&e.url, &visited, &unread_marked) {
            if unread > 0 {
                out.push(FeedLink { title: e.title.clone(), url: feed_key, unread, total });
            }
        }
    }
    out
}

// ─────────────────────────────────────────────── background story fetch

/// Fetch top stories from HN and Lobsters (called on a background thread).
/// Returns up to `limit` stories from each source that is on.
pub fn fetch_stories(limit: usize) -> Vec<StoryLink> {
    use crate::news::{fetch, Site};
    let mut out = Vec::new();
    if enabled(Service::HackerNews) {
        if let Some(feed) = fetch(Site::Hn("")) {
            for item in feed.items.into_iter().take(limit) {
                if let Some(url) = item.link {
                    out.push(StoryLink { title: item.title, url, source: "Hacker News".into() });
                }
            }
        }
    }
    if enabled(Service::Lobsters) {
        if let Some(feed) = fetch(Site::Lobsters) {
            for item in feed.items.into_iter().take(limit) {
                if let Some(url) = item.link {
                    out.push(StoryLink { title: item.title, url, source: "Lobsters".into() });
                }
            }
        }
    }
    out
}

/// Popular API docs (DevDocs slugs) you haven't downloaded, at most `n`
fn docs_to_try(downloaded: &[(String, String)], n: usize) -> Vec<(String, String)> {
    const POPULAR: [(&str, &str); 10] = [
        ("python", "Python"),
        ("javascript", "JavaScript"),
        ("rust", "Rust"),
        ("bash", "Bash"),
        ("git", "Git"),
        ("pandas", "pandas"),
        ("numpy", "NumPy"),
        ("node", "Node.js"),
        ("postgresql", "PostgreSQL"),
        ("css", "CSS"),
    ];
    // A downloaded `python~3.14` counts for `python`
    let have = |slug: &str| downloaded.iter().any(|(s, _)| s == slug || s.split('~').next() == Some(slug));
    POPULAR.iter().filter(|(slug, _)| !have(slug)).take(n).map(|(s, t)| (s.to_string(), t.to_string())).collect()
}

// ─────────────────────────────────────────────── source

/// Captures everything available at open time; `stories` are added when
/// the background task finishes.
pub struct ExploreSource {
    books: Vec<BookLink>,
    feeds: Vec<FeedLink>,
    /// API docs you might want: (DevDocs slug, name), not downloaded yet
    docs: Vec<(String, String)>,
    pub(crate) stories: Vec<StoryLink>,
}

impl ExploreSource {
    /// Build from the current state, plus any stories already fetched.
    pub fn new(state: &State, stories: Vec<StoryLink>) -> Self {
        let books = if enabled(Service::Books) { unoopened_books(state, 5) } else { Vec::new() };
        let feeds = if enabled(Service::Feeds) { feeds_with_unread(state) } else { Vec::new() };
        let docs = if enabled(Service::Devdocs) { docs_to_try(&crate::devdocs::downloaded(), 5) } else { Vec::new() };
        ExploreSource { books, feeds, docs, stories }
    }

    pub(crate) fn build_page(&self) -> crate::model::Page {
        let mut b = PageBuilder::new("index.html");
        b = b.h(1, "Explore");

        // ── Books to try ─────────────────────────────────────────────────────
        if !self.books.is_empty() {
            b = b.h(2, "Books to try");
            let mut items: Vec<Vec<Block>> = Vec::new();
            for bk in &self.books {
                let idx = b.external(&bk.url);
                let link_run = linked(&bk.title, idx);
                let mut runs = vec![link_run];
                if !bk.authors.is_empty() {
                    runs.push(dim(format!("  — {}", bk.authors)));
                }
                items.push(vec![Block::Para(runs)]);
            }
            b = b.list(false, items);
        }

        // ── Top stories ───────────────────────────────────────────────────────
        let stories_on = enabled(Service::HackerNews) || enabled(Service::Lobsters);
        if stories_on {
            b = b.h(2, "Top stories");
            if self.stories.is_empty() {
                b = b.para(vec![dim("Loading…")]);
            } else {
                let mut items: Vec<Vec<Block>> = Vec::new();
                for s in &self.stories {
                    let idx = b.external(&s.url);
                    let link_run = linked(&s.title, idx);
                    let source_run = dim(format!("  — {}", s.source));
                    items.push(vec![Block::Para(vec![link_run, source_run])]);
                }
                b = b.list(false, items);
            }
        }

        // ── Wikipedia ─────────────────────────────────────────────────────────
        if enabled(Service::Wikipedia) {
            b = b.h(2, "Wikipedia");
            let mut items: Vec<Vec<Block>> = Vec::new();
            {
                let idx = b.external("https://en.wikipedia.org/wiki/Special:Random");
                items.push(vec![Block::Para(vec![
                    linked("Random article", idx),
                    dim("  — a random Wikipedia article"),
                ])]);
            }
            {
                // The featured article: today's main page redirects there
                let idx = b.external("https://en.wikipedia.org/wiki/Wikipedia:Today%27s_featured_article");
                items.push(vec![Block::Para(vec![
                    linked("Featured article", idx),
                    dim("  — today's featured Wikipedia article"),
                ])]);
            }
            b = b.list(false, items);
        }

        // ── API docs ──────────────────────────────────────────────────────────
        if !self.docs.is_empty() {
            b = b.h(2, "API docs");
            let mut items: Vec<Vec<Block>> = Vec::new();
            for (slug, name) in &self.docs {
                let idx = b.external(format!("{}{slug}", crate::devdocs::PREFIX));
                items.push(vec![Block::Para(vec![linked(name, idx), dim("  — from DevDocs, to read offline")])]);
            }
            b = b.list(false, items);
        }

        // ── Your feeds ────────────────────────────────────────────────────────
        if !self.feeds.is_empty() {
            b = b.h(2, "Your feeds");
            let mut items: Vec<Vec<Block>> = Vec::new();
            for f in &self.feeds {
                let idx = b.external(&f.url);
                let link_run = linked(&f.title, idx);
                let count_run = dim(format!("  — {} unread of {}", f.unread, f.total));
                items.push(vec![Block::Para(vec![link_run, count_run])]);
            }
            b = b.list(false, items);
        }

        // If nothing at all to show (sources off, library empty, no feeds)
        if self.books.is_empty() && !stories_on && !enabled(Service::Wikipedia) && self.feeds.is_empty() {
            b = b.para(vec![Run::plain("Enable sources in the configuration to see content here.")]);
        }

        b.build()
    }
}

impl Source for ExploreSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        (path == "index.html").then(|| {
            b"<html><head><title>Explore</title></head>\
              <body><main><h1>Explore</h1></main></body></html>"
                .to_vec()
        })
    }

    fn key(&self) -> String {
        KEY.to_string()
    }

    fn page(&self, path: &str) -> Option<crate::model::Page> {
        (path == "index.html").then(|| self.build_page())
    }
}

// ─────────────────────────────────────────────── unit tests

#[cfg(test)]
mod tests {

    #[test]
    fn api_docs_to_try_leave_out_what_you_have() {
        let have =
            vec![("python~3.14".to_string(), "Python 3.14".to_string()), ("bash".to_string(), "Bash".to_string())];
        let got: Vec<String> = docs_to_try(&have, 3).into_iter().map(|(s, _)| s).collect();
        assert_eq!(got, ["javascript", "rust", "git"]);
    }

    use super::*;
    use crate::config::{Sources, State};
    use crate::env;

    fn page_text(page: &crate::model::Page) -> String {
        let mut out = String::new();
        for b in &page.blocks {
            match b {
                Block::Heading { runs, .. } | Block::Para(runs) => {
                    for r in runs {
                        out.push_str(&r.text);
                        out.push(' ');
                    }
                }
                Block::List { items, .. } => {
                    for item in items {
                        for blk in item {
                            if let Block::Para(runs) = blk {
                                for r in runs {
                                    out.push_str(&r.text);
                                    out.push(' ');
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        out
    }

    fn page_headings(page: &crate::model::Page) -> Vec<String> {
        page.blocks
            .iter()
            .filter_map(|b| match b {
                Block::Heading { runs, .. } => Some(runs.iter().map(|r| r.text.clone()).collect()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn explore_opens_without_network_sources_off() {
        crate::config::with_test_home(|_| {
            // Turn off all network sources
            let sources =
                Sources { include: None, exclude: vec![Service::HackerNews, Service::Lobsters, Service::Wikipedia] };
            let _guard = env::set_test_env(env::Env::new(7, &sources));
            let state = State::default();
            let src = ExploreSource::new(&state, Vec::new());
            let page = src.build_page();
            // Page builds without panic and has a title
            let text = page_text(&page);
            assert!(text.contains("Explore"), "h1 missing; text: {text}");
        });
    }

    #[test]
    fn explore_no_stories_shows_loading_when_sources_on() {
        crate::config::with_test_home(|_| {
            let state = State::default();
            let src = ExploreSource::new(&state, Vec::new());
            let page = src.build_page();
            let text = page_text(&page);
            // HN and Lobsters are on by default, so "Top stories" shows with "Loading…"
            if enabled(Service::HackerNews) || enabled(Service::Lobsters) {
                assert!(
                    text.contains("Top stories") || text.contains("Loading"),
                    "stories section or loading missing; text: {text}"
                );
            }
        });
    }

    #[test]
    fn explore_stories_appear_when_provided() {
        crate::config::with_test_home(|_| {
            let state = State::default();
            let stories = vec![
                StoryLink {
                    title: "Test Story One".into(),
                    url: "https://example.com/1".into(),
                    source: "Hacker News".into(),
                },
                StoryLink {
                    title: "Test Story Two".into(),
                    url: "https://example.com/2".into(),
                    source: "Lobsters".into(),
                },
            ];
            let src = ExploreSource::new(&state, stories);
            let page = src.build_page();
            let text = page_text(&page);
            assert!(text.contains("Test Story One"), "story 1 missing; text snippet: {}", &text[..200.min(text.len())]);
            assert!(text.contains("Test Story Two"), "story 2 missing");
        });
    }

    #[test]
    fn explore_outline_has_sections() {
        crate::config::with_test_home(|_| {
            let state = State::default();
            let src = ExploreSource::new(&state, Vec::new());
            let page = src.build_page();
            let headings = page_headings(&page);
            // Wikipedia section present when Wikipedia is on (default)
            if enabled(Service::Wikipedia) {
                assert!(headings.iter().any(|h| h == "Wikipedia"), "Wikipedia section missing");
            }
        });
    }

    #[test]
    fn explore_wikipedia_off_no_section() {
        crate::config::with_test_home(|_| {
            let sources = Sources { include: None, exclude: vec![Service::Wikipedia] };
            let _guard = env::set_test_env(env::Env::new(7, &sources));
            let state = State::default();
            let src = ExploreSource::new(&state, Vec::new());
            let page = src.build_page();
            let headings = page_headings(&page);
            assert!(!headings.iter().any(|h| h == "Wikipedia"), "Wikipedia shown when off");
        });
    }

    #[test]
    fn explore_source_key_is_correct() {
        crate::config::with_test_home(|_| {
            let state = State::default();
            let src = ExploreSource::new(&state, Vec::new());
            assert_eq!(src.key(), KEY);
        });
    }
}
