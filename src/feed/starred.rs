//! The "Starred" virtual book: items you starred with `g s`, across all feeds.

use crate::feed::{escape, page_id};
use crate::model::build::{dim, PageBuilder};
use crate::source::Source;

/// Location for the starred book
pub const STARRED_KEY: &str = "feeds:starred";

/// A virtual book of all items you have starred, newest first
pub struct StarredSource {
    /// (feed_key, feed_title, item) for each starred item
    items: Vec<(String, String, crate::feed::Item)>,
}

impl StarredSource {
    /// Build the starred book from all feed archives and starred state
    pub fn new(state: &crate::config::State) -> anyhow::Result<Self> {
        let entries = crate::library::books()
            .0
            .into_iter()
            .filter(|e| e.format == Some(crate::library::Kind::Feed))
            .filter(|e| crate::news::site_of(&e.url).is_none());

        let mut items: Vec<(String, String, crate::feed::Item)> = Vec::new();
        for entry in entries {
            let feed_key = entry.location(); // feed:URL
            let feed_url = &entry.url;
            let Some(feed) = crate::feed::archived(feed_url) else { continue };
            let book_st = state.books.get(&feed_key);
            let empty = std::collections::BTreeSet::new();
            let starred = book_st.map(|b| &b.starred).unwrap_or(&empty);
            for it in &feed.items {
                let id = page_id(&it.id);
                let href = format!("items/{id}.html");
                if starred.contains(&href) {
                    items.push((feed_key.clone(), feed.title.clone(), it.clone()));
                }
            }
        }
        // Newest first by date
        items.sort_by(|a, b| b.2.date.cmp(&a.2.date));

        Ok(StarredSource { items })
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

impl Source for StarredSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        if path == "index.html" {
            let title = "Starred";
            let mut nav = String::from("<nav id=\"tomes-files\"><ul>");
            nav.push_str(&format!("<li data-depth=\"0\"><a href=\"index.html\">{}</a></li>", escape(title)));
            let mut body = format!("<h1>{}</h1>", escape(title));
            if self.items.is_empty() {
                body.push_str("<p>No starred items. Use <code>g s</code> on a feed item to star it.</p>");
            } else {
                body.push_str(&format!("<p>{} starred items</p><ul>", self.items.len()));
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
            return Some(Self::page(title, &format!("{nav}{body}")));
        }
        // `items/N.html` — built as a model page in `page()`; return None
        // so Book::page() uses that path.
        let _ = path;
        None
    }

    fn key(&self) -> String {
        STARRED_KEY.to_string()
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
        let (_, feed_title, it) = self.items.get(i)?;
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
        Some(pb.build())
    }
}
