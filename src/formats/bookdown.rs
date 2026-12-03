//! bookdown, with either of its HTML themes: GitBook (`gitbook()`) and
//! Bootstrap 4 (`bs4_book()`). The text is Pandoc's HTML, as with Quarto;
//! what differs is the outline, the callouts (`div.rmdnote`, …), and
//! bs4_book's footnotes, which are popovers instead of a list.

use ego_tree::NodeRef;
use scraper::{node::Element, ElementRef, Html, Node};

use super::html::*;
use super::{BookInfo, Format};
use crate::model::*;
use crate::source::Source;

/// `gitbook()`
pub struct GitBook;

/// `bs4_book()`
pub struct Bs4Book;

impl Format for GitBook {
    fn name(&self) -> &'static str {
        "bookdown (GitBook)"
    }

    fn detect(&self, doc: &Html) -> u8 {
        let generator = generator(doc);
        if generator.contains("bookdown") && generator.contains("gitbook") {
            return 100;
        }
        if exists(doc, "div.book-summary") && exists(doc, "div.page-inner section.normal") {
            return 60;
        }
        0
    }

    fn book_info(&self, doc: &Html, href: &str, _source: &dyn Source) -> BookInfo {
        let mut info = BookInfo { title: book_title(doc, ".book-header h1"), ..Default::default() };
        let mut seen = std::collections::HashSet::new();
        for li in doc.select(&sel(".book-summary li")) {
            let el = li.value();
            if has_class(el, "part") || has_class(el, "appendix") {
                let title = squash(&text_of(*li));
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
                continue;
            }
            // Sections have the data-path of their chapter
            let Some(path) = el.attr("data-path") else { continue };
            let Some(a) = li.children().filter_map(ElementRef::wrap).find(|c| c.value().name() == "a") else {
                continue;
            };
            let page = resolve_path(href, path);
            if !seen.insert(page.clone()) {
                continue;
            }
            let number = a.select(&sel("b")).next().map(|b| squash(&text_of(*b))).filter(|n| !n.is_empty());
            let title = squash(&text_without(*a, "b"));
            // Books split by section have pages inside chapters
            let depth = li
                .ancestors()
                .filter(|n| n.value().as_element().is_some_and(|e| e.name() == "ul"))
                .count()
                .saturating_sub(1) as u8;
            info.chapters.push(Chapter { href: page, number, title, is_part: false, depth, anchor: None });
        }
        info.site_url = og_site_url(doc);
        info
    }

    fn content<'a>(&self, doc: &'a Html) -> Option<NodeRef<'a, Node>> {
        first(doc, &["div.page-inner section.normal", "div.page-inner", "body"])
    }

    fn title(&self, doc: &Html) -> String {
        page_title(doc)
    }

    fn skip(&self, el: &Element) -> bool {
        skip(el) || (el.name() == "a" && has_class(el, "navigation"))
    }

    fn block(&self, conv: &mut Conv, node: NodeRef<Node>, el: &Element, out: &mut Vec<Block>) -> bool {
        block(conv, node, el, out)
    }
}

impl Format for Bs4Book {
    fn name(&self) -> &'static str {
        "bookdown (bs4_book)"
    }

    fn detect(&self, doc: &Html) -> u8 {
        if generator(doc).contains("bs4_book") {
            return 100;
        }
        if exists(doc, "ul.book-toc") && exists(doc, "main#content") {
            return 60;
        }
        0
    }

    fn book_info(&self, doc: &Html, href: &str, _source: &dyn Source) -> BookInfo {
        let mut info = BookInfo { title: book_title(doc, "header.sidebar-book h1"), ..Default::default() };
        let mut seen = std::collections::HashSet::new();
        for li in doc.select(&sel("ul.book-toc > li")) {
            if has_class(li.value(), "book-part") {
                let title = squash(&text_of(*li));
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
                continue;
            }
            let Some(a) = li.select(&sel("a")).next() else { continue };
            let link = a.value().attr("href").unwrap_or("");
            if link.is_empty() || link.contains("://") || link.starts_with('#') {
                continue;
            }
            let page = resolve_path(href, link).split('#').next().unwrap_or("").to_string();
            if !seen.insert(page.clone()) {
                continue;
            }
            let number = a
                .select(&sel("span.header-section-number"))
                .next()
                .map(|n| squash(&text_of(*n)))
                .filter(|n| !n.is_empty());
            let title = squash(&text_without(*a, "span.header-section-number"));
            info.chapters.push(Chapter { href: page, number, title, is_part: false, depth: 0, anchor: None });
        }
        info.site_url = og_site_url(doc);
        info
    }

    fn content<'a>(&self, doc: &'a Html) -> Option<NodeRef<'a, Node>> {
        first(doc, &["main#content", "main", "body"])
    }

    fn title(&self, doc: &Html) -> String {
        page_title(doc)
    }

    fn skip(&self, el: &Element) -> bool {
        skip(el) || (el.name() == "div" && has_class(el, "chapter-nav"))
    }

    fn block(&self, conv: &mut Conv, node: NodeRef<Node>, el: &Element, out: &mut Vec<Block>) -> bool {
        block(conv, node, el, out)
    }

    fn inline(
        &self,
        conv: &mut Conv,
        node: NodeRef<Node>,
        el: &Element,
        style: Style,
        _link: Option<usize>,
        _pre: bool,
        out: &mut Vec<Run>,
    ) -> bool {
        // A footnote is a popover: its text is HTML in `data-content`
        let (true, Some(html)) = (el.name() == "a" && has_class(el, "footnote-ref"), el.attr("data-content")) else {
            return false;
        };
        let label = squash(&text_of(node));
        let id = format!("fn-popover-{}", conv.footnotes.len() + 1);
        let fragment = Html::parse_fragment(html);
        let blocks = clean_blocks(conv.blocks(*fragment.root_element()));
        conv.footnotes.push(Footnote { id: id.clone(), label: label.clone(), blocks });
        conv.links.push(Link { href: format!("#{id}"), target: Target::Footnote(id) });
        out.push(Run {
            text: superscript(&label),
            style: Style { note: true, ..style },
            link: Some(conv.links.len() - 1),
        });
        true
    }
}

fn exists(doc: &Html, s: &str) -> bool {
    doc.select(&sel(s)).next().is_some()
}

fn first<'a>(doc: &'a Html, sels: &[&str]) -> Option<NodeRef<'a, Node>> {
    sels.iter().find_map(|s| doc.select(&sel(s)).next()).map(|m| *m)
}

/// The text of `node` without the elements matching `s` (the number of a
/// chapter in the outline)
fn text_without(node: NodeRef<Node>, s: &str) -> String {
    let skip: Vec<_> = ElementRef::wrap(node).map(|e| e.select(&sel(s)).map(|m| m.id()).collect()).unwrap_or_default();
    let mut out = String::new();
    for d in node.descendants() {
        if let Node::Text(t) = d.value() {
            if !d.ancestors().any(|a| skip.contains(&a.id())) {
                out.push_str(t);
            }
        }
    }
    out
}

/// The book's title from the header, or from `<title>` ("1 Code | The Book")
fn book_title(doc: &Html, header: &str) -> String {
    if let Some(h) = doc.select(&sel(header)).next() {
        let t = squash(&text_of(*h));
        if !t.is_empty() {
            return t;
        }
    }
    let t = doc.select(&sel("title")).next().map(|t| squash(&text_of(*t))).unwrap_or_default();
    t.rsplit_once(" | ").map(|(_, b)| b.to_string()).unwrap_or(t)
}

/// The page's title: `<title>` is "1 Code | The Book"
fn page_title(doc: &Html) -> String {
    let t = doc.select(&sel("title")).next().map(|t| squash(&text_of(*t))).unwrap_or_default();
    t.rsplit_once(" | ").map(|(a, _)| a.to_string()).unwrap_or(t)
}

/// What both themes leave out: the `#` links after headings
fn skip(el: &Element) -> bool {
    el.name() == "a" && (has_class(el, "anchor-section") || has_class(el, "anchor"))
}

/// The kind of a callout from its classes: bookdown books write `rmdnote`,
/// `callout-note`, or just `note`
fn callout_kind(el: &Element) -> Option<&'static str> {
    const KINDS: [&str; 5] = ["note", "tip", "warning", "important", "caution"];
    for c in el.classes() {
        let k = c.strip_prefix("rmd").or_else(|| c.strip_prefix("callout-")).unwrap_or(c);
        if let Some(k) = KINDS.iter().find(|x| **x == k) {
            return Some(k);
        }
    }
    None
}

pub fn block(conv: &mut Conv, node: NodeRef<Node>, el: &Element, out: &mut Vec<Block>) -> bool {
    if el.name() != "div" {
        return false;
    }
    let Some(kind) = callout_kind(el) else { return false };
    let body = clean_blocks(conv.blocks(node));
    out.push(Block::Callout { kind: kind.to_string(), title: callout_title(kind), body, collapsed: false });
    true
}
