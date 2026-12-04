//! Man pages as HTML: mandoc's (`section.Sh` with `h2.Sh`, `section.Ss`,
//! `dl.Bl-tag` for options, `a.Xr` for links to other pages), groff's
//! (`h2`, and options in tables), and the HTML that tomes makes from
//! `man`'s text when there's neither (`man.rs`).

use ego_tree::NodeRef;
use scraper::{node::Element, Html, Node};

use super::html::*;
use super::{BookInfo, Format};
use crate::model::*;
use crate::source::Source;

pub struct Man;

fn generator(doc: &Html) -> String {
    doc.select(&sel("meta[name=generator]")).next().and_then(|m| m.value().attr("content")).unwrap_or("").to_lowercase()
}

/// `GREP(1)` → `grep(1)`
fn page_title(doc: &Html) -> String {
    let t = doc.select(&sel("title")).next().map(|t| squash(&text_of(*t))).unwrap_or_default();
    match t.split_once('(') {
        Some((name, rest)) => format!("{}({rest}", name.to_lowercase()),
        None => t.to_lowercase(),
    }
}

impl Format for Man {
    fn name(&self) -> &'static str {
        "man page"
    }

    fn detect(&self, doc: &Html) -> u8 {
        if doc.select(&sel("main.manual-text")).next().is_some() {
            return 100;
        }
        let g = generator(doc);
        if g.starts_with("groff") || g == "tomes man" {
            return 100;
        }
        0
    }

    fn book_info(&self, doc: &Html, href: &str, _source: &dyn Source) -> BookInfo {
        // All man pages: the start page lists them
        if doc.select(&sel("nav#tomes-files")).next().is_some() {
            return super::markdown::book_info(doc, href);
        }
        let title = page_title(doc);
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
        ["main.manual-text", "body"].iter().find_map(|s| doc.select(&sel(s)).next()).map(|m| *m)
    }

    fn title(&self, doc: &Html) -> String {
        page_title(doc)
    }

    fn skip(&self, el: &Element) -> bool {
        // groff's title and its list of sections at the top
        el.name() == "h1" || el.name() == "hr" || has_class(el, "head") || has_class(el, "foot")
    }

    fn block(&self, conv: &mut Conv, node: NodeRef<Node>, el: &Element, out: &mut Vec<Block>) -> bool {
        // groff: the links to the sections before the first `hr`
        if el.name() == "a" && el.attr("href").is_some_and(|h| h.starts_with('#')) {
            let before_hr = !node.prev_siblings().any(|s| s.value().as_element().is_some_and(|e| e.name() == "hr"));
            if before_hr {
                return true;
            }
        }
        if el.name() == "br" {
            return true;
        }
        // mandoc's one-line examples (`.Dl`): `div.Bd > code.Li`, as code
        if el.name() == "div" && has_class(el, "Bd") {
            let kids: Vec<NodeRef<Node>> = node.children().filter(|c| c.value().as_element().is_some()).collect();
            let only_code = !kids.is_empty()
                && kids
                    .iter()
                    .all(|c| c.value().as_element().is_some_and(|e| e.name() == "code" && has_class(e, "Li")));
            if only_code {
                let lines: Vec<Vec<Run>> = kids.iter().map(|c| vec![Run::plain(squash(&text_of(*c)))]).collect();
                out.push(Block::Code { lang: Some("sh".into()), lines, hidden: Vec::new() });
                return true;
            }
        }
        // mandoc's SYNOPSIS: a table per form of the command, as a line
        if el.name() == "table" && has_class(el, "Nm") {
            for tr in node.descendants().filter(|n| n.value().as_element().is_some_and(|e| e.name() == "tr")) {
                let mut runs = Vec::new();
                for td in tr.children().filter(|c| c.value().as_element().is_some_and(|e| e.name() == "td")) {
                    if !runs.is_empty() {
                        runs.push(Run::plain(" "));
                    }
                    runs.extend(conv.inline_runs(td));
                }
                if !runs.is_empty() {
                    out.push(Block::Para(runs));
                }
            }
            return true;
        }
        // groff's options: a row per option, the term in the 2nd cell and
        // its text in the 4th
        if el.name() == "table" && el.attr("frame") == Some("void") {
            let mut items = Vec::new();
            for tr in node.descendants().filter(|n| n.value().as_element().is_some_and(|e| e.name() == "tr")) {
                let cells: Vec<NodeRef<Node>> =
                    tr.children().filter(|c| c.value().as_element().is_some_and(|e| e.name() == "td")).collect();
                if cells.len() < 4 {
                    continue;
                }
                let term = conv.inline_runs(cells[1]);
                let body = clean_blocks(conv.blocks(cells[3]));
                items.push((term, body));
            }
            if !items.is_empty() {
                out.push(Block::DefList(items));
                return true;
            }
        }
        // groff writes examples as `pre` with an indent: code
        false
    }

    fn inline(
        &self,
        _conv: &mut Conv,
        node: NodeRef<Node>,
        el: &Element,
        style: Style,
        _link: Option<usize>,
        _pre: bool,
        out: &mut Vec<Run>,
    ) -> bool {
        // mandoc's headings are links to themselves
        if el.name() == "a" && has_class(el, "permalink") {
            out.push(Run { text: text_of(node), style, link: None });
            return true;
        }
        false
    }
}
