//! Texinfo manuals as HTML, made by `makeinfo` (the GNU manuals on
//! gnu.org): split by node (a page per chapter and section) or as one page.
//! The outline is the table of contents on the first page
//! (`div.contents`, with the numbers); the navigation panels ("Next:",
//! "Up:") and the index are left out; examples are code, displays quotes.

use ego_tree::NodeRef;
use scraper::{node::Element, ElementRef, Html, Node};

use super::html::*;
use super::{BookInfo, Format};
use crate::model::*;
use crate::source::Source;

pub struct Texinfo;

/// `2.1 Overview` → (`2.1`, `Overview`)
fn split_number(text: &str) -> (Option<String>, String) {
    match text.split_once(' ') {
        Some((n, rest))
            if n.chars().next().is_some_and(|c| c.is_ascii_digit() || c.is_ascii_uppercase())
                && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '.')
                && n.chars().any(|c| c.is_ascii_digit()) =>
        {
            (Some(n.trim_end_matches('.').to_string()), rest.trim().to_string())
        }
        _ => (None, text.to_string()),
    }
}

fn is_index(title: &str, href: &str) -> bool {
    title.ends_with("Index") || href.contains("Index.html") || href.contains("-Index")
}

impl Format for Texinfo {
    fn name(&self) -> &'static str {
        "Texinfo"
    }

    fn detect(&self, doc: &Html) -> u8 {
        let made = doc.select(&sel("meta")).any(|m| {
            m.value().attr("name").is_some_and(|n| n.eq_ignore_ascii_case("generator"))
                && m.value().attr("content").is_some_and(|c| c.to_lowercase().contains("makeinfo"))
        });
        if made {
            100
        } else {
            0
        }
    }

    fn book_info(&self, doc: &Html, href: &str, _source: &dyn Source) -> BookInfo {
        // `<title>Top (Bash Reference Manual)</title>`: the manual's name
        let from_title = doc
            .select(&sel("title"))
            .next()
            .map(|t| squash(&text_of(*t)))
            .and_then(|t| t.split_once('(').map(|(_, r)| r.trim_end_matches(')').trim().to_string()))
            .filter(|t| !t.is_empty());
        let title = from_title
            .or_else(|| {
                doc.select(&sel("h1.top, h1.settitle, h1"))
                    .next()
                    .map(|t| squash(&text_of(*t)).trim_end_matches('¶').trim().to_string())
            })
            .unwrap_or_else(|| self.title(doc));
        let mut info = BookInfo { title, ..Default::default() };
        // The table of contents; without one (no `@contents`), the top
        // page's list of chapters
        let Some(toc) = doc.select(&sel("div.contents > ul")).next().or_else(|| doc.select(&sel("ul.mini-toc")).next())
        else {
            return info;
        };
        let start_page = href.to_string();
        info.chapters.push(Chapter {
            href: start_page.clone(),
            number: None,
            title: info.title.clone(),
            is_part: false,
            depth: 0,
            anchor: None,
        });
        for a in toc.select(&sel("a")) {
            let Some(link) = a.value().attr("href") else { continue };
            let depth = ElementRef::wrap(*a)
                .into_iter()
                .flat_map(|e| e.ancestors())
                .take_while(|n| n.id() != toc.id())
                .filter(|n| n.value().as_element().is_some_and(|e| e.name() == "ul"))
                .count() as u8;
            let (number, title) = split_number(&squash(&text_of(*a)));
            let resolved = resolve_path(href, link);
            let (page, anchor) = match resolved.split_once('#') {
                Some((p, a)) => (if p.is_empty() { start_page.clone() } else { p.to_string() }, Some(a.to_string())),
                None => (resolved.clone(), None),
            };
            // The index, and links to the tables of contents themselves
            if is_index(&title, &page) || anchor.as_deref().is_some_and(|a| a.starts_with("SEC_")) {
                continue;
            }
            info.chapters.push(Chapter { href: page, number, title, is_part: false, depth, anchor });
        }
        info
    }

    fn content<'a>(&self, doc: &'a Html) -> Option<NodeRef<'a, Node>> {
        doc.select(&sel("body")).next().map(|b| *b)
    }

    fn title(&self, doc: &Html) -> String {
        for h in doc.select(&sel("h1, h2.chapter, h2.unnumbered, h2.appendix, h3, h4")) {
            let t = squash(&text_of(*h));
            let t = t.trim_end_matches('¶').trim();
            if !t.is_empty() && !t.eq_ignore_ascii_case("Table of Contents") {
                return split_number(t).1;
            }
        }
        doc.select(&sel("title")).next().map(|t| squash(&text_of(*t))).unwrap_or_default()
    }

    fn skip(&self, el: &Element) -> bool {
        has_class(el, "nav-panel")
            || has_class(el, "copiable-link")
            || has_class(el, "mini-toc")
            || has_class(el, "region-contents")
            || has_class(el, "region-shortcontents")
            || has_class(el, "shortcontents")
            || has_class(el, "contents-heading")
            || has_class(el, "shortcontents-heading")
            || has_class(el, "contents")
            || has_class(el, "printindex")
            || el.name() == "hr"
            || has_class(el, "footnotes-segment")
    }

    fn prepare(&self, doc: &Html, conv: &mut Conv) {
        // Texinfo's footnotes: `h5.footnote-body-heading` with `a#FOOT1`,
        // and the paragraphs after it
        for seg in doc.select(&sel("div.footnotes-segment")) {
            let kids: Vec<NodeRef<Node>> = seg.children().filter(|c| c.value().as_element().is_some()).collect();
            let mut i = 0;
            while i < kids.len() {
                let el = kids[i].value().as_element().expect("an element");
                if el.name() == "h5" && has_class(el, "footnote-body-heading") {
                    let id = kids[i]
                        .descendants()
                        .find_map(|d| d.value().as_element().and_then(|e| e.id()).map(String::from))
                        .unwrap_or_default();
                    let label = squash(&text_of(kids[i])).trim_matches(['(', ')']).to_string();
                    let mut blocks = Vec::new();
                    i += 1;
                    while i < kids.len() {
                        let e = kids[i].value().as_element().expect("an element");
                        if e.name() == "h5" {
                            break;
                        }
                        blocks.extend(conv.blocks(kids[i]));
                        i += 1;
                    }
                    conv.footnotes.push(Footnote { id, label, blocks: clean_blocks(blocks) });
                    continue;
                }
                i += 1;
            }
        }
    }

    fn block(&self, conv: &mut Conv, node: NodeRef<Node>, el: &Element, out: &mut Vec<Block>) -> bool {
        // Headings: `h2.chapter` is a chapter title, `h3.section` a section;
        // the number is part of the text
        let level = match el.classes().next().unwrap_or("") {
            "top" => Some(1),
            "chapter" | "unnumbered" | "appendix" | "chapheading" | "majorheading" => Some(1),
            "section" | "unnumberedsec" | "appendixsec" | "heading" => Some(2),
            "subsection" | "unnumberedsubsec" | "appendixsubsec" | "subheading" => Some(3),
            "subsubsection" | "unnumberedsubsubsec" | "appendixsubsubsec" | "subsubheading" => Some(4),
            _ => None,
        };
        if let (Some(level), true) = (level, matches!(el.name(), "h1" | "h2" | "h3" | "h4" | "h5")) {
            let mut runs = conv.inline_runs(node);
            let text = runs_text(&runs);
            let (number, _) = split_number(text.trim());
            if let Some(n) = &number {
                if let Some(first) = runs.first_mut() {
                    first.text = first
                        .text
                        .trim_start()
                        .trim_start_matches(n.as_str())
                        .trim_start_matches('.')
                        .trim_start()
                        .to_string();
                }
            }
            for r in &mut runs {
                r.link = None;
            }
            out.push(Block::Heading { level, number, runs, id: el.id().map(String::from) });
            return true;
        }
        // `@table`: several `dt`s before a `dd` are names of the same thing
        if el.name() == "dl" && has_class(el, "table") {
            let mut items: Vec<(Vec<Run>, Vec<Block>)> = Vec::new();
            let mut term: Vec<Run> = Vec::new();
            for c in node.children() {
                let Some(ce) = c.value().as_element() else { continue };
                match ce.name() {
                    "dt" => {
                        if !term.is_empty() {
                            term.push(Run::plain(", "));
                        }
                        let mut runs = conv.inline_runs(c);
                        for r in &mut runs {
                            r.text = r.text.replace('\n', " ");
                        }
                        term.extend(runs);
                    }
                    "dd" => items.push((std::mem::take(&mut term), clean_blocks(conv.blocks(c)))),
                    _ => {}
                }
            }
            if !term.is_empty() {
                items.push((term, Vec::new()));
            }
            out.push(Block::DefList(items));
            return true;
        }
        // `@display`, `@quotation`: quotes
        if el.name() == "div" && (has_class(el, "display") || has_class(el, "format")) {
            let text: Vec<Run> = vec![Run::plain(text_of(node).trim().to_string())];
            out.push(Block::Quote(vec![Block::Para(text)]));
            return true;
        }
        false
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
        if el.name() == "a" && has_class(el, "footnote") {
            let Some(href) = el.attr("href") else { return false };
            let idx = conv.link(href);
            if let Some(id) = href.strip_prefix('#') {
                conv.links[idx].target = Target::Footnote(id.to_string());
            }
            let label = squash(&text_of(node));
            out.push(Run { text: superscript(&label), style: Style { note: true, ..style }, link: Some(idx) });
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        assert_eq!(split_number("2.1 Overview"), (Some("2.1".into()), "Overview".into()));
        assert_eq!(split_number("A.3 Notes"), (Some("A.3".into()), "Notes".into()));
        assert_eq!(split_number("Concept Index"), (None, "Concept Index".into()));
    }
}
