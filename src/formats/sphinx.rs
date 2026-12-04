//! Documentation sites made with Sphinx (Python's docs, pytest, requests,
//! …) and MkDocs (with its own theme, Material, or Read the Docs'). The
//! outline is the site's table of contents: Sphinx's `toctree-lN` lists (in
//! the sidebar, or on the start page), MkDocs' navigation.

use ego_tree::NodeRef;
use scraper::node::Element;
use scraper::{ElementRef, Html, Node};

use super::html::*;
use super::{BookInfo, Format};
use crate::model::Chapter;
use crate::source::Source;

pub struct Sphinx;
pub struct MkDocs;

/// `1. Whetting Your Appetite`: (`1`, `Whetting Your Appetite`)
fn numbered(text: &str) -> (Option<String>, String) {
    match text.split_once(". ") {
        Some((n, t)) if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit() || c == '.') => {
            (Some(n.trim_end_matches('.').to_string()), t.to_string())
        }
        _ => (None, text.to_string()),
    }
}

/// A heading's text without Sphinx's `¶`
fn clean(t: &str) -> String {
    squash(t).trim_end_matches(['¶', '#', '\u{f0c1}']).trim().to_string()
}

/// The site's title: the start page's heading, or the `<title>` without
/// what comes after ` — `
fn site_title(doc: &Html) -> String {
    for s in ["h1", "title"] {
        if let Some(t) = doc.select(&sel(s)).next() {
            let t = clean(&text_of(*t));
            let t = t.split(" — ").next().unwrap_or(&t).split(" - ").next().unwrap_or(&t).trim().to_string();
            if !t.is_empty() {
                return t;
            }
        }
    }
    String::new()
}

/// Links to pages: (link, depth), once per page, in order
fn add_entry(
    info: &mut BookInfo,
    seen: &mut std::collections::HashSet<String>,
    href: &str,
    link: &str,
    text: &str,
    depth: u8,
) {
    if link.contains("://") || link.starts_with('#') || link.starts_with("mailto:") {
        return;
    }
    let mut page = resolve_path(href, link).split('#').next().unwrap_or("").to_string();
    if page.is_empty() {
        page = href.to_string();
    }
    if page.ends_with('/') {
        page.push_str("index.html");
    }
    if !seen.insert(page.clone()) {
        return;
    }
    let (number, title) = numbered(&clean(text));
    if title.is_empty() {
        return;
    }
    info.chapters.push(Chapter { href: page, number, title, is_part: false, depth, anchor: None });
}

/// Sphinx's (and Read the Docs') `li.toctree-lN > a`
fn toctree(doc: &Html, href: &str, info: &mut BookInfo, seen: &mut std::collections::HashSet<String>) {
    for a in doc.select(&sel("li[class*=\"toctree-l\"] > a")) {
        let Some(li) = a.parent().and_then(ElementRef::wrap) else { continue };
        let level = li
            .value()
            .classes()
            .find_map(|c| c.strip_prefix("toctree-l").and_then(|n| n.parse::<u8>().ok()))
            .unwrap_or(1);
        let link = a.value().attr("href").unwrap_or("");
        add_entry(info, seen, href, link, &text_of(*a), level.saturating_sub(1));
    }
}

/// What isn't the page's text, in both
fn clutter(el: &Element) -> bool {
    [
        "headerlink",
        "sphinxsidebar",
        "related",
        "footer",
        "prev-next-area",
        "related-pages",
        "toc-drawer",
        "mobile-header",
        "rst-footer-buttons",
        "wy-breadcrumbs",
        "edit-this-page",
        "md-source-file",
        "md-feedback",
        "md-content__button",
        "md-top",
        "md-footer",
        "bottom-of-page",
    ]
    .iter()
    .any(|c| has_class(el, c))
        || el.attr("role") == Some("navigation")
}

fn first<'a>(doc: &'a Html, selectors: &[&str]) -> Option<NodeRef<'a, Node>> {
    selectors.iter().find_map(|s| doc.select(&sel(s)).next()).map(|m| *m)
}

impl Format for Sphinx {
    fn name(&self) -> &'static str {
        "Sphinx"
    }

    fn detect(&self, doc: &Html) -> u8 {
        let sphinx =
            doc.select(&sel("li[class*=\"toctree-l\"], div.sphinxsidebar, div.toctree-wrapper")).next().is_some()
                || doc.select(&sel("script[src*=\"documentation_options.js\"]")).next().is_some();
        // (Jupyter Book is Sphinx too, and knows its own theme better: 90)
        if sphinx {
            50
        } else {
            0
        }
    }

    fn book_info(&self, doc: &Html, href: &str, _source: &dyn Source) -> BookInfo {
        let mut info = BookInfo { title: site_title(doc), ..Default::default() };
        let mut seen = std::collections::HashSet::new();
        // The start page first
        let title = info.title.clone();
        add_entry(&mut info, &mut seen, href, href, &title, 0);
        toctree(doc, href, &mut info, &mut seen);
        info
    }

    fn content<'a>(&self, doc: &'a Html) -> Option<NodeRef<'a, Node>> {
        first(
            doc,
            &[
                "article[role=main]",
                "div[itemprop=articleBody]",
                "div[role=main]",
                "div.body",
                "div.document",
                "main",
                "body",
            ],
        )
    }

    fn title(&self, doc: &Html) -> String {
        doc.select(&sel("h1")).next().map(|h| clean(&text_of(*h))).unwrap_or_else(|| site_title(doc))
    }

    fn skip(&self, el: &Element) -> bool {
        clutter(el)
    }

    fn highlighting(&self) -> super::highlight::Highlighting {
        super::highlight::Highlighting::Pygments
    }
}

impl Format for MkDocs {
    fn name(&self) -> &'static str {
        "MkDocs"
    }

    fn detect(&self, doc: &Html) -> u8 {
        let g = generator(doc);
        if g.starts_with("mkdocs") || g.starts_with("zensical") {
            95
        } else if doc.select(&sel("nav.md-nav")).next().is_some() {
            80
        } else if doc.select(&sel("ul.navbar-nav")).next().is_some()
            && doc
                .select(&sel("script[src*=\"search/main.js\"], div#mkdocs_search_modal, #mkdocs_search_modal"))
                .next()
                .is_some()
        {
            // MkDocs' own theme, without its generator
            60
        } else {
            0
        }
    }

    fn book_info(&self, doc: &Html, href: &str, _source: &dyn Source) -> BookInfo {
        let mut info = BookInfo { title: site_title(doc), ..Default::default() };
        let mut seen = std::collections::HashSet::new();
        let title = info.title.clone();
        add_entry(&mut info, &mut seen, href, href, &title, 0);
        // Material (and Zensical): the primary navigation, nested lists
        let part = |info: &mut BookInfo, text: &str| {
            let title = clean(text);
            if !title.is_empty() {
                info.chapters.push(Chapter {
                    href: String::new(),
                    number: None,
                    title,
                    is_part: true,
                    depth: 0,
                    anchor: None,
                });
            }
        };
        if let Some(nav) = doc.select(&sel("nav.md-nav--primary")).next() {
            for a in nav.select(&sel("a.md-nav__link, li.md-nav__item--nested > label.md-nav__link")) {
                // A section without a page of its own: a part
                if a.value().name() == "label" {
                    let has_page = a
                        .parent()
                        .and_then(ElementRef::wrap)
                        .is_some_and(|li| li.children().filter_map(ElementRef::wrap).any(|c| c.value().name() == "a"));
                    if !has_page {
                        part(&mut info, &text_of(*a));
                    }
                    continue;
                }
                // How deep: the lists it's in
                let depth = a
                    .ancestors()
                    .filter_map(ElementRef::wrap)
                    .filter(|e| e.value().name() == "ul")
                    .count()
                    .saturating_sub(1) as u8;
                let link = a.value().attr("href").unwrap_or("");
                add_entry(&mut info, &mut seen, href, link, &text_of(*a), depth);
            }
            return info;
        }
        // MkDocs' own theme: the menu bar, with its dropdowns
        if doc.select(&sel("ul.navbar-nav")).next().is_some() {
            for a in doc.select(&sel("ul.navbar-nav a.nav-link, ul.navbar-nav a.dropdown-item")) {
                if a.value().attr("data-toggle").is_some() || a.value().attr("data-bs-toggle").is_some() {
                    // A menu (not the search button): a part
                    let menu = a
                        .parent()
                        .and_then(ElementRef::wrap)
                        .is_some_and(|li| li.select(&sel("ul.dropdown-menu")).next().is_some());
                    if menu {
                        part(&mut info, &text_of(*a));
                    }
                    continue;
                }
                let depth = u8::from(a.value().classes().any(|c| c == "dropdown-item"));
                let link = a.value().attr("href").unwrap_or("");
                add_entry(&mut info, &mut seen, href, link, &text_of(*a), depth);
            }
            return info;
        }
        // Read the Docs' theme
        toctree(doc, href, &mut info, &mut seen);
        info
    }

    fn content<'a>(&self, doc: &'a Html) -> Option<NodeRef<'a, Node>> {
        first(doc, &["article.md-content__inner", "div[role=main]", "div.rst-content", "main", "body"])
    }

    fn title(&self, doc: &Html) -> String {
        doc.select(&sel("h1")).next().map(|h| clean(&text_of(*h))).unwrap_or_else(|| site_title(doc))
    }

    fn skip(&self, el: &Element) -> bool {
        clutter(el)
    }

    fn highlighting(&self) -> super::highlight::Highlighting {
        super::highlight::Highlighting::Pygments
    }
}
