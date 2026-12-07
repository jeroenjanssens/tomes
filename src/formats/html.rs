//! HTML to the document model: what every format shares. Most book tools use
//! Pandoc's HTML for the text (paragraphs, lists, tables, figures, footnotes,
//! math); what differs is in the formats' hooks.

use std::collections::HashMap;

use ego_tree::NodeRef;
use regex::Regex;
use scraper::{node::Element, CaseSensitivity, Html, Node, Selector};

use super::css::{align_of, apply_css};
use super::highlight;
use super::Format;
use crate::model::*;

pub fn sel(s: &str) -> Selector {
    Selector::parse(s).expect("valid selector")
}

pub fn has_class(el: &Element, c: &str) -> bool {
    el.has_class(c, CaseSensitivity::CaseSensitive)
}

/// Return the explicit text direction from a `dir` attribute, if present.
/// Only `"ltr"` and `"rtl"` (case-insensitive) are recognised.
pub fn element_dir(el: &Element) -> Option<Direction> {
    match el.attr("dir") {
        Some(d) if d.eq_ignore_ascii_case("ltr") => Some(Direction::Ltr),
        Some(d) if d.eq_ignore_ascii_case("rtl") => Some(Direction::Rtl),
        _ => None,
    }
}

pub fn text_of(node: NodeRef<Node>) -> String {
    let mut s = String::new();
    for d in node.descendants() {
        if let Node::Text(t) = d.value() {
            s.push_str(t);
        }
    }
    s
}

pub fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Resolve `href` against the directory of `page` (both relative to the book
/// root). Keeps the `#anchor`.
pub fn resolve_path(page: &str, href: &str) -> String {
    let (path, anchor) = match href.split_once('#') {
        Some((p, a)) => (p, Some(a)),
        None => (href, None),
    };
    let mut parts: Vec<&str> = if path.starts_with('/') {
        Vec::new()
    } else {
        let mut v: Vec<&str> = page.split('/').collect();
        v.pop();
        v
    };
    let trailing_slash = path.ends_with('/') || path == "." || path == "./";
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    let mut out = parts.join("/");
    if trailing_slash && !path.is_empty() {
        if !out.is_empty() {
            out.push('/');
        }
        out.push_str("index.html");
    }
    if path.is_empty() {
        out = page.to_string();
    }
    match anchor {
        Some(a) => format!("{out}#{a}"),
        None => out,
    }
}

/// A callout's title when the book doesn't give one: "Note" for `note`
pub fn callout_title(kind: &str) -> Vec<Run> {
    let mut k = kind.to_string();
    if let Some(f) = k.get_mut(0..1) {
        f.make_ascii_uppercase();
    }
    vec![Run::plain(k)]
}

/// The site's address from `<meta property="og:url">` (the directory of the
/// page it names)
pub fn og_site_url(doc: &Html) -> Option<String> {
    let m = doc.select(&sel("meta[property=\"og:url\"]")).next()?;
    m.value().attr("content").map(|u| {
        let u = u.rsplit_once('/').map(|(a, _)| a).unwrap_or(u);
        format!("{u}/")
    })
}

/// The URL of an RSS, Atom, or JSON Feed linked from a page's `<head>`.
/// Returns the absolute URL when `base_url` is given, or the raw href.
pub fn site_feed_url(doc: &Html, base_url: Option<&str>) -> Option<String> {
    // `<link rel="alternate" type="application/rss+xml" href="…">`
    // `<link rel="alternate" type="application/atom+xml" href="…">`
    // `<link rel="alternate" type="application/feed+json" href="…">`
    // `<link rel="alternate" type="application/json" href="…">` (JSON Feed variant)
    for link in doc.select(&sel("link[rel=\"alternate\"]")) {
        let t = link.value().attr("type").unwrap_or("").to_lowercase();
        if t.contains("rss") || t.contains("atom") || t.contains("feed+json") || t.contains("application/json") {
            if let Some(href) = link.value().attr("href").filter(|h| !h.is_empty()) {
                let url = if let Some(base) = base_url { crate::book::url_join(base, href) } else { href.to_string() };
                return Some(url);
            }
        }
    }
    None
}

/// Where a page sends you with `<meta http-equiv="refresh" content="0; url=…">`
pub fn redirect(doc: &Html) -> Option<String> {
    let m = doc
        .select(&sel("meta[http-equiv]"))
        .find(|m| m.value().attr("http-equiv").is_some_and(|h| h.eq_ignore_ascii_case("refresh")))?;
    let content = m.value().attr("content")?;
    let (_, url) = content.split_once(';')?;
    let url = url.trim();
    let url = url.strip_prefix("url=").or_else(|| url.strip_prefix("URL=")).unwrap_or(url);
    let url = url.trim_matches(|c| c == '\'' || c == '"');
    (!url.is_empty() && !url.contains("://")).then(|| url.to_string())
}

/// Where a page that only redirects sends you, also to another site: a
/// `<meta http-equiv="refresh">`, also one in `<noscript>` (which the
/// parser reads as text); only for a page with next to no text
pub fn redirect_anywhere(doc: &Html, html: &str) -> Option<String> {
    let text = doc.select(&sel("body")).next().map(|b| squash(&text_of(*b))).unwrap_or_default();
    if text.chars().count() > 200 {
        return None;
    }
    let re = regex::Regex::new(r#"(?i)http-equiv=["']?refresh["']?\s+content=["']?\d+\s*;\s*url=([^"'>\s]+)"#)
        .expect("a regex");
    re.captures(html).map(|c| c[1].to_string())
}

/// The `<meta name="generator">` of a page, in lower case
pub fn generator(doc: &Html) -> String {
    doc.select(&sel("meta[name=\"generator\"]"))
        .next()
        .and_then(|m| m.value().attr("content"))
        .unwrap_or("")
        .to_lowercase()
}

/// Drop empty paragraphs, merge nothing else
pub fn clean_blocks(blocks: Vec<Block>) -> Vec<Block> {
    blocks
        .into_iter()
        .filter(|b| match b {
            Block::Para(runs) => runs.iter().any(|r| !r.text.trim().is_empty()),
            _ => true,
        })
        .collect()
}

/// Converts the HTML of a page to the document model. Formats change what it
/// does through their hooks (`Format::block`, `Format::inline`, `Format::skip`).
pub struct Conv<'f> {
    /// The page, relative to the book root
    pub page: String,
    pub links: Vec<Link>,
    pub footnotes: Vec<Footnote>,
    pub fmt: &'f dyn Format,
    /// Things a format found on the page before converting it (e.g. the
    /// callout markers in quarto-term's CSS)
    pub notes: HashMap<String, Vec<String>>,
    /// TeX macros the page defines (`\newcommand`s), for its math
    pub macros: String,
}

const BLOCK_TAGS: &[&str] = &[
    "address",
    "article",
    "aside",
    "blockquote",
    "details",
    "dialog",
    "dd",
    "div",
    "dl",
    "dt",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hgroup",
    "hr",
    "li",
    "main",
    "nav",
    "ol",
    "p",
    "pre",
    "section",
    "table",
    "ul",
    "iframe",
    "video",
    "audio",
    "script",
    "style",
    "noscript",
    "template",
    "button",
    "canvas",
    "svg",
    "object",
    "embed",
    "summary",
    "center",
];

pub fn is_block(el: &Element) -> bool {
    BLOCK_TAGS.contains(&el.name())
        || (el.name() == "span" && has_class(el, "math") && has_class(el, "display"))
        || (el.name() == "math" && el.attr("display") == Some("block"))
}

pub fn is_blank(node: NodeRef<Node>) -> bool {
    match node.value() {
        Node::Text(t) => t.trim().is_empty(),
        Node::Comment(_) => true,
        _ => false,
    }
}

impl<'f> Conv<'f> {
    pub fn new(page: &str, fmt: &'f dyn Format) -> Self {
        Conv {
            page: page.to_string(),
            links: Vec::new(),
            footnotes: Vec::new(),
            fmt,
            notes: HashMap::new(),
            macros: String::new(),
        }
    }

    pub fn link(&mut self, href: &str) -> usize {
        let target = if href.contains("://") || href.starts_with("mailto:") || href.starts_with("tel:") {
            Target::External(href.to_string())
        } else if let Some(id) = href.strip_prefix('#') {
            if id.starts_with("fn") && self.is_footnote_id(id) {
                Target::Footnote(id.to_string())
            } else {
                Target::Internal { page: self.page.clone(), anchor: Some(id.to_string()) }
            }
        } else {
            let resolved = resolve_path(&self.page, href);
            let (path, anchor) = match resolved.split_once('#') {
                Some((p, a)) => (p.to_string(), Some(a.to_string())),
                None => (resolved.clone(), None),
            };
            let page =
                [".html", ".xhtml", ".htm", ".md", ".markdown"].iter().any(|e| path.to_ascii_lowercase().ends_with(e));
            if page || path.ends_with('/') || path.is_empty() {
                // `getting-started/` (MkDocs's addresses) is its index.html
                let path = if path.ends_with('/') { format!("{path}index.html") } else { path };
                Target::Internal { page: path, anchor }
            } else {
                Target::File(path)
            }
        };
        let href = match &target {
            Target::Internal { page, anchor } => match anchor {
                Some(a) => format!("{page}#{a}"),
                None => page.clone(),
            },
            Target::File(p) => p.clone(),
            _ => href.to_string(),
        };
        self.links.push(Link { href, target });
        self.links.len() - 1
    }

    fn is_footnote_id(&self, id: &str) -> bool {
        id[2..].chars().all(|c| c.is_ascii_digit()) && id.len() > 2
    }

    /// Convert the children of `node`, wrapping loose inline content in
    /// paragraphs
    pub fn blocks(&mut self, node: NodeRef<Node>) -> Vec<Block> {
        let mut out = Vec::new();
        let mut inl: Vec<Run> = Vec::new();
        let children: Vec<NodeRef<Node>> = node.children().collect();
        for (i, child) in children.iter().enumerate() {
            match child.value() {
                Node::Text(t) => push_text(&mut inl, t, Style::default(), None),
                Node::Element(el) => {
                    // An image on its own (nothing but space around it up to
                    // the next block, also inside a link or a `<picture>`,
                    // as READMEs have them): a figure, not its alt text
                    if let Some(img) = sole_image(*child).filter(|i| match i.value() {
                        Node::Element(ie) => !self.fmt.skip(ie) && !self.fmt.skip(el),
                        _ => false,
                    }) {
                        let before = inl.iter().all(|r| r.text.trim().is_empty());
                        let after = children[i + 1..]
                            .iter()
                            .take_while(|n| !matches!(n.value(), Node::Element(e) if is_block(e)))
                            .all(|n| is_blank(*n));
                        if before && after {
                            if let Node::Element(ie) = img.value() {
                                inl.clear();
                                out.push(self.image_figure(ie, Vec::new()));
                                continue;
                            }
                        }
                    }
                    if is_block(el) {
                        self.flush(&mut inl, &mut out);
                        self.block(*child, el, &mut out);
                    } else {
                        self.inline(*child, Style::default(), None, false, &mut inl);
                    }
                }
                _ => {}
            }
        }
        self.flush(&mut inl, &mut out);
        out
    }

    pub fn flush(&mut self, inl: &mut Vec<Run>, out: &mut Vec<Block>) {
        if inl.iter().any(|r| !r.text.trim().is_empty()) {
            out.push(Block::Para(normalize(std::mem::take(inl))));
        }
        inl.clear();
    }

    pub fn inline_runs(&mut self, node: NodeRef<Node>) -> Vec<Run> {
        let mut runs = Vec::new();
        for c in node.children() {
            self.inline(c, Style::default(), None, false, &mut runs);
        }
        normalize(runs)
    }

    pub fn image_figure(&mut self, el: &Element, caption: Vec<Run>) -> Block {
        let src = el.attr("src").unwrap_or("").to_string();
        let src = if src.contains("://") || src.starts_with("data:") { src } else { resolve_path(&self.page, &src) };
        let width = el
            .attr("style")
            .and_then(|s| {
                let re = Regex::new(r"width:\s*([0-9.]+)%").unwrap();
                re.captures(s).and_then(|c| c[1].parse::<f32>().ok())
            })
            .or_else(|| el.attr("width").and_then(|w| w.strip_suffix('%')).and_then(|w| w.trim().parse().ok()))
            .map(|w: f32| w / 100.0);
        // Sphinx makes the file name the alt text, which says nothing
        let alt = el.attr("alt").filter(|a| Some(*a) != el.attr("src")).unwrap_or("").to_string();
        Block::Figure { src, alt, caption, width }
    }

    pub fn block(&mut self, node: NodeRef<Node>, el: &Element, out: &mut Vec<Block>) {
        let name = el.name();
        let fmt = self.fmt;
        if fmt.skip(el) {
            return;
        }
        if let Some(id) = el.id() {
            if !matches!(name, "h1" | "h2" | "h3" | "h4" | "h5" | "h6") {
                out.push(Block::Anchor(id.to_string()));
            }
        }
        // Labels inside figures and tables (bookdown's `<span id="fig:x">`)
        if matches!(name, "figure" | "table") || (name == "div" && has_class(el, "figure")) {
            for d in node.descendants().skip(1) {
                if let Node::Element(de) = d.value() {
                    if let (Some(id), "span") = (de.id(), de.name()) {
                        out.push(Block::Anchor(id.to_string()));
                    }
                }
            }
        }
        if fmt.block(self, node, el, out) {
            return;
        }
        match name {
            "script" | "style" | "nav" | "button" | "noscript" | "template" | "form" | "canvas" => {}
            "section" | "aside" | "div" if has_class(el, "footnotes") || el.id() == Some("footnotes") => {
                self.footnote_section(node);
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                let level = name[1..].parse::<u8>().unwrap_or(2);
                out.push(self.heading(node, el, level));
            }
            "p" | "center" | "address" | "hgroup" | "main" | "article" | "section" | "aside" | "header" | "footer"
            | "fieldset" | "summary" | "figcaption" | "li" | "dt" | "dd" => {
                let inner = self.blocks(node);
                if let Some(dir) = element_dir(el) {
                    out.push(Block::Dir(dir, inner));
                } else {
                    out.extend(inner);
                }
            }
            // bookdown, Sphinx: `div.figure` with a `p.caption`
            "div" if has_class(el, "figure") => self.figure(node, out),
            "div" => {
                let inner_start = out.len();
                self.div(node, el, out);
                // Wrap `div` output in Block::Dir when the div has an explicit
                // `dir` attribute (e.g. `<div dir="ltr">`).
                if let Some(dir) = element_dir(el) {
                    let inner: Vec<Block> = out.drain(inner_start..).collect();
                    if !inner.is_empty() {
                        out.push(Block::Dir(dir, inner));
                    }
                }
            }
            "pre" => out.push(self.pre(node, el)),
            "ul" | "ol" => out.push(self.list(node, el, None)),
            "dl" => out.push(self.deflist(node)),
            "blockquote" => {
                let b = self.blocks(node);
                out.push(Block::Quote(clean_blocks(b)));
            }
            "table" => out.push(Block::Table(self.table(node, Vec::new()))),
            "figure" => self.figure(node, out),
            "hr" => out.push(Block::Rule),
            "details" => {
                let open = el.attr("open").is_some();
                let mut title = Vec::new();
                let mut body = Vec::new();
                for c in node.children() {
                    if let Node::Element(ce) = c.value() {
                        if ce.name() == "summary" {
                            title = self.inline_runs(c);
                            continue;
                        }
                    }
                    let mut tmp = Vec::new();
                    if let Node::Element(ce) = c.value() {
                        if is_block(ce) {
                            self.block(c, ce, &mut tmp);
                        } else {
                            let mut runs = Vec::new();
                            self.inline(c, Style::default(), None, false, &mut runs);
                            tmp.push(Block::Para(normalize(runs)));
                        }
                    }
                    body.extend(tmp);
                }
                out.push(Block::Callout { kind: "details".into(), title, body: clean_blocks(body), collapsed: !open });
            }
            "iframe" | "video" | "audio" | "object" | "embed" => {
                let src = el.attr("src").or_else(|| el.attr("data")).unwrap_or("");
                out.push(Block::Unsupported(format!("{name}: {src}")));
            }
            "svg" => out.push(Block::Unsupported("SVG graphic".into())),
            // MathML (arXiv's, Wikipedia's): its TeX
            "math" => match mathml_tex(node, el) {
                Some(tex) => out.push(Block::Math(tex)),
                None => out.push(Block::Para(vec![Run { text: text_of(node), style: Style::default(), link: None }])),
            },
            "span" => {
                // display math; one that only defines macros is kept for the
                // others, not shown
                let tex = strip_math(&text_of(node));
                if crate::unimath::only_definitions(&tex) {
                    self.macros.push_str(&tex);
                    self.macros.push('\n');
                } else {
                    out.push(Block::Math(tex));
                }
            }
            _ => out.extend(self.blocks(node)),
        }
    }

    pub fn heading(&mut self, node: NodeRef<Node>, el: &Element, level: u8) -> Block {
        let mut number = None;
        let mut runs = Vec::new();
        for c in node.children() {
            if let Node::Element(ce) = c.value() {
                if ce.name() == "span" && (has_class(ce, "header-section-number") || has_class(ce, "chapter-number")) {
                    number = Some(squash(&text_of(c)));
                    continue;
                }
                // Sphinx: "1.1. "
                if ce.name() == "span" && has_class(ce, "section-number") {
                    number = Some(squash(&text_of(c)).trim_end_matches('.').to_string());
                    continue;
                }
                if ce.name() == "span" && has_class(ce, "quarto-section-identifier") {
                    // The title block wraps the chapter number and title
                    for cc in c.children() {
                        if let Node::Element(cce) = cc.value() {
                            if has_class(cce, "chapter-number") {
                                number = Some(squash(&text_of(cc)));
                                continue;
                            }
                        }
                        self.inline(cc, Style::default(), None, false, &mut runs);
                    }
                    continue;
                }
                if self.fmt.skip(ce) {
                    continue;
                }
            }
            self.inline(c, Style::default(), None, false, &mut runs);
        }
        let id = el.id().map(String::from).or_else(|| el.attr("data-anchor-id").map(String::from));
        let mut runs = normalize(runs);
        // "5&nbsp; Scrubbing Data": the number is shown separately
        if let Some(first) = runs.first_mut() {
            first.text = first.text.trim_start_matches(|c: char| c.is_whitespace()).to_string();
        }
        runs.retain(|r| !r.text.is_empty());
        Block::Heading { level, number, runs, id }
    }

    fn div(&mut self, node: NodeRef<Node>, _el: &Element, out: &mut Vec<Block>) {
        let mut inner = self.blocks(node);
        out.append(&mut inner);
    }

    pub fn figure(&mut self, node: NodeRef<Node>, out: &mut Vec<Block>) {
        let mut caption = Vec::new();
        let mut imgs = Vec::new();
        let mut table = None;
        for d in node.descendants() {
            if let Node::Element(de) = d.value() {
                match de.name() {
                    "figcaption" if caption.is_empty() => caption = self.inline_runs(d),
                    "p" if caption.is_empty() && has_class(de, "caption") => caption = self.inline_runs(d),
                    "img" => imgs.push(d),
                    "table" if table.is_none() => table = Some(d),
                    _ => {}
                }
            }
        }
        if let Some(t) = table {
            out.push(Block::Table(self.table(t, caption)));
            return;
        }
        if imgs.len() == 1 {
            if let Node::Element(e) = imgs[0].value() {
                out.push(self.image_figure(e, caption));
                return;
            }
        }
        for c in node.children() {
            if let Node::Element(ce) = c.value() {
                if ce.name() == "figcaption" || (ce.name() == "p" && has_class(ce, "caption")) {
                    continue;
                }
                if is_block(ce) {
                    self.block(c, ce, out);
                } else {
                    let mut runs = Vec::new();
                    self.inline(c, Style::default(), None, false, &mut runs);
                    if !runs.is_empty() {
                        out.push(Block::Para(normalize(runs)));
                    }
                }
            }
        }
        if !caption.is_empty() {
            for r in &mut caption {
                r.style.italic = true;
            }
            out.push(Block::Para(caption));
        }
    }

    pub fn list(&mut self, node: NodeRef<Node>, el: &Element, markers: Option<Vec<String>>) -> Block {
        let ordered = el.name() == "ol";
        let start = el.attr("start").and_then(|s| s.parse().ok()).unwrap_or(1);
        let mut items = Vec::new();
        for c in node.children() {
            if let Node::Element(ce) = c.value() {
                if ce.name() == "li" {
                    let mut b = Vec::new();
                    if let Some(id) = ce.id() {
                        b.push(Block::Anchor(id.to_string()));
                    }
                    b.extend(self.blocks(c));
                    items.push(clean_blocks(b));
                }
            }
        }
        Block::List { ordered, start, markers, items }
    }

    pub fn deflist(&mut self, node: NodeRef<Node>) -> Block {
        let mut items: Vec<(Vec<Run>, Vec<Block>)> = Vec::new();
        for c in node.children() {
            if let Node::Element(ce) = c.value() {
                match ce.name() {
                    // A term's id (`<dt id="print">`, as Sphinx and DevDocs
                    // have them): an anchor where its definition starts
                    "dt" => items.push((
                        self.inline_runs(c),
                        ce.id().map(|id| vec![Block::Anchor(id.to_string())]).unwrap_or_default(),
                    )),
                    "dd" => {
                        let b = self.blocks(c);
                        match items.last_mut() {
                            Some(last) => last.1.extend(clean_blocks(b)),
                            None => items.push((Vec::new(), clean_blocks(b))),
                        }
                    }
                    _ => {}
                }
            }
        }
        Block::DefList(items)
    }

    pub fn footnote_section(&mut self, node: NodeRef<Node>) {
        for d in node.descendants() {
            if let Node::Element(de) = d.value() {
                // Pandoc's EPUBs: `aside`s instead of list items
                if de.name() == "li" || de.name() == "aside" {
                    if let Some(id) = de.id() {
                        let label = id.trim_start_matches("fn").to_string();
                        let blocks = clean_blocks(self.blocks(d));
                        self.footnotes.push(Footnote { id: id.to_string(), label, blocks });
                    }
                }
            }
        }
    }

    pub fn table(&mut self, node: NodeRef<Node>, mut caption: Vec<Run>) -> Table {
        let mut rows = Vec::new();
        let mut header_rows = 0;
        let mut in_body = false;
        let mut col_align: Vec<Align> = Vec::new();
        for d in node.descendants() {
            let Node::Element(de) = d.value() else { continue };
            // Skip nested tables
            if de.name() == "table" && d != node {
                continue;
            }
            match de.name() {
                "caption" if caption.is_empty() => caption = self.inline_runs(d),
                "col" => {
                    let a = de.attr("style").map(align_of).unwrap_or(Align::Left);
                    col_align.push(a);
                }
                "tbody" | "tfoot" => in_body = true,
                "tr" => {
                    if d.ancestors().find(|a| matches!(a.value(), Node::Element(e) if e.name() == "table"))
                        != Some(node)
                    {
                        continue;
                    }
                    let mut row = Vec::new();
                    for c in d.children() {
                        let Node::Element(ce) = c.value() else { continue };
                        if ce.name() != "td" && ce.name() != "th" {
                            continue;
                        }
                        let align = ce
                            .attr("style")
                            .map(align_of)
                            .or_else(|| ce.attr("align").map(|a| align_of(&format!("text-align:{a}"))))
                            .or_else(|| {
                                if has_class(ce, "text-right") || has_class(ce, "gt_right") {
                                    Some(Align::Right)
                                } else if has_class(ce, "text-center") || has_class(ce, "gt_center") {
                                    Some(Align::Center)
                                } else {
                                    None
                                }
                            })
                            .unwrap_or_else(|| col_align.get(row.len()).copied().unwrap_or(Align::Left));
                        let colspan = ce.attr("colspan").and_then(|s| s.parse().ok()).unwrap_or(1usize);
                        let blocks = self.blocks(c);
                        let mut runs = Vec::new();
                        for (i, b) in blocks.into_iter().enumerate() {
                            if i > 0 {
                                runs.push(Run::plain("\n"));
                            }
                            match b {
                                Block::Para(r) => runs.extend(r),
                                other => runs.push(Run::plain(crate::layout::plain_text(&[other]))),
                            }
                        }
                        row.push(Cell { runs, align, colspan, header: ce.name() == "th" });
                    }
                    if !in_body && (d.ancestors().any(|a| matches!(a.value(), Node::Element(e) if e.name() == "thead")))
                    {
                        header_rows += 1;
                    }
                    if !row.is_empty() {
                        rows.push(row);
                    }
                }
                _ => {}
            }
        }
        if header_rows == 0 && rows.first().is_some_and(|r| r.iter().all(|c| c.header)) {
            header_rows = 1;
        }
        let body_rows = rows.len().saturating_sub(header_rows);
        let collapsed = match node.value() {
            Node::Element(el) => self.fmt.table_collapsed(el, body_rows),
            _ => false,
        };
        Table { caption, header_rows, rows, collapsed }
    }

    pub fn pre(&mut self, node: NodeRef<Node>, el: &Element) -> Block {
        let mut lang = code_language(el.classes());
        let mut runs = Vec::new();
        for c in node.children() {
            if let Node::Element(ce) = c.value() {
                if ce.name() == "code" && lang.is_none() {
                    lang = code_language(ce.classes());
                }
            }
            self.inline(c, Style::default(), None, true, &mut runs);
        }
        Block::Code { lang, lines: split_lines(runs), hidden: Vec::new() }
    }

    pub fn inline(&mut self, node: NodeRef<Node>, style: Style, link: Option<usize>, pre: bool, out: &mut Vec<Run>) {
        match node.value() {
            Node::Text(t) => push_text(out, t, style, link),
            Node::Element(el) => {
                let fmt = self.fmt;
                if fmt.skip(el) {
                    return;
                }
                if fmt.inline(self, node, el, style, link, pre, out) {
                    return;
                }
                let mut style = style;
                let mut link = link;
                match el.name() {
                    "script" | "style" | "button" | "noscript" | "template" | "svg" => return,
                    "br" => {
                        push_text(out, "\u{2028}", style, link);
                        return;
                    }
                    "wbr" => return,
                    "a" => {
                        if has_class(el, "footnote-back") {
                            return;
                        }
                        // Line anchors in code (Quarto hides them, Pandoc's are empty)
                        if pre && (el.attr("aria-hidden") == Some("true") || text_of(node).is_empty()) {
                            return;
                        }
                        if let Some(href) = el.attr("href") {
                            let idx = self.link(href);
                            if has_class(el, "footnote-ref") || el.attr("role") == Some("doc-noteref") {
                                let label = squash(&text_of(node));
                                if let Target::Internal { anchor: Some(a), .. } = &self.links[idx].target {
                                    self.links[idx].target = Target::Footnote(a.clone());
                                }
                                let s = Style { note: true, ..style };
                                out.push(Run { text: superscript(&label), style: s, link: Some(idx) });
                                return;
                            }
                            link = Some(idx);
                        }
                    }
                    "em" | "i" | "cite" | "var" | "dfn" => {
                        if el.classes().any(|c| c.starts_with("bi") || c.starts_with("callout-icon")) {
                            return;
                        }
                        style.italic = true;
                    }
                    "strong" | "b" => style.bold = true,
                    "code" | "kbd" | "samp" | "tt" => {
                        if !pre {
                            style.code = true;
                        }
                    }
                    "del" | "s" | "strike" => style.strike = true,
                    "u" | "ins" => style.underline = true,
                    "mark" => style.bold = true,
                    "sup" | "sub" => {
                        let t = text_of(node);
                        let conv = if el.name() == "sup" { superscript(&t) } else { subscript(&t) };
                        if conv != t {
                            out.push(Run { text: conv, style, link });
                        } else {
                            let prefix = if el.name() == "sup" { "^" } else { "_" };
                            out.push(Run { text: format!("{prefix}{t}"), style, link });
                        }
                        return;
                    }
                    "img" => {
                        // `alt=""` marks a decorative image; skip it silently.
                        // A meaningful alt text is shown as `[text]`.
                        let alt = el.attr("alt").unwrap_or("image");
                        if !alt.is_empty() {
                            out.push(Run { text: format!("[{alt}]"), style: Style { dim: true, ..style }, link });
                        }
                        return;
                    }
                    "q" => {
                        out.push(Run { text: "“".into(), style, link });
                        for c in node.children() {
                            self.inline(c, style, link, pre, out);
                        }
                        out.push(Run { text: "”".into(), style, link });
                        return;
                    }
                    "input" => {
                        if el.attr("type") == Some("checkbox") {
                            let t = if el.attr("checked").is_some() { "☑ " } else { "☐ " };
                            out.push(Run { text: t.into(), style, link });
                        }
                        return;
                    }
                    "math" => {
                        let tex = mathml_tex(node, el).unwrap_or_else(|| squash(&text_of(node)));
                        out.push(Run { text: tex, style: Style { math: true, ..style }, link });
                        return;
                    }
                    "span" => {
                        if has_class(el, "math") {
                            let tex = strip_math(&text_of(node));
                            if crate::unimath::only_definitions(&tex) {
                                self.macros.push_str(&tex);
                                self.macros.push('\n');
                                return;
                            }
                            out.push(Run { text: tex, style: Style { math: true, ..style }, link });
                            return;
                        }
                        if has_class(el, "screen-reader-only")
                            || has_class(el, "visually-hidden")
                            || has_class(el, "sr-only")
                        {
                            return;
                        }
                        if pre {
                            if let Some(tok) = el.classes().next() {
                                highlight::apply(self.fmt.highlighting(), &mut style, tok);
                            }
                        }
                    }
                    _ => {}
                }
                if let Some(css) = el.attr("style") {
                    apply_css(&mut style, css);
                }
                for c in node.children() {
                    self.inline(c, style, link, pre, out);
                }
            }
            _ => {}
        }
    }
}

/// The language of a code block from its classes.
///
/// Priority order (returns the first match found left-to-right):
/// 1. `language-X` or `lang-X` prefix — Prism, Rouge/Jekyll, Pandoc, most tools
/// 2. `highlight-source-X` prefix — GitHub's rendered code
/// 3. `brush:X` — SyntaxHighlighter (also handles `brush: X` with a space)
/// 4. A bare class that syntect recognises as a language, or is on a
///    known-extra list (`r`, `julia`, `shell-session`, …)
///
/// `text`, `plain`, `plaintext`, `none`, `nohighlight` → no label (returns
/// `None`), even when prefixed (`language-text`, `lang-plain`, …).
pub fn code_language<'a>(classes: impl Iterator<Item = &'a str>) -> Option<String> {
    // Classes that mark the tool or presentation, never the language
    const NOT_A_LANGUAGE: &[&str] = &[
        // Bookdown / Quarto / RMarkdown
        "sourceCode",
        "code-with-copy",
        "downlit",
        "cell-code",
        "code-annotation-code",
        "numberSource",
        "numberLines",
        "number-lines",
        "code-overflow-wrap",
        "code-overflow-scroll",
        // highlight.js wrapper
        "hljs",
        // Generic wrapper class
        "highlight",
        // Jekyll / Rouge wrapper
        "highlighter-rouge",
        // Google Prettify
        "prettyprint",
        "linenums",
        // Python-Markdown CodeHilite and MkDocs
        "codehilite",
        // Hugo's built-in highlighter
        "chroma",
        // Shiki (Vitepress, Nuxt, etc.)
        "shiki",
        // Google Translate hint
        "notranslate",
        // WordPress Gutenberg code block
        "wp-block-code",
        // Generic class used by many CMS and static-site generators
        "code-block",
    ];
    // These class names (or their `language-X` / `lang-X` equivalents) mean
    // "no syntax highlighting" — show the block but don't label it
    const NO_LABEL: &[&str] = &["text", "plain", "plaintext", "none", "nohighlight"];

    let classes: Vec<&str> = classes.collect();

    // Handle `brush: python` (SyntaxHighlighter with a space: two tokens)
    if let Some(pos) = classes.iter().position(|&c| c == "brush:") {
        if let Some(&lang) = classes.get(pos + 1) {
            if !lang.is_empty() {
                return if NO_LABEL.contains(&lang) { None } else { Some(lang.to_string()) };
            }
        }
    }

    // First pass: a prefix that says it's the language wins over bare names
    // (Prism, Rouge, Pandoc: `language-X`; some tools: `lang-X`; GitHub:
    // `highlight-source-X`; SyntaxHighlighter: `brush:X`)
    const PREFIXES: &[&str] = &["language-", "lang-", "highlight-source-", "brush:"];
    for &c in &classes {
        if let Some(lang) = PREFIXES.iter().find_map(|p| c.strip_prefix(p)).map(str::trim) {
            if !lang.is_empty() {
                return (!NO_LABEL.contains(&lang)).then(|| lang.to_string());
            }
        }
    }

    // Second pass: bare class names — accept only if it looks like a language
    for &c in &classes {
        if NOT_A_LANGUAGE.contains(&c) || c.starts_with("number") || c.starts_with("code-") || c.starts_with("rouge-") {
            continue;
        }
        if NO_LABEL.contains(&c) {
            return None;
        }
        if highlight::is_known_language(c) {
            return Some(c.to_string());
        }
    }

    None
}

pub fn strip_math(s: &str) -> String {
    let s = s.trim();
    for (a, b) in [("\\(", "\\)"), ("\\[", "\\]"), ("$$", "$$"), ("$", "$")] {
        if let Some(inner) = s.strip_prefix(a).and_then(|x| x.strip_suffix(b)) {
            return inner.trim().to_string();
        }
    }
    s.to_string()
}

pub fn superscript(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '0' => '⁰',
            '1' => '¹',
            '2' => '²',
            '3' => '³',
            '4' => '⁴',
            '5' => '⁵',
            '6' => '⁶',
            '7' => '⁷',
            '8' => '⁸',
            '9' => '⁹',
            '+' => '⁺',
            '-' => '⁻',
            '(' => '⁽',
            ')' => '⁾',
            'n' => 'ⁿ',
            'i' => 'ⁱ',
            c => c,
        })
        .collect()
}

pub fn subscript(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '0'..='9' => char::from_u32('₀' as u32 + (c as u32 - '0' as u32)).unwrap_or(c),
            '+' => '₊',
            '-' => '₋',
            '(' => '₍',
            ')' => '₎',
            c => c,
        })
        .collect()
}

pub fn push_text(out: &mut Vec<Run>, t: &str, style: Style, link: Option<usize>) {
    if t.is_empty() {
        return;
    }
    if let Some(last) = out.last_mut() {
        if last.style == style && last.link == link {
            last.text.push_str(t);
            return;
        }
    }
    out.push(Run { text: t.to_string(), style, link });
}

/// Split runs on newlines (for preformatted text)
pub fn split_lines(runs: Vec<Run>) -> Vec<Vec<Run>> {
    let mut lines = vec![Vec::new()];
    for r in runs {
        let mut parts = r.text.split('\n');
        if let Some(first) = parts.next() {
            if !first.is_empty() {
                lines.last_mut().unwrap().push(Run { text: first.to_string(), ..r.clone() });
            }
        }
        for p in parts {
            lines.push(Vec::new());
            if !p.is_empty() {
                lines.last_mut().unwrap().push(Run { text: p.to_string(), ..r.clone() });
            }
        }
    }
    if lines.len() > 1 && lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    lines
}

/// HTML whitespace rules for flowing text: runs of whitespace become one
/// space, no space at the start or end. `<br>` (U+2028) becomes `\n`.
/// A space that would immediately follow `(`, `[`, or `{`, or precede `)`,
/// `]`, or `}`, is dropped: HTML source lines often break after `(`, which
/// would otherwise produce `(for` → `( for`.
pub fn normalize(runs: Vec<Run>) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    let mut prev_space = true;
    // The last non-space character seen across all runs (for the bracket rule)
    let mut prev_char: char = ' ';
    for r in runs {
        let mut text = String::with_capacity(r.text.len());
        for ch in r.text.chars() {
            if ch == '\u{2028}' {
                // Drop a space before the break
                if text.ends_with(' ') {
                    text.pop();
                } else if text.is_empty() {
                    if let Some(last) = out.last_mut() {
                        if last.text.ends_with(' ') {
                            last.text.pop();
                        }
                    }
                }
                text.push('\n');
                prev_space = true;
            } else if ch.is_whitespace() && ch != '\u{a0}' {
                // Don't add a space right after an opening bracket — HTML
                // source lines break there, producing `( word` from `(\nword`.
                if !prev_space && !matches!(prev_char, '(' | '[' | '{') {
                    text.push(' ');
                    prev_space = true;
                }
            } else {
                // Drop a pending space right before a closing bracket.
                if matches!(ch, ')' | ']' | '}') {
                    if text.ends_with(' ') {
                        text.pop();
                    } else if text.is_empty() {
                        if let Some(last) = out.last_mut() {
                            if last.text.ends_with(' ') {
                                last.text.pop();
                            }
                        }
                    }
                }
                text.push(ch);
                prev_char = ch;
                prev_space = false;
            }
        }
        if !text.is_empty() {
            match out.last_mut() {
                Some(last) if last.style == r.style && last.link == r.link => last.text.push_str(&text),
                _ => out.push(Run { text, ..r }),
            }
        }
    }
    if let Some(last) = out.last_mut() {
        let t = last.text.trim_end_matches(' ').to_string();
        last.text = t;
    }
    out.retain(|r| !r.text.is_empty());
    out
}

/// The TeX of a MathML `<math>`: its `alttext`, or its TeX annotation;
/// without Wikipedia's `{\displaystyle …}` around it
pub fn mathml_tex(node: NodeRef<Node>, el: &Element) -> Option<String> {
    // Wikipedia's (Parsoid's): in `data-mw`, `{"body":{"extsrc":"e^{i\\pi}"}}`
    let parsoid = || {
        let v: serde_json::Value = serde_json::from_str(el.attr("data-mw")?).ok()?;
        v.pointer("/body/extsrc").and_then(|t| t.as_str()).map(String::from)
    };
    let tex = el.attr("alttext").map(String::from).or_else(parsoid).or_else(|| {
        node.descendants()
            .filter_map(|n| n.value().as_element().map(|e| (n, e)))
            .find(|(_, e)| e.name() == "annotation" && e.attr("encoding") == Some("application/x-tex"))
            .map(|(n, _)| text_of(n))
    })?;
    let t = tex.trim();
    let t = match t.strip_prefix("{\\displaystyle").and_then(|r| r.strip_suffix('}')) {
        Some(inner) => inner.trim(),
        None => t,
    };
    let t = t.strip_prefix("\\displaystyle").map(str::trim).unwrap_or(t);
    if t.is_empty() {
        return None;
    }
    // If the alttext uses paper-specific macros that unimath/MathJax don't
    // know, fall back to building TeX from the MathML element (LaTeXML expands
    // custom macros in the MathML even when the alttext still has them raw).
    if !crate::formats::mathml::all_commands_known(t) {
        let from_mathml = crate::formats::mathml::mathml_to_tex(node);
        if !from_mathml.is_empty() {
            return Some(from_mathml);
        }
    }
    Some(t.to_string())
}

/// The image `node` is, or the only image in it when it holds nothing else
/// (a link or a `<picture>` around one image, with space and `<source>`s)
fn sole_image(node: NodeRef<Node>) -> Option<NodeRef<Node>> {
    let Node::Element(el) = node.value() else { return None };
    match el.name() {
        "img" => Some(node),
        "a" | "picture" | "span" => {
            let mut found = None;
            for c in node.children() {
                match c.value() {
                    Node::Text(t) if t.trim().is_empty() => {}
                    Node::Element(ce) if ce.name() == "source" => {}
                    Node::Element(_) if found.is_none() => found = Some(sole_image(c)?),
                    _ => return None,
                }
            }
            found
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_paths() {
        assert_eq!(resolve_path("chapter-5.html", "./chapter-2.html#x"), "chapter-2.html#x");
        assert_eq!(resolve_path("a/b.html", "../c.html"), "c.html");
        assert_eq!(resolve_path("a/b.html", "d.html"), "a/d.html");
        assert_eq!(resolve_path("index.html", "./"), "index.html");
        assert_eq!(resolve_path("x.html", "#sec"), "x.html#sec");
    }

    #[test]
    fn code_languages() {
        let lang = |c: &str| code_language(c.split_whitespace());

        // Existing cases: Quarto / bookdown downlit classes
        assert_eq!(lang("downlit sourceCode r code-with-copy").as_deref(), Some("r"));
        assert_eq!(lang("sourceCode python code-with-copy").as_deref(), Some("python"));
        assert_eq!(lang("sourceCode numberSource bash number-lines").as_deref(), Some("bash"));
        assert_eq!(lang("language-sql").as_deref(), Some("sql"));
        assert_eq!(lang("downlit sourceCode code-with-copy"), None);

        // Jekyll / Rouge: language-X highlighter-rouge
        assert_eq!(lang("language-python highlighter-rouge").as_deref(), Some("python"));
        // Jekyll without a language: only the wrapper class
        assert_eq!(lang("highlighter-rouge"), None);
        // Rouge internal classes
        assert_eq!(lang("rouge-table rouge-code"), None);

        // GitHub rendered code: highlight highlight-source-X
        assert_eq!(lang("highlight highlight-source-python").as_deref(), Some("python"));
        assert_eq!(lang("highlight highlight-source-ruby").as_deref(), Some("ruby"));
        assert_eq!(lang("highlight").as_deref(), None);

        // SyntaxHighlighter: brush:X (no space)
        assert_eq!(lang("brush:python").as_deref(), Some("python"));
        // SyntaxHighlighter: brush: X (space — two separate class tokens)
        assert_eq!(lang("brush: python").as_deref(), Some("python"));

        // No-label marker languages
        assert_eq!(lang("language-text"), None);
        assert_eq!(lang("language-plain"), None);
        assert_eq!(lang("language-plaintext"), None);
        assert_eq!(lang("language-none"), None);
        assert_eq!(lang("language-nohighlight"), None);
        // Bare no-label class
        assert_eq!(lang("text"), None);
        assert_eq!(lang("plain"), None);

        // CodeHilite (Python-Markdown / MkDocs): wraps language-X
        assert_eq!(lang("codehilite language-python").as_deref(), Some("python"));
        // No language in codehilite
        assert_eq!(lang("codehilite"), None);

        // hugo chroma, shiki: usually add language- too, but bare wrapper alone
        assert_eq!(lang("chroma"), None);
        assert_eq!(lang("shiki"), None);

        // Google Prettify: prettyprint lang-python
        assert_eq!(lang("prettyprint lang-python linenums").as_deref(), Some("python"));
        assert_eq!(lang("prettyprint linenums"), None);

        // Bare known language (syntect knows it)
        assert_eq!(lang("rust").as_deref(), Some("rust"));
        assert_eq!(lang("javascript").as_deref(), Some("javascript"));
        // julia is in the extra list
        assert_eq!(lang("julia").as_deref(), Some("julia"));

        // Unknown bare class: no label rather than a wrong one
        assert_eq!(lang("highlighter-rouge foo-bar-baz"), None);
    }
}
