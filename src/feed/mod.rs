//! Feeds (RSS 2.0, Atom, JSON Feed) as books: a page per item, newest
//! first, and a start page listing them. Items are kept in an archive in the
//! cache, so the ones that dropped out of the feed stay. The feed is fetched
//! again when it's older than an hour. An item's full article (the page it
//! links to, in reader mode) is a page too: `full/ID.html`.

pub mod starred;
pub mod unread;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::model::build::{dim, linked, PageBuilder};
use crate::model::{Block, Run, Style};
use crate::source::Source;

/// Locations like `feed:https://jvns.ca/atom.xml`
pub const PREFIX: &str = "feed:";

/// A feed whose content comes from a script: `url = "exec:~/bin/myfeed"`
pub const EXEC_PREFIX: &str = "exec:";

/// How long a fetched feed is fresh
const FRESH: Duration = Duration::from_secs(3600);

/// The most items kept
const KEEP: usize = 1000;

/// A file attached to a feed item (podcast episode, video, PDF)
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Enclosure {
    pub url: String,
    pub mime_type: Option<String>,
    /// Bytes
    pub size: Option<u64>,
}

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
    /// Attached files (podcasts, videos, PDFs)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enclosures: Vec<Enclosure>,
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
        // RSS `<enclosure url="…" type="…" length="…"/>`
        let enclosures: Vec<Enclosure> = it
            .children()
            .filter(|c| c.tag_name().name() == "enclosure")
            .filter_map(|c| {
                let url = c.attribute("url")?.to_string();
                if url.is_empty() {
                    return None;
                }
                Some(Enclosure {
                    url,
                    mime_type: c.attribute("type").map(String::from),
                    size: c.attribute("length").and_then(|l| l.parse().ok()),
                })
            })
            .collect();
        items.push(Item { id, title: plain(&title), link, date, author, html, enclosures });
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
        // Atom `<link rel="enclosure" href="…" type="…" length="…"/>`
        let enclosures: Vec<Enclosure> = e
            .children()
            .filter(|c| c.tag_name().name() == "link" && c.attribute("rel") == Some("enclosure"))
            .filter_map(|c| {
                let url = c.attribute("href")?.to_string();
                if url.is_empty() {
                    return None;
                }
                Some(Enclosure {
                    url,
                    mime_type: c.attribute("type").map(String::from),
                    size: c.attribute("length").and_then(|l| l.parse().ok()),
                })
            })
            .collect();
        items.push(Item {
            id,
            title: plain(&title),
            link,
            date,
            author: name_of(e).or_else(|| feed_author.clone()),
            html,
            enclosures,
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
            // JSON Feed `attachments`: [{"url":"…","mime_type":"…","size_in_bytes":N}]
            let enclosures: Vec<Enclosure> = it
                .get("attachments")
                .and_then(|a| a.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|a| {
                            let url = s(a, "url")?;
                            if url.is_empty() {
                                return None;
                            }
                            Some(Enclosure {
                                url,
                                mime_type: s(a, "mime_type"),
                                size: a.get("size_in_bytes").and_then(|x| x.as_u64()),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            Item {
                id: s(it, "id").or_else(|| link.clone()).unwrap_or_default(),
                title: s(it, "title").unwrap_or_default(),
                link,
                date: s(it, "date_published").or_else(|| s(it, "date_modified")).and_then(|d| date(&d)),
                author: author_of(it).or_else(|| author_of(&v)),
                html,
                enclosures,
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

/// Whether an item matches an ignore pattern. Patterns:
/// - `title:word` — word is in the title (case-insensitive)
/// - `author:name` — name is in the author (case-insensitive)
/// - `link:domain` — domain is in the link URL
/// - plain text — matches anywhere in the title (case-insensitive)
pub fn item_matches_ignore(item: &Item, pattern: &str) -> bool {
    let (field, needle) = match pattern.split_once(':') {
        Some(("title", n)) => ("title", n),
        Some(("author", n)) => ("author", n),
        Some(("link", n)) => ("link", n),
        _ => ("title", pattern),
    };
    let needle_lower = needle.to_lowercase();
    match field {
        "author" => item.author.as_deref().is_some_and(|a| a.to_lowercase().contains(&needle_lower)),
        "link" => item.link.as_deref().is_some_and(|l| l.to_lowercase().contains(&needle_lower)),
        _ => item.title.to_lowercase().contains(&needle_lower),
    }
}

/// Whether an item should be hidden by the given ignore patterns
pub fn is_ignored(item: &Item, patterns: &[String]) -> bool {
    patterns.iter().any(|p| item_matches_ignore(item, p))
}

// ---------------------------------------------------------------- the source

/// Where a feed's files are: `data/feeds/jvns.ca_atom.xml/`
fn cache_dir(url: &str) -> Option<PathBuf> {
    let name: String = url
        .split("://")
        .nth(1)
        .unwrap_or(url)
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' })
        .collect();
    crate::config::data_dir().map(|d| d.join("feeds").join(name))
}

fn fresh(file: &Path, max: Duration) -> bool {
    file.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.elapsed().ok()).is_some_and(|age| age < max)
}

/// The items of `new` in their order, then the archive's others (newest
/// first); at most 300 (a news site's stories go quickly)
pub fn merge_ranked(archive: &[Item], new: &[Item]) -> Vec<Item> {
    let mut rest: Vec<Item> = archive.iter().filter(|o| !new.iter().any(|n| n.id == o.id)).cloned().collect();
    rest.sort_by(|a, b| b.date.cmp(&a.date));
    let mut out = new.to_vec();
    out.extend(rest);
    out.truncate(300);
    out
}

/// The archive of a feed, as the library shows it (no fetching)
pub fn archived(url: &str) -> Option<Feed> {
    let dir = cache_dir(url)?;
    serde_json::from_slice(&std::fs::read(dir.join("feed.json")).ok()?).ok()
}

/// Whether an item (by its `page_id`) is considered read: visited and not
/// explicitly marked unread
pub fn is_read(id: &str, visited: &BTreeSet<String>, unread_marked: &BTreeSet<String>) -> bool {
    let href = format!("items/{id}.html");
    // The exact-match check is the common path; the ends_with handles old
    // state.json entries that were stored with a different prefix.
    (visited.contains(&href) || visited.iter().any(|v| v.ends_with(&format!("/{id}.html"))))
        && !unread_marked.contains(&href)
        && !unread_marked.iter().any(|u| u.ends_with(&format!("/{id}.html")))
}

/// How many of a feed's items you haven't opened (from its archive), and
/// how many it has
pub fn unread(url: &str, visited: &BTreeSet<String>, unread_marked: &BTreeSet<String>) -> Option<(usize, usize)> {
    let feed = archived(url)?;
    let n = feed
        .items
        .iter()
        .filter(|it| {
            let id = page_id(&it.id);
            !is_read(&id, visited, unread_marked)
        })
        .count();
    Some((n, feed.items.len()))
}

/// Whether a feed's archive is stale (older than FRESH) or missing
pub fn is_stale(url: &str) -> bool {
    let Some(dir) = cache_dir(url) else { return false };
    let file = dir.join("feed.json");
    !file.exists() || !fresh(&file, FRESH)
}

/// Whether a feed has a local archive (even if stale).
pub fn has_archive(url: &str) -> bool {
    cache_dir(url).is_some_and(|d| d.join("feed.json").exists())
}

/// Refresh a feed now (fetch it again, update the archive). Used by the
/// background refresh. Silently does nothing on error.
pub fn refresh_feed(url: &str) {
    let _ = load(url, None, true);
}

/// Run a script and parse its stdout as a feed (RSS, Atom, or JSON Feed).
/// Expands `~/` at the start of the command.
fn exec_feed(cmd: &str) -> Option<Feed> {
    use std::process::Command;
    // Expand ~/
    let expanded = if let Some(rest) = cmd.strip_prefix("~/") {
        dirs::home_dir().map(|h| format!("{}/{rest}", h.display())).unwrap_or_else(|| cmd.to_string())
    } else {
        cmd.to_string()
    };
    // Split into program and arguments (simple shell-like split on spaces)
    let mut parts = expanded.splitn(2, ' ');
    let prog = parts.next()?;
    let args: Vec<&str> = parts.next().map(|a| a.split_whitespace().collect()).unwrap_or_default();
    let output = Command::new(prog).args(&args).output().ok().filter(|o| o.status.success())?;
    parse(&output.stdout)
}

/// A feed: the archive, with what's new when it's older than an hour (ten
/// minutes for a news site), or when `refresh`
fn load(url: &str, site: Option<crate::news::Site>, refresh: bool) -> anyhow::Result<Feed> {
    let dir = cache_dir(url);
    let archive_file = dir.as_ref().map(|d| d.join("feed.json"));
    let archive: Option<Feed> =
        archive_file.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|d| serde_json::from_slice(&d).ok());
    let max_age = if site.is_some() { crate::news::FRESH } else { FRESH };
    let stale = refresh || archive_file.as_ref().is_none_or(|f| !fresh(f, max_age));
    if let (Some(a), false) = (&archive, stale) {
        return Ok(a.clone());
    }
    let fetched = match site {
        Some(s) => crate::news::fetch(s),
        None => {
            if let Some(cmd) = url.strip_prefix(EXEC_PREFIX) {
                // A program runs only when you put it in your own list (not
                // because a list from the web, or a link, has it)
                if !crate::library::in_your_list(url) {
                    anyhow::bail!("{url}: a script runs only from a [[feed]] in your library.toml");
                }
                exec_feed(cmd)
            } else {
                crate::source::http_get(url).ok().and_then(|d| parse(&d))
            }
        }
    };
    match fetched {
        Some(mut new) => {
            let old = archive.as_ref().map(|a| a.items.as_slice()).unwrap_or(&[]);
            // A site's own order (Hacker News' front page), then what dropped
            // off it
            new.items = if site.is_some() { merge_ranked(old, &new.items) } else { merge(old, &new.items) };
            if let (Some(d), Some(f)) = (&dir, &archive_file) {
                let _ = std::fs::create_dir_all(d);
                let _ = std::fs::write(f, serde_json::to_vec(&new).unwrap_or_default());
            }
            Ok(new)
        }
        // Offline or failed: the archive
        None => archive.ok_or_else(|| {
            if url.starts_with(EXEC_PREFIX) {
                anyhow::anyhow!("{url}: script produced no output or not a feed")
            } else {
                anyhow::anyhow!("{url}: not a feed, or can't be read")
            }
        }),
    }
}

/// A feed as a book
pub struct FeedSource {
    url: String,
    feed: Feed,
    dir: Option<PathBuf>,
    /// Items open as their full article
    full_text: bool,
    /// Hacker News or Slashdot: the stories' pages have the discussion
    site: Option<crate::news::Site>,
    /// The story an address asked for (`news.ycombinator.com/item?id=…`)
    wanted: Option<String>,
    /// Hacker News' lists: (slug, title, the ids of their stories)
    lists: Vec<(String, String, Vec<String>)>,
    /// What you've read (the app tells: `Source::set_read_state`)
    read: std::sync::RwLock<ReadState>,
}

/// What you've read of a feed: the pages you opened, the items you marked
/// unread, and whether its list leaves out what's read
#[derive(Clone, Debug, Default)]
pub struct ReadState {
    pub visited: BTreeSet<String>,
    pub unread_marked: BTreeSet<String>,
    pub hide_read: bool,
}

impl FeedSource {
    /// A feed from the web: the archive, with what's new when it's older
    /// than an hour (or `refresh`)
    pub fn new(url: &str, full_text: bool, refresh: bool) -> anyhow::Result<Self> {
        // A story on Hacker News: the front page, open at it
        let story = crate::news::hn_item_of(url);
        let site = crate::news::site_of(url).or(story.map(|_| crate::news::Site::Hn("")));
        let mut lists = Vec::new();
        let mut wanted = None;
        let (url, mut feed) = match site {
            // Hacker News: its lists (top, new, ask, show) in one book
            Some(crate::news::Site::Hn(path)) => {
                let loads: Vec<_> = crate::news::HN_LISTS
                    .iter()
                    .map(|(slug, p, title)| {
                        let s = crate::news::Site::Hn(p);
                        let a = crate::news::address(s);
                        (*slug, *title, std::thread::spawn(move || load(&a, Some(s), refresh)))
                    })
                    .collect();
                let mut all = Feed {
                    title: "Hacker News".into(),
                    link: Some(crate::news::address(crate::news::Site::Hn(""))),
                    description: Some("Stories from news.ycombinator.com, with their discussions".into()),
                    items: Vec::new(),
                };
                for (slug, title, h) in loads {
                    let Ok(Ok(f)) = h.join() else { continue };
                    let ids: Vec<String> = f.items.iter().map(|i| i.id.clone()).collect();
                    for it in f.items {
                        if !all.items.iter().any(|x| x.id == it.id) {
                            all.items.push(it);
                        }
                    }
                    lists.push((slug.to_string(), title.to_string(), ids));
                }
                if lists.is_empty() {
                    anyhow::bail!("Hacker News can't be read (offline?)");
                }
                if story.is_none() && !path.is_empty() {
                    wanted = crate::news::HN_LISTS
                        .iter()
                        .find(|(_, p, _)| *p == path)
                        .map(|(s, _, _)| format!("list/{s}.html"));
                }
                (crate::news::address(crate::news::Site::Hn("")), all)
            }
            Some(s) => {
                let a = crate::news::address(s);
                let f = load(&a, Some(s), refresh)?;
                (a, f)
            }
            None => (url.to_string(), load(url, None, refresh)?),
        };
        if feed.title.is_empty() {
            feed.title = url.clone();
        }
        if let Some(n) = story {
            let id = format!("hn:{n}");
            if !feed.items.iter().any(|i| i.id == id) {
                let it = crate::news::hn_item(n).ok_or_else(|| anyhow::anyhow!("no story {n} on Hacker News"))?;
                feed.items.insert(0, it);
            }
            wanted = Some(format!("items/{}.html", page_id(&id)));
        }
        let dir = cache_dir(&url);
        // A refresh is for the discussions too
        if refresh && site.is_some() {
            if let Some(d) = &dir {
                let _ = std::fs::remove_dir_all(d.join("comments"));
            }
        }
        // Apply per-feed item limit and filters (news sites skip these)
        if site.is_none() {
            let entry = crate::library::books().0.into_iter().find(|e| e.url == url);
            let max = entry.as_ref().and_then(|e| e.max_items).unwrap_or(1_000);
            // Per-feed ignore patterns merged with global ones
            let per_feed: Vec<String> = entry.map(|e| e.ignore).unwrap_or_default();
            let global = crate::config::Config::load().0.feeds.ignore;
            if !per_feed.is_empty() || !global.is_empty() {
                feed.items.retain(|it| !is_ignored(it, &per_feed) && !is_ignored(it, &global));
            }
            feed.items.truncate(max);
        }
        Ok(FeedSource { url, feed, dir, full_text, site, wanted, lists, read: Default::default() })
    }

    /// A feed from its cached archive only — no network access.
    /// Returns `None` if there is no archive for this URL.
    pub fn from_archive(url: &str) -> Option<Self> {
        let feed = archived(url)?;
        let dir = cache_dir(url);
        Some(FeedSource {
            url: url.to_string(),
            feed,
            dir,
            full_text: false,
            site: None,
            wanted: None,
            lists: Vec::new(),
            read: Default::default(),
        })
    }

    /// A feed from its bytes (for tests)
    #[cfg(test)]
    pub fn from_bytes(url: &str, data: &[u8]) -> Option<Self> {
        let mut feed = parse(data)?;
        feed.items = merge(&[], &feed.items);
        Some(FeedSource {
            url: url.to_string(),
            feed,
            dir: None,
            full_text: false,
            site: None,
            wanted: None,
            lists: Vec::new(),
            read: Default::default(),
        })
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

    fn html_page(title: &str, head: &str, nav: &str, body: &str) -> Vec<u8> {
        format!(
            "<html><head><meta name=\"generator\" content=\"tomes feed\"><title>{}</title>{head}</head><body>{nav}<main id=\"tomes-feed\">{body}</main></body></html>",
            escape(title)
        )
        .into_bytes()
    }

    /// Build an item page as a model `Page` (no HTML round-trip).
    fn item_page(&self, path: &str, it: &Item) -> crate::model::Page {
        // Byline: author · date · feed_title
        let byline = {
            let mut parts: Vec<String> = Vec::new();
            if let Some(a) = &it.author {
                if !a.is_empty() {
                    parts.push(a.clone());
                }
            }
            if let Some(d) = &it.date {
                parts.push(d[..d.len().min(10)].to_string());
            }
            parts.push(self.feed.title.clone());
            parts.join(" · ")
        };

        let mut pb = PageBuilder::new(path);
        // Title heading
        pb = pb.h(1, it.title.as_str());
        // Byline (dim)
        if !byline.is_empty() {
            pb = pb.para(vec![dim(byline)]);
        }
        // Item body HTML → model page (links made absolute first), then merged
        let body_html = it.link.as_deref().map(|l| absolute_links(&it.html, l)).unwrap_or_else(|| it.html.clone());
        pb = pb.append_page(crate::news::html_to_page(&body_html));

        if let Some(site) = self.site {
            // News site item: link to full article / on-site link, then discussion
            let (name, on_site) = crate::news::story_on_site(site, it);
            let full_id = page_id(&it.id);
            let has_article = it
                .link
                .as_deref()
                .filter(|l| Some(*l) != on_site.as_deref() && !l.starts_with("https://news.ycombinator.com/"))
                .is_some();
            let mut footer_runs: Vec<Run> = Vec::new();
            if has_article {
                let full_href = format!("full/{full_id}.html");
                let idx = pb.internal(&full_href);
                footer_runs.push(linked("The article", idx));
                footer_runs.push(Run { text: " (".into(), style: Style::default(), link: None });
                footer_runs.push(Run {
                    text: "gf".into(),
                    style: Style { code: true, ..Default::default() },
                    link: None,
                });
                footer_runs.push(Run { text: ")".into(), style: Style::default(), link: None });
                if on_site.is_some() {
                    footer_runs.push(Run::plain(" · "));
                }
            }
            if let Some(s) = &on_site {
                let idx = pb.external(s.as_str());
                footer_runs.push(linked(format!("On {name}"), idx));
            }
            if !footer_runs.is_empty() {
                pb = pb.para(footer_runs);
            }
            match crate::news::discussion(site, it, self.dir.as_deref()) {
                Some(blocks) => {
                    for block in blocks {
                        pb = pb.push(block);
                    }
                }
                None => {
                    pb = pb.p("The comments can't be read now (offline?).");
                }
            }
        } else {
            // Regular feed item: enclosures and full article link
            if !it.enclosures.is_empty() {
                pb = pb.rule();
                let mut enc_items: Vec<Vec<Block>> = Vec::new();
                for enc in &it.enclosures {
                    let name = enc.url.split('/').next_back().unwrap_or(&enc.url);
                    let icon = match enc.mime_type.as_deref().unwrap_or("") {
                        t if t.starts_with("audio/") || t.starts_with("video/") => "▶",
                        _ => "⬇",
                    };
                    let kind = enc
                        .mime_type
                        .as_deref()
                        .map(|t| format!(" · {}", t.split('/').next_back().unwrap_or(t)))
                        .unwrap_or_default();
                    let size = enc
                        .size
                        .map(|n| {
                            if n >= 1_000_000 {
                                format!(" · {} MB", n / 1_000_000)
                            } else if n >= 1_000 {
                                format!(" · {} KB", n / 1_000)
                            } else {
                                format!(" · {n} B")
                            }
                        })
                        .unwrap_or_default();
                    let link_text = format!("{icon} {name}{kind}{size}");
                    let idx = pb.external(enc.url.as_str());
                    enc_items.push(vec![Block::Para(vec![linked(link_text, idx)])]);
                }
                pb = pb.list(false, enc_items);
            }
            if let Some(l) = &it.link {
                pb = pb.rule();
                let full_href = format!("full/{}.html", page_id(&it.id));
                let full_idx = pb.internal(&full_href);
                let web_idx = pb.external(l.as_str());
                let runs = vec![
                    linked("The full article", full_idx),
                    Run::plain(" ("),
                    Run { text: "gf".into(), style: Style { code: true, ..Default::default() }, link: None },
                    Run::plain(") · "),
                    linked("on the web", web_idx),
                ];
                pb = pb.para(runs);
            }
        }

        pb.build()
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
    fn set_read_state(&self, read: ReadState) {
        if let Ok(mut r) = self.read.write() {
            *r = read;
        }
    }

    fn read(&self, path: &str) -> Option<Vec<u8>> {
        if path == "index.html" && !self.lists.is_empty() {
            // The lists, their stories below them
            let mut nav = String::from("<nav id=\"tomes-files\"><ul>");
            nav.push_str(&format!("<li data-depth=\"0\"><a href=\"index.html\">{}</a></li>", escape(&self.feed.title)));
            let mut body = format!("<h1>{}</h1><ul>", escape(&self.feed.title));
            // The story asked for by its address (from search, or an old
            // one) when it's in none of the lists: at the top, beside them
            // (not the other stories the archive keeps)
            let asked = |it: &&Item| self.wanted.as_deref() == Some(self.page_of(it).as_str());
            for it in self
                .feed
                .items
                .iter()
                .filter(asked)
                .filter(|it| !self.lists.iter().any(|(_, _, ids)| ids.contains(&it.id)))
            {
                let t = if it.title.is_empty() { "(untitled)" } else { &it.title };
                nav.push_str(&format!("<li data-depth=\"0\"><a href=\"{}\">{}</a></li>", self.page_of(it), escape(t)));
            }
            for (slug, title, ids) in &self.lists {
                nav.push_str(&format!("<li data-depth=\"0\"><a href=\"list/{slug}.html\">{}</a></li>", escape(title)));
                body.push_str(&format!(
                    "<li><a href=\"list/{slug}.html\">{}</a>: {} stories</li>",
                    escape(title),
                    ids.len()
                ));
                for it in ids.iter().filter_map(|id| self.feed.items.iter().find(|i| &i.id == id)) {
                    let t = if it.title.is_empty() { "(untitled)" } else { &it.title };
                    nav.push_str(&format!(
                        "<li data-depth=\"1\"><a href=\"{}\">{}</a></li>",
                        self.page_of(it),
                        escape(t)
                    ));
                }
            }
            nav.push_str("</ul></nav>");
            body.push_str("</ul>");
            return Some(Self::html_page(&self.feed.title, "", &nav, &body));
        }
        if let Some(slug) = path.strip_prefix("list/").and_then(|p| p.strip_suffix(".html")) {
            let (_, title, ids) = self.lists.iter().find(|(s, _, _)| s == slug)?;
            let mut body = format!("<h1>{}</h1><ul>", escape(title));
            // Its points and comments: the first line of the item's text
            let first = regex::Regex::new(r"^<p[^>]*>([^<]*)</p>").expect("a regex");
            for it in ids.iter().filter_map(|id| self.feed.items.iter().find(|i| &i.id == id)) {
                let t = if it.title.is_empty() { "(untitled)" } else { &it.title };
                let score = first.captures(&it.html).map(|c| format!(" <em>{}</em>", &c[1])).unwrap_or_default();
                body.push_str(&format!("<li><a href=\"../{}\">{}</a>{score}</li>", self.page_of(it), escape(t)));
            }
            body.push_str("</ul>");
            return Some(Self::html_page(title, "", "", &body));
        }
        if path == "index.html" {
            let mut nav = String::from("<nav id=\"tomes-files\"><ul>");
            nav.push_str(&format!("<li data-depth=\"0\"><a href=\"index.html\">{}</a></li>", escape(&self.feed.title)));
            let mut body = format!("<h1>{}</h1>", escape(&self.feed.title));
            if let Some(d) = &self.feed.description {
                body.push_str(&format!("<p>{}</p>", escape(d)));
            }
            body.push_str("<ul>");
            let state = self.read.read().map(|r| r.clone()).unwrap_or_default();
            for it in &self.feed.items {
                let id = page_id(&it.id);
                let read = is_read(&id, &state.visited, &state.unread_marked);
                if state.hide_read && read {
                    continue;
                }
                let page = self.page_of(it);
                let title = if it.title.is_empty() { "(untitled)" } else { &it.title };
                let check = if read { " ✓" } else { "" };
                nav.push_str(&format!("<li data-depth=\"0\"><a href=\"{page}\">{}{check}</a></li>", escape(title)));
                let when = it
                    .date
                    .as_deref()
                    .map(|d| format!(" <em>{}</em>", escape(&d[..d.len().min(10)])))
                    .unwrap_or_default();
                let check_html = if read { " <em>✓</em>" } else { "" };
                body.push_str(&format!("<li><a href=\"{page}\">{}</a>{when}{check_html}</li>", escape(title)));
            }
            nav.push_str("</ul></nav>");
            body.push_str("</ul>");
            if let Some(l) = &self.feed.link {
                body.push_str(&format!("<p><a href=\"{}\">{}</a></p>", escape(l), escape(l)));
            }
            return Some(Self::html_page(&self.feed.title, "", &nav, &body));
        }
        let it = self.item(path)?;
        if path.starts_with("full/") {
            return self.full(it).map(String::into_bytes);
        }
        // Item pages are built as model pages in `page()`; return None so
        // Book::page() uses that path instead.
        let _ = it;
        None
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
        // Not the full articles, nor a news site's discussions: each one is
        // a download
        !path.starts_with("full/") && !(self.site.is_some() && path.starts_with("items/"))
    }
    fn is_fast(&self, path: &str) -> bool {
        // The same paths that preload skips need a network round-trip at
        // navigation time too: full article fetches and news-site discussions.
        self.preload(path)
    }
    fn wanted(&self) -> Option<String> {
        self.wanted.clone()
    }

    fn page(&self, path: &str) -> Option<crate::model::Page> {
        // Index and list pages still use read() for the outline nav;
        // full articles are HTML from the web and use read() too.
        if path == "index.html" || path.starts_with("list/") || path.starts_with("full/") {
            return None;
        }
        let it = self.item(path)?;
        Some(self.item_page(path, it))
    }
}

// ---------------------------------------------------------------- read state helpers

/// Toggle a feed's read/unread state: if all items are read, mark all unread;
/// otherwise mark all read. Returns the toast message, or `None` if the feed
/// has no cached archive.
pub fn toggle_feed_read(state: &mut crate::config::State, feed_key: &str) -> Option<String> {
    let url = feed_key.strip_prefix(PREFIX)?;
    let feed = archived(url)?;
    let st = state.books.entry(feed_key.to_string()).or_default();
    let all_read = feed.items.iter().all(|it| {
        let href = format!("items/{}.html", page_id(&it.id));
        st.visited.contains(&href) && !st.unread_marked.contains(&href)
    });
    if all_read {
        // Mark all unread: move visited items into unread_marked
        for it in &feed.items {
            let href = format!("items/{}.html", page_id(&it.id));
            if st.visited.contains(&href) {
                st.unread_marked.insert(href);
            }
        }
        Some(format!("{} items marked unread", feed.items.len()))
    } else {
        // Mark all read: add unvisited items to visited, clear unread_marked
        st.unread_marked.clear();
        for it in &feed.items {
            let href = format!("items/{}.html", page_id(&it.id));
            st.visited.insert(href);
        }
        Some(format!("{} items marked read", feed.items.len()))
    }
}

/// Mark all feeds read; returns the total number of items marked.
pub fn mark_all_feeds_read(state: &mut crate::config::State) -> usize {
    let mut feed_keys: Vec<String> = state.books.keys().filter(|k| k.starts_with(PREFIX)).cloned().collect();
    for entry in crate::library::books().0.iter().filter(|e| e.format == Some(crate::library::Kind::Feed)) {
        let key = entry.location();
        if !feed_keys.contains(&key) {
            feed_keys.push(key);
        }
    }
    let mut count = 0;
    for key in &feed_keys {
        let url = &key[PREFIX.len()..];
        let Some(feed) = archived(url) else { continue };
        let st = state.books.entry(key.clone()).or_default();
        st.unread_marked.clear();
        for it in &feed.items {
            let href = format!("items/{}.html", page_id(&it.id));
            st.visited.insert(href);
        }
        count += feed.items.len();
    }
    count
}

/// Trim a feed's `visited` and `unread_marked` to only the items currently in
/// its archive, so the sets don't grow without bound. `starred` is kept as-is:
/// stars survive an item leaving the archive.
/// Call this when the feed is opened or refreshed.
pub fn trim_feed_visited(state: &mut crate::config::State, feed_key: &str) {
    let Some(url) = feed_key.strip_prefix(PREFIX) else { return };
    let Some(feed) = archived(url) else { return };
    let Some(st) = state.books.get_mut(feed_key) else { return };
    let archive_hrefs: BTreeSet<String> =
        feed.items.iter().map(|it| format!("items/{}.html", page_id(&it.id))).collect();
    st.visited.retain(|h| archive_hrefs.contains(h));
    st.unread_marked.retain(|h| archive_hrefs.contains(h));
}

/// A feed for OPML export
pub struct OpmlEntry {
    pub title: String,
    pub url: String,
    /// Tags become OPML folders; a feed can be in multiple folders
    pub tags: Vec<String>,
}

/// Export feeds to OPML. Tags become `<outline>` folders; feeds with no
/// tags go at the top level.
pub fn export_opml(feeds: &[OpmlEntry]) -> String {
    let mut out =
        String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<opml version=\"2.0\">\n  <head/>\n  <body>\n");
    // Group by tags: feeds with no tags first (at top level), then per tag
    let no_tag: Vec<&OpmlEntry> = feeds.iter().filter(|f| f.tags.is_empty()).collect();
    for f in &no_tag {
        out.push_str(&format!(
            "    <outline text=\"{}\" type=\"rss\" xmlUrl=\"{}\"/>\n",
            xml_attr(&f.title),
            xml_attr(&f.url)
        ));
    }
    // Collect all unique tags preserving first-occurrence order
    let mut seen_tags: Vec<&str> = Vec::new();
    for f in feeds {
        for t in &f.tags {
            if !seen_tags.contains(&t.as_str()) {
                seen_tags.push(t);
            }
        }
    }
    for tag in seen_tags {
        let tagged: Vec<&OpmlEntry> = feeds.iter().filter(|f| f.tags.iter().any(|t| t == tag)).collect();
        out.push_str(&format!("    <outline text=\"{}\">\n", xml_attr(tag)));
        for f in tagged {
            out.push_str(&format!(
                "      <outline text=\"{}\" type=\"rss\" xmlUrl=\"{}\"/>\n",
                xml_attr(&f.title),
                xml_attr(&f.url)
            ));
        }
        out.push_str("    </outline>\n");
    }
    out.push_str("  </body>\n</opml>");
    out
}

fn xml_attr(s: &str) -> String {
    s.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;")
}

/// The feeds in an OPML file (what feed readers export): (title, URL, tags).
/// Tags come from containing folder outlines (`<outline text="Blogs">`).
pub fn opml_feeds(text: &str) -> Vec<(String, String, Vec<String>)> {
    let Ok(doc) = roxmltree::Document::parse(text) else { return Vec::new() };
    doc.descendants()
        .filter(|n| n.has_tag_name("outline"))
        .filter_map(|n| {
            let url = n.attribute("xmlUrl")?.trim().to_string();
            if url.is_empty() {
                return None;
            }
            let title = n.attribute("title").or(n.attribute("text")).unwrap_or(&url).trim().to_string();
            // Collect tags from parent folder outlines (those without xmlUrl)
            let mut tags: Vec<String> = Vec::new();
            let mut p = n.parent_element();
            while let Some(parent) = p {
                if parent.has_tag_name("outline") && parent.attribute("xmlUrl").is_none() {
                    if let Some(t) = parent.attribute("text").or(parent.attribute("title")) {
                        tags.push(t.trim().to_string());
                    }
                }
                p = parent.parent_element();
            }
            tags.reverse(); // top-level folder first
            Some((title, url, tags))
        })
        .collect()
}

/// Add a single feed to `library.toml` by URL. Fetches the feed to read its
/// title when `title` is empty. Returns an error if the feed is already there.
pub fn subscribe_feed(url: &str, title: &str, list: &std::path::Path) -> anyhow::Result<()> {
    let mut text = std::fs::read_to_string(list).unwrap_or_default();
    let parsed = crate::library::parse(&text, "library.toml");
    if parsed.books.iter().any(|b| b.url == url)
        || text.contains(&format!("url = {}", toml::Value::String(url.to_string())))
    {
        anyhow::bail!("already subscribed");
    }
    // Fetch the feed title if not provided
    let resolved_title: String = if !title.is_empty() {
        title.to_string()
    } else {
        // Try to load a cached or fresh copy of the feed
        match FeedSource::new(url, false, false) {
            Ok(src) => src.feed.title.clone(),
            Err(_) => url.to_string(),
        }
    };
    if !text.is_empty() && !text.ends_with("\n\n") {
        text.push_str(if text.ends_with('\n') { "\n" } else { "\n\n" });
    }
    text.push_str(&format!(
        "[[feed]]\ntitle = {}\nurl = {}\n",
        toml::Value::String(resolved_title),
        toml::Value::String(url.to_string())
    ));
    if let Some(d) = list.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(list, text)?;
    Ok(())
}

/// Remove a feed from `library.toml` by URL. Removes the entire `[[feed]]`
/// block for that URL, preserving the rest of the file.
pub fn remove_feed(url: &str, list: &std::path::Path) -> anyhow::Result<()> {
    let text = std::fs::read_to_string(list)?;
    let url_toml = toml::Value::String(url.to_string()).to_string();
    // Split into [[...]] sections; remove the [[feed]] section with this URL
    let mut result = String::new();
    let mut current_section = String::new();
    let mut in_target = false;
    let mut found = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("[[") {
            // Flush previous section
            if !in_target {
                result.push_str(&current_section);
            } else {
                found = true;
            }
            current_section = format!("{line}\n");
            in_target = false;
        } else {
            current_section.push_str(line);
            current_section.push('\n');
            if trimmed.starts_with("url") && trimmed.contains(&url_toml) {
                in_target = true;
            }
        }
    }
    // Flush the last section
    if !in_target {
        result.push_str(&current_section);
    } else {
        found = true;
    }
    if !found {
        anyhow::bail!("feed {url} not found in {}", list.display());
    }
    // Trim trailing blank lines but keep one trailing newline
    let result = result.trim_end().to_string() + "\n";
    std::fs::write(list, result)?;
    Ok(())
}

/// Add an OPML file's feeds to a `library.toml` (those that aren't in it
/// yet) as `[[feed]]` entries; OPML folders become `tags`. Returns how many
/// were added.
pub fn import_opml(opml: &Path, list: &Path) -> anyhow::Result<usize> {
    let feeds = opml_feeds(&std::fs::read_to_string(opml)?);
    if feeds.is_empty() {
        anyhow::bail!("{}: no feeds in it (an OPML file has <outline xmlUrl=…>)", opml.display());
    }
    let mut text = std::fs::read_to_string(list).unwrap_or_default();
    let parsed = crate::library::parse(&text, "library.toml");
    let mut added = 0;
    for (title, url, tags) in feeds {
        // Already in books or feeds by URL, or by raw text (hand-written files)
        if parsed.books.iter().any(|b| b.url == url)
            || text.contains(&format!("url = {}", toml::Value::String(url.clone())))
        {
            continue;
        }
        if !text.is_empty() && !text.ends_with("\n\n") {
            text.push_str(if text.ends_with('\n') { "\n" } else { "\n\n" });
        }
        let mut entry =
            format!("[[feed]]\ntitle = {}\nurl = {}\n", toml::Value::String(title), toml::Value::String(url));
        if !tags.is_empty() {
            let tags_val = toml::Value::Array(tags.into_iter().map(toml::Value::String).collect());
            entry.push_str(&format!("tags = {tags_val}\n"));
        }
        text.push_str(&entry);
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

    // ---------------------------------------------------------------- helpers

    /// Run a test with a TOMES_HOME of its own
    fn with_tmp_home<F: FnOnce(&std::path::Path) -> R, R>(f: F) -> R {
        crate::config::with_test_home(f)
    }

    /// Write a feed.json for `url` into the TOMES_HOME data directory
    fn write_archive(home: &std::path::Path, url: &str, feed: &Feed) {
        let name: String = url
            .split("://")
            .nth(1)
            .unwrap_or(url)
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' })
            .collect();
        let dir = home.join("data").join("feeds").join(name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("feed.json"), serde_json::to_vec(feed).unwrap()).unwrap();
    }

    fn test_feed(n_items: usize) -> Feed {
        Feed {
            title: "Test".into(),
            link: None,
            description: None,
            items: (0..n_items)
                .map(|i| Item {
                    id: format!("item-{i}"),
                    title: format!("Item {i}"),
                    html: String::new(),
                    date: None,
                    author: None,
                    link: None,
                    enclosures: Vec::new(),
                })
                .collect(),
        }
    }

    // ---------------------------------------------------------------- toggle_feed_read

    #[test]
    fn toggle_feed_read_all_unread_to_read() {
        with_tmp_home(|home| {
            let url = "https://example.com/feed.xml";
            let key = format!("{PREFIX}{url}");
            let feed = test_feed(3);
            write_archive(home, url, &feed);

            let mut state = crate::config::State::default();
            // No visits yet: all unread → toggle should mark all read
            let msg = toggle_feed_read(&mut state, &key).expect("should return a message");
            assert!(msg.contains("read"), "expected 'read' in {msg:?}");
            let st = state.books.get(&key).expect("state entry created");
            // All items should now be in visited
            for it in &feed.items {
                let href = format!("items/{}.html", page_id(&it.id));
                assert!(st.visited.contains(&href), "{href} should be visited after marking read");
            }
            assert!(st.unread_marked.is_empty(), "unread_marked should be empty after marking all read");
        });
    }

    #[test]
    fn toggle_feed_read_all_read_to_unread() {
        with_tmp_home(|home| {
            let url = "https://example.com/feed2.xml";
            let key = format!("{PREFIX}{url}");
            let feed = test_feed(3);
            write_archive(home, url, &feed);

            let mut state = crate::config::State::default();
            // Pre-visit all items
            {
                let st = state.books.entry(key.clone()).or_default();
                for it in &feed.items {
                    st.visited.insert(format!("items/{}.html", page_id(&it.id)));
                }
            }
            // All visited, nothing in unread_marked: all read → toggle should mark all unread
            let msg = toggle_feed_read(&mut state, &key).expect("should return a message");
            assert!(msg.contains("unread"), "expected 'unread' in {msg:?}");
            let st = state.books.get(&key).expect("state entry exists");
            // All items should now be in unread_marked
            for it in &feed.items {
                let href = format!("items/{}.html", page_id(&it.id));
                assert!(st.unread_marked.contains(&href), "{href} should be in unread_marked after marking all unread");
            }
        });
    }

    #[test]
    fn toggle_feed_read_no_archive_returns_none() {
        with_tmp_home(|_home| {
            let mut state = crate::config::State::default();
            // No feed.json in the cache: should return None
            let result = toggle_feed_read(&mut state, "feed:https://nonexistent.example.com/feed.xml");
            assert!(result.is_none());
        });
    }

    // ---------------------------------------------------------------- mark_all_feeds_read

    #[test]
    fn mark_all_feeds_read_marks_all_items() {
        with_tmp_home(|home| {
            let url_a = "https://a.example.com/feed.xml";
            let url_b = "https://b.example.com/feed.xml";
            let key_a = format!("{PREFIX}{url_a}");
            let key_b = format!("{PREFIX}{url_b}");
            let feed_a = test_feed(2);
            let feed_b = test_feed(3);
            write_archive(home, url_a, &feed_a);
            write_archive(home, url_b, &feed_b);

            let mut state = crate::config::State::default();
            state.books.insert(key_a.clone(), Default::default());
            state.books.insert(key_b.clone(), Default::default());

            let count = mark_all_feeds_read(&mut state);
            // 2 + 3 = 5 items total
            assert_eq!(count, 5, "should count all items across feeds");

            for (key, feed) in [(&key_a, &feed_a), (&key_b, &feed_b)] {
                let st = state.books.get(key).expect("state entry");
                for it in &feed.items {
                    let href = format!("items/{}.html", page_id(&it.id));
                    assert!(st.visited.contains(&href), "{key} {href} should be visited");
                }
                assert!(st.unread_marked.is_empty(), "{key} unread_marked should be empty");
            }
        });
    }

    #[test]
    fn mark_all_feeds_read_no_duplicate_visits() {
        with_tmp_home(|home| {
            let url = "https://c.example.com/feed.xml";
            let key = format!("{PREFIX}{url}");
            let feed = test_feed(2);
            write_archive(home, url, &feed);

            let mut state = crate::config::State::default();
            // Pre-visit the first item
            let href0 = format!("items/{}.html", page_id(&feed.items[0].id));
            state.books.entry(key.clone()).or_default().visited.insert(href0.clone());

            mark_all_feeds_read(&mut state);
            let st = state.books.get(&key).unwrap();
            // href0 should appear exactly once
            let count = st.visited.iter().filter(|h| *h == &href0).count();
            assert_eq!(count, 1, "already-visited item should not be duplicated");
        });
    }

    // ---------------------------------------------------------------- is_read

    #[test]
    fn is_read_respects_unread_marked() {
        let id = page_id("https://example.com/special");
        let href = format!("items/{id}.html");
        let visited: BTreeSet<String> = [href.clone()].into_iter().collect();
        let unread_marked: BTreeSet<String> = [href.clone()].into_iter().collect();
        let empty = BTreeSet::new();
        // Visited but explicitly marked unread: not read
        assert!(!is_read(&id, &visited, &unread_marked));
        // Visited and not in unread_marked: read
        assert!(is_read(&id, &visited, &empty));
        // Not visited: not read regardless of unread_marked
        assert!(!is_read(&id, &empty, &unread_marked));
        assert!(!is_read(&id, &empty, &empty));
    }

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
        let list = dir.join("library.toml");
        // B is already in the list as a [[feed]] entry
        std::fs::write(&list, "[[feed]]\ntitle = \"B\"\nurl = \"https://b.org/rss\"\n").unwrap();
        assert_eq!(import_opml(&opml, &list).unwrap(), 1);
        assert_eq!(import_opml(&opml, &list).unwrap(), 0);
        let parsed = crate::library::parse(&std::fs::read_to_string(&list).unwrap(), "library.toml");
        std::fs::remove_dir_all(&dir).ok();
        // B is already there, only A was added
        assert_eq!(parsed.books.len(), 2);
        assert_eq!(parsed.books[1].title, "A \"blog\"");
        assert_eq!(parsed.books[1].location(), "feed:https://a.org/feed");
        assert_eq!(parsed.books[1].topics, vec!["Blogs"]);
    }

    #[test]
    fn merging_keeps_old_items() {
        let it = |id: &str, d: &str| Item { id: id.into(), date: Some(d.into()), ..Default::default() };
        let m = merge(&[it("a", "2026-01-01"), it("b", "2026-01-02")], &[it("c", "2026-01-03"), it("b", "2026-01-02")]);
        assert_eq!(m.iter().map(|i| i.id.as_str()).collect::<Vec<_>>(), ["c", "b", "a"]);
    }

    #[test]
    fn read_unread_logic() {
        let id = page_id("https://example.com/post/1");
        let href = format!("items/{id}.html");
        let r: BTreeSet<String> = [href.clone()].into_iter().collect();
        let empty = BTreeSet::new();
        // Not visited: unread
        assert!(!is_read(&id, &empty, &empty));
        // Visited: read
        assert!(is_read(&id, &r, &empty));
        // Visited but explicitly marked unread: unread again
        assert!(!is_read(&id, &r, &r));
        // Not visited but marked unread: still unread (noop)
        assert!(!is_read(&id, &empty, &r));
    }

    #[test]
    fn unread_count_respects_marked_unread() {
        let id_a = page_id("a");
        let id_b = page_id("b");
        let href_a = format!("items/{id_a}.html");
        let href_b = format!("items/{id_b}.html");
        let ra: BTreeSet<String> = [href_a.clone()].into_iter().collect();
        let rb: BTreeSet<String> = [href_b.clone()].into_iter().collect();
        let empty = BTreeSet::new();
        // Both unread
        assert!(!is_read(&id_a, &empty, &empty));
        assert!(!is_read(&id_b, &empty, &empty));
        // A visited → read; B not visited → unread
        assert!(is_read(&id_a, &ra, &empty));
        assert!(!is_read(&id_b, &ra, &empty));
        // A visited but marked unread → unread again
        assert!(!is_read(&id_a, &ra, &ra));
        // B visited → read
        assert!(is_read(&id_b, &rb, &empty));
    }

    #[test]
    fn enclosures_parsed_from_rss() {
        let rss = br#"<?xml version="1.0"?>
<rss version="2.0"><channel>
  <title>Podcast</title>
  <item>
    <title>Episode 1</title>
    <guid>ep1</guid>
    <enclosure url="https://example.com/ep1.mp3" type="audio/mpeg" length="4200000"/>
  </item>
</channel></rss>"#;
        let feed = parse(rss).unwrap();
        assert_eq!(feed.items[0].enclosures.len(), 1);
        let enc = &feed.items[0].enclosures[0];
        assert_eq!(enc.url, "https://example.com/ep1.mp3");
        assert_eq!(enc.mime_type.as_deref(), Some("audio/mpeg"));
        assert_eq!(enc.size, Some(4_200_000));
    }

    #[test]
    fn enclosures_parsed_from_atom() {
        let atom = br#"<?xml version="1.0"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>Show</title>
  <entry>
    <id>ep2</id>
    <title>Episode 2</title>
    <link rel="enclosure" href="https://example.com/ep2.ogg" type="audio/ogg" length="3100000"/>
  </entry>
</feed>"#;
        let feed = parse(atom).unwrap();
        assert_eq!(feed.items[0].enclosures.len(), 1);
        let enc = &feed.items[0].enclosures[0];
        assert_eq!(enc.url, "https://example.com/ep2.ogg");
        assert_eq!(enc.mime_type.as_deref(), Some("audio/ogg"));
        assert_eq!(enc.size, Some(3_100_000));
    }

    #[test]
    fn enclosures_parsed_from_json_feed() {
        let json = br#"{
  "version": "https://jsonfeed.org/version/1.1",
  "title": "Show",
  "items": [{
    "id": "ep3",
    "title": "Episode 3",
    "attachments": [{"url": "https://example.com/ep3.mp3", "mime_type": "audio/mpeg", "size_in_bytes": 5000000}]
  }]
}"#;
        let feed = parse(json).unwrap();
        assert_eq!(feed.items[0].enclosures.len(), 1);
        let enc = &feed.items[0].enclosures[0];
        assert_eq!(enc.url, "https://example.com/ep3.mp3");
        assert_eq!(enc.mime_type.as_deref(), Some("audio/mpeg"));
        assert_eq!(enc.size, Some(5_000_000));
    }

    #[test]
    fn opml_export_round_trip() {
        let feeds = vec![
            OpmlEntry { title: "No tag".into(), url: "https://a.org/feed".into(), tags: vec![] },
            OpmlEntry { title: "Tech <feed>".into(), url: "https://b.org/rss".into(), tags: vec!["Tech".into()] },
            OpmlEntry { title: "Also Tech".into(), url: "https://c.org/atom".into(), tags: vec!["Tech".into()] },
        ];
        let opml = export_opml(&feeds);
        assert!(opml.contains("<?xml"), "should start with XML declaration");
        assert!(opml.contains("<opml version=\"2.0\">"), "should be OPML 2.0");
        // No-tag feed is at top level
        assert!(opml.contains("xmlUrl=\"https://a.org/feed\""), "no-tag feed at top level");
        // Tagged feeds are inside a folder
        assert!(opml.contains("<outline text=\"Tech\">"), "tagged feeds grouped in folder");
        assert!(opml.contains("xmlUrl=\"https://b.org/rss\""), "first tagged feed present");
        assert!(opml.contains("xmlUrl=\"https://c.org/atom\""), "second tagged feed present");
        // XML special chars escaped
        assert!(opml.contains("Tech &lt;feed&gt;"), "< and > escaped in title");
        // Round-trip through the OPML parser
        let parsed = opml_feeds(&opml);
        assert_eq!(parsed.len(), 3, "all three feeds round-trip");
        let tech_feeds: Vec<_> = parsed.iter().filter(|(_, _, tags)| tags.contains(&"Tech".to_string())).collect();
        assert_eq!(tech_feeds.len(), 2, "two feeds tagged Tech");
    }

    #[test]
    fn a_script_not_in_your_list_does_not_run() {
        // (as from the list on the website, or a link): nothing runs
        let err = load("exec:/bin/echo tomes-should-not-run", None, true).unwrap_err().to_string();
        assert!(err.contains("library.toml"), "{err}");
    }

    #[test]
    fn exec_prefix_constant() {
        // The exec: prefix is stripped before calling exec_feed
        let url = "exec:~/bin/myfeed";
        assert!(url.starts_with(EXEC_PREFIX));
        let cmd = url.strip_prefix(EXEC_PREFIX).unwrap();
        assert_eq!(cmd, "~/bin/myfeed");
        // A regular URL doesn't trigger exec
        assert!(!url.starts_with("http://"));
    }

    #[test]
    fn ignore_patterns_match_items() {
        let item = Item {
            id: "1".into(),
            title: "Sponsored: Buy stuff".into(),
            author: Some("sponsor-bot".into()),
            link: Some("https://ads.example.com/article".into()),
            html: String::new(),
            date: None,
            enclosures: Vec::new(),
        };
        // Plain text matches title
        assert!(item_matches_ignore(&item, "Sponsored"));
        assert!(item_matches_ignore(&item, "sponsored")); // case-insensitive
        assert!(!item_matches_ignore(&item, "unrelated"));
        // title: prefix
        assert!(item_matches_ignore(&item, "title:Buy"));
        assert!(!item_matches_ignore(&item, "title:missing"));
        // author: prefix
        assert!(item_matches_ignore(&item, "author:sponsor-bot"));
        assert!(!item_matches_ignore(&item, "author:human"));
        // link: prefix
        assert!(item_matches_ignore(&item, "link:ads.example.com"));
        assert!(!item_matches_ignore(&item, "link:clean.example.com"));
        // is_ignored: any match
        assert!(is_ignored(&item, &["link:ads.example.com".into(), "unrelated".into()]));
        assert!(!is_ignored(&item, &["unrelated".into()]));
        assert!(!is_ignored(&item, &[]));
    }
}
