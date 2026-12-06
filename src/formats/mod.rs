//! Book formats: Quarto, bookdown, Jupyter Book, mdBook, and any other HTML. Each format knows where a book's
//! outline and text are, and what is special about its HTML; the conversion
//! that all formats share is in `html.rs`.

mod arxiv;
pub mod bookdown;
pub mod css;
pub mod epub;
mod feed;
pub mod generic;
pub mod greatdocs;
pub mod highlight;
pub mod html;
mod jupyterbook;
mod man;
pub mod markdown;
pub mod mathml;
mod mdbook;
pub mod pkgdown;
pub mod quarto;
pub mod quartosite;
mod sphinx;
mod texinfo;
pub mod wikipedia;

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
    /// A feed on this site, found in `<link rel="alternate" type="...">`.
    /// Filled in by `book.rs` after the format's `book_info`, not by formats.
    pub site_feed: Option<String>,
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

    /// A web article: its title (shown first if the text doesn't start
    /// with a heading) and who wrote it when (shown under the title)
    fn article(&self, _doc: &Html) -> Option<(String, Option<String>)> {
        None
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

    /// Whether a table with this element and row count should start folded.
    /// True for Wikipedia infoboxes, sidebars, and large tables.
    fn table_collapsed(&self, _el: &Element, _rows: usize) -> bool {
        false
    }

    /// How code tokens are marked
    fn highlighting(&self) -> Highlighting {
        Highlighting::Pandoc
    }

    /// The relative path from `page` to the site root, when `page` is not at
    /// the root (e.g. `"../"` for a page one directory deep). Return `None`
    /// when already at the root or when this format doesn't have a known root.
    /// Used by `Book::open` to re-root a source opened on a deep page so that
    /// the whole site's outline is available.
    fn site_root(&self, _doc: &Html, _page: &str) -> Option<String> {
        None
    }
}

/// Every format, most specific first
pub fn all() -> &'static [&'static dyn Format] {
    &[
        &pkgdown::Pkgdown,
        &greatdocs::GreatDocs,
        &quartosite::QuartoSite,
        &quarto::Quarto,
        &bookdown::GitBook,
        &bookdown::Bs4Book,
        &jupyterbook::JupyterBook,
        &mdbook::MdBook,
        &man::Man,
        &markdown::Markdown,
        &markdown::Info,
        &texinfo::Texinfo,
        &sphinx::Sphinx,
        &sphinx::MkDocs,
        &feed::Feed,
        &wikipedia::Wikipedia,
        &arxiv::Arxiv,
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

/// Detect the base direction of a page from its `<html>` element.
///
/// Priority:
/// 1. `dir="rtl"` on `<html>` or `<body>`
/// 2. `lang` attribute naming an RTL language (ar, he, fa, ur, yi, ps, sd,
///    ug, dv)
/// 3. First strong character in the page's text (Unicode P2/P3)
pub fn page_direction(doc: &Html) -> Direction {
    // Check <html dir="…"> and <body dir="…">
    for sel_str in ["html", "body"] {
        if let Some(el) = doc.select(&sel(sel_str)).next() {
            if let Some(dir) = el.value().attr("dir") {
                match dir.trim().to_ascii_lowercase().as_str() {
                    "rtl" => return Direction::Rtl,
                    "ltr" => return Direction::Ltr,
                    _ => {}
                }
            }
        }
    }
    // Check lang attribute for known RTL languages
    if let Some(html_el) = doc.select(&sel("html")).next() {
        if let Some(lang) = html_el.value().attr("lang") {
            let tag = lang.split('-').next().unwrap_or(lang).to_ascii_lowercase();
            if RTL_LANG_TAGS.contains(&tag.as_str()) {
                return Direction::Rtl;
            }
        }
    }
    // Fall back to first strong character in the body text
    if let Some(body) = doc.select(&sel("body")).next() {
        let text = text_of(*body);
        return crate::bidi::first_strong_direction(&text);
    }
    Direction::Ltr
}

/// BCP 47 primary language subtags whose default direction is RTL.
const RTL_LANG_TAGS: &[&str] = &[
    "ar",  // Arabic
    "he",  // Hebrew
    "fa",  // Persian / Farsi
    "ur",  // Urdu
    "yi",  // Yiddish
    "ps",  // Pashto
    "sd",  // Sindhi
    "ug",  // Uyghur
    "dv",  // Divehi / Maldivian
    "ku",  // Kurdish (Sorani)
    "prs", // Dari Persian (sometimes "prs")
];

/// A page of a book in a format
pub fn parse_page(href: &str, html: &str, fmt: &dyn Format) -> Page {
    let doc = Html::parse_document(html);
    let mut conv = Conv::new(href, fmt);
    fmt.prepare(&doc, &mut conv);
    let mut blocks = match fmt.content(&doc) {
        Some(m) => conv.blocks(m),
        None => Vec::new(),
    };
    if let Some((title, by)) = fmt.article(&doc) {
        // The title first, unless the text starts with a heading; the byline
        // after it
        let first = blocks.iter().position(|b| !matches!(b, Block::Anchor(_)));
        let mut at = match first {
            Some(i) if matches!(blocks[i], Block::Heading { .. }) => i + 1,
            _ => 0,
        };
        if at == 0 && !title.is_empty() {
            let runs = vec![Run { text: title, style: Style::default(), link: None }];
            blocks.insert(0, Block::Heading { level: 1, number: None, runs, id: None });
            at = 1;
        }
        if let Some(by) = by {
            let style = Style { dim: true, ..Default::default() };
            blocks.insert(at, Block::Para(vec![Run { text: by, style, link: None }]));
        }
    }
    let dir = page_direction(&doc);
    Page {
        href: href.to_string(),
        title: fmt.title(&doc),
        blocks: clean_blocks(blocks),
        footnotes: conv.footnotes,
        links: conv.links,
        palettes: fmt.palettes(&doc),
        macros: conv.macros,
        dir,
    }
}
