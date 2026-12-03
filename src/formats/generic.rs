//! Any other HTML: the main content of a page, as one page. Also the base for
//! formats that are close to it.

use ego_tree::NodeRef;
use scraper::{Html, Node};

use super::html::{sel, squash, text_of};
use super::{BookInfo, Format};
use crate::model::Chapter;
use crate::source::Source;

pub struct Generic;

impl Format for Generic {
    fn name(&self) -> &'static str {
        "HTML"
    }

    fn detect(&self, _doc: &Html) -> u8 {
        1
    }

    fn book_info(&self, doc: &Html, href: &str, _source: &dyn Source) -> BookInfo {
        let title = doc.select(&sel("title")).next().map(|t| squash(&text_of(*t))).unwrap_or_default();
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
        ["main", "article", "[role=main]", "body"].iter().find_map(|s| doc.select(&sel(s)).next()).map(|m| *m)
    }
}
