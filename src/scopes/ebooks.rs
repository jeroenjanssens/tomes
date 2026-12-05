//! Ebook catalog search scope.
//!
//! Delegates to `crate::catalog::search`, which queries Project Gutenberg
//! and Standard Ebooks in parallel. Results are cached by the catalog
//! module itself (the response HTML is cached by `http_get`'s caching for
//! online sources).
//!
//! This scope is "far" in that it may do HTTP, but it's driven by `catalog::search`
//! which handles its own requests.

use crate::app::{PickAction, PickItem};
use crate::library::Entry;

/// Search both ebook catalogs and return `PickItem`s.
/// Opens the ebook by its URL (the EPUB is downloaded on first open).
pub fn search(query: &str) -> Vec<PickItem> {
    let entries = crate::catalog::search(query);
    entries_to_items(entries)
}

pub fn entries_to_items(entries: Vec<Entry>) -> Vec<PickItem> {
    entries
        .into_iter()
        .map(|e| {
            let detail = match (e.authors.first(), e.publisher.as_deref()) {
                (Some(a), Some(p)) => format!("{a} · {p}"),
                (Some(a), None) => a.clone(),
                (None, Some(p)) => p.to_string(),
                (None, None) => String::new(),
            };
            PickItem {
                icon: "📚".to_string(),
                text: e.title.clone(),
                detail,
                action: PickAction::Exec(format!("open {}", e.url)),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{parse_gutenberg, parse_standard_ebooks};

    #[test]
    fn parse_standard_ebooks_fixture() {
        let html = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/catalogs/standardebooks.html"
        ))
        .expect("standard ebooks fixture");
        let entries = parse_standard_ebooks(&html);
        // The fixture must contain at least one entry
        assert!(!entries.is_empty(), "standard ebooks fixture should have results");
        // Check conversion to items
        let items = entries_to_items(entries);
        assert!(!items.is_empty());
        let first = &items[0];
        assert!(!first.text.is_empty(), "title empty");
        match &first.action {
            PickAction::Exec(cmd) => assert!(cmd.starts_with("open "), "cmd: {cmd}"),
            other => panic!("expected Exec, got {other:?}"),
        }
    }

    #[test]
    fn parse_gutenberg_fixture() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/catalogs/gutenberg.opds"))
            .expect("gutenberg fixture");
        let entries = parse_gutenberg(&String::from_utf8_lossy(&data));
        assert!(!entries.is_empty(), "gutenberg fixture should have results");
        let items = entries_to_items(entries);
        assert!(!items.is_empty());
    }
}
