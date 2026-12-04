//! EPUB (2 and 3). The book is a ZIP file (`source::EpubSource`); the OPF
//! file says what's in it (the metadata, the manifest, the spine: the
//! reading order) and where the outline is (`nav.xhtml` in EPUB 3,
//! `toc.ncx` in EPUB 2). The pages are XHTML. Pandoc's EPUBs (Quarto,
//! bookdown) color code like Pandoc's HTML; others get colors from syntect.
//! The format is chosen by the source, never by the HTML.

use ego_tree::NodeRef;
use scraper::{node::Element, Html, Node};

use super::highlight::Highlighting;
use super::html::*;
use super::{BookInfo, Format};
use crate::model::*;
use crate::source::Source;

/// An EPUB made by Pandoc (code colored with Pandoc's classes)
pub struct EpubPandoc;
/// Any other EPUB
pub struct Epub;

pub static PANDOC: EpubPandoc = EpubPandoc;
pub static OTHER: Epub = Epub;

/// What the OPF file says
#[derive(Debug, Default)]
pub struct Package {
    pub title: String,
    pub authors: Vec<String>,
    pub language: Option<String>,
    pub publisher: Option<String>,
    /// The pages in reading order (paths in the ZIP)
    pub spine: Vec<String>,
    /// The table of contents: `nav.xhtml` or `toc.ncx`
    pub nav: Option<String>,
    pub ncx: Option<String>,
    pub cover: Option<String>,
    pub pandoc: bool,
    /// Fixed-layout (pages drawn like pictures)
    pub fixed: bool,
}

/// `href` relative to the file `base` (both paths in the ZIP, encoded the
/// way links are, so `end%20notes.xhtml` is the same page everywhere)
pub fn join(base: &str, href: &str) -> String {
    resolve_path(base, href)
}

/// `end%20notes.xhtml` → `end notes.xhtml`
pub fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

/// Where the OPF file is, from `META-INF/container.xml`
pub fn opf_path(source: &dyn Source) -> Option<String> {
    let xml = String::from_utf8(source.read("META-INF/container.xml")?).ok()?;
    let doc = roxmltree::Document::parse(&xml).ok()?;
    doc.descendants().find(|n| n.has_tag_name("rootfile")).and_then(|n| n.attribute("full-path")).map(String::from)
}

/// Read the OPF file
pub fn package(source: &dyn Source) -> Option<Package> {
    let opf = opf_path(source)?;
    let xml = String::from_utf8_lossy(&source.read(&opf)?).to_string();
    let doc = roxmltree::Document::parse_with_options(
        &xml,
        roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() },
    )
    .ok()?;
    let mut p = Package::default();
    let text = |n: roxmltree::Node| n.text().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
    let mut cover_id = None;
    for n in doc.descendants().filter(|n| n.is_element()) {
        match n.tag_name().name() {
            "title" if p.title.is_empty() => p.title = text(n),
            "creator" => p.authors.push(text(n)),
            "language" if p.language.is_none() => p.language = Some(text(n)),
            "publisher" if p.publisher.is_none() => p.publisher = Some(text(n)),
            "meta" => {
                let name = n.attribute("name").unwrap_or("");
                let content = n.attribute("content").unwrap_or("");
                if name == "cover" {
                    cover_id = Some(content.to_string());
                }
                if name == "generator" && content.to_lowercase().contains("pandoc") {
                    p.pandoc = true;
                }
                if n.attribute("property") == Some("rendition:layout") && text(n) == "pre-paginated" {
                    p.fixed = true;
                }
            }
            _ => {}
        }
    }
    let mut manifest = std::collections::HashMap::new();
    for item in doc.descendants().filter(|n| n.has_tag_name("item")) {
        let (Some(id), Some(href)) = (item.attribute("id"), item.attribute("href")) else { continue };
        let path = join(&opf, href);
        let props = item.attribute("properties").unwrap_or("");
        if props.split_whitespace().any(|x| x == "nav") {
            p.nav = Some(path.clone());
        }
        if props.split_whitespace().any(|x| x == "cover-image") {
            p.cover = Some(path.clone());
        }
        if item.attribute("media-type") == Some("application/x-dtbncx+xml") {
            p.ncx = Some(path.clone());
        }
        manifest.insert(id.to_string(), path);
    }
    if p.cover.is_none() {
        p.cover = cover_id.and_then(|id| manifest.get(&id).cloned());
    }
    if let Some(spine) = doc.descendants().find(|n| n.has_tag_name("spine")) {
        if let Some(toc) = spine.attribute("toc").and_then(|t| manifest.get(t)) {
            p.ncx = Some(toc.clone());
        }
        for r in spine.children().filter(|n| n.has_tag_name("itemref")) {
            if let Some(path) = r.attribute("idref").and_then(|i| manifest.get(i)) {
                p.spine.push(path.clone());
            }
        }
    }
    // Pandoc doesn't always say so, but its pages have its class names
    if !p.pandoc {
        p.pandoc = xml.contains("pandoc")
            || p.spine.iter().any(|page| {
                source.read(page).is_some_and(|h| {
                    let h = String::from_utf8_lossy(&h);
                    h.contains("class=\"sourceCode") || h.contains("footnote-ref") || h.contains("title-block-header")
                })
            });
    }
    Some(p)
}

/// Whether an EPUB is protected with DRM (encrypted pages, not only
/// obfuscated fonts)
pub fn has_drm(source: &dyn Source) -> bool {
    let Some(xml) = source.read("META-INF/encryption.xml") else { return false };
    let xml = String::from_utf8_lossy(&xml);
    let Ok(doc) = roxmltree::Document::parse(&xml) else { return true };
    let fonts = ["http://www.idpf.org/2008/embedding", "http://ns.adobe.com/pdf/enc#RC"];
    doc.descendants().filter(|n| n.has_tag_name("EncryptionMethod")).any(|m| {
        let alg = m.attribute("Algorithm").unwrap_or("");
        !fonts.contains(&alg)
    })
}

/// An entry of the outline: (page, anchor)
fn split_href(path: &str) -> (String, Option<String>) {
    match path.split_once('#') {
        Some((p, a)) if !a.is_empty() => (p.to_string(), Some(a.to_string())),
        Some((p, _)) => (p.to_string(), None),
        None => (path.to_string(), None),
    }
}

/// The outline from EPUB 3's `nav.xhtml`: `nav[epub:type=toc] > ol`
fn nav_outline(source: &dyn Source, nav: &str) -> Vec<Chapter> {
    let Some(html) = source.read(nav) else { return Vec::new() };
    let doc = Html::parse_document(&String::from_utf8_lossy(&html));
    let toc = doc
        .select(&sel("nav"))
        .find(|n| n.value().attr("epub:type").is_some_and(|t| t.split_whitespace().any(|x| x == "toc")))
        .or_else(|| doc.select(&sel("nav")).next());
    let Some(toc) = toc else { return Vec::new() };
    let mut out = Vec::new();
    for li in toc.select(&sel("li")) {
        let depth = li.ancestors().filter(|n| n.value().as_element().is_some_and(|e| e.name() == "ol")).count();
        let depth = depth.saturating_sub(1) as u8;
        // Its own link or label, not one of its children's
        let own = li.children().find_map(|c| {
            let e = c.value().as_element()?;
            matches!(e.name(), "a" | "span").then_some(c)
        });
        let Some(own) = own else { continue };
        let title = squash(&text_of(own));
        if title.is_empty() {
            continue;
        }
        let el = own.value().as_element().expect("an element");
        match el.attr("href") {
            Some(h) if el.name() == "a" => {
                let (href, anchor) = split_href(&join(nav, h));
                out.push(Chapter { href, number: None, title, is_part: false, depth, anchor });
            }
            _ => out.push(Chapter { href: String::new(), number: None, title, is_part: true, depth: 0, anchor: None }),
        }
    }
    out
}

/// The outline from EPUB 2's `toc.ncx`: nested `navPoint`s
fn ncx_outline(source: &dyn Source, ncx: &str) -> Vec<Chapter> {
    let Some(xml) = source.read(ncx) else { return Vec::new() };
    let xml = String::from_utf8_lossy(&xml).to_string();
    let Ok(doc) = roxmltree::Document::parse_with_options(
        &xml,
        roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() },
    ) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for p in doc.descendants().filter(|n| n.has_tag_name("navPoint")) {
        // `ancestors` starts with the node itself
        let depth = p.ancestors().skip(1).filter(|n| n.has_tag_name("navPoint")).count() as u8;
        let title = p
            .children()
            .find(|c| c.has_tag_name("navLabel"))
            .and_then(|l| l.descendants().find(|c| c.has_tag_name("text")))
            .and_then(|t| t.text())
            .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
            .unwrap_or_default();
        let src = p.children().find(|c| c.has_tag_name("content")).and_then(|c| c.attribute("src"));
        if let (false, Some(src)) = (title.is_empty(), src) {
            let (href, anchor) = split_href(&join(ncx, src));
            out.push(Chapter { href, number: None, title, is_part: false, depth, anchor });
        }
    }
    out
}

/// Title, outline, start, and the reading order of an EPUB
pub fn book_info(source: &dyn Source) -> BookInfo {
    let Some(p) = package(source) else { return BookInfo::default() };
    let mut chapters = match &p.nav {
        Some(nav) => nav_outline(source, nav),
        None => Vec::new(),
    };
    if chapters.iter().all(|c| c.is_part) {
        if let Some(ncx) = &p.ncx {
            chapters = ncx_outline(source, ncx);
        }
    }
    // An entry that points at the top of its page needs no anchor when it's
    // the first on that page
    let mut seen = std::collections::HashSet::new();
    for c in chapters.iter_mut().filter(|c| !c.is_part) {
        if seen.insert(c.href.clone()) {
            if let Some(a) = &c.anchor {
                if a.starts_with("pgepubid") || a == "top" {
                    c.anchor = None;
                }
            }
        }
    }
    chapters.retain(|c| c.is_part || p.spine.contains(&c.href));
    let start = p.spine.first().cloned();
    let note = p
        .fixed
        .then(|| "This EPUB has a fixed layout (its pages are like pictures): tomes shows the text it has".to_string());
    BookInfo { title: p.title.clone(), chapters, start, pages: p.spine.clone(), note, ..Default::default() }
}

/// What both kinds of EPUB do
fn content(doc: &Html) -> Option<NodeRef<'_, Node>> {
    doc.select(&sel("body")).next().map(|b| *b)
}

fn epub_type(el: &Element) -> &str {
    el.attr("epub:type").unwrap_or("")
}

fn is(el: &Element, kind: &str) -> bool {
    epub_type(el).split_whitespace().any(|t| t == kind)
}

fn skip(el: &Element) -> bool {
    is(el, "pagebreak") || el.attr("role") == Some("doc-pagebreak")
}

/// `aside[epub:type=footnote]` (and endnotes): a footnote, not text; and
/// code with a language, colored here when the book didn't (`color`)
fn block(conv: &mut Conv, node: NodeRef<Node>, el: &Element, out: &mut Vec<Block>, color: bool) -> bool {
    // Quarto's EPUBs keep Quarto's callouts, tabsets, and terminal sessions,
    // and bookdown's its `div.rmdnote` callouts
    let quarto =
        has_class(el, "callout") || has_class(el, "panel-tabset") || el.classes().any(|c| c.starts_with("term-"));
    if quarto && super::quarto::Quarto.block(conv, node, el, out) {
        return true;
    }
    if super::bookdown::block(conv, node, el, out) {
        return true;
    }
    // Display math (MathML): its TeX
    if el.name() == "math" && el.attr("display") == Some("block") {
        if let Some(tex) = tex_of(node) {
            out.push(Block::Math(tex));
            return true;
        }
    }
    if color && el.name() == "pre" {
        if let Block::Code { lang: Some(lang), lines, hidden } = conv.pre(node, el) {
            let texts: Vec<String> = lines.iter().map(|l| runs_text(l)).collect();
            let lines = super::highlight::syntect(&lang, &texts).unwrap_or(lines);
            out.push(Block::Code { lang: Some(lang), lines, hidden });
            return true;
        }
        return false;
    }
    if el.name() == "aside" && ["footnote", "endnote", "rearnote", "note"].iter().any(|k| is(el, k)) {
        if let Some(id) = el.id() {
            let label = id.chars().filter(|c| c.is_ascii_digit()).collect::<String>();
            let label = if label.is_empty() { (conv.footnotes.len() + 1).to_string() } else { label };
            let blocks = clean_blocks(conv.blocks(node));
            conv.footnotes.push(Footnote { id: id.to_string(), label, blocks });
        }
        return true;
    }
    // Endnotes in a list (`ol` of `li[epub:type=endnote]`) are just text on
    // their page: links to them open in the K popup through the book
    false
}

/// The TeX of MathML math, from its annotation
fn tex_of(node: NodeRef<Node>) -> Option<String> {
    node.descendants()
        .find(|d| {
            d.value()
                .as_element()
                .is_some_and(|e| e.name() == "annotation" && e.attr("encoding").is_some_and(|x| x.contains("tex")))
        })
        .map(|a| text_of(a).trim().to_string())
}

/// `a[epub:type=noteref]`: a footnote mark; MathML: its TeX
fn inline(conv: &mut Conv, node: NodeRef<Node>, el: &Element, style: Style, out: &mut Vec<Run>) -> bool {
    if el.name() == "math" {
        if let Some(tex) = tex_of(node) {
            out.push(Run { text: tex, style: Style { math: true, ..style }, link: None });
            return true;
        }
        return false;
    }
    if el.name() != "a" || !is(el, "noteref") {
        return false;
    }
    let Some(href) = el.attr("href") else { return false };
    let idx = conv.link(href);
    if let Target::Internal { anchor: Some(a), page } = &conv.links[idx].target {
        // On this page: a footnote; elsewhere: a link that K shows
        if page.is_empty() || *page == conv.page {
            conv.links[idx].target = Target::Footnote(a.clone());
        }
    }
    let label = squash(&text_of(node)).trim_matches(['[', ']', '(', ')']).to_string();
    out.push(Run { text: superscript(&label), style: Style { note: true, ..style }, link: Some(idx) });
    true
}

macro_rules! epub_format {
    ($t:ty, $hl:expr, $color:expr) => {
        impl Format for $t {
            fn name(&self) -> &'static str {
                "EPUB"
            }

            fn detect(&self, _doc: &Html) -> u8 {
                0
            }

            fn book_info(&self, _doc: &Html, _href: &str, source: &dyn Source) -> BookInfo {
                book_info(source)
            }

            fn content<'a>(&self, doc: &'a Html) -> Option<NodeRef<'a, Node>> {
                content(doc)
            }

            fn skip(&self, el: &Element) -> bool {
                skip(el)
            }

            fn block(&self, conv: &mut Conv, node: NodeRef<Node>, el: &Element, out: &mut Vec<Block>) -> bool {
                block(conv, node, el, out, $color)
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
                inline(conv, node, el, style, out)
            }

            fn highlighting(&self) -> Highlighting {
                $hl
            }
        }
    };
}

epub_format!(EpubPandoc, Highlighting::Pandoc, false);
epub_format!(Epub, Highlighting::None, true);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_in_the_zip() {
        assert_eq!(join("OEBPS/content.opf", "text/ch%201.xhtml"), "OEBPS/text/ch%201.xhtml");
        assert_eq!(percent_decode("ch%201.xhtml"), "ch 1.xhtml");
        assert_eq!(join("EPUB/nav.xhtml", "text/ch1.xhtml#s2"), "EPUB/text/ch1.xhtml#s2");
        assert_eq!(split_href("a.xhtml#b"), ("a.xhtml".into(), Some("b".into())));
    }
}
