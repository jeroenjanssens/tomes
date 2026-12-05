//! Wikipedia full-text search scope.
//!
//! API: `https://{lang}.wikipedia.org/w/rest.php/v1/search/page?q={query}&limit=20`
//! Returns JSON with `pages` array; each page has `title`, `excerpt`
//! (HTML with `<span class="searchmatch">` around matched words).
//! Enter opens the article in the Wikipedia book at the matching text.

use crate::app::{PickAction, PickItem};

const SCOPE_NAME: &str = "wikipedia";
const LIMIT: usize = 20;

/// Fetch the raw API bytes for a Wikipedia full-text search.
/// Returns `None` on network error.
pub fn fetch(lang: &str, query: &str) -> Option<Vec<u8>> {
    let q: String = query
        .chars()
        .flat_map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' { vec![c] } else { vec![] })
        .collect();
    let q = q.split_whitespace().collect::<Vec<_>>().join("%20");
    if q.is_empty() {
        return None;
    }
    let url = format!("https://{lang}.wikipedia.org/w/rest.php/v1/search/page?q={q}&limit={LIMIT}");
    crate::source::http_get(&url).ok()
}

/// Parse a Wikipedia search API response (JSON bytes) into `PickItem`s.
/// Each item's action opens the article in the Wikipedia book.
pub fn parse(data: &[u8], lang: &str) -> Vec<PickItem> {
    let v: serde_json::Value = match serde_json::from_slice(data) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let pages = match v.get("pages").and_then(|p| p.as_array()) {
        Some(a) => a,
        None => return Vec::new(),
    };
    pages
        .iter()
        .filter_map(|p| {
            let title = p.get("title")?.as_str()?.to_string();
            let excerpt_html = p.get("excerpt").and_then(|e| e.as_str()).unwrap_or("");
            let excerpt = super::strip_html(excerpt_html);
            // The article's encoded title for the Wikipedia source
            let page_name = encode_title(&title);
            // Location to open: wikipedia:{lang}:{title}
            let location =
                crate::address::Address::Wikipedia { lang: lang.to_string(), title: title.clone() }.to_string();
            // Key of the Wikipedia source for this language
            let key = crate::address::Address::Wikipedia { lang: lang.to_string(), title: String::new() }
                .key()
                .unwrap_or_default();
            Some(PickItem {
                icon: "📄".to_string(),
                text: title.clone(),
                detail: if excerpt.is_empty() {
                    lang.to_string()
                } else {
                    excerpt.chars().take(80).collect::<String>()
                },
                action: PickAction::BookGoto {
                    location,
                    key,
                    page: format!("{page_name}.html"),
                    unit: 0,
                    query: excerpt,
                },
            })
        })
        .collect()
}

/// URL-encode a Wikipedia article title (spaces → `_`, ASCII letters/digits
/// and a few punctuation marks unchanged, all else percent-encoded).
fn encode_title(title: &str) -> String {
    title
        .trim()
        .replace(' ', "_")
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' | b'.' | b'(' | b')' | b',' | b'\'' | b'%' | b'!' => {
                (b as char).to_string()
            }
            b => format!("%{b:02X}"),
        })
        .collect()
}

/// Full search: load from cache, or fetch and cache.
pub fn search(lang: &str, query: &str) -> Vec<PickItem> {
    // Cache key includes language so "en:rust" and "fr:rust" are different
    let cache_key = format!("{lang}:{query}");
    if let Some(data) = super::load_cache(SCOPE_NAME, &cache_key) {
        return parse(&data, lang);
    }
    let Some(data) = fetch(lang, query) else {
        return Vec::new();
    };
    super::save_cache(SCOPE_NAME, &cache_key, &data);
    parse(&data, lang)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_wikipedia_fixture() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/search/wikipedia.json"))
            .expect("wikipedia search fixture");
        let items = parse(&data, "en");
        assert!(!items.is_empty(), "should parse at least one result");
        // First result should have a title and an action
        let first = &items[0];
        assert!(!first.text.is_empty(), "title should not be empty");
        // Action should be BookGoto to a wikipedia: location
        match &first.action {
            crate::app::PickAction::BookGoto { location, key, page, .. } => {
                assert!(location.starts_with("wikipedia:en:"), "location: {location}");
                assert_eq!(key, "wikipedia:en");
                assert!(page.ends_with(".html"), "page: {page}");
            }
            other => panic!("expected BookGoto, got {other:?}"),
        }
    }

    #[test]
    fn encode_title_handles_spaces_and_parens() {
        assert_eq!(encode_title("Rust (programming language)"), "Rust_(programming_language)");
        assert_eq!(encode_title("C++"), "C%2B%2B");
    }
}
