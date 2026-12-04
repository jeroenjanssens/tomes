//! Book formats: Quarto, bookdown, Jupyter Book, mdBook, and any other HTML. Each format knows where a book's
//! outline and text are, and what is special about its HTML; the conversion
//! that all formats share is in `html.rs`.

pub mod bookdown;
pub mod css;
pub mod epub;
mod generic;
pub mod highlight;
pub mod html;
mod jupyterbook;
mod man;
pub mod markdown;
mod mdbook;
pub mod quarto;
mod texinfo;

use ego_tree::NodeRef;
use scraper::{node::Element, Html, Node};

pub use html::Conv;

use crate::model::*;
use crate::source::Source;
use highlight::Highlighting;
use html::{clean_blocks, sel, squash, text_of};

/// The cover a book's start page points to: Quarto's cover image, an
/// `img.cover` (bookdown's bs4_book), `og:image`, or a logo (Jupyter Book)
pub fn cover_image(doc: &Html) -> Option<String> {
    for (s, attr) in [
        ("img.quarto-cover-image", "src"),
        ("img.cover", "src"),
        ("meta[property='og:image']", "content"),
        ("meta[name='og:image']", "content"),
        ("img.logo", "src"),
        ("img.sidebar-logo", "src"),
    ] {
        if let Some(v) = doc.select(&sel(s)).next().and_then(|e| e.value().attr(attr)) {
            if !v.trim().is_empty() {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

/// What's the same for every page of a book
#[derive(Clone, Debug, Default)]
pub struct BookInfo {
    pub title: String,
    pub chapters: Vec<Chapter>,
    /// The palette for dark terminal blocks and the one for light ones
    pub palettes: Vec<Palette>,
    pub site_url: Option<String>,
    /// Where to start when it isn't the first page (mdBook's index.html is
    /// a copy of the first chapter)
    pub start: Option<String>,
    /// Every page in reading order, when it isn't the outline's (an EPUB's
    /// spine also has pages without an outline entry)
    pub pages: Vec<String>,
    /// Something to tell the reader when the book opens
    pub note: Option<String>,
}

/// A way books are made (Quarto, bookdown, …)
pub trait Format: Sync {
    fn name(&self) -> &'static str;

    /// How sure we are that a page is in this format (0: not at all)
    fn detect(&self, doc: &Html) -> u8;

    /// Title, outline, palettes, and site URL, from the book's start page.
    /// `source` is for formats with the outline on a page of its own.
    fn book_info(&self, doc: &Html, href: &str, source: &dyn Source) -> BookInfo;

    /// Where the text of a page is
    fn content<'a>(&self, doc: &'a Html) -> Option<NodeRef<'a, Node>>;

    /// The title of a page
    fn title(&self, doc: &Html) -> String {
        for s in ["h1.title", "h1", "title"] {
            if let Some(t) = doc.select(&sel(s)).next() {
                let t = squash(&text_of(*t));
                if !t.is_empty() {
                    return t;
                }
            }
        }
        String::new()
    }

    /// Look at the page before converting it
    fn prepare(&self, _doc: &Html, _conv: &mut Conv) {}

    /// Colors for terminal output that the page brings (quarto-term's)
    fn palettes(&self, _doc: &Html) -> Vec<Palette> {
        Vec::new()
    }

    /// Elements to leave out
    fn skip(&self, _el: &Element) -> bool {
        false
    }

    /// Convert a block element in a special way; `true` when done
    fn block(&self, _conv: &mut Conv, _node: NodeRef<Node>, _el: &Element, _out: &mut Vec<Block>) -> bool {
        false
    }

    /// Convert an inline element in a special way; `true` when done
    #[allow(clippy::too_many_arguments)]
    fn inline(
        &self,
        _conv: &mut Conv,
        _node: NodeRef<Node>,
        _el: &Element,
        _style: Style,
        _link: Option<usize>,
        _pre: bool,
        _out: &mut Vec<Run>,
    ) -> bool {
        false
    }

    /// How code tokens are marked
    fn highlighting(&self) -> Highlighting {
        Highlighting::Pandoc
    }
}

/// Every format, most specific first
pub fn all() -> &'static [&'static dyn Format] {
    &[
        &quarto::Quarto,
        &bookdown::GitBook,
        &bookdown::Bs4Book,
        &jupyterbook::JupyterBook,
        &mdbook::MdBook,
        &man::Man,
        &markdown::Markdown,
        &markdown::Info,
        &texinfo::Texinfo,
        &generic::Generic,
    ]
}

/// The format of a page
pub fn detect(doc: &Html) -> &'static dyn Format {
    let mut best: &'static dyn Format = &generic::Generic;
    let mut score = 0;
    for f in all() {
        let s = f.detect(doc);
        if s > score {
            score = s;
            best = *f;
        }
    }
    best
}

/// A page of a book in a format
pub fn parse_page(href: &str, html: &str, fmt: &dyn Format) -> Page {
    let doc = Html::parse_document(html);
    let mut conv = Conv::new(href, fmt);
    fmt.prepare(&doc, &mut conv);
    let blocks = match fmt.content(&doc) {
        Some(m) => conv.blocks(m),
        None => Vec::new(),
    };
    Page {
        href: href.to_string(),
        title: fmt.title(&doc),
        blocks: clean_blocks(blocks),
        footnotes: conv.footnotes,
        links: conv.links,
        palettes: fmt.palettes(&doc),
        macros: conv.macros,
    }
}
