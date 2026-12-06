//! Quarto *websites* (not books): `quarto-` classes and generator meta, but no
//! chapter list. The outline comes from the sidebar's sections and nesting, or
//! the navbar when there is no sidebar. Sections are depth-based groups (not
//! `is_part` entries) so they nest correctly and can be opened.
//!
//! Also handles quartodoc reference pages (Python package API docs built on
//! Quarto): the reference index's table becomes entries under "Reference", and
//! a reference page's signature is a code block.

use std::collections::HashSet;

use ego_tree::NodeRef;
use scraper::{node::Element, Html, Node};

use super::html::*;
use super::quarto::Quarto;
use super::{BookInfo, Format};
use crate::model::*;
use crate::source::Source;

pub struct QuartoSite;

impl Format for QuartoSite {
    fn name(&self) -> &'static str {
        "Quarto website"
    }

    fn detect(&self, doc: &Html) -> u8 {
        // Must look like Quarto
        let gen = generator(doc);
        if !gen.starts_with("quarto") && doc.select(&sel("main#quarto-document-content")).next().is_none() {
            return 0;
        }
        // But not a Quarto book (books have chapter numbers or prev/next links)
        if is_quarto_book(doc) {
            return 0;
        }
        95
    }

    fn book_info(&self, doc: &Html, href: &str, source: &dyn Source) -> BookInfo {
        quarto_site_book_info(doc, href, source)
    }

    fn content<'a>(&self, doc: &'a Html) -> Option<NodeRef<'a, Node>> {
        Quarto.content(doc)
    }

    fn prepare(&self, doc: &Html, conv: &mut Conv) {
        Quarto.prepare(doc, conv)
    }

    fn palettes(&self, doc: &Html) -> Vec<Palette> {
        Quarto.palettes(doc)
    }

    fn skip(&self, el: &Element) -> bool {
        Quarto.skip(el)
    }

    fn block(&self, conv: &mut Conv, node: NodeRef<Node>, el: &Element, out: &mut Vec<Block>) -> bool {
        Quarto.block(conv, node, el, out)
    }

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
        Quarto.inline(conv, node, el, style, link, pre, out)
    }

    fn highlighting(&self) -> super::highlight::Highlighting {
        Quarto.highlighting()
    }

    fn site_root(&self, doc: &Html, _page: &str) -> Option<String> {
        quarto_offset(doc)
    }
}

// ─── book detection ──────────────────────────────────────────────────────────

/// True when the page is part of a Quarto book (not a website).
/// Books have chapter numbers in the sidebar, or prev/next navigation links.
pub fn is_quarto_book(doc: &Html) -> bool {
    // Quarto books emit `link[rel=next]` / `link[rel=prev]` for chapter
    // navigation; websites don't.
    if doc.select(&sel("link[rel='next'], link[rel='prev']")).next().is_some() {
        return true;
    }
    // Quarto books number their chapters; websites don't.
    doc.select(&sel("#quarto-sidebar .chapter-number")).next().is_some()
}

// ─── site root ───────────────────────────────────────────────────────────────

/// The relative path to the site root, from `meta[name="quarto:offset"]`.
/// Returns `None` when already at the root.
pub fn quarto_offset(doc: &Html) -> Option<String> {
    let offset = doc.select(&sel("meta[name='quarto:offset']")).next().and_then(|m| m.value().attr("content"))?;
    if offset.is_empty() || offset == "./" || offset == "." {
        None
    } else {
        Some(offset.to_string())
    }
}

// ─── book_info ───────────────────────────────────────────────────────────────

fn quarto_site_book_info(doc: &Html, page_href: &str, source: &dyn Source) -> BookInfo {
    let mut info = BookInfo::default();

    // Title: sidebar title, navbar brand, or <title>
    if let Some(t) = doc.select(&sel("#quarto-sidebar .sidebar-title")).next() {
        info.title = squash(&text_of(*t));
    }
    if info.title.is_empty() {
        if let Some(t) = doc.select(&sel("nav.navbar .navbar-title")).next() {
            info.title = squash(&text_of(*t));
        }
    }
    if info.title.is_empty() {
        if let Some(t) = doc.select(&sel(".navbar-brand")).next() {
            info.title = squash(&text_of(*t));
        }
    }
    if info.title.is_empty() {
        if let Some(t) = doc.select(&sel("title")).next() {
            info.title = squash(&text_of(*t));
        }
    }

    let mut seen: HashSet<String> = HashSet::new();

    // Build from sidebar when present
    if let Some(nav) = doc.select(&sel("#quarto-sidebar")).next() {
        info.chapters = sidebar_chapters(*nav, page_href, 0, &mut seen);
    }

    // Fall back to navbar when sidebar gives nothing useful
    if info.chapters.is_empty() {
        for a in doc.select(&sel("nav.navbar a.nav-link")) {
            let href = a.value().attr("href").unwrap_or("");
            if href.contains("://") || href.starts_with('#') || href.is_empty() {
                continue;
            }
            let resolved = resolve_path(page_href, href);
            if seen.insert(resolved.clone()) {
                info.chapters.push(Chapter {
                    href: resolved,
                    number: None,
                    title: squash(&text_of(*a)),
                    is_part: false,
                    depth: 0,
                    anchor: None,
                });
            }
        }
    }

    // quartodoc: add Reference entries if reference/index.html has a table.
    // Use quarto:offset to find the site root so that this works even when
    // book_info is called from a deep page (e.g. guide/installation.html).
    if !info.chapters.iter().any(|c| c.title == "Reference" && c.depth == 0) {
        let offset = quarto_offset(doc).unwrap_or_default();
        let ref_index = if offset.is_empty() {
            resolve_path(page_href, "reference/index.html")
        } else {
            resolve_path(page_href, &format!("{offset}reference/index.html"))
        };
        if !seen.contains(&ref_index) {
            if let Some(raw) = source.read(&ref_index) {
                let ref_doc = Html::parse_document(&String::from_utf8_lossy(&raw));
                let ref_chapters = quartodoc_reference_chapters(&ref_doc, &ref_index, &mut seen);
                if !ref_chapters.is_empty() {
                    // Add "Reference" as a navigable depth-0 entry (not is_part),
                    // so it links to reference/index.html and nests its children.
                    seen.insert(ref_index.clone());
                    info.chapters.push(Chapter {
                        href: ref_index,
                        number: None,
                        title: "Reference".to_string(),
                        is_part: false,
                        depth: 0,
                        anchor: None,
                    });
                    info.chapters.extend(ref_chapters);
                }
            }
        }
    }

    for style in doc.select(&sel("style")) {
        let css = text_of(*style);
        info.palettes.extend(super::quarto::parse_palettes(&css));
    }
    info.site_url = og_site_url(doc);
    info
}

// ─── sidebar traversal ───────────────────────────────────────────────────────

/// Collect Chapter entries from the Quarto sidebar nav element.
/// Groups (sections) are expressed as depth-N entries that link to their first
/// child page; their remaining children appear at depth N+1.
/// Public so that `greatdocs.rs` can call it on a sidebar from another page.
pub fn sidebar_chapters_pub(
    nav: NodeRef<Node>,
    page_href: &str,
    depth: u8,
    seen: &mut HashSet<String>,
) -> Vec<Chapter> {
    sidebar_chapters(nav, page_href, depth, seen)
}

fn sidebar_chapters(nav: NodeRef<Node>, page_href: &str, depth: u8, seen: &mut HashSet<String>) -> Vec<Chapter> {
    let mut out = Vec::new();
    for child in nav.children() {
        let Some(el) = child.value().as_element() else { continue };
        match el.name() {
            "li" if has_class(el, "sidebar-item-section") => {
                // Find the section toggle's title text
                let title = child
                    .descendants()
                    .find(|d| d.value().as_element().is_some_and(|e| has_class(e, "menu-text")))
                    .map(|d| squash(&text_of(d)))
                    .unwrap_or_default();
                if title.is_empty() {
                    continue;
                }
                // Find the section's children list
                let section_ul = child.children().find(|c| {
                    c.value().as_element().is_some_and(|e| e.name() == "ul" && has_class(e, "sidebar-section"))
                });
                let Some(ul) = section_ul else { continue };
                // Peek at the first child href without consuming `seen`
                let first_href = first_link_href(ul, page_href);
                let Some(href) = first_href.filter(|h| !seen.contains(h)) else {
                    // No linkable children; collect anyway without a header
                    out.extend(sidebar_chapters(ul, page_href, depth + 1, seen));
                    continue;
                };
                // Add the section as a navigable header at this depth
                seen.insert(href.clone());
                out.push(Chapter { href, number: None, title, is_part: false, depth, anchor: None });
                // Add children at depth+1, skipping the first (used as header)
                let mut skip_first = true;
                for child_chapter in sidebar_children(ul, page_href, depth + 1, seen, &mut skip_first) {
                    out.push(child_chapter);
                }
            }
            "li" if has_class(el, "sidebar-item") => {
                // A direct page link
                if let Some(a) = child
                    .descendants()
                    .find(|d| d.value().as_element().is_some_and(|e| e.name() == "a" && has_class(e, "sidebar-link")))
                {
                    if let Some(chapter) = link_chapter(a, page_href, depth, seen) {
                        out.push(chapter);
                    }
                }
            }
            "div" | "ul" => {
                out.extend(sidebar_chapters(child, page_href, depth, seen));
            }
            _ => {}
        }
    }
    out
}

/// Like `sidebar_chapters` but skips the very first linkable item if
/// `skip_first` is true (it was already added as the section header).
fn sidebar_children(
    ul: NodeRef<Node>,
    page_href: &str,
    depth: u8,
    seen: &mut HashSet<String>,
    skip_first: &mut bool,
) -> Vec<Chapter> {
    let mut out = Vec::new();
    for child in ul.children() {
        let Some(el) = child.value().as_element() else { continue };
        match el.name() {
            "li" if has_class(el, "sidebar-item-section") => {
                // Nested section: recurse normally (the skip only applies to plain items)
                let title = child
                    .descendants()
                    .find(|d| d.value().as_element().is_some_and(|e| has_class(e, "menu-text")))
                    .map(|d| squash(&text_of(d)))
                    .unwrap_or_default();
                if title.is_empty() {
                    continue;
                }
                let section_ul = child.children().find(|c| {
                    c.value().as_element().is_some_and(|e| e.name() == "ul" && has_class(e, "sidebar-section"))
                });
                let Some(sub_ul) = section_ul else { continue };
                let first_href = first_link_href(sub_ul, page_href);
                let Some(href) = first_href.filter(|h| !seen.contains(h)) else {
                    out.extend(sidebar_chapters(sub_ul, page_href, depth + 1, seen));
                    continue;
                };
                seen.insert(href.clone());
                out.push(Chapter { href, number: None, title, is_part: false, depth, anchor: None });
                let mut skip = true;
                for c in sidebar_children(sub_ul, page_href, depth + 1, seen, &mut skip) {
                    out.push(c);
                }
            }
            "li" if has_class(el, "sidebar-item") => {
                if let Some(a) = child
                    .descendants()
                    .find(|d| d.value().as_element().is_some_and(|e| e.name() == "a" && has_class(e, "sidebar-link")))
                {
                    let href_str = a.value().as_element().and_then(|e| e.attr("href")).unwrap_or("");
                    if href_str.is_empty() || href_str.contains("://") || href_str.starts_with('#') {
                        continue;
                    }
                    let resolved = resolve_path(page_href, href_str);
                    let resolved = resolved.split('#').next().unwrap_or("").to_string();
                    if resolved.is_empty() {
                        continue;
                    }
                    if *skip_first && !seen.contains(&resolved) {
                        // This is the first linkable item, already used as the header
                        *skip_first = false;
                        continue;
                    }
                    *skip_first = false;
                    if let Some(chapter) = link_chapter(a, page_href, depth, seen) {
                        out.push(chapter);
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// Find the href of the first plain `a.sidebar-link` in a `ul.sidebar-section`.
fn first_link_href(ul: NodeRef<Node>, page_href: &str) -> Option<String> {
    for child in ul.children() {
        let Some(el) = child.value().as_element() else { continue };
        if el.name() == "li" && has_class(el, "sidebar-item") && !has_class(el, "sidebar-item-section") {
            if let Some(a) = child
                .descendants()
                .find(|d| d.value().as_element().is_some_and(|e| e.name() == "a" && has_class(e, "sidebar-link")))
            {
                let href_str = a.value().as_element().and_then(|e| e.attr("href")).unwrap_or("");
                if href_str.is_empty() || href_str.contains("://") || href_str.starts_with('#') {
                    continue;
                }
                let resolved = resolve_path(page_href, href_str);
                let resolved = resolved.split('#').next().unwrap_or("").to_string();
                if !resolved.is_empty() {
                    return Some(resolved);
                }
            }
        }
    }
    None
}

/// Build a Chapter from an `a.sidebar-link` node.
fn link_chapter(a: NodeRef<Node>, page_href: &str, depth: u8, seen: &mut HashSet<String>) -> Option<Chapter> {
    let href_str = a.value().as_element()?.attr("href")?;
    if href_str.is_empty() || href_str.contains("://") || href_str.starts_with('#') {
        return None;
    }
    let resolved = resolve_path(page_href, href_str);
    let resolved = resolved.split('#').next().unwrap_or("").to_string();
    if resolved.is_empty() || !seen.insert(resolved.clone()) {
        return None;
    }
    // Title from .menu-text or the link's text
    let title = a
        .descendants()
        .find(|d| d.value().as_element().is_some_and(|e| has_class(e, "menu-text")))
        .map(|d| squash(&text_of(d)))
        .unwrap_or_else(|| squash(&text_of(a)));
    if title.is_empty() {
        return None;
    }
    Some(Chapter { href: resolved, number: None, title, is_part: false, depth, anchor: None })
}

// ─── quartodoc reference ─────────────────────────────────────────────────────

/// Parse a quartodoc `reference/index.html`: tables of function entries.
/// Returns the function chapters grouped under their section headings.
/// The section headings are depth 1 (linkable, anchored to the index page);
/// function entries are depth 2.
pub fn quartodoc_reference_chapters(doc: &Html, ref_index: &str, seen: &mut HashSet<String>) -> Vec<Chapter> {
    let mut chapters = Vec::new();
    // quartodoc writes h2 or h3 headings followed by a table with
    // `<td><a href="…">fn()</a></td><td>description</td>` rows.
    // We scan the main content for sections and their tables.
    let main = doc.select(&sel("main, #quarto-document-content, article")).next();
    let Some(main) = main else { return chapters };

    let mut fn_depth = 2u8;

    for section in main.descendants() {
        let Some(el) = section.value().as_element() else { continue };
        // A section heading becomes a group
        if matches!(el.name(), "h2" | "h3" | "h4") {
            let title = squash(&text_of(section));
            if title.is_empty() {
                continue;
            }
            let anchor = el.attr("id").map(str::to_string);
            let depth = match el.name() {
                "h3" => 2,
                "h4" => 3,
                _ => 1,
            };
            fn_depth = depth + 1;
            chapters.push(Chapter { href: ref_index.to_string(), number: None, title, is_part: false, depth, anchor });
            continue;
        }
        // A table row with a function link
        if el.name() == "tr" {
            // First td should contain a link to a reference page
            let first_td = section.children().find(|c| c.value().as_element().is_some_and(|e| e.name() == "td"));
            let Some(td) = first_td else { continue };
            let a = td
                .descendants()
                .find(|d| d.value().as_element().is_some_and(|e| e.name() == "a" && e.attr("href").is_some()));
            let Some(a) = a else { continue };
            let href_str = a.value().as_element().and_then(|e| e.attr("href")).unwrap_or("");
            if href_str.is_empty() || href_str.contains("://") {
                continue;
            }
            let page = resolve_path(ref_index, href_str).split('#').next().unwrap_or("").to_string();
            if page.is_empty() || !seen.insert(page.clone()) {
                continue;
            }
            // Function name from the link text (or code inside it)
            let fn_name = a
                .descendants()
                .find(|d| d.value().as_element().is_some_and(|e| e.name() == "code"))
                .map(|d| squash(&text_of(d)))
                .unwrap_or_else(|| squash(&text_of(a)));
            let title = if fn_name.is_empty() { squash(&text_of(a)) } else { fn_name };
            if title.is_empty() {
                continue;
            }
            chapters.push(Chapter { href: page, number: None, title, is_part: false, depth: fn_depth, anchor: None });
        }
    }
    chapters
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(html: &str) -> Html {
        Html::parse_document(html)
    }

    fn quarto_meta(gen: &str) -> String {
        format!(
            r#"<!DOCTYPE html><html><head>
<meta name="generator" content="{gen}">
<meta name="quarto:offset" content="./">
</head><body><main id="quarto-document-content"></main></body></html>"#
        )
    }

    fn quarto_book_html() -> String {
        format!(
            r#"{}
<nav id="quarto-sidebar">
  <a href="ch1.html" class="sidebar-item-text sidebar-link">
    <span class="menu-text"><span class="chapter-number">1</span> Chapter 1</span>
  </a>
</nav>"#,
            quarto_meta("quarto-1.0")
        )
    }

    fn quarto_site_html() -> String {
        format!(
            r#"{}
<nav id="quarto-sidebar">
  <ul class="list-unstyled mt-1">
    <li class="sidebar-item sidebar-item-section">
      <div class="sidebar-item-container">
        <button class="sidebar-item-text sidebar-item-toggle sidebar-link" data-bs-toggle="collapse">
          <span class="menu-text">Get started</span>
        </button>
      </div>
      <ul class="sidebar-section depth1">
        <li class="sidebar-item">
          <div class="sidebar-item-container">
            <a href="installation.html" class="sidebar-item-text sidebar-link">
              <span class="menu-text">Installation</span>
            </a>
          </div>
        </li>
        <li class="sidebar-item">
          <div class="sidebar-item-container">
            <a href="quickstart.html" class="sidebar-item-text sidebar-link">
              <span class="menu-text">Quick start</span>
            </a>
          </div>
        </li>
      </ul>
    </li>
    <li class="sidebar-item sidebar-item-section">
      <div class="sidebar-item-container">
        <button class="sidebar-item-text sidebar-item-toggle sidebar-link" data-bs-toggle="collapse">
          <span class="menu-text">Reading</span>
        </button>
      </div>
      <ul class="sidebar-section depth1">
        <li class="sidebar-item">
          <div class="sidebar-item-container">
            <a href="navigating.html" class="sidebar-item-text sidebar-link">
              <span class="menu-text">Navigating</span>
            </a>
          </div>
        </li>
      </ul>
    </li>
  </ul>
</nav>"#,
            quarto_meta("quarto-1.0")
        )
    }

    #[test]
    fn detect_quarto_website() {
        let doc = parse(&quarto_site_html());
        assert_eq!(QuartoSite.detect(&doc), 95, "QuartoSite detects Quarto website");
    }

    #[test]
    fn does_not_detect_quarto_book() {
        let doc = parse(&quarto_book_html());
        assert_eq!(QuartoSite.detect(&doc), 0, "QuartoSite does not detect Quarto book");
    }

    #[test]
    fn does_not_detect_quarto_book_with_next_link() {
        let html = r#"<!DOCTYPE html><html><head>
<meta name="generator" content="quarto-1.0">
<link rel="next" href="ch2.html">
</head><body><main id="quarto-document-content"></main></body></html>"#;
        let doc = parse(html);
        assert_eq!(QuartoSite.detect(&doc), 0, "QuartoSite does not detect book with link[rel=next]");
    }

    #[test]
    fn sidebar_chapters_groups_by_depth() {
        let html = quarto_site_html();
        let doc = parse(&html);
        let nav = doc.select(&sel("#quarto-sidebar")).next().unwrap();
        let mut seen = HashSet::new();
        let chapters = sidebar_chapters(*nav, "index.html", 0, &mut seen);

        // "Get started" section: header at depth 0, Quick Start at depth 1
        let titles: Vec<_> = chapters.iter().map(|c| c.title.as_str()).collect();
        let depths: Vec<_> = chapters.iter().map(|c| c.depth).collect();
        let hrefs: Vec<_> = chapters.iter().map(|c| c.href.as_str()).collect();

        assert!(titles.contains(&"Get started"), "section header in outline: {titles:?}");
        assert!(titles.contains(&"Quick start"), "Quick start in outline: {titles:?}");
        assert!(titles.contains(&"Reading"), "Reading section in outline: {titles:?}");
        // "Navigating" is the only page in "Reading"; it becomes the "Reading" header link.
        // It does not appear as a separate entry since it was promoted to the section header.
        assert!(!titles.contains(&"Navigating"), "Navigating is promoted to Reading header: {titles:?}");

        // Section header "Get started" should be at depth 0
        let gs_idx = titles.iter().position(|t| *t == "Get started").unwrap();
        assert_eq!(depths[gs_idx], 0, "Get started at depth 0");
        assert_eq!(hrefs[gs_idx], "installation.html", "Get started links to first child");

        // "Quick start" should be at depth 1 (the second child of "Get started")
        let qs_idx = titles.iter().position(|t| *t == "Quick start").unwrap();
        assert_eq!(depths[qs_idx], 1, "Quick start at depth 1");

        // "Reading" section header links to navigating.html (its only child)
        let r_idx = titles.iter().position(|t| *t == "Reading").unwrap();
        assert_eq!(depths[r_idx], 0, "Reading at depth 0");
        assert_eq!(hrefs[r_idx], "navigating.html", "Reading links to its first (only) child");

        // "Installation" should NOT appear separately (used as "Get started" header)
        assert!(!titles.contains(&"Installation"), "Installation is not duplicated: {titles:?}");

        // No is_part entries
        assert!(chapters.iter().all(|c| !c.is_part), "no is_part entries");
    }

    #[test]
    fn quarto_offset_returns_prefix() {
        let html = r#"<!DOCTYPE html><html><head>
<meta name="quarto:offset" content="../">
</head><body></body></html>"#;
        let doc = parse(html);
        assert_eq!(quarto_offset(&doc), Some("../".to_string()));
    }

    #[test]
    fn quarto_offset_none_at_root() {
        let html = r#"<!DOCTYPE html><html><head>
<meta name="quarto:offset" content="./">
</head><body></body></html>"#;
        let doc = parse(html);
        assert_eq!(quarto_offset(&doc), None);
    }

    #[test]
    fn quartodoc_reference_index_parsed() {
        let html = r#"<html><body><main id="quarto-document-content">
<h2 id="core">Core functions</h2>
<table>
  <tr><td><a href="pkg.foo.html"><code>foo()</code></a></td><td>Does foo</td></tr>
  <tr><td><a href="pkg.bar.html"><code>bar()</code></a></td><td>Does bar</td></tr>
</table>
<h2 id="utils">Utilities</h2>
<table>
  <tr><td><a href="pkg.helper.html"><code>helper()</code></a></td><td>A helper</td></tr>
</table>
</main></body></html>"#;
        let doc = parse(html);
        let mut seen = HashSet::new();
        let chapters = quartodoc_reference_chapters(&doc, "reference/index.html", &mut seen);
        let titles: Vec<_> = chapters.iter().map(|c| c.title.as_str()).collect();
        let depths: Vec<_> = chapters.iter().map(|c| c.depth).collect();

        assert!(titles.contains(&"Core functions"), "section heading: {titles:?}");
        assert!(titles.contains(&"foo()"), "function entry: {titles:?}");
        assert!(titles.contains(&"Utilities"), "second group: {titles:?}");
        assert!(titles.contains(&"helper()"), "helper function: {titles:?}");

        // Section headings at depth 1, functions at depth 2
        let core_idx = titles.iter().position(|t| *t == "Core functions").unwrap();
        let foo_idx = titles.iter().position(|t| *t == "foo()").unwrap();
        assert_eq!(depths[core_idx], 1, "Core functions at depth 1");
        assert_eq!(depths[foo_idx], 2, "foo() at depth 2");
    }
}
