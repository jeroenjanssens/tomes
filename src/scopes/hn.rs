//! Hacker News search scope via Algolia.
//!
//! Best (by relevance): `https://hn.algolia.com/api/v1/search?query={q}&hitsPerPage=20`
//! Newest: `https://hn.algolia.com/api/v1/search_by_date?query={q}&hitsPerPage=20`
//! Both return stories and comments.
//! `Ctrl-s` in the picker switches between best and newest.
//! Enter opens the story in the HN book, at the comment if it's a comment.

use crate::app::{PickAction, PickItem};

const SCOPE_NAME_BEST: &str = "hn_best";
const SCOPE_NAME_NEW: &str = "hn_new";
const HITS: usize = 20;

/// Which HN ranking to use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum HnSort {
    #[default]
    Best,
    Newest,
}

impl HnSort {
    pub fn toggle(self) -> HnSort {
        match self {
            HnSort::Best => HnSort::Newest,
            HnSort::Newest => HnSort::Best,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            HnSort::Best => "best",
            HnSort::Newest => "newest",
        }
    }
}

/// Fetch the raw JSON for an HN search.
pub fn fetch(query: &str, sort: HnSort) -> Option<Vec<u8>> {
    let q = encode(query);
    if q.is_empty() {
        return None;
    }
    let endpoint = match sort {
        HnSort::Best => "search",
        HnSort::Newest => "search_by_date",
    };
    let url = format!("https://hn.algolia.com/api/v1/{endpoint}?query={q}&hitsPerPage={HITS}");
    crate::source::http_get(&url).ok()
}

fn encode(s: &str) -> String {
    s.trim()
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            b' ' => "+".to_string(),
            b => format!("%{b:02X}"),
        })
        .collect()
}

/// Parse an HN Algolia search response into `PickItem`s.
pub fn parse(data: &[u8]) -> Vec<PickItem> {
    let v: serde_json::Value = match serde_json::from_slice(data) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let hits = match v.get("hits").and_then(|h| h.as_array()) {
        Some(a) => a,
        None => return Vec::new(),
    };
    hits.iter().filter_map(parse_hit).collect()
}

fn parse_hit(h: &serde_json::Value) -> Option<PickItem> {
    let obj_type =
        h.get("_tags").and_then(|t| t.as_array()).and_then(|a| a.first()).and_then(|t| t.as_str()).unwrap_or("story");

    let is_comment = obj_type == "comment";

    let title = if is_comment {
        // Comments have `comment_text`, stories have `title`
        let comment = h.get("comment_text").and_then(|t| t.as_str()).unwrap_or("");
        super::strip_html(comment).chars().take(80).collect::<String>()
    } else {
        h.get("title").or_else(|| h.get("story_title")).and_then(|t| t.as_str())?.to_string()
    };
    if title.is_empty() {
        return None;
    }

    let story_id = h
        .get("story_id")
        .and_then(|v| v.as_i64())
        .or_else(|| h.get("objectID").and_then(|v| v.as_str()).and_then(|s| s.parse().ok()))?;
    let comment_id =
        if is_comment { h.get("objectID").and_then(|v| v.as_str()).and_then(|s| s.parse::<i64>().ok()) } else { None };

    let author = h.get("author").and_then(|a| a.as_str()).unwrap_or("?");
    let points = h.get("points").and_then(|p| p.as_i64()).unwrap_or(0);
    let detail =
        if is_comment { format!("comment by {author} on HN") } else { format!("{author} · {points} pts · HN") };

    // Open the HN story URL; comments navigate within the story
    let hn_url = match comment_id {
        Some(cid) => format!("https://news.ycombinator.com/item?id={story_id}#{cid}"),
        None => format!("https://news.ycombinator.com/item?id={story_id}"),
    };

    Some(PickItem {
        icon: if is_comment { "💬".to_string() } else { "📰".to_string() },
        text: title,
        detail,
        action: PickAction::Exec(format!("open {hn_url}")),
    })
}

/// Full search: cache-first, then fetch.
pub fn search(query: &str, sort: HnSort) -> Vec<PickItem> {
    let scope_name = match sort {
        HnSort::Best => SCOPE_NAME_BEST,
        HnSort::Newest => SCOPE_NAME_NEW,
    };
    if let Some(data) = super::load_cache(scope_name, query) {
        return parse(&data);
    }
    let Some(data) = fetch(query, sort) else { return Vec::new() };
    super::save_cache(scope_name, query, &data);
    parse(&data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hn_fixture() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/search/hn.json"))
            .expect("hn search fixture");
        let items = parse(&data);
        assert!(!items.is_empty(), "should parse at least one result");
        let first = &items[0];
        assert!(!first.text.is_empty(), "title should not be empty");
        // Action should be an Exec("open ...") that opens the story
        match &first.action {
            PickAction::Exec(cmd) => {
                assert!(cmd.starts_with("open "), "command: {cmd}");
                assert!(cmd.contains("news.ycombinator.com"), "command: {cmd}");
            }
            other => panic!("expected Exec, got {other:?}"),
        }
    }

    #[test]
    fn hn_sort_toggles() {
        assert_eq!(HnSort::Best.toggle(), HnSort::Newest);
        assert_eq!(HnSort::Newest.toggle(), HnSort::Best);
    }
}
