//! Jupyter Book 1: Sphinx with the PyData and Sphinx Book themes. Code has
//! Pygments' classes, notebook cells have their outputs right after them
//! (text, HTML, images, ANSI colors), callouts are admonitions, and
//! footnotes are docutils' asides.

use ego_tree::NodeRef;
use scraper::{node::Element, Html, Node};

use super::highlight::Highlighting;
use super::html::*;
use super::{BookInfo, Format};
use crate::model::*;
use crate::source::Source;

pub struct JupyterBook;

impl Format for JupyterBook {
    fn name(&self) -> &'static str {
        "Jupyter Book"
    }

    fn detect(&self, doc: &Html) -> u8 {
        // Jupyter Book's theme (sphinx-book-theme) is made on
        // pydata-sphinx-theme; pandas' and NumPy's docs have the same
        // article and nav, but not the book theme's files: those are Sphinx
        let book_theme =
            doc.select(&sel("link[href*=\"sphinx-book-theme\"], script[src*=\"sphinx-book-theme\"]")).next().is_some();
        if book_theme && doc.select(&sel("article.bd-article, nav.bd-docs-nav")).next().is_some() {
            return 90;
        }
        0
    }

    fn book_info(&self, doc: &Html, href: &str, _source: &dyn Source) -> BookInfo {
        let mut info = BookInfo { title: book_title(doc), ..Default::default() };
        let mut seen = std::collections::HashSet::new();
        let Some(nav) = doc.select(&sel("nav.bd-docs-nav")).next() else { return info };
        for d in nav.descendants() {
            let Node::Element(el) = d.value() else { continue };
            if el.name() == "p" && has_class(el, "caption") {
                let title = squash(&text_of(d));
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
            // Chapters are `toctree-l1`; their sections are on their pages
            let in_l1 = d
                .parent()
                .and_then(|p| p.value().as_element().map(|p| p.name() == "li" && has_class(p, "toctree-l1")))
                .unwrap_or(false);
            if el.name() != "a" || !in_l1 {
                continue;
            }
            let link = el.attr("href").unwrap_or("");
            if link.contains("://") {
                continue;
            }
            let page = resolve_path(href, link).split('#').next().unwrap_or("").to_string();
            if page.is_empty() || !seen.insert(page.clone()) {
                continue;
            }
            // "1. Code": numbered parts put the number in the text
            let text = squash(&text_of(d));
            let (number, title) = match text.split_once(". ") {
                Some((n, t)) if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit() || c == '.') => {
                    (Some(n.to_string()), t.to_string())
                }
                _ => (None, text),
            };
            info.chapters.push(Chapter { href: page, number, title, is_part: false, depth: 0, anchor: None });
        }
        info.site_url = og_site_url(doc);
        info
    }

    fn content<'a>(&self, doc: &'a Html) -> Option<NodeRef<'a, Node>> {
        ["article.bd-article", "div[role=main]", "main", "body"]
            .iter()
            .find_map(|s| doc.select(&sel(s)).next())
            .map(|m| *m)
    }

    /// `<title>` is "1. Code — The Book"
    fn title(&self, doc: &Html) -> String {
        let t = doc.select(&sel("title")).next().map(|t| squash(&text_of(*t))).unwrap_or_default();
        t.rsplit_once(" — ").map(|(a, _)| a.to_string()).unwrap_or(t)
    }

    fn skip(&self, el: &Element) -> bool {
        match el.name() {
            "a" => has_class(el, "headerlink"),
            // The line above the footnotes
            "hr" => has_class(el, "footnotes"),
            "span" => has_class(el, "fn-bracket"),
            // A hidden cell's toggle says "Show code cell content" and
            // "Hide code cell content": keep the first
            "p" => has_class(el, "expanded") && has_class(el, "admonition-title"),
            "div" => has_class(el, "toctree-wrapper") && el.attr("id").is_none(),
            _ => false,
        }
    }

    fn highlighting(&self) -> Highlighting {
        Highlighting::Pygments
    }

    fn block(&self, conv: &mut Conv, node: NodeRef<Node>, el: &Element, out: &mut Vec<Block>) -> bool {
        match el.name() {
            // `div.highlight-python > div.highlight > pre`: the language is
            // on the outer div
            "div" if el.classes().any(|c| c.starts_with("highlight-")) => {
                let Some(pre) = node.descendants().find(|d| d.value().as_element().is_some_and(|e| e.name() == "pre"))
                else {
                    return false;
                };
                let Block::Code { lines, .. } = conv.pre(pre, pre.value().as_element().unwrap()) else {
                    return false;
                };
                let lang = el.classes().find_map(|c| c.strip_prefix("highlight-")).and_then(language);
                out.push(Block::Code { lang, lines: trim_lines(lines), hidden: Vec::new() });
                true
            }
            "div" if has_class(el, "math") => {
                out.push(Block::Math(strip_math(&text_of(node))));
                true
            }
            "div" if has_class(el, "admonition") => {
                out.push(admonition(conv, node, el));
                true
            }
            // docutils 0.18+: `aside.footnote-list > aside.footnote`
            "aside" if has_class(el, "footnote-list") => {
                for c in node.children() {
                    if let Some(ce) = c.value().as_element() {
                        if ce.name() == "aside" && has_class(ce, "footnote") {
                            footnote(conv, c, ce);
                        }
                    }
                }
                true
            }
            "aside" if has_class(el, "footnote") => {
                footnote(conv, node, el);
                true
            }
            // Older docutils: `dl.footnote` with `dt.label` and `dd`
            "dl" if has_class(el, "footnote") => {
                let mut id = None;
                let mut label = String::new();
                for c in node.children() {
                    let Some(ce) = c.value().as_element() else { continue };
                    match ce.name() {
                        "dt" => {
                            id = ce.id().map(String::from);
                            label = squash(&text_of(c)).trim_matches(['[', ']']).to_string();
                        }
                        "dd" => {
                            if let Some(id) = id.take() {
                                let blocks = clean_blocks(conv.blocks(c));
                                conv.footnotes.push(Footnote { id, label: label.clone(), blocks });
                            }
                        }
                        _ => {}
                    }
                }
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
            // Footnote references: `<a class="footnote-reference" href="#x">[1]</a>`
            "a" if has_class(el, "footnote-reference") => {
                let Some(id) = el.attr("href").and_then(|h| h.strip_prefix('#')) else { return false };
                let label = squash(&text_of(node)).trim_matches(['[', ']']).to_string();
                conv.links.push(Link { href: format!("#{id}"), target: Target::Footnote(id.to_string()) });
                let s = Style { note: true, ..style };
                out.push(Run { text: superscript(&label), style: s, link: Some(conv.links.len() - 1) });
                true
            }
            // Terminal colors in output: `-Color -Color-Bold -Color-Bold-Red`
            "span" if pre && el.classes().any(|c| c == "-Color") => {
                let mut style = style;
                if let Some(c) = el.classes().filter(|c| c.starts_with("-Color-")).max_by_key(|c| c.len()) {
                    ansi(&mut style, &c["-Color-".len()..]);
                }
                for c in node.children() {
                    conv.inline(c, style, link, pre, out);
                }
                true
            }
            _ => false,
        }
    }
}

/// The book's title from the logo, or from `<title>`
fn book_title(doc: &Html) -> String {
    if let Some(t) = doc.select(&sel(".navbar-brand .title, .navbar-brand")).next() {
        let t = squash(&text_of(*t));
        if !t.is_empty() {
            return t;
        }
    }
    let t = doc.select(&sel("title")).next().map(|t| squash(&text_of(*t))).unwrap_or_default();
    t.rsplit_once(" — ").map(|(_, b)| b.to_string()).unwrap_or(t)
}

/// The language from `highlight-<lexer>`; output (`myst-ansi`, `none`) has none
fn language(lexer: &str) -> Option<String> {
    match lexer {
        "ipython3" | "ipython" | "python3" | "py" => Some("python".into()),
        "myst-ansi" | "none" | "default" | "text" | "output" => None,
        l => Some(l.to_string()),
    }
}

/// Pygments leaves a newline at the end of the block
fn trim_lines(mut lines: Vec<Vec<Run>>) -> Vec<Vec<Run>> {
    while lines.last().is_some_and(|l| runs_text(l).trim().is_empty()) {
        lines.pop();
    }
    lines
}

/// myst-nb's ANSI classes after `-Color-`: `Bold-Faint-Red-BGC208`
fn ansi(style: &mut Style, parts: &str) {
    const NAMES: [&str; 8] = ["Black", "Red", "Green", "Yellow", "Blue", "Magenta", "Cyan", "White"];
    let color = |p: &str| -> Option<Color> {
        if let Some(i) = NAMES.iter().position(|n| *n == p) {
            return Some(Color::Ansi(i as u8));
        }
        let n: u8 = p.strip_prefix('C')?.parse().ok()?;
        Some(if n < 16 { Color::Ansi(n) } else { Color::Indexed(n) })
    };
    for p in parts.split('-') {
        match p {
            "Bold" => style.bold = true,
            "Faint" => style.dim = true,
            p => {
                if let Some(bg) = p.strip_prefix("BG") {
                    style.bg = color(bg).or(style.bg);
                } else if let Some(c) = color(p) {
                    style.fg = Some(c);
                }
            }
        }
    }
}

/// `div.admonition.note` with `p.admonition-title`
fn admonition(conv: &mut Conv, node: NodeRef<Node>, el: &Element) -> Block {
    let kind = el
        .classes()
        .find_map(|c| match c {
            "note" | "seealso" => Some("note"),
            "tip" | "hint" => Some("tip"),
            "warning" | "attention" => Some("warning"),
            "important" => Some("important"),
            "caution" | "danger" | "error" => Some("caution"),
            _ => None,
        })
        .unwrap_or("note");
    let mut title = Vec::new();
    let mut body = Vec::new();
    for c in node.children() {
        match c.value() {
            Node::Element(ce) if ce.name() == "p" && has_class(ce, "admonition-title") => {
                title = conv.inline_runs(c);
            }
            Node::Element(ce) if is_block(ce) => conv.block(c, ce, &mut body),
            Node::Element(_) => {
                let mut runs = Vec::new();
                conv.inline(c, Style::default(), None, false, &mut runs);
                body.push(Block::Para(normalize(runs)));
            }
            _ => {}
        }
    }
    if title.is_empty() {
        title = callout_title(kind);
    }
    Block::Callout { kind: kind.to_string(), title, body: clean_blocks(body), collapsed: has_class(el, "dropdown") }
}

/// `aside.footnote#id` with `span.label` and the text
fn footnote(conv: &mut Conv, node: NodeRef<Node>, el: &Element) {
    let Some(id) = el.id() else { return };
    let mut label = String::new();
    let mut blocks = Vec::new();
    for c in node.children() {
        match c.value() {
            Node::Element(ce) if ce.name() == "span" && has_class(ce, "label") => {
                label = squash(&text_of(c)).trim_matches(['[', ']']).to_string();
            }
            Node::Element(ce) if is_block(ce) => conv.block(c, ce, &mut blocks),
            _ => {}
        }
    }
    conv.footnotes.push(Footnote { id: id.to_string(), label, blocks: clean_blocks(blocks) });
}

#[cfg(test)]
mod detect_tests {
    use super::*;

    /// pandas' and NumPy's docs use pydata-sphinx-theme, as Jupyter Book's
    /// theme does, but they're Sphinx sites, not Jupyter Books
    #[test]
    fn pydata_without_the_book_theme_is_not_a_jupyter_book() {
        let pydata = Html::parse_document(
            r#"<html><head><script src="_static/documentation_options.js"></script></head>
            <body><nav class="bd-docs-nav"></nav><article class="bd-article"><h1>pandas</h1></article></body></html>"#,
        );
        assert_eq!(JupyterBook.detect(&pydata), 0);
        let book = Html::parse_document(
            r#"<html><head><link rel="stylesheet" href="_static/styles/sphinx-book-theme.css"></head>
            <body><nav class="bd-docs-nav"></nav><article class="bd-article"><h1>A book</h1></article></body></html>"#,
        );
        assert_eq!(JupyterBook.detect(&book), 90);
    }
}
