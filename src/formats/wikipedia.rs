//! Wikipedia's articles (`wikipedia.rs` makes their pages): the article,
//! without the boxes that link to other articles, the "edit" links, and
//! the notices about the article itself.

use ego_tree::NodeRef;
use scraper::node::Element;
use scraper::{Html, Node};

use super::html::{has_class, sel, squash, text_of};
use super::{BookInfo, Format};
use crate::model::Chapter;
use crate::source::Source;

pub struct Wikipedia;

/// What isn't the article
const SKIP: &[&str] = &[
    "navbox",
    "navbox-styles",
    "vertical-navbox",
    "mw-editsection",
    "noprint",
    "metadata",
    "ambox",
    "sistersitebox",
    "mw-empty-elt",
    "shortdescription",
    "portalbox",
    "authority-control",
];

impl Format for Wikipedia {
    fn name(&self) -> &'static str {
        "Wikipedia"
    }

    fn detect(&self, doc: &Html) -> u8 {
        let made =
            doc.select(&sel("meta[name=generator]")).any(|m| m.value().attr("content") == Some("tomes wikipedia"));
        if made {
            100
        } else {
            0
        }
    }

    fn book_info(&self, doc: &Html, href: &str, _source: &dyn Source) -> BookInfo {
        let title = self.title(doc);
        BookInfo {
            title: "Wikipedia".into(),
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
        doc.select(&sel("main")).next().map(|m| *m)
    }

    fn title(&self, doc: &Html) -> String {
        doc.select(&sel("title")).next().map(|t| squash(&text_of(*t))).unwrap_or_default()
    }

    fn article(&self, doc: &Html) -> Option<(String, Option<String>)> {
        Some((self.title(doc), Some("Wikipedia".into())))
    }

    fn skip(&self, el: &Element) -> bool {
        matches!(el.name(), "style" | "link" | "script")
            || SKIP.iter().any(|c| has_class(el, c))
            || el.attr("role") == Some("navigation")
    }

    fn table_collapsed(&self, el: &Element, rows: usize) -> bool {
        // Always fold infoboxes, sidebars, and navigation-style tables
        let class_fold = ["infobox", "sidebar", "vertical-navbox", "mw-collapsible"];
        if class_fold.iter().any(|c| has_class(el, c)) {
            return true;
        }
        // Fold large tables (body rows only; header excluded from count)
        rows > 8
    }
}
