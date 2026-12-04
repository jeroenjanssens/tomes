//! arXiv papers (`arxiv.rs` makes their pages): the abstract, and the
//! paper's HTML version from LaTeXML, with its equations as math.

use ego_tree::NodeRef;
use scraper::node::Element;
use scraper::{Html, Node};

use super::generic::Generic;
use super::html::{has_class, sel, Conv};
use super::{BookInfo, Format};
use crate::model::Block;
use crate::source::Source;

pub struct Arxiv;

impl Format for Arxiv {
    fn name(&self) -> &'static str {
        "arXiv"
    }

    fn detect(&self, doc: &Html) -> u8 {
        let made = doc.select(&sel("meta[name=generator]")).any(|m| m.value().attr("content") == Some("tomes arxiv"));
        if made {
            100
        } else {
            0
        }
    }

    fn book_info(&self, doc: &Html, href: &str, _source: &dyn Source) -> BookInfo {
        let mut info = super::markdown::book_info(doc, href);
        info.title = Generic.title(doc);
        info
    }

    fn content<'a>(&self, doc: &'a Html) -> Option<NodeRef<'a, Node>> {
        doc.select(&sel("main")).next().map(|m| *m)
    }

    fn title(&self, doc: &Html) -> String {
        Generic.title(doc)
    }

    fn article(&self, doc: &Html) -> Option<(String, Option<String>)> {
        Generic.article(doc)
    }

    fn skip(&self, el: &Element) -> bool {
        Generic.skip(el) || has_class(el, "ltx_page_footer") || has_class(el, "ltx_role_institutetext")
    }

    fn block(&self, _conv: &mut Conv, node: NodeRef<Node>, el: &Element, out: &mut Vec<Block>) -> bool {
        // An equation (LaTeXML lays them out as tables): its math, as display
        // math, one after the other
        if el.name() == "table" && el.classes().any(|c| c.starts_with("ltx_equation")) {
            for n in node.descendants() {
                if let Some(e) = n.value().as_element() {
                    if e.name() == "math" {
                        if let Some(tex) = super::html::mathml_tex(n, e) {
                            out.push(Block::Math(tex));
                        }
                    }
                }
            }
            return true;
        }
        false
    }

    fn highlighting(&self) -> super::highlight::Highlighting {
        super::highlight::Highlighting::None
    }
}
