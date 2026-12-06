//! Documentation sites made with Sphinx (Python's docs, pytest, requests,
//! …) and MkDocs (with its own theme, Material, or Read the Docs'). The
//! outline is the site's table of contents: Sphinx's `toctree-lN` lists (in
//! the sidebar, or on the start page), MkDocs' navigation.

use ego_tree::NodeRef;
use scraper::node::Element;
use scraper::{ElementRef, Html, Node};

use super::html::*;
use super::{BookInfo, Format};
use crate::model::{Block, Chapter, Run, Style};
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

/// A heading's text without Sphinx's `¶` or mkdocstrings' `¤`
fn clean(t: &str) -> String {
    squash(t).trim_end_matches(['¶', '#', '\u{f0c1}', '¤']).trim().to_string()
}

/// The site's title: the start page's heading, or the `<title>` without
/// what comes after ` — `
fn site_title(doc: &Html) -> String {
    // The site's name, the same on every page: after the dash in the
    // page's <title> ("pandas.DataFrame.merge — pandas 3.1.2 documentation")
    if let Some(t) = doc.select(&sel("title")).next() {
        let t = clean(&text_of(*t));
        if let Some((_, site)) = t.rsplit_once(" — ") {
            // Sphinx's default: "Project documentation"
            let site = squash(site);
            let site = site.strip_suffix(" documentation").unwrap_or(&site).trim();
            if !site.is_empty() {
                return site.to_string();
            }
        }
    }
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

/// Sphinx's (and Read the Docs') `li.toctree-lN > a`, starting at `base` depth
fn toctree_at(doc: &Html, href: &str, info: &mut BookInfo, seen: &mut std::collections::HashSet<String>, base: u8) {
    for a in doc.select(&sel("li[class*=\"toctree-l\"] > a")) {
        let Some(li) = a.parent().and_then(ElementRef::wrap) else { continue };
        let level = li
            .value()
            .classes()
            .find_map(|c| c.strip_prefix("toctree-l").and_then(|n| n.parse::<u8>().ok()))
            .unwrap_or(1);
        let link = a.value().attr("href").unwrap_or("");
        add_entry(info, seen, href, link, &text_of(*a), base.saturating_add(level.saturating_sub(1)));
    }
}

/// Regular toctree: entries start at depth 0
fn toctree(doc: &Html, href: &str, info: &mut BookInfo, seen: &mut std::collections::HashSet<String>) {
    toctree_at(doc, href, info, seen, 0);
}

/// What isn't the page's text, in both formats
fn clutter(el: &Element) -> bool {
    [
        "headerlink",
        "viewcode-link",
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

/// Extract the text of a Sphinx `dt.sig` element, skipping `a.headerlink`
/// and `a.viewcode-link` subtrees (which would add `¶` and `[source]`).
fn autodoc_sig(node: NodeRef<Node>) -> String {
    let mut parts = Vec::new();
    for d in node.descendants() {
        if let Node::Text(t) = d.value() {
            let skip = d.ancestors().any(|a| {
                a.value()
                    .as_element()
                    .is_some_and(|e| e.name() == "a" && (has_class(e, "headerlink") || has_class(e, "viewcode-link")))
            });
            if !skip {
                parts.push(t.to_string());
            }
        }
    }
    squash(&parts.join(""))
}

fn first<'a>(doc: &'a Html, selectors: &[&str]) -> Option<NodeRef<'a, Node>> {
    selectors.iter().find_map(|s| doc.select(&sel(s)).next()).map(|m| *m)
}

impl Format for Sphinx {
    /// A parameter's type (numpydoc: `<strong>right</strong><span
    /// class="classifier">DataFrame</span>`): `right : DataFrame`
    fn inline(
        &self,
        conv: &mut Conv,
        node: NodeRef<Node>,
        el: &Element,
        style: Style,
        link: Option<usize>,
        pre: bool,
        out: &mut Vec<Run>,
    ) -> bool {
        if !(el.name() == "span" && has_class(el, "classifier")) {
            return false;
        }
        out.push(Run { text: " : ".into(), style, link: None });
        for c in node.children() {
            conv.inline(c, style, link, pre, out);
        }
        true
    }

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

        // pydata-sphinx-theme: horizontal top bar defines the top level.
        // The active navbar item's section toctree goes at depth 1 beneath it.
        // This same HTML appears on every page (root or deep), so the outline
        // is consistent regardless of where the book was opened from.
        let pydata_nav: Vec<(String, String, bool)> = doc
            .select(&sel("ul.bd-navbar-elements a.nav-link.nav-internal"))
            .map(|a| (a.value().attr("href").unwrap_or("").to_string(), text_of(*a), has_class(a.value(), "active")))
            .collect();
        if !pydata_nav.is_empty() {
            for (link, text, is_active) in &pydata_nav {
                add_entry(&mut info, &mut seen, href, link, text, 0);
                if *is_active {
                    toctree_at(doc, href, &mut info, &mut seen, 1);
                }
            }
            return info;
        }

        // Regular Sphinx: start page first, then toctree entries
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

    fn block(&self, conv: &mut Conv, node: NodeRef<Node>, el: &Element, out: &mut Vec<Block>) -> bool {
        // Sphinx autodoc `dl.py.*`, `dl.c.*`, `dl.js.*`: format each
        // `dt.sig` as a code block (the signature) preceded by an
        // `Anchor` for in-page navigation, then the `dd` as normal.
        if el.name() == "dl" && (has_class(el, "py") || has_class(el, "c") || has_class(el, "js")) {
            for child in node.children() {
                let Some(ce) = child.value().as_element() else { continue };
                if ce.name() == "dt" && has_class(ce, "sig") {
                    if let Some(id) = ce.attr("id") {
                        out.push(Block::Anchor(id.to_string()));
                    }
                    let sig = autodoc_sig(child);
                    if !sig.is_empty() {
                        out.push(Block::Code {
                            lang: Some("python".to_string()),
                            lines: vec![vec![Run::plain(sig)]],
                            hidden: vec![],
                        });
                    }
                } else if ce.name() == "dd" {
                    for b in conv.blocks(child) {
                        out.push(b);
                    }
                }
            }
            return true;
        }
        false
    }

    fn highlighting(&self) -> super::highlight::Highlighting {
        super::highlight::Highlighting::Pygments
    }

    fn site_root(&self, doc: &Html, _page: &str) -> Option<String> {
        // `_static/documentation_options.js` is at the Sphinx root; its
        // relative path from the page tells us how many levels up the root is.
        // E.g. `../../_static/documentation_options.js` → root is `../../`.
        doc.select(&sel("script[src]"))
            .filter_map(|s| s.value().attr("src"))
            .find(|s| s.contains("documentation_options.js"))
            .and_then(|s| {
                let s = s.split('?').next().unwrap_or(s);
                s.strip_suffix("_static/documentation_options.js")
            })
            .filter(|p| !p.is_empty() && *p != "./")
            .map(str::to_string)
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

    fn site_root(&self, doc: &Html, _page: &str) -> Option<String> {
        // Material for MkDocs: `a.md-logo` href is the path back to the site
        // root, empty when the page is already at the root.
        if let Some(href) = doc
            .select(&sel("a.md-logo"))
            .find_map(|a| a.value().attr("href").filter(|h| !h.is_empty() && *h != "." && *h != "./"))
        {
            let mut s = href.to_string();
            if !s.ends_with('/') {
                s.push('/');
            }
            return Some(s);
        }
        // Default MkDocs theme: `a.navbar-brand` href is the site root.
        if let Some(href) = doc
            .select(&sel("a.navbar-brand"))
            .find_map(|a| a.value().attr("href").filter(|h| *h != "." && *h != "./" && !h.is_empty()))
        {
            let mut s = href.to_string();
            if !s.ends_with('/') {
                s.push('/');
            }
            return Some(s);
        }
        None
    }
}
