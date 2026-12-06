//! DevDocs search scope.
//!
//! Searches the entries of the docs you have downloaded (their `index.json`),
//! then catalog families whose names match the query.
//! Enter opens the entry in the doc's book (downloading if needed).

use crate::app::{PickAction, PickItem};
use crate::devdocs;

#[allow(dead_code)]
const SCOPE_NAME: &str = "devdocs";
const MAX_RESULTS: usize = 30;

/// Search downloaded docs' entries for `query`, then match catalog families.
/// No network: searches what's already on disk.
pub fn search(query: &str) -> Vec<PickItem> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let mut items: Vec<PickItem> = Vec::new();

    // 1. Entries of downloaded docs that contain the query
    let downloaded = devdocs::downloaded();
    'outer: for (slug, title) in &downloaded {
        if items.len() >= MAX_RESULTS {
            break;
        }
        let Some(index) = load_index(slug) else { continue };
        for entry in &index.entries {
            if items.len() >= MAX_RESULTS {
                break 'outer;
            }
            if entry.name.to_lowercase().contains(&q) {
                let location = crate::address::Address::Docs(slug.to_string()).to_string();
                let key = location.clone();
                // The page is the entry's path (e.g. `library/functions#open`)
                let (page, _anchor) = entry.path.split_once('#').unwrap_or((&entry.path, ""));
                let page_html = if page.ends_with(".html") { page.to_string() } else { format!("{page}.html") };
                items.push(PickItem {
                    icon: "📖".to_string(),
                    text: entry.name.clone(),
                    detail: format!(
                        "{title} › {}",
                        if entry.kind.is_empty() { "entry".to_string() } else { entry.kind.clone() }
                    ),
                    action: PickAction::BookGoto { location, key, page: page_html, unit: 0, query: entry.name.clone() },
                });
            }
        }
    }

    // 2. Catalog families whose name matches (for docs not yet downloaded)
    if items.len() < MAX_RESULTS {
        let catalog = devdocs::catalog();
        let have_names: std::collections::HashSet<String> = downloaded.iter().map(|(_, t)| t.to_lowercase()).collect();
        for doc in &catalog {
            if items.len() >= MAX_RESULTS {
                break;
            }
            let name_lc = doc.name.to_lowercase();
            if name_lc.contains(&q) && !have_names.contains(&name_lc) {
                items.push(PickItem {
                    icon: "⬇".to_string(),
                    text: doc.title(),
                    detail: "DevDocs catalog — not downloaded (Enter to get it)".to_string(),
                    action: PickAction::BookGoto {
                        location: crate::address::Address::Docs(doc.slug.clone()).to_string(),
                        key: crate::address::Address::Docs(doc.slug.clone()).to_string(),
                        page: "index.html".to_string(),
                        unit: 0,
                        query: q.clone(),
                    },
                });
            }
        }
    }

    items
}

/// Load a doc's `index.json` from the data directory.
fn load_index(slug: &str) -> Option<devdocs::Index> {
    let dir = crate::config::data_dir()?.join("devdocs").join(slug);
    let data = std::fs::read(dir.join("index.json")).ok()?;
    serde_json::from_slice(&data).ok()
}

/// A test-only version that searches a provided index (no disk access).
#[cfg(test)]
pub fn search_index(query: &str, index: &devdocs::Index, slug: &str, title: &str) -> Vec<PickItem> {
    let q = query.trim().to_lowercase();
    index
        .entries
        .iter()
        .filter(|e| e.name.to_lowercase().contains(&q))
        .take(MAX_RESULTS)
        .map(|entry| {
            let location = crate::address::Address::Docs(slug.to_string()).to_string();
            let key = location.clone();
            let (page, _) = entry.path.split_once('#').unwrap_or((&entry.path, ""));
            let page_html = if page.ends_with(".html") { page.to_string() } else { format!("{page}.html") };
            PickItem {
                icon: "📖".to_string(),
                text: entry.name.clone(),
                detail: format!(
                    "{title} › {}",
                    if entry.kind.is_empty() { "entry".to_string() } else { entry.kind.clone() }
                ),
                action: PickAction::BookGoto { location, key, page: page_html, unit: 0, query: entry.name.clone() },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devdocs::{Entry, Index};

    fn test_index() -> Index {
        Index {
            entries: vec![
                Entry {
                    name: "open".to_string(),
                    path: "library/functions#open".to_string(),
                    kind: "Built-in Functions".to_string(),
                },
                Entry {
                    name: "close".to_string(),
                    path: "library/functions#close".to_string(),
                    kind: "Built-in Functions".to_string(),
                },
                Entry {
                    name: "os.path.join".to_string(),
                    path: "library/os.path#join".to_string(),
                    kind: "Module Functions".to_string(),
                },
            ],
            types: Vec::new(),
        }
    }

    #[test]
    fn devdocs_search_finds_matching_entries() {
        let idx = test_index();
        let items = search_index("open", &idx, "python~3.14", "Python 3.14");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].text, "open");
        match &items[0].action {
            PickAction::BookGoto { location, page, .. } => {
                assert!(location.contains("python~3.14"), "{location}");
                assert!(page.contains("library/functions"), "{page}");
            }
            other => panic!("expected BookGoto, got {other:?}"),
        }
    }

    #[test]
    fn devdocs_search_no_match_returns_empty() {
        let idx = test_index();
        let items = search_index("xyz_not_found", &idx, "python~3.14", "Python 3.14");
        assert!(items.is_empty());
    }

    #[test]
    fn scope_name_is_devdocs() {
        assert_eq!(SCOPE_NAME, "devdocs");
    }
}
