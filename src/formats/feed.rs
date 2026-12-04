//! Feeds (`feed.rs` makes their pages): the start page lists the items, an
//! item's page is the feed's text of it, and its full article is a web page
//! read in reader mode.

use ego_tree::NodeRef;
use scraper::node::Element;
use scraper::{Html, Node};

use super::generic::Generic;
use super::html::sel;
use super::{BookInfo, Format};
use crate::source::Source;

pub struct Feed;

impl Format for Feed {
    fn name(&self) -> &'static str {
        "Feed"
    }

    fn detect(&self, doc: &Html) -> u8 {
        let made = doc.select(&sel("meta[name=generator]")).any(|m| m.value().attr("content") == Some("tomes feed"));
        if made {
            100
        } else {
            0
        }
    }

    fn book_info(&self, doc: &Html, href: &str, _source: &dyn Source) -> BookInfo {
        super::markdown::book_info(doc, href)
    }

    fn content<'a>(&self, doc: &'a Html) -> Option<NodeRef<'a, Node>> {
        // A full article: the web page in reader mode
        doc.select(&sel("main#tomes-feed")).next().map(|m| *m).or_else(|| Generic.content(doc))
    }

    fn title(&self, doc: &Html) -> String {
        Generic.title(doc)
    }

    fn article(&self, doc: &Html) -> Option<(String, Option<String>)> {
        // The start page has its own heading
        if doc.select(&sel("nav#tomes-files")).next().is_some() {
            return None;
        }
        Generic.article(doc)
    }

    fn skip(&self, el: &Element) -> bool {
        Generic.skip(el)
    }

    fn highlighting(&self) -> super::highlight::Highlighting {
        super::highlight::Highlighting::None
    }
}
