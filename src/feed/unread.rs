//! The "all unread" river: a virtual book that shows unread items from
//! every feed (or every feed with a given tag), newest first. Reading an
//! item marks it read in its own feed.

use crate::feed::{escape, is_read, page_id};
use crate::model::build::{dim, linked, PageBuilder};
use crate::model::Run;
use crate::source::Source;

/// Location prefix for the unread river
pub const UNREAD_PREFIX: &str = "feeds:unread";

/// A virtual book of all unread items from your feeds, newest first
pub struct UnreadSource {
    /// `feeds:unread` or `feeds:unread:TAG`
    key: String,
    /// Optional tag filter
    tag: Option<String>,
    /// (feed_key, feed_title, item) for each unread item, newest first
    items: Vec<(String, String, crate::feed::Item)>,
}

impl UnreadSource {
    /// Build the unread river from all feed archives
    pub fn new(key: &str, tag: Option<&str>, state: &crate::config::State) -> anyhow::Result<Self> {
        let entries = crate::library::books()
            .0
            .into_iter()
            .filter(|e| e.format == Some(crate::library::Kind::Feed))
            .filter(|e| crate::news::site_of(&e.url).is_none())
            .filter(|e| tag.is_none_or(|t| e.topics.iter().any(|topic| topic == t)));

        let mut items: Vec<(String, String, crate::feed::Item)> = Vec::new();
        for entry in entries {
            let feed_key = entry.location(); // feed:URL
            let feed_url = &entry.url;
            let Some(feed) = crate::feed::archived(feed_url) else { continue };
            let book_st = state.books.get(&feed_key);
            let empty = std::collections::BTreeSet::new();
            let visited = book_st.map(|b| &b.visited).unwrap_or(&empty);
            let unread_marked = book_st.map(|b| &b.unread_marked).unwrap_or(&empty);
            for it in feed.items {
                let id = page_id(&it.id);
                if !is_read(&id, visited, unread_marked) {
                    items.push((feed_key.clone(), feed.title.clone(), it));
                }
            }
        }
        // Sort newest first by date (items without a date go last)
        items.sort_by(|a, b| b.2.date.cmp(&a.2.date));

        Ok(UnreadSource { key: key.to_string(), tag: tag.map(String::from), items })
    }

    fn item_href(i: usize) -> String {
        format!("items/{i}.html")
    }

    fn page(title: &str, body: &str) -> Vec<u8> {
        format!(
            "<html><head><meta name=\"generator\" content=\"tomes feed\"><title>{}</title></head><body><main id=\"tomes-feed\">{body}</main></body></html>",
            escape(title)
        )
        .into_bytes()
    }
}

impl Source for UnreadSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        if path == "index.html" {
            let title = match &self.tag {
                Some(t) => format!("All unread: {t}"),
                None => "All unread".to_string(),
            };
            let mut nav = String::from("<nav id=\"tomes-files\"><ul>");
            nav.push_str(&format!("<li data-depth=\"0\"><a href=\"index.html\">{}</a></li>", escape(&title)));
            let mut body = format!("<h1>{}</h1>", escape(&title));
            if self.items.is_empty() {
                body.push_str("<p>All caught up — no unread items.</p>");
            } else {
                body.push_str(&format!("<p>{} items</p><ul>", self.items.len()));
                for (i, (feed_key, feed_title, it)) in self.items.iter().enumerate() {
                    let href = Self::item_href(i);
                    let t = if it.title.is_empty() { "(untitled)" } else { &it.title };
                    let when = it
                        .date
                        .as_deref()
                        .map(|d| format!(" <em>{}</em>", escape(&d[..d.len().min(10)])))
                        .unwrap_or_default();
                    let feed_label = format!(" — <a href=\"{}\">{}</a>", escape(feed_key), escape(feed_title));
                    nav.push_str(&format!("<li data-depth=\"0\"><a href=\"{href}\">{}</a></li>", escape(t)));
                    body.push_str(&format!("<li><a href=\"{href}\">{}</a>{when}{feed_label}</li>", escape(t)));
                }
                body.push_str("</ul>");
            }
            nav.push_str("</ul></nav>");
            return Some(Self::page(&title, &format!("{nav}{body}")));
        }
        // `items/N.html` — built as a model page in `page()`; return None
        // so Book::page() uses that path.
        let _ = path;
        None
    }

    fn key(&self) -> String {
        self.key.clone()
    }

    fn start(&self) -> String {
        "index.html".to_string()
    }

    fn river_item_origin(&self, href: &str) -> Option<(String, String)> {
        let i: usize =
            href.strip_prefix("items/").and_then(|p| p.strip_suffix(".html")).and_then(|n| n.parse().ok())?;
        let (feed_key, _, it) = self.items.get(i)?;
        let id = page_id(&it.id);
        Some((feed_key.clone(), format!("items/{id}.html")))
    }

    fn page(&self, path: &str) -> Option<crate::model::Page> {
        let i: usize =
            path.strip_prefix("items/").and_then(|p| p.strip_suffix(".html")).and_then(|n| n.parse().ok())?;
        let (feed_key, feed_title, it) = self.items.get(i)?;
        // Byline: author · date · feed_title
        let byline = {
            let mut parts: Vec<String> = Vec::new();
            if let Some(a) = &it.author {
                if !a.is_empty() {
                    parts.push(a.clone());
                }
            }
            if let Some(d) = &it.date {
                parts.push(d[..d.len().min(10)].to_string());
            }
            parts.push(feed_title.clone());
            parts.join(" · ")
        };
        let mut pb = PageBuilder::new(path);
        pb = pb.h(1, it.title.as_str());
        if !byline.is_empty() {
            pb = pb.para(vec![dim(byline)]);
        }
        // Item body HTML → model page (links made absolute first), then merged
        let body_html =
            it.link.as_deref().map(|l| crate::feed::absolute_links(&it.html, l)).unwrap_or_else(|| it.html.clone());
        pb = pb.append_page(crate::news::html_to_page(&body_html));
        // Footer: "From FEED" and "On the web"
        pb = pb.rule();
        let feed_idx = pb.internal(feed_key.as_str());
        let mut footer: Vec<Run> = vec![Run::plain("From "), linked(feed_title.as_str(), feed_idx)];
        if let Some(l) = &it.link {
            let web_idx = pb.external(l.as_str());
            footer.push(Run::plain(" · "));
            footer.push(linked("on the web", web_idx));
        }
        pb = pb.para(footer);
        Some(pb.build())
    }
}

/// Open the unread river for a location like `feeds:unread` or
/// `feeds:unread:TAG`
pub fn open(location: &str, state: &crate::config::State) -> anyhow::Result<std::sync::Arc<dyn Source>> {
    let tag = location.strip_prefix(UNREAD_PREFIX).and_then(|rest| rest.strip_prefix(':')).filter(|t| !t.is_empty());
    let source = UnreadSource::new(location, tag, state)?;
    Ok(std::sync::Arc::new(source))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::Source;

    #[test]
    fn river_item_origin_round_trips() {
        let feed_key = "feed:https://example.com/feed.xml".to_string();
        let item = crate::feed::Item {
            id: "item-1".to_string(),
            title: "Test item".to_string(),
            html: "<p>Content</p>".to_string(),
            date: Some("2024-01-01T00:00:00Z".to_string()),
            author: None,
            link: None,
            enclosures: Vec::new(),
        };
        let src = UnreadSource {
            key: UNREAD_PREFIX.to_string(),
            tag: None,
            items: vec![(feed_key.clone(), "Example Feed".to_string(), item)],
        };
        // items/0.html → maps back to the feed key and the item's href
        let origin = src.river_item_origin("items/0.html");
        assert!(origin.is_some(), "should return an origin for items/0.html");
        let (key, href) = origin.unwrap();
        assert_eq!(key, feed_key);
        assert!(href.starts_with("items/"), "href should be items/PAGEID.html, got {href}");
        assert!(href.ends_with(".html"), "href should end with .html, got {href}");
        // Out-of-range index → None
        assert!(src.river_item_origin("items/99.html").is_none());
        // Non-item path → None
        assert!(src.river_item_origin("index.html").is_none());
    }
}
