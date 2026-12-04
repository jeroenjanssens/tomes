//! Feeds (RSS 2.0, Atom, JSON Feed) as books: a page per item, newest
//! first, and a start page listing them. Items are kept in an archive in the
//! cache, so the ones that dropped out of the feed stay. The feed is fetched
//! again when it's older than an hour. An item's full article (the page it
//! links to, in reader mode) is a page too: `full/ID.html`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::source::Source;

/// Locations like `feed:https://jvns.ca/atom.xml`
pub const PREFIX: &str = "feed:";

/// How long a fetched feed is fresh
const FRESH: Duration = Duration::from_secs(3600);

/// The most items kept
const KEEP: usize = 1000;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Item {
    pub id: String,
    pub title: String,
    pub link: Option<String>,
    /// `2026-12-02 09:30`, for sorting and showing
    pub date: Option<String>,
    pub author: Option<String>,
    /// The feed's text of it (HTML)
    pub html: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Feed {
    pub title: String,
    /// The site
    pub link: Option<String>,
    pub description: Option<String>,
    pub items: Vec<Item>,
}

// ---------------------------------------------------------------- parsing

/// A feed from its bytes: RSS, Atom, or JSON Feed
pub fn parse(data: &[u8]) -> Option<Feed> {
    let text = String::from_utf8_lossy(data);
    let t = text.trim_start_matches('\u{feff}').trim_start();
    if t.starts_with('{') {
        return json(t);
    }
    let doc =
        roxmltree::Document::parse_with_options(t, roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() })
            .ok()?;
    let root = doc.root_element();
    match root.tag_name().name() {
        "rss" => rss(root.children().find(|c| c.has_tag_name("channel"))?),
        // RSS 1.0 (RDF): items next to the channel
        "RDF" => rss(root),
        "feed" => atom(root),
        _ => None,
    }
}

/// Whether bytes look like a feed (to open a URL as one)
pub fn looks_like(data: &[u8]) -> bool {
    let head = String::from_utf8_lossy(&data[..data.len().min(2048)]).to_lowercase();
    head.contains("<rss")
        || head.contains("<feed")
        || head.contains("<rdf:rdf")
        || head.contains("jsonfeed.org/version")
}

fn child_text(n: roxmltree::Node, name: &str) -> Option<String> {
    n.children()
        .find(|c| c.tag_name().name() == name)
        .map(|c| c.children().filter_map(|t| t.text()).collect::<String>().trim().to_string())
}

/// Text that may be HTML (escaped in the feed) or plain
fn as_html(s: &str) -> String {
    if s.contains('<') {
        s.to_string()
    } else {
        s.split("\n\n").map(|p| format!("<p>{}</p>", escape(p.trim()))).collect()
    }
}

fn rss(channel: roxmltree::Node) -> Option<Feed> {
    // (RSS 1.0 has the items next to its channel, in the root)
    let chan = channel.children().find(|c| c.has_tag_name("channel")).unwrap_or(channel);
    let mut items = Vec::new();
    for it in channel.children().filter(|c| c.tag_name().name() == "item") {
        let title = child_text(it, "title").unwrap_or_default();
        let link = child_text(it, "link").filter(|l| !l.is_empty());
        let html = child_text(it, "encoded")
            .filter(|c| !c.is_empty())
            .or_else(|| child_text(it, "description"))
            .map(|c| as_html(&c))
            .unwrap_or_default();
        let id =
            child_text(it, "guid").filter(|g| !g.is_empty()).or_else(|| link.clone()).unwrap_or_else(|| title.clone());
        let date = child_text(it, "pubDate").or_else(|| child_text(it, "date")).and_then(|d| date(&d));
        let author = child_text(it, "creator").or_else(|| child_text(it, "author")).filter(|a| !a.is_empty());
        items.push(Item { id, title: plain(&title), link, date, author, html });
    }
    Some(Feed {
        title: child_text(chan, "title").map(|t| plain(&t)).unwrap_or_default(),
        link: child_text(chan, "link").filter(|l| !l.is_empty()),
        description: child_text(chan, "description").map(|d| plain(&d)).filter(|d| !d.is_empty()),
        items,
    })
}

fn atom(feed: roxmltree::Node) -> Option<Feed> {
    let link_of = |n: roxmltree::Node| {
        let links: Vec<roxmltree::Node> = n.children().filter(|c| c.tag_name().name() == "link").collect();
        links
            .iter()
            .find(|l| l.attribute("rel").is_none_or(|r| r == "alternate"))
            .or(links.first())
            .and_then(|l| l.attribute("href"))
            .map(String::from)
    };
    let name_of =
        |n: roxmltree::Node| n.children().find(|c| c.tag_name().name() == "author").and_then(|a| child_text(a, "name"));
    let feed_author = name_of(feed);
    let mut items = Vec::new();
    for e in feed.children().filter(|c| c.tag_name().name() == "entry") {
        let title = child_text(e, "title").unwrap_or_default();
        let link = link_of(e);
        let content = e.children().find(|c| c.tag_name().name() == "content");
        let summary = e.children().find(|c| c.tag_name().name() == "summary");
        let html = content
            .or(summary)
            .map(|c| {
                // `type="xhtml"`: the markup is in the feed itself
                if c.attribute("type") == Some("xhtml") {
                    let r = c.range();
                    let src = c.document().input_text();
                    let inner = &src[r];
                    let start = inner.find('>').map(|i| i + 1).unwrap_or(0);
                    let end = inner.rfind("</").unwrap_or(inner.len());
                    inner[start..end.max(start)].to_string()
                } else {
                    as_html(&c.children().filter_map(|t| t.text()).collect::<String>())
                }
            })
            .unwrap_or_default();
        let id =
            child_text(e, "id").filter(|i| !i.is_empty()).or_else(|| link.clone()).unwrap_or_else(|| title.clone());
        let date = child_text(e, "published").or_else(|| child_text(e, "updated")).and_then(|d| date(&d));
        items.push(Item {
            id,
            title: plain(&title),
            link,
            date,
            author: name_of(e).or_else(|| feed_author.clone()),
            html,
        });
    }
    Some(Feed {
        title: child_text(feed, "title").map(|t| plain(&t)).unwrap_or_default(),
        link: link_of(feed),
        description: child_text(feed, "subtitle").map(|d| plain(&d)).filter(|d| !d.is_empty()),
        items,
    })
}

fn json(text: &str) -> Option<Feed> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let s = |v: &serde_json::Value, k: &str| v.get(k).and_then(|x| x.as_str()).map(String::from);
    let author_of = |v: &serde_json::Value| {
        v.get("authors")
            .and_then(|a| a.as_array())
            .and_then(|a| a.first())
            .or_else(|| v.get("author"))
            .and_then(|a| s(a, "name"))
    };
    let items = v
        .get("items")?
        .as_array()?
        .iter()
        .map(|it| {
            let link = s(it, "url");
            let html = s(it, "content_html")
                .or_else(|| s(it, "content_text").map(|t| as_html(&escape(&t))))
                .or_else(|| s(it, "summary").map(|t| as_html(&escape(&t))))
                .unwrap_or_default();
            Item {
                id: s(it, "id").or_else(|| link.clone()).unwrap_or_default(),
                title: s(it, "title").unwrap_or_default(),
                link,
                date: s(it, "date_published").or_else(|| s(it, "date_modified")).and_then(|d| date(&d)),
                author: author_of(it).or_else(|| author_of(&v)),
                html,
            }
        })
        .collect();
    Some(Feed {
        title: s(&v, "title").unwrap_or_default(),
        link: s(&v, "home_page_url"),
        description: s(&v, "description"),
        items,
    })
}

/// A title as text (feeds escape HTML in them)
fn plain(s: &str) -> String {
    let s =
        s.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'");
    let tags = regex::Regex::new(r"<[^>]+>").expect("a regex");
    tags.replace_all(&s, "").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `Tue, 03 Jun 2003 09:39:21 GMT` (RSS) and `2003-06-03T09:39:21Z` (Atom,
/// JSON Feed) are `2003-06-03 09:39`
pub fn date(s: &str) -> Option<String> {
    let s = s.trim();
    if s.len() >= 10 && s.as_bytes()[4] == b'-' && s.as_bytes()[7] == b'-' {
        let day = &s[..10];
        let time = s.get(11..16).filter(|t| t.as_bytes().get(2) == Some(&b':'));
        return Some(match time {
            Some(t) => format!("{day} {t}"),
            None => day.to_string(),
        });
    }
    const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
    let parts: Vec<&str> = s.split(|c: char| c.is_whitespace() || c == ',').filter(|p| !p.is_empty()).collect();
    let i = parts.iter().position(|p| p.chars().all(|c| c.is_ascii_digit()) && p.len() <= 2)?;
    let day: u32 = parts[i].parse().ok()?;
    let month = MONTHS.iter().position(|m| parts.get(i + 1).is_some_and(|p| p.to_lowercase().starts_with(m)))? + 1;
    let mut year: u32 = parts.get(i + 2)?.parse().ok()?;
    if year < 100 {
        year += 2000;
    }
    let time = parts.get(i + 3).filter(|t| t.len() >= 5 && t.as_bytes()[2] == b':').map(|t| &t[..5]);
    Some(match time {
        Some(t) => format!("{year:04}-{month:02}-{day:02} {t}"),
        None => format!("{year:04}-{month:02}-{day:02}"),
    })
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// An item's page name: a hash of its id
pub fn page_id(id: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in id.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

/// The items of `new` first (they're the latest), then the archive's others;
/// newest first, at most `KEEP`
pub fn merge(archive: &[Item], new: &[Item]) -> Vec<Item> {
    let mut out: Vec<Item> = new.to_vec();
    for old in archive {
        if !out.iter().any(|n| n.id == old.id) {
            out.push(old.clone());
        }
    }
    // Newest first; items without a date keep their place among the others
    out.sort_by(|a, b| match (&a.date, &b.date) {
        (Some(x), Some(y)) => y.cmp(x),
        _ => std::cmp::Ordering::Equal,
    });
    out.truncate(KEEP);
    out
}

// ---------------------------------------------------------------- the source

/// Where a feed's files are: `cache/feeds/jvns.ca_atom.xml/`
fn cache_dir(url: &str) -> Option<PathBuf> {
    let name: String = url
        .split("://")
        .nth(1)
        .unwrap_or(url)
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' })
        .collect();
    crate::config::cache_dir().map(|d| d.join("feeds").join(name))
}

fn fresh(file: &Path) -> bool {
    file.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.elapsed().ok()).is_some_and(|age| age < FRESH)
}

/// The archive of a feed, as the library shows it (no fetching)
pub fn archived(url: &str) -> Option<Feed> {
    let dir = cache_dir(url)?;
    serde_json::from_slice(&std::fs::read(dir.join("feed.json")).ok()?).ok()
}

/// How many of a feed's items you haven't opened (from its archive), and
/// how many it has
pub fn unread(url: &str, visited: &[String]) -> Option<(usize, usize)> {
    let feed = archived(url)?;
    let n = feed
        .items
        .iter()
        .filter(|it| {
            let id = page_id(&it.id);
            !visited.iter().any(|v| v.ends_with(&format!("/{id}.html")))
        })
        .count();
    Some((n, feed.items.len()))
}

/// A feed as a book
pub struct FeedSource {
    url: String,
    feed: Feed,
    dir: Option<PathBuf>,
    /// Items open as their full article
    full_text: bool,
}

impl FeedSource {
    /// A feed from the web: the archive, with what's new when it's older
    /// than an hour (or `refresh`)
    pub fn new(url: &str, full_text: bool, refresh: bool) -> anyhow::Result<Self> {
        let dir = cache_dir(url);
        let archive_file = dir.as_ref().map(|d| d.join("feed.json"));
        let archive: Option<Feed> =
            archive_file.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|d| serde_json::from_slice(&d).ok());
        let stale = refresh || archive_file.as_ref().is_none_or(|f| !fresh(f));
        let mut feed = match (&archive, stale) {
            (Some(a), false) => a.clone(),
            _ => match crate::source::http_get(url).ok().and_then(|d| parse(&d)) {
                Some(mut new) => {
                    let old = archive.as_ref().map(|a| a.items.as_slice()).unwrap_or(&[]);
                    new.items = merge(old, &new.items);
                    if let (Some(d), Some(f)) = (&dir, &archive_file) {
                        let _ = std::fs::create_dir_all(d);
                        let _ = std::fs::write(f, serde_json::to_vec(&new).unwrap_or_default());
                    }
                    new
                }
                // Offline: the archive
                None => archive.ok_or_else(|| anyhow::anyhow!("{url}: not a feed, or can't be read"))?,
            },
        };
        if feed.title.is_empty() {
            feed.title = url.to_string();
        }
        Ok(FeedSource { url: url.to_string(), feed, dir, full_text })
    }

    /// A feed from its bytes (for tests)
    #[cfg(test)]
    pub fn from_bytes(url: &str, data: &[u8]) -> Option<Self> {
        let mut feed = parse(data)?;
        feed.items = merge(&[], &feed.items);
        Some(FeedSource { url: url.to_string(), feed, dir: None, full_text: false })
    }

    fn item(&self, page: &str) -> Option<&Item> {
        let id = page.rsplit('/').next()?.strip_suffix(".html")?;
        self.feed.items.iter().find(|i| page_id(&i.id) == id)
    }

    fn page_of(&self, it: &Item) -> String {
        let id = page_id(&it.id);
        if self.full_text && it.link.is_some() {
            format!("full/{id}.html")
        } else {
            format!("items/{id}.html")
        }
    }

    /// An item's article from the web, its links made absolute, cached
    fn full(&self, it: &Item) -> Option<String> {
        let link = it.link.as_ref()?;
        let file = self.dir.as_ref().map(|d| d.join("full").join(format!("{}.html", page_id(&it.id))));
        if let Some(html) = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()) {
            return Some(html);
        }
        let data = crate::source::http_get(link).ok()?;
        let html = absolute_links(&String::from_utf8_lossy(&data), link);
        if let Some(f) = &file {
            let _ = std::fs::create_dir_all(f.parent().unwrap_or(Path::new(".")));
            let _ = std::fs::write(f, &html);
        }
        Some(html)
    }

    fn page(title: &str, head: &str, nav: &str, body: &str) -> Vec<u8> {
        format!(
            "<html><head><meta name=\"generator\" content=\"tomes feed\"><title>{}</title>{head}</head><body>{nav}<main id=\"tomes-feed\">{body}</main></body></html>",
            escape(title)
        )
        .into_bytes()
    }
}

/// `href="/a"` and `src="b.png"` on the page at `base` as full URLs, so
/// they work in the book
pub fn absolute_links(html: &str, base: &str) -> String {
    let re = regex::Regex::new(r#"(?i)\b(href|src)\s*=\s*"([^"]*)""#).expect("a regex");
    re.replace_all(html, |c: &regex::Captures| {
        let v = &c[2];
        if v.is_empty() || v.starts_with('#') || v.contains("://") || v.starts_with("data:") || v.starts_with("mailto:")
        {
            c[0].to_string()
        } else {
            format!("{}=\"{}\"", &c[1], crate::book::url_join(base, v))
        }
    })
    .to_string()
}

impl Source for FeedSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        if path == "index.html" {
            let mut nav = String::from("<nav id=\"tomes-files\"><ul>");
            nav.push_str(&format!("<li data-depth=\"0\"><a href=\"index.html\">{}</a></li>", escape(&self.feed.title)));
            let mut body = format!("<h1>{}</h1>", escape(&self.feed.title));
            if let Some(d) = &self.feed.description {
                body.push_str(&format!("<p>{}</p>", escape(d)));
            }
            body.push_str("<ul>");
            for it in &self.feed.items {
                let page = self.page_of(it);
                let title = if it.title.is_empty() { "(untitled)" } else { &it.title };
                nav.push_str(&format!("<li data-depth=\"0\"><a href=\"{page}\">{}</a></li>", escape(title)));
                let when = it
                    .date
                    .as_deref()
                    .map(|d| format!(" <em>{}</em>", escape(&d[..d.len().min(10)])))
                    .unwrap_or_default();
                body.push_str(&format!("<li><a href=\"{page}\">{}</a>{when}</li>", escape(title)));
            }
            nav.push_str("</ul></nav>");
            body.push_str("</ul>");
            if let Some(l) = &self.feed.link {
                body.push_str(&format!("<p><a href=\"{}\">{}</a></p>", escape(l), escape(l)));
            }
            return Some(Self::page(&self.feed.title, "", &nav, &body));
        }
        let it = self.item(path)?;
        if path.starts_with("full/") {
            return self.full(it).map(String::into_bytes);
        }
        // The title and byline from the head (as an article's)
        let mut head = format!(
            "<meta property=\"og:title\" content=\"{}\"><meta property=\"og:site_name\" content=\"{}\">",
            escape(&it.title),
            escape(&self.feed.title)
        );
        if let Some(a) = &it.author {
            head.push_str(&format!("<meta name=\"author\" content=\"{}\">", escape(a)));
        }
        if let Some(d) = &it.date {
            head.push_str(&format!(
                "<meta property=\"article:published_time\" content=\"{}\">",
                escape(&d[..d.len().min(10)])
            ));
        }
        // The feed's links as full URLs (not the one to the full article)
        let mut body = it.link.as_deref().map(|l| absolute_links(&it.html, l)).unwrap_or_else(|| it.html.clone());
        if let Some(l) = &it.link {
            body.push_str(&format!(
                "<hr><p><a href=\"../full/{}.html\">The full article</a> (<code>gf</code>) · <a href=\"{}\">on the web</a></p>",
                page_id(&it.id),
                escape(l)
            ));
        }
        Some(Self::page(&it.title, &head, "", &body))
    }
    fn key(&self) -> String {
        format!("{PREFIX}{}", self.url)
    }
    fn start(&self) -> String {
        "index.html".to_string()
    }
    fn web_url(&self, path: &str) -> Option<String> {
        if path == "index.html" {
            return self.feed.link.clone().or_else(|| Some(self.url.clone()));
        }
        self.item(path).and_then(|i| i.link.clone())
    }
    fn preload(&self, path: &str) -> bool {
        // Not the full articles: each one is a download
        !path.starts_with("full/")
    }
}

/// The feeds in an OPML file (what feed readers export): (title, URL)
pub fn opml_feeds(text: &str) -> Vec<(String, String)> {
    let Ok(doc) = roxmltree::Document::parse(text) else { return Vec::new() };
    doc.descendants()
        .filter(|n| n.has_tag_name("outline"))
        .filter_map(|n| {
            let url = n.attribute("xmlUrl")?.trim().to_string();
            let title = n.attribute("title").or(n.attribute("text")).unwrap_or(&url).trim().to_string();
            (!url.is_empty()).then_some((title, url))
        })
        .collect()
}

/// Add an OPML file's feeds to a `books.toml` (those that aren't in it yet);
/// how many were added
pub fn import_opml(opml: &Path, list: &Path) -> anyhow::Result<usize> {
    let feeds = opml_feeds(&std::fs::read_to_string(opml)?);
    if feeds.is_empty() {
        anyhow::bail!("{}: no feeds in it (an OPML file has <outline xmlUrl=…>)", opml.display());
    }
    let mut text = std::fs::read_to_string(list).unwrap_or_default();
    let known = crate::library::parse(&text, "books.toml").books;
    let mut added = 0;
    for (title, url) in feeds {
        if known.iter().any(|b| b.url == url) || text.contains(&format!("url = {}", toml::Value::String(url.clone()))) {
            continue;
        }
        if !text.is_empty() && !text.ends_with("\n\n") {
            text.push_str(if text.ends_with('\n') { "\n" } else { "\n\n" });
        }
        text.push_str(&format!(
            "[[book]]\ntitle = {}\nurl = {}\nformat = \"feed\"\n",
            toml::Value::String(title),
            toml::Value::String(url)
        ));
        added += 1;
    }
    if let Some(d) = list.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(list, text)?;
    Ok(added)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(date("Tue, 03 Jun 2003 09:39:21 GMT").as_deref(), Some("2003-06-03 09:39"));
        assert_eq!(date("2026-12-02T09:30:00+01:00").as_deref(), Some("2026-12-02 09:30"));
        assert_eq!(date("2026-12-02").as_deref(), Some("2026-12-02"));
        assert_eq!(date("3 Jun 03").as_deref(), Some("2003-06-03"));
    }

    #[test]
    fn links_made_absolute() {
        let html =
            absolute_links(r##"<a href="/a">x</a> <img src="b.png"> <a href="#c">y</a>"##, "https://e.org/p/q.html");
        assert_eq!(html, r##"<a href="https://e.org/a">x</a> <img src="https://e.org/p/b.png"> <a href="#c">y</a>"##);
    }

    #[test]
    fn importing_opml() {
        let dir = std::env::temp_dir().join(format!("tomes-opml-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let opml = dir.join("subs.opml");
        std::fs::write(
            &opml,
            r#"<opml version="2.0"><body><outline text="Blogs"><outline text="A &quot;blog&quot;" xmlUrl="https://a.org/feed"/><outline title="B" xmlUrl="https://b.org/rss"/></outline></body></opml>"#,
        )
        .unwrap();
        let list = dir.join("books.toml");
        std::fs::write(&list, "[[book]]\ntitle = \"B\"\nurl = \"https://b.org/rss\"\nformat = \"feed\"\n").unwrap();
        assert_eq!(import_opml(&opml, &list).unwrap(), 1);
        assert_eq!(import_opml(&opml, &list).unwrap(), 0);
        let books = crate::library::parse(&std::fs::read_to_string(&list).unwrap(), "books.toml").books;
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(books.len(), 2);
        assert_eq!(books[1].title, "A \"blog\"");
        assert_eq!(books[1].location(), "feed:https://a.org/feed");
    }

    #[test]
    fn merging_keeps_old_items() {
        let it = |id: &str, d: &str| Item { id: id.into(), date: Some(d.into()), ..Default::default() };
        let m = merge(&[it("a", "2026-01-01"), it("b", "2026-01-02")], &[it("c", "2026-01-03"), it("b", "2026-01-02")]);
        assert_eq!(m.iter().map(|i| i.id.as_str()).collect::<Vec<_>>(), ["c", "b", "a"]);
    }
}
