//! Great Docs: a Quarto website with `gd-` assets and a structured layout
//! (home page, user guide with a sidebar, reference, changelog). Detected
//! ahead of plain Quarto websites by the `meta[name^="gd-"]` marker.

use std::collections::HashSet;

use ego_tree::NodeRef;
use scraper::{node::Element, Html, Node};

use super::html::*;
use super::quartosite::{quarto_offset, quartodoc_reference_chapters, QuartoSite};
use super::{BookInfo, Format};
use crate::model::*;
use crate::source::Source;

pub struct GreatDocs;

impl Format for GreatDocs {
    fn name(&self) -> &'static str {
        "Great Docs"
    }

    fn detect(&self, doc: &Html) -> u8 {
        // `meta[name^="gd-"]` is the reliable Great Docs marker.
        if doc.select(&sel("meta[name^='gd-']")).next().is_some() {
            return 100;
        }
        // `gd-` scripts or stylesheets also work (the homepage has these before
        // any gd meta is added).
        if doc.select(&sel("script[src*='gd-'], link[href*='gd-']")).next().is_some() {
            return 90;
        }
        0
    }

    fn book_info(&self, doc: &Html, href: &str, source: &dyn Source) -> BookInfo {
        great_docs_book_info(doc, href, source)
    }

    fn content<'a>(&self, doc: &'a Html) -> Option<NodeRef<'a, Node>> {
        QuartoSite.content(doc)
    }

    fn prepare(&self, doc: &Html, conv: &mut Conv) {
        QuartoSite.prepare(doc, conv)
    }

    fn palettes(&self, doc: &Html) -> Vec<Palette> {
        QuartoSite.palettes(doc)
    }

    fn skip(&self, el: &Element) -> bool {
        QuartoSite.skip(el)
    }

    fn block(&self, conv: &mut Conv, node: NodeRef<Node>, el: &Element, out: &mut Vec<Block>) -> bool {
        QuartoSite.block(conv, node, el, out)
    }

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
        QuartoSite.inline(conv, node, el, style, link, pre, out)
    }

    fn highlighting(&self) -> super::highlight::Highlighting {
        QuartoSite.highlighting()
    }

    fn site_root(&self, doc: &Html, page: &str) -> Option<String> {
        quarto_offset(doc).or_else(|| great_docs_root_from_assets(doc, page))
    }
}

// ─── book_info ───────────────────────────────────────────────────────────────

fn great_docs_book_info(doc: &Html, page_href: &str, source: &dyn Source) -> BookInfo {
    let mut info = BookInfo::default();

    // Title from navbar brand
    if let Some(t) = doc.select(&sel("nav.navbar .navbar-title")).next() {
        info.title = squash(&text_of(*t));
    }
    if info.title.is_empty() {
        if let Some(t) = doc.select(&sel(".navbar-brand")).next() {
            info.title = squash(&text_of(*t));
        }
    }
    if info.title.is_empty() {
        if let Some(t) = doc.select(&sel("title")).next() {
            info.title = squash(&text_of(*t));
        }
    }

    let mut seen: HashSet<String> = HashSet::new();

    // The site root prefix: "" at root, "sub/" one level deep, etc.
    // Uses quarto:offset (e.g. "../" from user-guide/page.html → root_prefix = "").
    let root_prefix = root_prefix_from_offset(doc, page_href);

    // 1. Home page
    let home = format!("{root_prefix}index.html");
    seen.insert(home.clone());
    info.chapters.push(Chapter {
        href: home,
        number: None,
        title: "Home".to_string(),
        is_part: false,
        depth: 0,
        anchor: None,
    });

    // 2. Collect navbar links in order. The navbar is the same on every page, so this
    //    gives a consistent outline regardless of which page is currently open.
    let mut navbar_links: Vec<(String, String)> = Vec::new();
    for a in doc.select(&sel("nav.navbar a.nav-link")) {
        let href_str = a.value().attr("href").unwrap_or("");
        if href_str.contains("://") || href_str.starts_with('#') || href_str.is_empty() {
            continue;
        }
        let resolved = resolve_path(page_href, href_str);
        let resolved = resolved.split('#').next().unwrap_or("").to_string();
        if resolved.is_empty() {
            continue;
        }
        let title = squash(&text_of(*a));
        if !title.is_empty() {
            navbar_links.push((resolved, title));
        }
    }

    // 3. For each navbar section: fetch its page and extract its sidebar.
    //    Use the navbar link's title (not the sidebar's aria-label) as the section name.
    //    This keeps the outline in navbar order and uses consistent labels from any page.
    for (section_href, section_title) in &navbar_links {
        if seen.contains(section_href) {
            continue;
        }

        // If the current page IS the section's landing page, reuse doc directly.
        // Otherwise fetch from source.
        let parsed_opt: Option<Html> = if section_href == page_href {
            None
        } else {
            source
                .read(section_href)
                .or_else(|| {
                    let dir = section_href
                        .rsplit('/')
                        .skip(1)
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect::<Vec<_>>()
                        .join("/");
                    if !dir.is_empty() {
                        source.read(&format!("{dir}/index.html"))
                    } else {
                        None
                    }
                })
                .map(|r| Html::parse_document(&String::from_utf8_lossy(&r)))
        };

        let sdoc: &Html = match &parsed_opt {
            Some(p) => p,
            None if section_href == page_href => doc,
            None => {
                // Couldn't read the section page; add as a plain page
                if seen.insert(section_href.clone()) {
                    info.chapters.push(Chapter {
                        href: section_href.clone(),
                        number: None,
                        title: section_title.clone(),
                        is_part: false,
                        depth: 0,
                        anchor: None,
                    });
                }
                continue;
            }
        };

        if let Some(nav) = sdoc.select(&sel("#quarto-sidebar")).next() {
            let children = super::quartosite::sidebar_chapters_pub(*nav, section_href, 1, &mut seen);
            if !children.is_empty() {
                seen.insert(section_href.clone());
                info.chapters.push(Chapter {
                    href: section_href.clone(),
                    number: None,
                    title: section_title.clone(),
                    is_part: false,
                    depth: 0,
                    anchor: None,
                });
                info.chapters.extend(children);
                continue;
            }
        }
        // No sidebar: add as a plain page
        if seen.insert(section_href.clone()) {
            info.chapters.push(Chapter {
                href: section_href.clone(),
                number: None,
                title: section_title.clone(),
                is_part: false,
                depth: 0,
                anchor: None,
            });
        }
    }

    // 4. quartodoc reference — fallback for sites where reference/index.html is not
    //    a navbar link (e.g. a Quarto website with quartodoc embedded but no nav entry).
    let ref_index = format!("{root_prefix}reference/index.html");
    if !seen.contains(&ref_index) {
        if let Some(raw) = source.read(&ref_index) {
            let ref_doc = Html::parse_document(&String::from_utf8_lossy(&raw));
            let ref_chapters = quartodoc_reference_chapters(&ref_doc, &ref_index, &mut seen);
            if !ref_chapters.is_empty() {
                seen.insert(ref_index.clone());
                info.chapters.push(Chapter {
                    href: ref_index,
                    number: None,
                    title: "Reference".to_string(),
                    is_part: false,
                    depth: 0,
                    anchor: None,
                });
                info.chapters.extend(ref_chapters);
            }
        }
    }

    // 5. Changelog — fallback for sites where changelog.html is not a navbar link.
    let changelog = format!("{root_prefix}changelog.html");
    if !seen.contains(&changelog) && source.read(&changelog).is_some() && seen.insert(changelog.clone()) {
        info.chapters.push(Chapter {
            href: changelog,
            number: None,
            title: "Changelog".to_string(),
            is_part: false,
            depth: 0,
            anchor: None,
        });
    }

    for style in doc.select(&sel("style")) {
        let css = text_of(*style);
        info.palettes.extend(super::quarto::parse_palettes(&css));
    }
    info.site_url = og_site_url(doc);
    info
}

/// The site root prefix: "" for a root-level page, "sub/" for one level deep, etc.
/// Uses `quarto:offset` (the relative path from the current page to the site root).
/// E.g. page `user-guide/page.html` with offset `"../"` → root prefix `""`.
fn root_prefix_from_offset(doc: &Html, page_href: &str) -> String {
    let offset = quarto_offset(doc).unwrap_or_default();
    if offset.is_empty() {
        return String::new();
    }
    // Apply the offset to the page's directory to get the root path.
    let page_dir = if let Some(i) = page_href.rfind('/') { &page_href[..i + 1] } else { "" };
    let combined = format!("{page_dir}{offset}");
    let mut parts: Vec<&str> = Vec::new();
    for seg in combined.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!("{}/", parts.join("/"))
    }
}

/// Try to infer the site root from gd- asset paths.
/// E.g. a page at `user-guide/installation.html` with
/// `<script src="../gd-lightbox.js">` → root is `"../"`.
fn great_docs_root_from_assets(doc: &Html, _page: &str) -> Option<String> {
    for src in doc
        .select(&sel("script[src*='gd-'], link[href*='gd-']"))
        .filter_map(|e| e.value().attr("src").or_else(|| e.value().attr("href")))
    {
        if let Some(prefix) = src.split("gd-").next() {
            let p = prefix.trim_start_matches("./");
            if !p.is_empty() && p != "./" {
                return Some(p.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(html: &str) -> Html {
        Html::parse_document(html)
    }

    fn great_docs_html() -> String {
        r#"<!DOCTYPE html><html><head>
<meta name="generator" content="quarto-1.0">
<meta name="gd-navbar-style" data-preset="mint">
<meta name="quarto:offset" content="./">
</head><body class="gd-homepage">
<nav class="navbar">
  <a class="navbar-brand" href="index.html"><span class="navbar-title">My Docs</span></a>
  <ul class="navbar-nav">
    <li><a class="nav-link" href="user-guide/installation.html">User guide</a></li>
    <li><a class="nav-link" href="changelog.html">Changelog</a></li>
  </ul>
</nav>
<main id="quarto-document-content">
  <h1>Welcome</h1>
  <p>This is the home page.</p>
</main>
</body></html>"#
            .to_string()
    }

    #[test]
    fn detect_great_docs() {
        let doc = parse(&great_docs_html());
        assert_eq!(GreatDocs.detect(&doc), 100, "GreatDocs detects gd-meta");
    }

    #[test]
    fn detect_by_gd_script() {
        let html = r#"<!DOCTYPE html><html><head>
<meta name="generator" content="quarto-1.0">
<script src="./gd-lightbox.js"></script>
</head><body></body></html>"#;
        let doc = parse(html);
        assert_eq!(GreatDocs.detect(&doc), 90, "GreatDocs detects gd- script");
    }

    #[test]
    fn does_not_detect_plain_quarto() {
        let html = r#"<!DOCTYPE html><html><head>
<meta name="generator" content="quarto-1.0">
</head><body><main id="quarto-document-content"></main></body></html>"#;
        let doc = parse(html);
        assert_eq!(GreatDocs.detect(&doc), 0, "GreatDocs does not detect plain Quarto");
    }
}
