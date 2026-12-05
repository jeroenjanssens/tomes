//! Search across your books: the ones that can be read without downloading
//! (cached books from the web, books on your computer, EPUBs, the book built
//! into the program). An index per book, built on a background thread, book
//! by book; they stay in memory while tomes runs.

use std::sync::Arc;

use crate::book::Book;
use crate::search::{Hit, Index};
use crate::source::Source;

/// A book in the search, and its index
pub struct Indexed {
    /// What opens it
    pub location: String,
    /// The key its state is under
    pub key: String,
    /// Short, for results: `R for Data Science`
    pub title: String,
    pub index: Index,
}

/// A result: which book, and which entry of its index
pub struct LibHit {
    pub book: usize,
    pub hit: Hit,
}

/// The books to search: (location, title), from "Your books" and feeds
/// in the library, without downloading anything
pub fn books(state: &crate::config::State) -> Vec<(String, String)> {
    let lib = crate::libpage::Library::new(state, "", false);
    let mut out: Vec<(String, String)> = Vec::new();
    for it in lib.yours {
        if out.iter().any(|(l, _)| *l == it.location) {
            continue;
        }
        out.push((it.location.clone(), it.entry.full_title()));
    }
    // Include feeds that have a cached archive (no network access)
    for it in lib.feeds {
        // Skip the virtual "All unread" entry
        if it.location == crate::feed::unread::UNREAD_PREFIX {
            continue;
        }
        if out.iter().any(|(l, _)| *l == it.location) {
            continue;
        }
        // Only include feeds with something archived
        let feed_url;
        let url = match crate::address::Address::parse(&it.location).ok() {
            Some(crate::address::Address::Feed(u)) => {
                feed_url = u;
                feed_url.as_str()
            }
            _ => &it.location,
        };
        if crate::feed::archived(url).is_some_and(|f| !f.items.is_empty()) {
            out.push((it.location.clone(), it.entry.full_title()));
        }
    }
    out
}

/// A source for a book that reads nothing from the web
pub fn offline_source(location: &str) -> Option<Arc<dyn Source>> {
    if location.starts_with("http://") || location.starts_with("https://") {
        if let Some(b) = crate::source::built_in().filter(|b| b.url == location) {
            return Some(b);
        }
        return crate::source::UrlSource::cached_only(location).map(|s| Arc::new(s) as Arc<dyn Source>);
    }
    // Feeds: use the archive only, no network access
    if let Ok(crate::address::Address::Feed(url)) = crate::address::Address::parse(location) {
        return crate::feed::FeedSource::from_archive(&url).map(|s| Arc::new(s) as Arc<dyn Source>);
    }
    crate::source::open_location(location).ok()
}

/// Index one book (every page that can be read)
pub fn index_book(location: &str, title: &str) -> Option<Indexed> {
    let source = offline_source(location)?;
    let key = source.key();
    let mut book = Book::open(source).ok()?;
    book.load_all_now();
    let mut index = Index::default();
    for href in book.order.clone() {
        if let Some(p) = book.parsed.get(&href).cloned() {
            let label = book.label(&href);
            index.add(&p, &label);
        }
    }
    let title = if title.is_empty() || title.starts_with('/') || title.contains("://") {
        book.info.title.clone()
    } else {
        title.to_string()
    };
    Some(Indexed { location: location.to_string(), key, title, index })
}

/// Search every indexed book; the best results first
pub fn search(books: &[Indexed], query: &str, limit: usize) -> Vec<LibHit> {
    let mut hits: Vec<LibHit> = books
        .iter()
        .enumerate()
        .flat_map(|(i, b)| b.index.search(query, limit).into_iter().map(move |hit| LibHit { book: i, hit }))
        .collect();
    hits.sort_by_key(|a| std::cmp::Reverse(a.hit.score));
    hits.truncate(limit);
    hits
}

/// A book's title, short enough for a result
pub fn short_title(title: &str) -> String {
    let t = title.split(':').next().unwrap_or(title).trim();
    let t = t.split(" (").next().unwrap_or(t);
    if t.chars().count() > 28 {
        format!("{}…", t.chars().take(27).collect::<String>())
    } else {
        t.to_string()
    }
}
