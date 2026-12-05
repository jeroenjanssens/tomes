//! arXiv full-text search scope.
//!
//! API: `https://export.arxiv.org/api/query?search_query=all:{query}&max_results=20`
//! Returns Atom XML; each entry has title, authors, published date, and id.
//! Enter opens the paper as `tomes arxiv {id}` does.

use crate::app::{PickAction, PickItem};

const SCOPE_NAME: &str = "arxiv";
const MAX_RESULTS: usize = 20;

/// Fetch the raw Atom XML for an arXiv search.
pub fn fetch(query: &str) -> Option<Vec<u8>> {
    let q = encode(query);
    if q.is_empty() {
        return None;
    }
    let url =
        format!("https://export.arxiv.org/api/query?search_query=all:{q}&max_results={MAX_RESULTS}&sortBy=relevance");
    crate::source::http_get(&url).ok()
}

fn encode(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join("+")
}

/// Parse arXiv Atom XML into `PickItem`s.
pub fn parse(data: &[u8]) -> Vec<PickItem> {
    let xml = match std::str::from_utf8(data) {
        Ok(s) => s,
        Err(_) => return Vec::new(),
    };
    let doc = match roxmltree::Document::parse(xml) {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };
    let text = |node: roxmltree::Node, name: &str| -> String {
        node.children()
            .find(|c| c.tag_name().name() == name)
            .map(|c| c.descendants().filter(|t| t.is_text()).filter_map(|t| t.text()).collect::<String>())
            .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
            .unwrap_or_default()
    };

    doc.descendants()
        .filter(|n| n.tag_name().name() == "entry")
        .filter_map(|entry| {
            let title = text(entry, "title");
            if title.is_empty() || title == "Error" {
                return None;
            }
            // Extract paper ID from the <id> element: `http://arxiv.org/abs/2401.04088v2`
            let id_url = text(entry, "id");
            let id = arxiv_id_of(&id_url)?;
            let authors: Vec<String> = entry
                .children()
                .filter(|c| c.tag_name().name() == "author")
                .filter_map(|a| {
                    let name = text(a, "name");
                    if name.is_empty() {
                        None
                    } else {
                        Some(name)
                    }
                })
                .collect();
            let published = text(entry, "published").chars().take(4).collect::<String>(); // year
            let author_line = match authors.len() {
                0 => String::new(),
                1 => format!("{} · {published}", authors[0]),
                2 => format!("{} & {} · {published}", authors[0], authors[1]),
                n => format!("{} et al. ({n}) · {published}", authors[0]),
            };
            let location = crate::address::Address::Arxiv(id.to_string()).to_string();
            let key = location.clone();
            Some(PickItem {
                icon: "📄".to_string(),
                text: title,
                detail: author_line,
                action: PickAction::BookGoto {
                    location,
                    key,
                    page: "abstract.html".to_string(),
                    unit: 0,
                    query: String::new(),
                },
            })
        })
        .collect()
}

/// Extract the numeric/old-style arXiv ID from a URL like
/// `http://arxiv.org/abs/2401.04088v2` → `2401.04088v2`
fn arxiv_id_of(url: &str) -> Option<String> {
    let rest = url.trim().trim_end_matches('/');
    for prefix in &["arxiv.org/abs/", "arxiv.org/pdf/", "arxiv.org/html/"] {
        if let Some(id) = rest.split(prefix).nth(1) {
            let id = id.trim_end_matches(".pdf");
            if !id.is_empty() {
                return Some(id.to_string());
            }
        }
    }
    None
}

/// Full search: cache-first, then fetch.
pub fn search(query: &str) -> Vec<PickItem> {
    if let Some(data) = super::load_cache(SCOPE_NAME, query) {
        return parse(&data);
    }
    let Some(data) = fetch(query) else { return Vec::new() };
    super::save_cache(SCOPE_NAME, query, &data);
    parse(&data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_arxiv_fixture() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/search/arxiv.xml"))
            .expect("arxiv search fixture");
        let items = parse(&data);
        assert!(!items.is_empty(), "should parse at least one result");
        let first = &items[0];
        assert!(!first.text.is_empty(), "title should not be empty");
        match &first.action {
            crate::app::PickAction::BookGoto { location, .. } => {
                assert!(location.starts_with("arxiv:"), "location: {location}");
            }
            other => panic!("expected BookGoto, got {other:?}"),
        }
    }

    #[test]
    fn arxiv_id_extraction() {
        assert_eq!(arxiv_id_of("http://arxiv.org/abs/2401.04088v2"), Some("2401.04088v2".to_string()));
        assert_eq!(arxiv_id_of("https://arxiv.org/abs/2401.04088"), Some("2401.04088".to_string()));
        assert_eq!(arxiv_id_of("not a url"), None);
    }
}
