//! Free ebook catalogs to search from the library: Project Gutenberg (its
//! OPDS search) and Standard Ebooks (its search page; its OPDS feed is for
//! patrons). A result is an entry whose URL is the EPUB, which tomes
//! downloads into its cache when you open it.

use crate::library::{Entry, Kind};

fn entry(title: String, authors: Vec<String>, url: String, cover: Option<String>, publisher: &str) -> Entry {
    Entry {
        title,
        edition: None,
        authors,
        publisher: Some(publisher.to_string()),
        year: None,
        url,
        format: Some(Kind::Epub),
        topics: Vec::new(),
        language: None,
        license: None,
        cover,
        description: None,
        full_text: None,
        max_items: None,
        ignore: Vec::new(),
        mine: false,
        pkg_doc: false,
    }
}

fn encode(q: &str) -> String {
    q.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            b' ' => "+".to_string(),
            b => format!("%{b:02X}"),
        })
        .collect()
}

/// Both catalogs, searched at the same time; Standard Ebooks' (fewer, and
/// carefully made) first. Skips a catalog when its source is off.
pub fn search(query: &str) -> Vec<Entry> {
    use crate::config::{enabled, Service};
    let do_se = enabled(Service::StandardEbooks);
    let do_pg = enabled(Service::Gutenberg);
    let q = query.to_string();
    let se = std::thread::spawn(move || if do_se { standard_ebooks(&q) } else { Vec::new() });
    let pg = if do_pg { gutenberg(query) } else { Vec::new() };
    let mut out = se.join().unwrap_or_default();
    out.extend(pg);
    out
}

pub fn standard_ebooks(query: &str) -> Vec<Entry> {
    let url = format!("https://standardebooks.org/ebooks?query={}&per-page=24", encode(query));
    crate::source::http_get(&url).map(|d| parse_standard_ebooks(&String::from_utf8_lossy(&d))).unwrap_or_default()
}

/// Standard Ebooks' search page: `<li typeof="schema:Book" about="/ebooks/mary-shelley/frankenstein">`
pub fn parse_standard_ebooks(html: &str) -> Vec<Entry> {
    use scraper::{Html, Selector};
    let sel = |s: &str| Selector::parse(s).expect("a selector");
    let doc = Html::parse_document(html);
    let mut out = Vec::new();
    for li in doc.select(&sel("li[typeof=\"schema:Book\"]")) {
        let Some(about) = li.value().attr("about") else { continue };
        let Some(slug) = about.strip_prefix("/ebooks/") else { continue };
        let text = |s: &str| {
            li.select(&sel(s))
                .map(|e| e.text().collect::<String>().trim().to_string())
                .filter(|t| !t.is_empty())
                .collect::<Vec<_>>()
        };
        let Some(title) = text("[property=\"schema:name\"]").into_iter().next() else { continue };
        let authors = text(".author [property=\"schema:name\"]");
        let cover = li.select(&sel("img")).next().and_then(|i| i.value().attr("src")).map(|s| {
            if s.starts_with('/') {
                format!("https://standardebooks.org{s}")
            } else {
                s.to_string()
            }
        });
        let url = format!("https://standardebooks.org{about}/downloads/{}.epub", slug.replace('/', "_"));
        out.push(entry(title, authors, url, cover, "Standard Ebooks"));
    }
    out
}

pub fn gutenberg(query: &str) -> Vec<Entry> {
    let url = format!("https://www.gutenberg.org/ebooks/search.opds/?query={}", encode(query));
    crate::source::http_get(&url).map(|d| parse_gutenberg(&String::from_utf8_lossy(&d))).unwrap_or_default()
}

/// Project Gutenberg's OPDS search: an Atom feed, an entry per book (with
/// its number in the links), and some entries that aren't books (sorting)
pub fn parse_gutenberg(xml: &str) -> Vec<Entry> {
    let Ok(doc) = roxmltree::Document::parse(xml) else { return Vec::new() };
    let number = regex::Regex::new(r"/ebooks/(\d+)").expect("a regex");
    let mut out = Vec::new();
    for e in doc.descendants().filter(|n| n.has_tag_name("entry")) {
        let text = |name: &str| {
            e.children()
                .find(|c| c.tag_name().name() == name)
                .map(|c| {
                    c.descendants()
                        .filter(|t| t.is_text())
                        .filter_map(|t| t.text())
                        .collect::<String>()
                        .trim()
                        .to_string()
                })
                .filter(|t| !t.is_empty())
        };
        // The book's number, from its id or its links
        let mut places: Vec<String> = text("id").into_iter().collect();
        places.extend(
            e.children()
                .filter(|c| c.tag_name().name() == "link")
                .filter_map(|l| l.attribute("href"))
                .map(String::from),
        );
        let Some(n) = places.iter().find_map(|h| number.captures(h).map(|c| c[1].to_string())) else { continue };
        let Some(title) = text("title") else { continue };
        // The author: `<author><name>`, or the entry's `<content>` in search results
        let author = e
            .children()
            .find(|c| c.tag_name().name() == "author")
            .and_then(|a| a.children().find(|c| c.tag_name().name() == "name"))
            .and_then(|n| n.text())
            .map(|s| s.trim().to_string())
            .or_else(|| text("content"));
        let url = format!("https://www.gutenberg.org/ebooks/{n}.epub3.images");
        let cover = Some(format!("https://www.gutenberg.org/cache/epub/{n}/pg{n}.cover.medium.jpg"));
        if out.iter().any(|x: &Entry| x.url == url) {
            continue;
        }
        out.push(entry(title, author.into_iter().collect(), url, cover, "Project Gutenberg"));
    }
    out
}

/// An EPUB on the web (`…/frankenstein.epub`, `…/84.epub3.images`)
pub fn is_epub_url(url: &str) -> bool {
    (url.starts_with("https://") || url.starts_with("http://"))
        && url.split(['?', '#']).next().unwrap_or(url).rsplit('/').next().is_some_and(|f| f.contains(".epub"))
}

/// Where an EPUB from the web is kept (downloaded or not)
pub fn epub_file(url: &str) -> Option<std::path::PathBuf> {
    let name: String = url
        .split("://")
        .nth(1)
        .unwrap_or(url)
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' })
        .collect();
    let dir = crate::config::data_dir()?.join("epubs");
    Some(dir.join(format!("{}.epub", name.trim_end_matches(".epub"))))
}

/// Download an EPUB into the cache (once), and say where it is
pub fn download_epub(url: &str) -> anyhow::Result<std::path::PathBuf> {
    let file = epub_file(url).ok_or_else(|| anyhow::anyhow!("no cache directory"))?;
    let dir = file.parent().map(std::path::Path::to_path_buf).unwrap_or_default();
    if file.exists() {
        return Ok(file);
    }
    let mut data = crate::source::http_get(url)?;
    // A page first ("Your download has started!") that sends you on to the
    // file, as Standard Ebooks has
    if !data.starts_with(b"PK") {
        let html = String::from_utf8_lossy(&data).to_string();
        let doc = scraper::Html::parse_document(&html);
        if let Some(to) = crate::formats::html::redirect_anywhere(&doc, &html).or_else(|| {
            let re = regex::Regex::new(r#"(?i)http-equiv=["']refresh["'][^>]*url=([^"'>\s]+)"#).expect("a regex");
            re.captures(&html).map(|c| c[1].to_string())
        }) {
            data = crate::source::http_get(&crate::book::url_join(url, &to.replace("&amp;", "&")))?;
        }
    }
    if !data.starts_with(b"PK") {
        anyhow::bail!("{url}: not an EPUB");
    }
    std::fs::create_dir_all(&dir)?;
    std::fs::write(&file, data)?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epub_urls() {
        assert!(is_epub_url("https://www.gutenberg.org/ebooks/84.epub3.images"));
        assert!(is_epub_url("https://standardebooks.org/ebooks/a/b/downloads/a_b.epub"));
        assert!(!is_epub_url("https://r4ds.hadley.nz/"));
        assert!(!is_epub_url("book.epub"));
        assert_eq!(encode("war & peace"), "war+%26+peace");
    }
}
