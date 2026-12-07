//! A book: its outline and its pages, parsed on demand or in the background.

use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use anyhow::{bail, Result};

use crate::model::{Chapter, Page};
use scraper::Html;

use crate::formats::{self, BookInfo, Format};
use crate::source::Source;

pub struct Book {
    pub source: Arc<dyn Source>,
    start: String,
    /// How the book is made (Quarto, bookdown, …)
    pub format: &'static dyn Format,
    pub info: BookInfo,
    /// Pages in reading order (the outline without part headings)
    pub order: Vec<String>,
    pub parsed: HashMap<String, Arc<Page>>,
}

impl Book {
    pub fn open(source: Arc<dyn Source>) -> Result<Book> {
        Self::open_following(source, 0)
    }

    /// Open a book, following a web page that redirects elsewhere (a few
    /// times at most)
    fn open_following(source: Arc<dyn Source>, hops: u8) -> Result<Book> {
        let mut start = source.start();
        let Some(html) = source.read(&start) else {
            bail!("can't read {start} from {}", source.key());
        };
        let mut html = String::from_utf8_lossy(&html).to_string();
        let mut doc = Html::parse_document(&html);
        // A feed: as one
        if hops < 3 && crate::feed::looks_like(html.as_bytes()) {
            if let Some(url) = source.web_url(&start).filter(|u| u.starts_with("http")) {
                let url = url.strip_suffix("/index.html").unwrap_or(&url).to_string();
                return Self::open_following(
                    crate::address::Address::Feed(url.clone()).open(&Default::default())?,
                    hops + 1,
                );
            }
        }
        // A web page that sends you to another address
        // (one within the book is the next case's)
        if hops < 3 && formats::html::redirect(&doc).is_none() {
            if let Some(url) = source.web_url(&start).and_then(|here| {
                let to = formats::html::redirect_anywhere(&doc, &html)?;
                let to = url_join(&here, &to);
                (to != here && to.starts_with("http")).then_some(to)
            }) {
                return Self::open_following(crate::source::open_location(&url)?, hops + 1);
            }
        }
        // A start page that only redirects (Jupyter Book's index.html)
        if let Some(to) = formats::html::redirect(&doc) {
            let to = formats::html::resolve_path(&start, &to);
            let to = to.split('#').next().unwrap_or("").to_string();
            if let Some(h) = source.read(&to) {
                start = to;
                html = String::from_utf8_lossy(&h).to_string();
                doc = Html::parse_document(&html);
            }
        }
        let format: &'static dyn Format = if source.is_epub() {
            if formats::epub::package(source.as_ref()).is_some_and(|p| p.pandoc) {
                &formats::epub::PANDOC
            } else {
                &formats::epub::OTHER
            }
        } else {
            formats::detect(&doc)
        };
        // A site format may know the site root; if the source was opened on a
        // deep page (e.g. `https://pkg.r-lib.org/reference/fun.html`), re-open
        // from the root so the whole outline is available.
        if hops < 5 && !source.is_epub() {
            if let Some(rel) = format.site_root(&doc, &start) {
                let new_source: Option<Arc<dyn Source>> = if let Some(web_url) = source.web_url(&start) {
                    // Web: resolve the relative offset to get the new base URL
                    let new_base = url_join(&web_url, &rel);
                    let new_base = if new_base.ends_with('/') { new_base.clone() } else { new_base + "/" };
                    if new_base != source.key() {
                        // Start page relative to new root (strip new_base from full URL)
                        let new_start = web_url.strip_prefix(&new_base).unwrap_or(&start).to_string();
                        Some(Arc::new(crate::source::UrlSource::rooted(&new_base, &new_start)))
                    } else {
                        None
                    }
                } else if let Some(page_path) = source.local_path(&start) {
                    // Local dir: resolve the filesystem path
                    let page_dir = page_path.parent().unwrap_or(&page_path);
                    let new_root = {
                        let mut p = page_dir.to_path_buf();
                        for seg in rel.split('/') {
                            match seg {
                                "" | "." => {}
                                ".." => {
                                    p.pop();
                                }
                                s => p.push(s),
                            }
                        }
                        p
                    };
                    let old_root = std::path::PathBuf::from(source.key());
                    let new_root_canon = new_root.canonicalize().unwrap_or(new_root);
                    let old_root_canon = old_root.canonicalize().unwrap_or(old_root);
                    if new_root_canon != old_root_canon {
                        let new_start = page_path
                            .strip_prefix(&new_root_canon)
                            .ok()
                            .map(|p| p.to_string_lossy().to_string())
                            .unwrap_or(start.clone());
                        Some(Arc::new(crate::source::DirSource::rooted(new_root_canon, new_start)))
                    } else {
                        None
                    }
                } else {
                    None
                };
                if let Some(ns) = new_source {
                    return Self::open_following(ns, hops + 1);
                }
            }
        }
        let mut info = format.book_info(&doc, &start, source.as_ref());
        // Detect a feed linked from this page (only for web pages, not EPUBs)
        if !source.is_epub() && info.site_feed.is_none() {
            let base = source.web_url(&start);
            info.site_feed = formats::html::site_feed_url(&doc, base.as_deref());
        }
        drop(doc);
        if let Some(to) = info.start.take().filter(|to| *to != start) {
            if let Some(h) = source.read(&to) {
                start = to;
                html = String::from_utf8_lossy(&h).to_string();
            }
        }
        if info.chapters.iter().all(|c| c.is_part) {
            info.chapters = vec![Chapter {
                href: start.clone(),
                number: None,
                title: info.title.clone(),
                is_part: false,
                depth: 0,
                anchor: None,
            }];
        }
        // The pages in reading order, each once (entries can share a page);
        // an EPUB's spine has them all, also those without an entry
        let mut order: Vec<String> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let outline = info.chapters.iter().filter(|c| !c.is_part).map(|c| &c.href);
        for href in info.pages.iter().chain(outline) {
            if seen.insert(href.clone()) {
                order.push(href.clone());
            }
        }
        // If the source can build the page model directly, prefer that; the
        // HTML read above is still used for `book_info` / format detection.
        let page = source.page(&start).unwrap_or_else(|| formats::parse_page(&start, &html, format)).link_addresses();
        let mut book = Book { source, start: start.clone(), format, info, order, parsed: HashMap::new() };
        book.add_palettes(&page);
        book.parsed.insert(start, Arc::new(page));
        Ok(book)
    }

    /// The first page (after a redirect)
    pub fn start(&self) -> String {
        self.start.clone()
    }

    pub fn page(&mut self, href: &str) -> Option<Arc<Page>> {
        if let Some(p) = self.parsed.get(href) {
            return Some(p.clone());
        }
        // Try the source's native model page first (no HTML round-trip)
        if let Some(p) = self.source.page(href) {
            let p = Arc::new(p.link_addresses());
            self.add_palettes(&p);
            self.parsed.insert(href.to_string(), p.clone());
            return Some(p);
        }
        let html = self.source.read(href)?;
        let page = Arc::new(formats::parse_page(href, &String::from_utf8_lossy(&html), self.format).link_addresses());
        self.add_palettes(&page);
        self.parsed.insert(href.to_string(), page.clone());
        Some(page)
    }

    /// Parse every page on a background thread
    /// quarto-term writes its palettes only on pages with terminal output;
    /// returns whether this page brought the first ones
    pub fn add_palettes(&mut self, page: &Page) -> bool {
        if self.info.palettes.is_empty() && !page.palettes.is_empty() {
            self.info.palettes = page.palettes.clone();
            return true;
        }
        false
    }

    pub fn load_all<T: Send + 'static>(&self, tx: Sender<T>, wrap: impl Fn(Arc<Page>) -> T + Send + 'static) {
        // Every page, also from the web (on this thread: search, the outline,
        // and reading offline later need them); not where there are too many
        // (man, tldr: `preload`)
        let todo: Vec<String> =
            self.order.iter().filter(|h| !self.parsed.contains_key(*h) && self.source.preload(h)).cloned().collect();
        let source = self.source.clone();
        let format = self.format;
        std::thread::spawn(move || {
            for href in todo {
                // Native model page first; fall back to HTML
                let page = if let Some(p) = source.page(&href) {
                    Arc::new(p.link_addresses())
                } else if let Some(html) = source.read(&href) {
                    Arc::new(formats::parse_page(&href, &String::from_utf8_lossy(&html), format).link_addresses())
                } else {
                    continue;
                };
                if tx.send(wrap(page)).is_err() {
                    break;
                }
            }
        });
    }

    pub fn load_all_now(&mut self) {
        for h in self.order.clone() {
            if self.source.preload(&h) {
                self.page(&h);
            }
        }
    }

    /// The outline in reading order, without parts: entries can be on the
    /// same page (with an anchor)
    pub fn entries(&self) -> Vec<&Chapter> {
        self.info.chapters.iter().filter(|c| !c.is_part).collect()
    }

    pub fn chapter(&self, href: &str) -> Option<&Chapter> {
        self.info.chapters.iter().find(|c| c.href == href)
    }

    pub fn index_of(&self, href: &str) -> Option<usize> {
        self.order.iter().position(|h| h == href)
    }

    pub fn label(&self, href: &str) -> String {
        match self.chapter(href) {
            Some(c) => match &c.number {
                Some(n) => format!("{n}  {}", c.title),
                None => c.title.clone(),
            },
            None => self.parsed.get(href).map(|p| p.title.clone()).unwrap_or_else(|| href.to_string()),
        }
    }

    /// The appendix with the command-line tools (DSatCL)
    pub fn tools_page(&self) -> Option<String> {
        self.order.iter().find(|h| is_tools_page(h)).cloned()
    }

    /// The section about a tool: (page, anchor)
    pub fn tool(&mut self, name: &str) -> Option<(String, String)> {
        let href = self.tools_page()?;
        let page = self.page(&href)?;
        let lay = crate::search::flat_layout(&page);
        let name = name.trim().to_lowercase();
        let h = lay
            .headings
            .iter()
            .find(|h| h.level == 2 && h.title.to_lowercase() == name)
            .or_else(|| lay.headings.iter().find(|h| h.level == 2 && h.title.to_lowercase().starts_with(&name)))
            .or_else(|| lay.headings.iter().find(|h| h.level == 2 && h.title.to_lowercase().contains(&name)))?;
        Some((href, h.id.clone()?))
    }

    /// A chapter by number ("5"), file name, or part of its title
    pub fn find(&self, query: &str) -> Option<String> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return None;
        }
        let pages = self.info.chapters.iter().filter(|c| !c.is_part);
        if let Some(c) = pages.clone().find(|c| c.number.as_deref().map(|n| n.to_lowercase()) == Some(q.clone())) {
            return Some(c.href.clone());
        }
        if let Some(c) =
            pages.clone().find(|c| c.href.to_lowercase() == q || c.href.to_lowercase() == format!("{q}.html"))
        {
            return Some(c.href.clone());
        }
        pages
            .clone()
            .find(|c| c.title.to_lowercase().contains(&q) || c.href.to_lowercase().contains(&q))
            .map(|c| c.href.clone())
    }
}

pub fn is_tools_page(href: &str) -> bool {
    href.contains("list-of-command-line-tools")
}

/// A link on a web page as a full URL: `https://a.org/x/y.html` and
/// `../z/` is `https://a.org/z/`
pub fn url_join(here: &str, to: &str) -> String {
    if to.contains("://") {
        return to.to_string();
    }
    let (scheme, rest) = here.split_once("://").unwrap_or(("https", here));
    let host = rest.split('/').next().unwrap_or(rest);
    if let Some(abs) = to.strip_prefix('/') {
        return format!("{scheme}://{host}/{abs}");
    }
    let dir = here.rsplit_once('/').map(|(d, _)| d).unwrap_or(here);
    let mut parts: Vec<&str> = dir.split('/').collect();
    for p in to.split('/') {
        match p {
            ".." if parts.len() > 3 => {
                parts.pop();
            }
            "." | ".." => {}
            p => parts.push(p),
        }
    }
    parts.join("/")
}
