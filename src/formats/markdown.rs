//! Plain Markdown files: one, or a directory of them. `source::MarkdownSource`
//! turns each file into HTML with pulldown-cmark (what mdBook uses), so the
//! rest is mdBook's: footnotes, code colored by tomes. The outline is the
//! files, which the start page lists in `nav#tomes-files`.

use ego_tree::NodeRef;
use scraper::{node::Element, Html, Node};

use super::html::*;
use super::{BookInfo, Format};
use crate::model::*;
use crate::source::Source;

pub struct Markdown;

/// Info files (`info.rs` makes their HTML the same way)
pub struct Info;

/// Markdown as an HTML page, with `files` (path, title) listed for the outline
pub fn to_html(markdown: &str, files: &[(String, String)]) -> String {
    use pulldown_cmark::{html, Options, Parser};
    let opts = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_MATH
        | Options::ENABLE_HEADING_ATTRIBUTES
        | Options::ENABLE_GFM;
    // Headings get GitHub's ids (`## Second part` is `#second-part`), so
    // links to a section land
    let mut events: Vec<pulldown_cmark::Event> = Parser::new_ext(markdown, opts).collect();
    let mut seen = std::collections::HashMap::new();
    for i in 0..events.len() {
        let pulldown_cmark::Event::Start(pulldown_cmark::Tag::Heading { id: None, .. }) = &events[i] else { continue };
        let mut text = String::new();
        for e in &events[i + 1..] {
            match e {
                pulldown_cmark::Event::End(pulldown_cmark::TagEnd::Heading(_)) => break,
                pulldown_cmark::Event::Text(t) | pulldown_cmark::Event::Code(t) => text.push_str(t),
                _ => {}
            }
        }
        let mut slug: String = text
            .to_lowercase()
            .chars()
            .filter_map(|c| match c {
                ' ' => Some('-'),
                c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
                _ => None,
            })
            .collect();
        let n = seen.entry(slug.clone()).or_insert(0);
        if *n > 0 {
            slug = format!("{slug}-{n}");
        }
        *n += 1;
        if let pulldown_cmark::Event::Start(pulldown_cmark::Tag::Heading { id, .. }) = &mut events[i] {
            *id = Some(slug.into());
        }
    }
    let mut body = String::new();
    html::push_html(&mut body, events.into_iter());
    // Math the way the HTML converter knows it
    let body = body
        .replace("class=\"math math-display\"", "class=\"math display\"")
        .replace("class=\"math math-inline\"", "class=\"math inline\"");
    let title = title_of(markdown).unwrap_or_default();
    let mut nav = String::new();
    if !files.is_empty() {
        nav.push_str("<nav id=\"tomes-files\"><ul>");
        for (path, t) in files {
            nav.push_str(&format!("<li><a href=\"{}\">{}</a></li>", escape(path), escape(t)));
        }
        nav.push_str("</ul></nav>");
    }
    format!(
        "<html><head><meta name=\"generator\" content=\"tomes markdown\"><title>{}</title></head><body>{nav}<main>{body}</main></body></html>",
        escape(&title)
    )
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The first heading of a Markdown file (`# Title`, or a Setext one)
pub fn title_of(markdown: &str) -> Option<String> {
    let mut prev = "";
    for line in markdown.lines() {
        let t = line.trim();
        if let Some(h) = t.strip_prefix("# ") {
            return Some(h.trim().trim_end_matches('#').trim().to_string());
        }
        if !prev.trim().is_empty() && t.len() >= 3 && t.chars().all(|c| c == '=') {
            return Some(prev.trim().to_string());
        }
        prev = line;
    }
    None
}

impl Format for Markdown {
    fn name(&self) -> &'static str {
        "Markdown"
    }

    fn detect(&self, doc: &Html) -> u8 {
        let made =
            doc.select(&sel("meta[name=generator]")).any(|m| m.value().attr("content") == Some("tomes markdown"));
        if made {
            100
        } else {
            0
        }
    }

    fn book_info(&self, doc: &Html, href: &str, _source: &dyn Source) -> BookInfo {
        book_info(doc, href)
    }

    fn content<'a>(&self, doc: &'a Html) -> Option<NodeRef<'a, Node>> {
        doc.select(&sel("main")).next().map(|m| *m)
    }

    fn block(&self, conv: &mut Conv, node: NodeRef<Node>, el: &Element, out: &mut Vec<Block>) -> bool {
        super::mdbook::MdBook.block(conv, node, el, out)
    }

    #[allow(clippy::too_many_arguments)]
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
        super::mdbook::MdBook.inline(conv, node, el, style, link, pre, out)
    }

    fn highlighting(&self) -> super::highlight::Highlighting {
        super::highlight::Highlighting::None
    }
}

impl Format for Info {
    fn name(&self) -> &'static str {
        "Info"
    }

    fn detect(&self, doc: &Html) -> u8 {
        let made = doc.select(&sel("meta[name=generator]")).any(|m| m.value().attr("content") == Some("tomes info"));
        if made {
            100
        } else {
            0
        }
    }

    fn book_info(&self, doc: &Html, href: &str, _source: &dyn Source) -> BookInfo {
        book_info(doc, href)
    }

    fn content<'a>(&self, doc: &'a Html) -> Option<NodeRef<'a, Node>> {
        doc.select(&sel("main")).next().map(|m| *m)
    }

    fn highlighting(&self) -> super::highlight::Highlighting {
        super::highlight::Highlighting::None
    }
}

/// `2.1 Overview` → (`2.1`, `Overview`)
fn split_number(t: &str) -> (Option<String>, String) {
    match t.split_once(' ') {
        Some((n, rest))
            if n.chars().next().is_some_and(|c| c.is_ascii_digit())
                && n.chars().all(|c| c.is_ascii_digit() || c == '.') =>
        {
            (Some(n.trim_end_matches('.').to_string()), rest.trim().to_string())
        }
        _ => (None, t.to_string()),
    }
}

/// The outline from `nav#tomes-files`: a link per page, with its depth
/// Also for man pages and tldr pages as one book
pub(crate) fn book_info(doc: &Html, href: &str) -> BookInfo {
    {
        let mut info = BookInfo::default();
        for a in doc.select(&sel("nav#tomes-files a")) {
            let Some(link) = a.value().attr("href") else { continue };
            let depth = a
                .parent()
                .and_then(|li| li.value().as_element().and_then(|e| e.attr("data-depth")))
                .and_then(|d| d.parse().ok())
                .unwrap_or(0);
            let (number, title) = split_number(&squash(&text_of(*a)));
            info.chapters.push(Chapter {
                href: resolve_path(href, link),
                number,
                title,
                is_part: false,
                depth,
                anchor: None,
            });
        }
        info.title = doc
            .select(&sel("title"))
            .next()
            .map(|t| squash(&text_of(*t)))
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| href.trim_end_matches(".md").to_string());
        info
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles() {
        assert_eq!(title_of("# Notes\n\ntext").as_deref(), Some("Notes"));
        assert_eq!(title_of("Notes\n=====\n").as_deref(), Some("Notes"));
        assert_eq!(title_of("no title"), None);
    }
}
