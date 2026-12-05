//! Far search scopes: Wikipedia, arXiv, DevDocs, Hacker News, Ebooks.
//!
//! Each scope exposes:
//! - `fetch(query) -> Option<Vec<u8>>`: raw HTTP response (skipped in tests)
//! - `parse(bytes) -> Vec<PickItem>`: parse a saved API answer into hits
//! - `search(query) -> Vec<PickItem>`: try the day-cache first, else fetch+cache+parse
//!
//! The search picker calls `search` on a background thread after 300 ms without
//! typing, and delivers results as `Msg::Found(scope, query, hits)`.

use std::path::PathBuf;
use std::time::Duration;

pub mod arxiv;
pub mod devdocs;
pub mod ebooks;
pub mod hn;
pub mod wikipedia;

// ------------------------------------------------------------------ cache

/// Directory for search result caches: `{cache}/search/{scope_name}/`
pub fn scope_cache_dir(scope_name: &str) -> Option<PathBuf> {
    crate::config::cache_dir().map(|d| d.join("search").join(scope_name))
}

/// A stable filename for a query: FNV-1a of its lowercase form.
///
/// FNV-1a is written out here (no dependency) and is stable across Rust
/// versions, so cached results survive a toolchain update.
pub fn query_cache_name(query: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in query.to_lowercase().bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// Load cached search results (raw API bytes) if younger than one day.
pub fn load_cache(scope_name: &str, query: &str) -> Option<Vec<u8>> {
    let dir = scope_cache_dir(scope_name)?;
    let path = dir.join(format!("{}.bin", query_cache_name(query)));
    let age = path.metadata().ok()?.modified().ok()?.elapsed().ok()?;
    if age < Duration::from_secs(86400) {
        std::fs::read(&path).ok()
    } else {
        None
    }
}

/// Save raw API bytes to the search cache.
pub fn save_cache(scope_name: &str, query: &str, data: &[u8]) {
    let Some(dir) = scope_cache_dir(scope_name) else { return };
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join(format!("{}.bin", query_cache_name(query))), data);
}

// ------------------------------------------------------------------ excerpt helpers

/// An excerpt as plain text: without its tags (Wikipedia's `<span
/// class="searchmatch">`), its entities decoded (`&quot;` is `"`), and its
/// spaces as one
pub fn strip_html(s: &str) -> String {
    // A new paragraph or line is a space (Hacker News' comments)
    let s = s.replace("<p>", " <p>").replace("<br", " <br");
    let text: String = scraper::Html::parse_fragment(&s).root_element().text().collect();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Extract the words highlighted in `<span class="searchmatch">...</span>`
    fn highlighted_words(s: &str) -> Vec<String> {
        let mut words = Vec::new();
        let mut rest = s;
        while let Some(start) = rest.find("<span") {
            let after_open = match rest[start..].find('>') {
                Some(i) => start + i + 1,
                None => break,
            };
            if let Some(end) = rest[after_open..].find("</span>") {
                let matched = &rest[after_open..after_open + end];
                words.push(matched.trim().to_string());
                rest = &rest[after_open + end + 7..];
            } else {
                break;
            }
        }
        words
    }

    #[test]
    fn strip_html_removes_tags() {
        assert_eq!(strip_html("hello <b>world</b>"), "hello world");
        assert_eq!(strip_html("<span class=\"searchmatch\">Rust</span> programming"), "Rust programming");
        assert_eq!(strip_html("some slack.<p>I'm willing"), "some slack. I'm willing");
        assert_eq!(strip_html("println!(&quot;{r}&quot;); a &amp; b"), "println!(\"{r}\"); a & b");
        assert_eq!(strip_html("plain text"), "plain text");
    }

    #[test]
    fn highlighted_words_extracts_matches() {
        let s = "The <span class=\"searchmatch\">Rust</span> programming <span class=\"searchmatch\">language</span>";
        let words = highlighted_words(s);
        assert_eq!(words, vec!["Rust", "language"]);
    }
}
