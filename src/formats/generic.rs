//! Any other HTML: a web page that isn't a book, as one page, in "reader
//! mode": the article without the site around it. The text is the element
//! with the most paragraph text in it (paragraphs count for their parent,
//! and half for the one above that); navigation, sidebars, footers, forms,
//! share buttons, and comments are left out; the title and byline come from
//! the page's metadata when it has it.

use ego_tree::NodeRef;
use scraper::node::Element;
use scraper::{ElementRef, Html, Node};

use super::html::{has_class, sel, squash, text_of};
use super::{BookInfo, Format};
use crate::model::Chapter;
use crate::source::Source;

pub struct Generic;

/// Elements that are never the article
const SKIP_TAGS: &[&str] =
    &["nav", "aside", "footer", "form", "button", "dialog", "noscript", "iframe", "script", "style", "template"];

/// Class and id words of what's around an article (`share-buttons`,
/// `comments`, `newsletter-signup`)
const SKIP_WORDS: &[&str] = &[
    "share",
    "sharing",
    "social",
    "related",
    "newsletter",
    "subscribe",
    "subscription",
    "comment",
    "comments",
    "cookie",
    "cookies",
    "banner",
    "advert",
    "advertisement",
    "ad",
    "ads",
    "promo",
    "sidebar",
    "breadcrumb",
    "breadcrumbs",
    "skip",
    "popup",
    "modal",
    "signup",
    "paywall",
    "sponsor",
    "sponsored",
];

/// Whether an element is around the article rather than in it
fn clutter(el: &Element) -> bool {
    if SKIP_TAGS.contains(&el.name()) {
        return true;
    }
    if matches!(el.attr("role"), Some("navigation" | "complementary" | "banner" | "contentinfo" | "dialog")) {
        return true;
    }
    if el.attr("aria-hidden") == Some("true") || el.attr("hidden").is_some() {
        return true;
    }
    let words = el
        .attr("class")
        .into_iter()
        .chain(el.attr("id"))
        .flat_map(|v| v.split(|c: char| c.is_whitespace() || c == '-' || c == '_').map(|w| w.to_ascii_lowercase()));
    let mut words = words.peekable();
    words.peek().is_some() && words.any(|w| SKIP_WORDS.contains(&w.as_str()))
}

/// The element with the most paragraph text, links counting less
fn best<'a>(doc: &'a Html) -> Option<ElementRef<'a>> {
    use std::collections::HashMap;
    let mut score: HashMap<ego_tree::NodeId, f64> = HashMap::new();
    for p in doc.select(&sel("p, pre, blockquote, li, td")) {
        // Not in a menu, a footer, the comments, …
        if p.ancestors().filter_map(ElementRef::wrap).any(|a| clutter(a.value())) {
            continue;
        }
        let text = squash(&text_of(*p));
        let len = text.chars().count();
        if len < 25 {
            continue;
        }
        let links: usize = p.select(&sel("a")).map(|a| squash(&text_of(*a)).chars().count()).sum();
        let weight = len as f64 * (1.0 - (links as f64 / len as f64).min(1.0));
        let mut up = p.parent();
        for share in [1.0, 0.5] {
            let Some(node) = up else { break };
            if node.value().is_element() {
                *score.entry(node.id()).or_default() += weight * share;
            }
            up = node.parent();
        }
    }
    let (id, s) = score.into_iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
    // Too little text to be an article: let `main` or the body be it
    if s < 400.0 {
        return None;
    }
    doc.tree.get(id).and_then(ElementRef::wrap)
}

fn meta(doc: &Html, names: &[&str]) -> Option<String> {
    for n in names {
        let found = doc
            .select(&sel(&format!("meta[property=\"{n}\"], meta[name=\"{n}\"]")))
            .find_map(|m| m.value().attr("content"))
            .map(squash)
            .filter(|c| !c.is_empty());
        if found.is_some() {
            return found;
        }
    }
    None
}

/// A title without the site's name after it: `Announcing Rust 1.83.0 |
/// Rust Blog`, or `… — The Site` when the site is called that
fn without_site(title: &str, site: Option<&str>) -> String {
    for sep in [" | ", " — ", " – ", " - ", " · "] {
        if let Some((t, after)) = title.rsplit_once(sep) {
            let is_site = site.is_some_and(|s| s.eq_ignore_ascii_case(after.trim()))
                || (sep == " | " && after.chars().count() <= 30);
            if is_site && t.chars().count() >= 8 {
                return t.trim().to_string();
            }
        }
    }
    title.to_string()
}

/// `2024-12-31T09:30:00Z` → `2024-12-31`
fn date_only(d: &str) -> String {
    d.split('T').next().unwrap_or(d).trim().to_string()
}

impl Format for Generic {
    fn name(&self) -> &'static str {
        "HTML"
    }

    fn detect(&self, _doc: &Html) -> u8 {
        1
    }

    fn book_info(&self, doc: &Html, href: &str, _source: &dyn Source) -> BookInfo {
        let title = self.title(doc);
        BookInfo {
            title: title.clone(),
            chapters: vec![Chapter {
                href: href.to_string(),
                number: None,
                title,
                is_part: false,
                depth: 0,
                anchor: None,
            }],
            ..Default::default()
        }
    }

    fn content<'a>(&self, doc: &'a Html) -> Option<NodeRef<'a, Node>> {
        // The article's element, or the one above it when the heading is
        // there too (`<article><h1>…</h1><div>the text</div></article>`)
        if let Some(b) = best(doc) {
            let parent = b.parent().and_then(ElementRef::wrap);
            if let Some(p) = parent.filter(|p| {
                p.value().name() != "body"
                    && !clutter(p.value())
                    && p.select(&sel("h1")).next().is_some()
                    && b.select(&sel("h1")).next().is_none()
            }) {
                return Some(*p);
            }
            return Some(*b);
        }
        ["main", "article", "[role=main]", "body"].iter().find_map(|s| doc.select(&sel(s)).next()).map(|m| *m)
    }

    fn title(&self, doc: &Html) -> String {
        let first = |s: &str| {
            doc.select(&sel(s))
                .find(|e| !e.ancestors().filter_map(ElementRef::wrap).any(|a| clutter(a.value())))
                .map(|t| squash(&text_of(*t)))
                .filter(|t| !t.is_empty())
        };
        let h1 = first("h1");
        // `og:title` often has the site's name too (`Announcing Rust 1.83.0 |
        // Rust Blog`): the heading then
        let t = match (meta(doc, &["og:title", "twitter:title"]), h1) {
            (Some(og), Some(h)) if og.contains(&h) => return h,
            (Some(og), _) => og,
            (None, Some(h)) => return h,
            (None, None) => first("title").unwrap_or_default(),
        };
        without_site(&t, meta(doc, &["og:site_name"]).as_deref())
    }

    fn article(&self, doc: &Html) -> Option<(String, Option<String>)> {
        Some((self.title(doc), byline(doc)))
    }

    fn skip(&self, el: &Element) -> bool {
        clutter(el) && !has_class(el, "footnotes")
    }
}

/// Who wrote an article and when, and where: `Ian Sample · 2026-12-02 · the
/// Guardian`
fn byline(doc: &Html) -> Option<String> {
    {
        // (Not a URL, or a handle like `@rustlang`)
        let author = meta(doc, &["author", "article:author", "dc.creator"])
            .filter(|a| !a.starts_with("http") && !a.starts_with('@'))
            .or_else(|| {
                doc.select(&sel("[rel=author], .byline .author, .author-name, [itemprop=author] [itemprop=name]"))
                    .next()
                    .map(|a| squash(&text_of(*a)))
                    .filter(|a| !a.is_empty() && a.chars().count() < 80)
            });
        let date = meta(doc, &["article:published_time", "date", "dc.date", "pubdate"])
            .or_else(|| {
                doc.select(&sel("time[datetime]")).next().and_then(|t| t.value().attr("datetime").map(String::from))
            })
            .map(|d| date_only(&d));
        let site = meta(doc, &["og:site_name"]).filter(|s| author.as_ref() != Some(s));
        let parts: Vec<String> = [author, date, site].into_iter().flatten().collect();
        (!parts.is_empty()).then(|| parts.join(" · "))
    }
}
