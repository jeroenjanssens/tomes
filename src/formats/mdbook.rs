//! mdBook. Every chapter is a page, also the nested ones. The outline is
//! in `toc.html` (0.4.40+) or in every page's sidebar (older). Code has no
//! colors (the browser adds them), so it's highlighted here, and lines that
//! start with `# ` in Rust (`span.boring`) are hidden until unfolded.

use ego_tree::NodeRef;
use scraper::{node::Element, Html, Node};

use super::highlight::{self, Highlighting};
use super::html::*;
use super::{BookInfo, Format};
use crate::model::*;
use crate::source::Source;

pub struct MdBook;

impl Format for MdBook {
    fn name(&self) -> &'static str {
        "mdBook"
    }

    fn detect(&self, doc: &Html) -> u8 {
        let generated =
            doc.tree.values().any(|n| matches!(n, Node::Comment(c) if c.contains("generated using mdBook")));
        if generated {
            return 100;
        }
        if doc.select(&sel("#mdbook-content, nav#sidebar ol.chapter")).next().is_some() {
            return 60;
        }
        0
    }

    fn book_info(&self, doc: &Html, href: &str, source: &dyn Source) -> BookInfo {
        let title = match doc.select(&sel("h1.menu-title")).next() {
            Some(t) => squash(&text_of(*t)),
            None => page_title(doc).1,
        };
        let mut info = BookInfo { title, ..Default::default() };
        // The sidebar: in the page (older), or in toc.html
        let toc_page;
        let toc = if doc.select(&sel("ol.chapter")).next().is_some() {
            doc
        } else {
            let toc_href = resolve_path(href, "toc.html");
            match source.read(&toc_href) {
                Some(html) => {
                    toc_page = Html::parse_document(&String::from_utf8_lossy(&html));
                    &toc_page
                }
                None => doc,
            }
        };
        let mut seen = std::collections::HashSet::new();
        for li in toc.select(&sel("ol.chapter li")) {
            let el = li.value();
            if has_class(el, "part-title") {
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
            if !has_class(el, "chapter-item") {
                continue;
            }
            // Its own link, not one of its sections' (drafts have none)
            let Some(a) = li.select(&sel("a")).find(|a| {
                a.ancestors().find(|n| n.value().as_element().is_some_and(|e| e.name() == "li")).map(|n| n.id())
                    == Some(li.id())
            }) else {
                continue;
            };
            let link = a.value().attr("href").unwrap_or("");
            if link.is_empty() || link.contains("://") {
                continue;
            }
            let page = resolve_path(href, link).split('#').next().unwrap_or("").to_string();
            if !seen.insert(page.clone()) {
                continue;
            }
            let number =
                a.select(&sel("strong")).next().map(|s| squash(&text_of(*s)).trim_end_matches('.').to_string());
            let mut title = String::new();
            for c in a.children() {
                match c.value() {
                    Node::Element(e) if e.name() == "strong" => {}
                    _ => title.push_str(&text_of(c)),
                }
            }
            let depth = li
                .ancestors()
                .filter(|n| n.value().as_element().is_some_and(|e| e.name() == "ol" && has_class(e, "section")))
                .count() as u8;
            info.chapters.push(Chapter {
                href: page,
                number,
                title: squash(&title),
                is_part: false,
                depth,
                anchor: None,
            });
        }
        // index.html is a copy of the first chapter: start there instead
        info.start = info.chapters.iter().find(|c| !c.is_part).map(|c| c.href.clone());
        info.site_url = og_site_url(doc);
        info
    }

    fn content<'a>(&self, doc: &'a Html) -> Option<NodeRef<'a, Node>> {
        ["main", "#content", "body"].iter().find_map(|s| doc.select(&sel(s)).next()).map(|m| *m)
    }

    /// `<title>` is "Code - The Book"
    fn title(&self, doc: &Html) -> String {
        page_title(doc).0
    }

    fn highlighting(&self) -> Highlighting {
        Highlighting::None
    }

    fn block(&self, conv: &mut Conv, node: NodeRef<Node>, el: &Element, out: &mut Vec<Block>) -> bool {
        match el.name() {
            // The line above the footnotes (they get their own)
            "hr" => {
                let next = node.next_siblings().find_map(|n| n.value().as_element());
                next.is_some_and(|e| has_class(e, "footnote-definition"))
            }
            "pre" => {
                let Some(code) = node.children().find(|c| c.value().as_element().is_some_and(|e| e.name() == "code"))
                else {
                    return false;
                };
                out.push(code_block(code));
                true
            }
            // 0.5: `ol.footnote-definition > li#footnote-x`
            "ol" if has_class(el, "footnote-definition") => {
                for (i, c) in
                    node.children().filter(|c| c.value().as_element().is_some_and(|e| e.name() == "li")).enumerate()
                {
                    let Some(id) = c.value().as_element().and_then(|e| e.id()) else { continue };
                    let blocks = clean_blocks(conv.blocks(c));
                    conv.footnotes.push(Footnote { id: id.to_string(), label: (i + 1).to_string(), blocks });
                }
                true
            }
            // 0.4: `div.footnote-definition#x` with `sup.footnote-definition-label`
            "div" if has_class(el, "footnote-definition") => {
                let Some(id) = el.id() else { return false };
                let label = node
                    .descendants()
                    .find(|d| d.value().as_element().is_some_and(|e| has_class(e, "footnote-definition-label")))
                    .map(|d| squash(&text_of(d)))
                    .unwrap_or_default();
                let blocks = clean_blocks(conv.blocks(node));
                conv.footnotes.push(Footnote { id: id.to_string(), label, blocks });
                true
            }
            // GitHub's alerts (`> [!NOTE]`), 0.5
            "blockquote" if has_class(el, "blockquote-tag") => {
                let kind = el.classes().find_map(|c| c.strip_prefix("blockquote-tag-")).unwrap_or("note");
                let kind = if kind == "title" { "note" } else { kind };
                callout(conv, node, kind, "blockquote-tag-title", out);
                true
            }
            // mdbook-admonish
            "div" if has_class(el, "admonition") => {
                let kind = el.classes().find_map(|c| c.strip_prefix("admonish-")).unwrap_or("note");
                callout(conv, node, kind, "admonition-title", out);
                true
            }
            // An image you can click to zoom: `p > label > input + img`
            "p" if node
                .descendants()
                .any(|d| d.value().as_element().is_some_and(|e| has_class(e, "checkbox-label"))) =>
            {
                let img = node.descendants().find_map(|d| d.value().as_element().filter(|e| e.name() == "img"));
                let Some(img) = img else { return false };
                out.push(conv.image_figure(img, Vec::new()));
                true
            }
            _ => false,
        }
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
        match el.name() {
            // A heading's text is a link to itself
            "a" if has_class(el, "header") => {
                for c in node.children() {
                    conv.inline(c, style, link, pre, out);
                }
                true
            }
            // The link back from a footnote
            "a" if text_of(node).trim() == "↩" => true,
            "sup" if has_class(el, "footnote-definition-label") => true,
            "sup" if has_class(el, "footnote-reference") => {
                let a = node.descendants().find_map(|d| d.value().as_element().filter(|e| e.name() == "a"));
                let Some(id) = a.and_then(|a| a.attr("href")).and_then(|h| h.strip_prefix('#')) else { return false };
                let label = squash(&text_of(node));
                conv.links.push(Link { href: format!("#{id}"), target: Target::Footnote(id.to_string()) });
                let s = Style { note: true, ..style };
                out.push(Run { text: superscript(&label), style: s, link: Some(conv.links.len() - 1) });
                true
            }
            _ => false,
        }
    }
}

/// "Code - The Book" as ("Code", "The Book")
fn page_title(doc: &Html) -> (String, String) {
    let t = doc.select(&sel("title")).next().map(|t| squash(&text_of(*t))).unwrap_or_default();
    match t.rsplit_once(" - ") {
        Some((a, b)) => (a.to_string(), b.to_string()),
        None => (t.clone(), t),
    }
}

/// A callout with its title in an element with class `title_class`
fn callout(conv: &mut Conv, node: NodeRef<Node>, kind: &str, title_class: &str, out: &mut Vec<Block>) {
    let kind = match kind {
        "note" | "info" | "abstract" | "summary" | "tldr" | "question" | "example" | "quote" => "note",
        "tip" | "hint" | "success" | "check" | "done" => "tip",
        "warning" | "attention" => "warning",
        "important" => "important",
        "caution" | "danger" | "error" | "bug" | "failure" | "fail" | "missing" => "caution",
        _ => "note",
    };
    let mut title = Vec::new();
    let mut body = Vec::new();
    for c in node.children() {
        let Some(ce) = c.value().as_element() else { continue };
        if has_class(ce, title_class) {
            title = conv.inline_runs(c);
            title.retain(|r| !r.text.trim().is_empty() || r.link.is_none());
        } else if is_block(ce) {
            conv.block(c, ce, &mut body);
        }
    }
    let title = if runs_text(&title).trim().is_empty() { callout_title(kind) } else { title };
    out.push(Block::Callout { kind: kind.to_string(), title, body: clean_blocks(body), collapsed: false });
}

/// The classes on mdBook's code that aren't the language
fn language(code: &Element) -> Option<String> {
    code.classes().filter_map(|c| c.strip_prefix("language-")).find(|l| !l.is_empty()).map(String::from)
}

/// The lines of the code, which are hidden (`span.boring`), and colors
fn code_block(code: NodeRef<Node>) -> Block {
    let lang = code.value().as_element().and_then(language);
    // Text, and whether it's in `span.boring`
    let mut lines: Vec<(String, bool, bool)> = vec![(String::new(), false, false)];
    for d in code.descendants() {
        let Node::Text(t) = d.value() else { continue };
        let boring = d.ancestors().any(|a| a.value().as_element().is_some_and(|e| has_class(e, "boring")));
        let parts: Vec<&str> = t.split('\n').collect();
        for (i, part) in parts.iter().enumerate() {
            let last = lines.last_mut().unwrap();
            if !part.is_empty() {
                last.0.push_str(part);
            }
            // A newline belongs to the line it ends
            let newline = i + 1 < parts.len();
            if !part.is_empty() || newline {
                if boring {
                    last.1 = true;
                } else if !part.trim().is_empty() {
                    last.2 = true;
                }
            }
            if newline {
                lines.push((String::new(), false, false));
            }
        }
    }
    if lines.last().is_some_and(|l| l.0.is_empty()) {
        lines.pop();
    }
    let texts: Vec<String> = lines.iter().map(|l| l.0.clone()).collect();
    // Hidden: only boring text on the line
    let hidden: Vec<bool> = lines.iter().map(|l| l.1 && !l.2).collect();
    let runs = lang
        .as_deref()
        .and_then(|l| highlight::syntect(l, &texts))
        .unwrap_or_else(|| texts.iter().map(|t| vec![Run::plain(t.clone())]).collect());
    let hidden = if hidden.iter().any(|h| *h) { hidden } else { Vec::new() };
    Block::Code { lang, lines: runs, hidden }
}
