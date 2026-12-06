//! Quarto (and quarto-term): the sidebar, the title block, callouts,
//! tabsets, and quarto-term's terminal sessions, prompts, callouts, and
//! palettes.

use std::collections::HashMap;
use std::sync::OnceLock;

use ego_tree::NodeRef;
use regex::Regex;
use scraper::{node::Element, Html, Node};

use super::css::{parse_hex, xterm_rgb};
use super::highlight::Highlighting;
use super::html::*;
use super::{BookInfo, Format};
use crate::model::*;
use crate::source::Source;

const DEFAULT_CALLOUTS: [&str; 9] = ["➊", "➋", "➌", "➍", "➎", "➏", "➐", "➑", "➒"];

pub struct Quarto;

impl Format for Quarto {
    fn name(&self) -> &'static str {
        "Quarto"
    }

    fn detect(&self, doc: &Html) -> u8 {
        let gen = generator(doc);
        let is_quarto = gen.starts_with("quarto") || doc.select(&sel("main#quarto-document-content")).next().is_some();
        if !is_quarto {
            return 0;
        }
        // QuartoSite and GreatDocs handle websites (score 95/100); only give a
        // high score here when the page is actually a book.
        if crate::formats::quartosite::is_quarto_book(doc) {
            100
        } else {
            // A Quarto page that isn't a book: return a low score so QuartoSite
            // or GreatDocs win, but keep this as a fallback.
            50
        }
    }

    fn site_root(&self, doc: &Html, _page: &str) -> Option<String> {
        crate::formats::quartosite::quarto_offset(doc)
    }

    fn book_info(&self, doc: &Html, href: &str, _source: &dyn Source) -> BookInfo {
        quarto_book_info(doc, href)
    }

    fn content<'a>(&self, doc: &'a Html) -> Option<NodeRef<'a, Node>> {
        doc.select(&sel("main#quarto-document-content"))
            .next()
            .or_else(|| doc.select(&sel("main")).next())
            .or_else(|| doc.select(&sel("body")).next())
            .map(|m| *m)
    }

    fn prepare(&self, doc: &Html, conv: &mut Conv) {
        conv.notes = callout_symbols(doc);
    }

    fn palettes(&self, doc: &Html) -> Vec<Palette> {
        let mut out = Vec::new();
        for style in doc.select(&sel("style")) {
            let css = text_of(*style);
            if css.contains("--term-bg") {
                out.extend(parse_palettes(&css));
            }
        }
        out
    }

    fn skip(&self, el: &Element) -> bool {
        match el.name() {
            "a" => has_class(el, "anchorjs-link"),
            "span" => has_class(el, "term-prompt"),
            "div" => {
                has_class(el, "quarto-title-banner")
                    || has_class(el, "quarto-alternate-formats")
                    || has_class(el, "quarto-other-links")
                    || has_class(el, "code-copy-button")
            }
            _ => false,
        }
    }

    fn highlighting(&self) -> Highlighting {
        Highlighting::Pandoc
    }

    fn block(&self, conv: &mut Conv, node: NodeRef<Node>, el: &Element, out: &mut Vec<Block>) -> bool {
        match el.name() {
            "pre" if has_class(el, "term-output") || has_class(el, "term-screen") || has_class(el, "term-source") => {
                out.push(Block::Term(term(conv, node)));
                true
            }
            "p" if has_class(el, "subtitle") => {
                let mut runs = conv.inline_runs(node);
                for r in &mut runs {
                    r.style.italic = true;
                }
                out.push(Block::Para(runs));
                true
            }
            "div" if has_class(el, "callout") => {
                out.push(callout(conv, node, el));
                true
            }
            "div" if has_class(el, "term-callout-list") => {
                let markers = el
                    .classes()
                    .find_map(|c| conv.notes.get(c).cloned())
                    .unwrap_or_else(|| DEFAULT_CALLOUTS.iter().map(|s| s.to_string()).collect());
                for c in node.children() {
                    if let Node::Element(ce) = c.value() {
                        if ce.name() == "ol" || ce.name() == "ul" {
                            out.push(conv.list(c, ce, Some(markers.clone())));
                        }
                    }
                }
                true
            }
            "div" if has_class(el, "panel-tabset") => {
                out.push(tabset(conv, node));
                true
            }
            "div" if has_class(el, "quarto-title-meta") => {
                out.extend(title_meta(node));
                true
            }
            _ => false,
        }
    }
}

/// "Author / Jeroen Janssens" as one line each
fn title_meta(node: NodeRef<Node>) -> Vec<Block> {
    let mut lines = Vec::new();
    for d in node.descendants() {
        if let Node::Element(de) = d.value() {
            if has_class(de, "quarto-title-meta-heading") {
                let heading = squash(&text_of(d));
                let contents = d
                    .next_siblings()
                    .find(|s| matches!(s.value(), Node::Element(e) if has_class(e, "quarto-title-meta-contents")))
                    .map(|s| squash(&text_of(s)))
                    .unwrap_or_default();
                if !contents.is_empty() {
                    lines.push(Block::Para(vec![
                        Run::styled(format!("{heading}: "), Style { dim: true, ..Default::default() }),
                        Run::plain(contents),
                    ]));
                }
            }
        }
    }
    lines
}

fn tabset(conv: &mut Conv, node: NodeRef<Node>) -> Block {
    let mut titles = Vec::new();
    let mut panes = Vec::new();
    for d in node.descendants() {
        if let Node::Element(de) = d.value() {
            if de.name() == "a" && has_class(de, "nav-link") {
                titles.push(squash(&text_of(d)));
            }
            if de.name() == "div" && has_class(de, "tab-pane") {
                let b = conv.blocks(d);
                panes.push(clean_blocks(b));
            }
        }
    }
    // In an EPUB: `ul.panel-tabset-tabby` with the titles, and a `div` per
    // pane in `div.tab-content`
    if panes.is_empty() {
        for d in node.descendants() {
            let Node::Element(de) = d.value() else { continue };
            if de.name() == "ul" && has_class(de, "panel-tabset-tabby") {
                titles = d
                    .descendants()
                    .filter(|a| matches!(a.value(), Node::Element(e) if e.name() == "a"))
                    .map(|a| squash(&text_of(a)))
                    .collect();
            }
            if de.name() == "div" && has_class(de, "tab-content") {
                for pane in d.children().filter(|c| matches!(c.value(), Node::Element(e) if e.name() == "div")) {
                    let b = conv.blocks(pane);
                    panes.push(clean_blocks(b));
                }
            }
        }
    }
    while titles.len() < panes.len() {
        titles.push(format!("Tab {}", titles.len() + 1));
    }
    Block::Tabset { titles, panes }
}

fn callout(conv: &mut Conv, node: NodeRef<Node>, el: &Element) -> Block {
    let kind = el
        .classes()
        .filter_map(|c| c.strip_prefix("callout-"))
        .find(|k| matches!(*k, "note" | "tip" | "warning" | "important" | "caution"))
        .unwrap_or("note")
        .to_string();
    let mut title = Vec::new();
    let mut body = Vec::new();
    let mut collapsed = false;
    for d in node.descendants() {
        if let Node::Element(de) = d.value() {
            // On the web `callout-title-container`; in an EPUB `callout-title`
            if (has_class(de, "callout-title-container") || has_class(de, "callout-title")) && title.is_empty() {
                title = conv.inline_runs(d);
            }
            if has_class(de, "callout-collapse") && has_class(de, "collapse") && !has_class(de, "show") {
                collapsed = true;
            }
            if (has_class(de, "callout-body-container") || has_class(de, "callout-content")) && body.is_empty() {
                body = conv.blocks(d);
            }
        }
    }
    if title.is_empty() {
        title = callout_title(&kind);
    }
    Block::Callout { kind, title, body: clean_blocks(body), collapsed }
}

fn term(conv: &mut Conv, node: NodeRef<Node>) -> TermBlock {
    let code = node.children().find(|c| matches!(c.value(), Node::Element(e) if e.name() == "code")).unwrap_or(node);
    let mut lines: Vec<TermLine> = Vec::new();
    let mut cur = TermLine { kind: TermLineKind::Output, prompt: String::new(), runs: Vec::new(), callout: None };
    let mut started = false;
    let finish = |cur: &mut TermLine, lines: &mut Vec<TermLine>, started: &mut bool| {
        if *started || !cur.runs.is_empty() {
            lines.push(std::mem::replace(
                cur,
                TermLine { kind: TermLineKind::Output, prompt: String::new(), runs: Vec::new(), callout: None },
            ));
        }
        *started = false;
    };
    for c in code.children() {
        match c.value() {
            Node::Text(t) => {
                let mut parts = t.split('\n');
                if let Some(first) = parts.next() {
                    push_text(&mut cur.runs, first, Style::default(), None);
                }
                for p in parts {
                    finish(&mut cur, &mut lines, &mut started);
                    push_text(&mut cur.runs, p, Style::default(), None);
                }
            }
            Node::Element(ce) => {
                if ce.name() == "span" && has_class(ce, "term-prompt") {
                    let prompt = ce.attr("data-prompt").unwrap_or("$ ").to_string();
                    let continuation = prompt.trim() == ">";
                    cur.kind = TermLineKind::Command { continuation };
                    cur.prompt = prompt;
                    started = true;
                } else if ce.name() == "span" && has_class(ce, "term-output") {
                    cur.kind = TermLineKind::Output;
                    started = true;
                    let mut runs = Vec::new();
                    for cc in c.children() {
                        conv.inline(cc, Style::default(), None, true, &mut runs);
                    }
                    // An output span is one line, but be safe
                    let mut split = split_lines(runs).into_iter();
                    if let Some(first) = split.next() {
                        cur.runs.extend(first);
                    }
                    for l in split {
                        finish(&mut cur, &mut lines, &mut started);
                        cur.runs = l;
                        started = true;
                    }
                } else if ce.name() == "span" && has_class(ce, "term-callout") {
                    cur.callout = Some(squash(&text_of(c)));
                    // Remove the space before the marker
                    if let Some(last) = cur.runs.last_mut() {
                        let t = last.text.trim_end().to_string();
                        last.text = t;
                    }
                } else {
                    let mut runs = Vec::new();
                    conv.inline(c, Style::default(), None, true, &mut runs);
                    let mut split = split_lines(runs).into_iter();
                    if let Some(first) = split.next() {
                        cur.runs.extend(first);
                    }
                    for l in split {
                        finish(&mut cur, &mut lines, &mut started);
                        cur.runs = l;
                    }
                }
            }
            _ => {}
        }
    }
    finish(&mut cur, &mut lines, &mut started);
    for l in &mut lines {
        l.runs.retain(|r| !r.text.is_empty());
    }
    TermBlock { lines }
}

/// Outline, title, palettes, and site URL, from any page of the book
fn quarto_book_info(doc: &Html, page_href: &str) -> BookInfo {
    let mut info = BookInfo::default();

    if let Some(t) = doc.select(&sel("#quarto-sidebar .sidebar-title")).next() {
        info.title = squash(&text_of(*t));
    }
    if info.title.is_empty() {
        if let Some(t) = doc.select(&sel("nav.navbar .navbar-title")).next() {
            info.title = squash(&text_of(*t));
        }
    }
    if info.title.is_empty() {
        if let Some(t) = doc.select(&sel("title")).next() {
            info.title = squash(&text_of(*t));
        }
    }

    let mut seen = std::collections::HashSet::new();
    for a in doc.select(&sel(
        "#quarto-sidebar a.sidebar-link, #quarto-sidebar a.sidebar-item-text, #quarto-sidebar button.sidebar-item-text",
    )) {
        let el = a.value();
        let title_node = a.select(&sel(".menu-text")).next().map(|n| *n).unwrap_or(*a);
        let number = a.select(&sel(".chapter-number")).next().map(|n| squash(&text_of(*n)));
        let title = match a.select(&sel(".chapter-title")).next() {
            Some(t) => squash(&text_of(*t)),
            None => squash(&text_of(title_node)),
        };
        let href = el.attr("href").unwrap_or("");
        let toggles = el.attr("data-bs-toggle").is_some();
        if toggles || href.is_empty() || href.starts_with('#') {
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
        if href.contains("://") {
            continue;
        }
        let resolved = resolve_path(page_href, href);
        let resolved = resolved.split('#').next().unwrap_or("").to_string();
        let resolved =
            if resolved.is_empty() || resolved.ends_with('/') { format!("{resolved}index.html") } else { resolved };
        if seen.insert(resolved.clone()) {
            info.chapters.push(Chapter { href: resolved, number, title, is_part: false, depth: 0, anchor: None });
        }
    }

    // A website without a sidebar: use the navbar
    if info.chapters.iter().all(|c| c.is_part) {
        info.chapters.clear();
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

    for style in doc.select(&sel("style")) {
        let css = text_of(*style);
        info.palettes.extend(parse_palettes(&css));
    }
    info.site_url = og_site_url(doc);
    info
}

static PALETTE_RE: OnceLock<Regex> = OnceLock::new();
static VAR_RE: OnceLock<Regex> = OnceLock::new();

/// quarto-term writes `body.quarto-light { --term-0: #…; … }` and the same
/// for `.quarto-dark` (or a single `:root` block)
pub fn parse_palettes(css: &str) -> Vec<Palette> {
    let block_re = PALETTE_RE.get_or_init(|| Regex::new(r"(?s)([^{}]*)\{([^{}]*--term-bg[^{}]*)\}").unwrap());
    let var_re = VAR_RE.get_or_init(|| Regex::new(r"--term-([0-9a-z]+)\s*:\s*(#[0-9a-fA-F]{3,6})").unwrap());
    let mut out = Vec::new();
    for cap in block_re.captures_iter(css) {
        let body = &cap[2];
        let mut p = Palette { colors: [(0, 0, 0); 16], fg: (255, 255, 255), bg: (0, 0, 0) };
        let mut found = 0;
        for v in var_re.captures_iter(body) {
            let Some(Color::Rgb(r, g, b)) = parse_hex(&v[2]).map(|c| match c {
                Color::Indexed(i) => {
                    let (r, g, b) = xterm_rgb(i);
                    Color::Rgb(r, g, b)
                }
                c => c,
            }) else {
                continue;
            };
            match &v[1] {
                "fg" => p.fg = (r, g, b),
                "bg" => p.bg = (r, g, b),
                n => {
                    if let Ok(i) = n.parse::<usize>() {
                        if i < 16 {
                            p.colors[i] = (r, g, b);
                            found += 1;
                        }
                    }
                }
            }
        }
        if found >= 8 && !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// The callout markers per `term-callouts-…` class, from the page's CSS
fn callout_symbols(doc: &Html) -> HashMap<String, Vec<String>> {
    let re = Regex::new(r#"(?s)@counter-style\s+(term-callouts-[0-9a-f]+)\s*\{[^}]*symbols:\s*([^;]*);"#).unwrap();
    let sym = Regex::new(r#""([^"]*)""#).unwrap();
    let mut map = HashMap::new();
    for style in doc.select(&sel("style")) {
        let css = text_of(*style);
        for cap in re.captures_iter(&css) {
            let symbols: Vec<String> = sym.captures_iter(&cap[2]).map(|c| c[1].to_string()).collect();
            if !symbols.is_empty() {
                map.insert(cap[1].to_string(), symbols);
            }
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn term_block() {
        let html = r#"<main id="quarto-document-content"><pre class="term-output"><code><span class="term-prompt" data-prompt="$ "></span><span style="color:var(--term-2)">seq</span> 100 |
<span class="term-prompt" data-prompt="> "></span><span style="color:var(--term-2)">fizzbuzz</span> | <span class="term-callout">➊</span>
<span class="term-prompt" data-prompt="> "></span>tee fb.seq
<span class="term-output">1</span>
<span class="term-output"><span style="font-weight:bold">2</span></span></code></pre></main>"#;
        let page = super::super::parse_page("x.html", html, &Quarto);
        let Block::Term(t) = &page.blocks[0] else { panic!("{:?}", page.blocks) };
        assert_eq!(t.lines.len(), 5);
        assert_eq!(t.commands(), "seq 100 |\nfizzbuzz |\ntee fb.seq");
        assert_eq!(t.output(), "1\n2");
        assert_eq!(t.lines[1].callout.as_deref(), Some("➊"));
        assert_eq!(t.lines[0].runs[0].style.fg, Some(Color::Ansi(2)));
    }
}
