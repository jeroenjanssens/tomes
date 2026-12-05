//! Hacker News and Slashdot: feeds of stories (see `feed.rs`) whose pages
//! also have the discussion. Hacker News comes from Algolia's API (a list in
//! one request, a story with all its comments in another); Slashdot from its
//! RSS feed, and the comments from the story's `comments.pl` page.

use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::feed::{Feed, Item};
use crate::model::{Block, Run};

/// How long a list of stories, and a discussion, are fresh
pub const FRESH: Duration = Duration::from_secs(600);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    /// Hacker News: the front page, `newest`, `ask`, `show`
    Hn(&'static str),
    Slashdot,
    Lobsters,
}

/// The site's name, and a story's page on it
pub fn story_on_site(site: Site, it: &Item) -> (&'static str, Option<String>) {
    match site {
        Site::Hn(_) => ("Hacker News", it.id.strip_prefix("hn:").map(|n| format!("{HN}item?id={n}"))),
        Site::Slashdot => ("Slashdot", it.link.clone()),
        Site::Lobsters => ("Lobsters", it.id.strip_prefix("lobsters:").map(|n| format!("{LOBSTERS}s/{n}"))),
    }
}

const HN: &str = "https://news.ycombinator.com/";
const SLASHDOT: &str = "https://slashdot.org/";
const LOBSTERS: &str = "https://lobste.rs/";

/// The lists of Hacker News: (name in `tomes hn NAME`, its address's path,
/// its title)
pub const HN_LISTS: [(&str, &str, &str); 4] = [
    ("top", "", "Front page"),
    ("new", "newest", "Hacker News: New"),
    ("ask", "ask", "Ask HN"),
    ("show", "show", "Show HN"),
];

/// The site an address is the front page (or a list) of
pub fn site_of(url: &str) -> Option<Site> {
    let u = url.trim().trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("www.");
    let u = u.split(['?', '#']).next().unwrap_or(u).trim_end_matches('/');
    if let Some(rest) = u.strip_prefix("news.ycombinator.com") {
        let path = rest.trim_start_matches('/');
        let path = if path == "news" || path == "front" { "" } else { path };
        return HN_LISTS.iter().find(|(_, p, _)| *p == path).map(|(_, p, _)| Site::Hn(p));
    }
    let host = u.split('/').next().unwrap_or(u);
    let path = u.strip_prefix(host).unwrap_or("");
    if host == "lobste.rs" && (path.is_empty() || path == "/hottest" || path == "/hottest.json") {
        return Some(Site::Lobsters);
    }
    if (host == "slashdot.org" || host == "rss.slashdot.org") && (path.is_empty() || path.starts_with("/Slashdot")) {
        return Some(Site::Slashdot);
    }
    None
}

/// `news.ycombinator.com/item?id=42`: 42
pub fn hn_item_of(url: &str) -> Option<u64> {
    let u = url.trim().trim_start_matches("https://").trim_start_matches("http://");
    let q = u.strip_prefix("news.ycombinator.com/item?")?;
    q.split('&').find_map(|p| p.strip_prefix("id=")).and_then(|n| n.parse().ok())
}

/// A site's address as tomes keeps it (the feed's key)
pub fn address(site: Site) -> String {
    match site {
        Site::Hn(path) => format!("{HN}{path}"),
        Site::Slashdot => SLASHDOT.to_string(),
        Site::Lobsters => LOBSTERS.to_string(),
    }
}

/// `tomes hn new`: the address of a list (`top` when none)
pub fn hn_list(name: &str) -> Option<String> {
    let name = if name.is_empty() { "top" } else { name };
    HN_LISTS.iter().find(|(n, p, _)| *n == name || *p == name).map(|(_, p, _)| format!("{HN}{p}"))
}

fn http_json(url: &str) -> Option<serde_json::Value> {
    serde_json::from_slice(&crate::source::http_get(url).ok()?).ok()
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// `https://www.example.org/a/b` is `example.org`
fn domain(url: &str) -> String {
    let host = url.split("://").nth(1).unwrap_or(url).split('/').next().unwrap_or("");
    host.trim_start_matches("www.").to_string()
}

// ---------------------------------------------------------------- the stories

/// The stories of a site now, in its order
pub fn fetch(site: Site) -> Option<Feed> {
    match site {
        Site::Hn(path) => {
            let (q, title) = match path {
                "" => ("search?tags=front_page&hitsPerPage=60", "Hacker News"),
                "newest" => ("search_by_date?tags=story&hitsPerPage=60", "Hacker News: New"),
                "ask" => ("search_by_date?tags=ask_hn&hitsPerPage=60", "Ask HN"),
                _ => ("search_by_date?tags=show_hn&hitsPerPage=60", "Show HN"),
            };
            let v = http_json(&format!("https://hn.algolia.com/api/v1/{q}"))?;
            let mut items: Vec<Item> = v.get("hits")?.as_array()?.iter().filter_map(hn_story).collect();
            // The front page: by points and time as the site ranks them
            if path.is_empty() {
                items.sort_by_key(|i| std::cmp::Reverse(hn_rank(i)));
            }
            Some(Feed {
                title: title.to_string(),
                link: Some(address(site)),
                description: Some("Stories from news.ycombinator.com, with their discussions".into()),
                items,
            })
        }
        Site::Lobsters => {
            let v = http_json(&format!("{LOBSTERS}hottest.json"))?;
            let items = v.as_array()?.iter().filter_map(lobsters_story).collect();
            Some(Feed {
                title: "Lobsters".into(),
                link: Some(LOBSTERS.into()),
                description: Some("A computing-focused community, with its discussions".into()),
                items,
            })
        }
        Site::Slashdot => {
            let data = crate::source::http_get("https://rss.slashdot.org/Slashdot/slashdotMain").ok()?;
            let mut feed = crate::feed::parse(&data)?;
            for it in &mut feed.items {
                // Without the `?utm_source=…`
                if let Some(l) = &mut it.link {
                    *l = l.split('?').next().unwrap_or(l).to_string();
                    it.id = l.clone();
                }
            }
            feed.link = Some(SLASHDOT.into());
            Some(feed)
        }
    }
}

/// A story from Algolia's search
fn hn_story(h: &serde_json::Value) -> Option<Item> {
    let s = |k: &str| h.get(k).and_then(|x| x.as_str()).map(String::from);
    let n = |k: &str| h.get(k).and_then(|x| x.as_u64());
    let id = s("objectID")?;
    let page = format!("{HN}item?id={id}");
    let link = s("url").filter(|u| !u.is_empty());
    let points = n("points").unwrap_or(0);
    let comments = n("num_comments").unwrap_or(0);
    let site = link.as_deref().map(|l| format!(" · {}", escape(&domain(l)))).unwrap_or_default();
    let plural = |n: u64, one: &str| if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") };
    let mut html =
        format!("<p class=\"hn-score\">{} · {}{site}</p>", plural(points, "point"), plural(comments, "comment"));
    if let Some(t) = s("story_text").filter(|t| !t.is_empty()) {
        html.push_str(&t);
    }
    Some(Item {
        id: format!("hn:{id}"),
        title: s("title").unwrap_or_default(),
        link: Some(link.unwrap_or(page)),
        date: s("created_at").and_then(|d| crate::feed::date(&d)),
        author: s("author"),
        html,
        enclosures: Vec::new(),
    })
}

/// A story from Lobsters' `hottest.json`
pub fn lobsters_story(s: &serde_json::Value) -> Option<Item> {
    let st = |k: &str| s.get(k).and_then(|x| x.as_str()).map(String::from);
    let num = |k: &str| s.get(k).and_then(|x| x.as_u64().or_else(|| x.as_str().and_then(|t| t.parse().ok())));
    let id = st("short_id")?;
    let link = st("url").filter(|u| !u.is_empty()).or_else(|| st("short_id_url"));
    let plural = |n: u64, one: &str| if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") };
    let site = st("url").filter(|u| !u.is_empty()).map(|l| format!(" · {}", escape(&domain(&l)))).unwrap_or_default();
    let tags: Vec<String> = s
        .get("tags")
        .and_then(|t| t.as_array())
        .map(|t| t.iter().filter_map(|x| x.as_str().map(String::from)).collect())
        .unwrap_or_default();
    let tags = if tags.is_empty() { String::new() } else { format!(" · {}", escape(&tags.join(", "))) };
    let mut html = format!(
        "<p class=\"hn-score\">{} · {}{site}{tags}</p>",
        plural(num("score").unwrap_or(0), "point"),
        plural(num("comment_count").unwrap_or(0), "comment")
    );
    if let Some(d) = st("description").filter(|d| !d.trim().is_empty()) {
        html.push_str(&d);
    }
    // `submitter_user`: a name, or (in older answers) an object with one
    let author = s.get("submitter_user").and_then(|u| {
        u.as_str().map(String::from).or_else(|| u.get("username").and_then(|n| n.as_str()).map(String::from))
    });
    Some(Item {
        id: format!("lobsters:{id}"),
        title: st("title").unwrap_or_default(),
        link,
        date: st("created_at").and_then(|d| crate::feed::date(&d)),
        author,
        html,
        enclosures: Vec::new(),
    })
}

/// Lobsters' comments: a flat list with each one's depth, in thread order
pub fn lobsters_comments(v: &serde_json::Value) -> Vec<Comment> {
    let op = v
        .get("submitter_user")
        .and_then(|u| {
            u.as_str().map(String::from).or_else(|| u.get("username").and_then(|n| n.as_str()).map(String::from))
        })
        .unwrap_or_default();
    lobsters_comments_inner(v, &op)
}

fn lobsters_comments_inner(v: &serde_json::Value, op: &str) -> Vec<Comment> {
    let Some(list) = v.get("comments").and_then(|c| c.as_array()) else { return Vec::new() };
    let mut roots: Vec<Comment> = Vec::new();
    for c in list {
        let st = |k: &str| c.get(k).and_then(|x| x.as_str()).map(String::from);
        let depth = c.get("depth").and_then(|d| d.as_u64()).unwrap_or(0) as usize;
        let deleted = c.get("is_deleted").and_then(|d| d.as_bool()).unwrap_or(false);
        let user = c.get("commenting_user").and_then(|u| {
            u.as_str().map(String::from).or_else(|| u.get("username").and_then(|n| n.as_str()).map(String::from))
        });
        let score = c.get("score").and_then(|x| x.as_i64()).map(|n| {
            if n == 1 {
                "1 point".to_string()
            } else {
                format!("{n} points")
            }
        });
        let raw_id = st("short_id").unwrap_or_default();
        let author_str: String = if deleted { "[deleted]".into() } else { user.unwrap_or_else(|| "[deleted]".into()) };
        let is_op = !op.is_empty() && author_str == op;
        let comment = Comment {
            id: if raw_id.is_empty() { raw_id } else { format!("lobsters:{raw_id}") },
            author: author_str,
            when: st("created_at").and_then(|d| crate::feed::date(&d)).unwrap_or_default(),
            score,
            title: None,
            html: if deleted { "<p>[deleted]</p>".into() } else { st("comment").unwrap_or_default() },
            replies: Vec::new(),
            op: is_op,
        };
        // Under the last comment one level up
        let mut level = &mut roots;
        for _ in 0..depth {
            if level.is_empty() {
                break;
            }
            level = &mut level.last_mut().expect("not empty").replies;
        }
        level.push(comment);
    }
    roots
}

/// Hacker News' ranking, roughly: points, less for age (`(p - 1) / (h + 2)^1.8`)
fn hn_rank(it: &Item) -> i64 {
    let points: f64 = regex::Regex::new(r"^<p[^>]*>(\d+) points?")
        .ok()
        .and_then(|r| r.captures(&it.html).and_then(|c| c[1].parse().ok()))
        .unwrap_or(1.0);
    let age_hours = it
        .date
        .as_deref()
        .and_then(|d| {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as f64;
            Some(((now - epoch_of(d)?) / 3600.0).max(0.0))
        })
        .unwrap_or(24.0);
    ((points - 1.0).max(0.0) / (age_hours + 2.0).powf(1.8) * 1e6) as i64
}

/// `2026-12-04 09:30` as seconds since 1970 (UTC)
fn epoch_of(d: &str) -> Option<f64> {
    let (y, m, day) =
        (d.get(0..4)?.parse::<i64>().ok()?, d.get(5..7)?.parse::<i64>().ok()?, d.get(8..10)?.parse::<i64>().ok()?);
    let (h, min) = (
        d.get(11..13).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0),
        d.get(14..16).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0),
    );
    // Days since 1970 (from the civil calendar)
    let (y2, m2) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * m2 + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    Some((days * 86400 + h * 3600 + min * 60) as f64)
}

/// One story by its number (an address like `item?id=42`), for the feed
pub fn hn_item(id: u64) -> Option<Item> {
    let v = http_json(&format!("https://hn.algolia.com/api/v1/items/{id}"))?;
    let mut h = serde_json::Map::new();
    h.insert("objectID".into(), serde_json::Value::String(id.to_string()));
    for (from, to) in
        [("title", "title"), ("url", "url"), ("author", "author"), ("created_at", "created_at"), ("text", "story_text")]
    {
        if let Some(x) = v.get(from) {
            h.insert(to.into(), x.clone());
        }
    }
    if let Some(p) = v.get("points") {
        h.insert("points".into(), p.clone());
    }
    let count = count(&v);
    h.insert("num_comments".into(), serde_json::Value::from(count));
    hn_story(&serde_json::Value::Object(h))
}

fn count(v: &serde_json::Value) -> u64 {
    v.get("children").and_then(|c| c.as_array()).map(|c| c.iter().map(|x| 1 + count(x)).sum()).unwrap_or(0)
}

// ---------------------------------------------------------------- discussions

/// A comment and its replies
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Comment {
    /// Unique id (e.g. `hn:42`), used as anchor and fold key
    pub id: String,
    pub author: String,
    pub when: String,
    /// Slashdot's: `Score: 5, Insightful`
    pub score: Option<String>,
    /// Slashdot's comments have a subject
    pub title: Option<String>,
    pub html: String,
    pub replies: Vec<Comment>,
    /// Is this the story's original poster?
    pub op: bool,
}

fn replies_of(c: &Comment) -> usize {
    c.replies.iter().map(|r| 1 + replies_of(r)).sum()
}

/// The discussion of a story as `Block::Comment` blocks.
///
/// This is the model-native replacement for the old `discussion_html()` path
/// that wrote `<article class="tomes-comment">` and re-parsed it.
pub fn discussion_blocks(comments: &[Comment]) -> Vec<Block> {
    let total: usize = comments.iter().map(|c| 1 + replies_of(c)).sum();
    let mut blocks: Vec<Block> = Vec::new();
    if total == 0 {
        blocks.push(Block::Heading { level: 2, number: None, runs: vec![Run::plain("Comments")], id: None });
        blocks.push(Block::Para(vec![Run::plain("No comments yet.")]));
        return blocks;
    }
    blocks.push(Block::Heading {
        level: 2,
        number: None,
        runs: vec![Run::plain(format!("Comments ({total})"))],
        id: None,
    });
    for (i, c) in comments.iter().enumerate() {
        blocks.push(comment_block(c, &(i + 1).to_string()));
    }
    blocks
}

/// Build one `Block::Comment` (and its replies) from a [`Comment`]. `at` is
/// its place in the thread ("3.1.2"): its id when the site gave it none (a
/// comment is folded by its id, so two must never share one)
fn comment_block(c: &Comment, at: &str) -> Block {
    let n = replies_of(c);
    // Author: "Name" or "Name: Subject"
    let author_text = match c.title.as_deref().filter(|t| !t.is_empty() && *t != "Re:") {
        Some(title) => format!("{}: {title}", c.author),
        None => c.author.clone(),
    };
    let author = vec![Run::plain(author_text)];
    // Meta: when · score · N replies
    let mut meta_parts: Vec<String> = [c.when.as_str(), c.score.as_deref().unwrap_or("")]
        .into_iter()
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect();
    let replies_str = match n {
        0 => String::new(),
        1 => "1 reply".into(),
        m => format!("{m} replies"),
    };
    if !replies_str.is_empty() {
        meta_parts.push(replies_str);
    }
    let meta = if meta_parts.is_empty() { vec![] } else { vec![Run::plain(meta_parts.join(" · "))] };
    // Body: convert the comment's own HTML (from the site) through formats/html.rs
    let body = html_to_blocks(&c.html);
    // Replies: recursive
    let replies: Vec<Block> =
        c.replies.iter().enumerate().map(|(i, r)| comment_block(r, &format!("{at}.{}", i + 1))).collect();
    let id = if c.id.is_empty() { format!("comment:{at}") } else { c.id.clone() };
    Block::Comment { id, author, meta, op: c.op, body, replies }
}

/// Convert a snippet of body HTML (from a comment or item) into a [`Page`].
///
/// The HTML comes from the site — it isn't generated by tomes — so it still
/// goes through `formats/html.rs`.  The caller uses
/// [`PageBuilder::append_page`] to merge the result into the page being built,
/// which correctly remaps link indices.
pub fn html_to_page(html: &str) -> crate::model::Page {
    use crate::formats;
    use crate::formats::generic::Generic;
    let wrapped = format!("<html><body><main>{html}</main></body></html>");
    formats::parse_page("", &wrapped, &Generic)
}

/// A convenience wrapper when only blocks are needed (no link merging required,
/// e.g. inside a `Block::Comment` where links are not clickable).
pub fn html_to_blocks(html: &str) -> Vec<Block> {
    html_to_page(html).blocks
}

/// A story's discussion as model blocks (cached as JSON for ten minutes).
pub fn discussion(site: Site, it: &Item, dir: Option<&Path>) -> Option<Vec<Block>> {
    let file = dir.map(|d| d.join("comments").join(format!("{}.json", crate::feed::page_id(&it.id))));
    let fresh =
        file.as_ref().and_then(|f| f.metadata().ok()?.modified().ok()?.elapsed().ok()).is_some_and(|a| a < FRESH);
    if fresh {
        if let Some(data) = file.as_ref().and_then(|f| std::fs::read(f).ok()) {
            if let Ok(c) = serde_json::from_slice::<Vec<Comment>>(&data) {
                return Some(discussion_blocks(&c));
            }
        }
    }
    let comments = match site {
        Site::Hn(_) => {
            let id = it.id.strip_prefix("hn:")?;
            http_json(&format!("https://hn.algolia.com/api/v1/items/{id}")).map(|v| hn_comments(&v))
        }
        Site::Slashdot => it.link.as_deref().and_then(slashdot_comments),
        Site::Lobsters => {
            let id = it.id.strip_prefix("lobsters:")?;
            http_json(&format!("{LOBSTERS}s/{id}.json")).map(|v| lobsters_comments(&v))
        }
    };
    match comments {
        Some(c) => {
            if let Some(f) = &file {
                let _ = std::fs::create_dir_all(f.parent().unwrap_or(Path::new(".")));
                if let Ok(json) = serde_json::to_vec(&c) {
                    let _ = std::fs::write(f, json);
                }
            }
            Some(discussion_blocks(&c))
        }
        // Offline: use the cached JSON (even if stale)
        None => file
            .and_then(|f| std::fs::read(f).ok())
            .and_then(|data| serde_json::from_slice::<Vec<Comment>>(&data).ok())
            .map(|c| discussion_blocks(&c)),
    }
}

/// Algolia's tree of a story's comments
pub fn hn_comments(v: &serde_json::Value) -> Vec<Comment> {
    let op = v.get("author").and_then(|a| a.as_str()).unwrap_or("").to_string();
    hn_comments_inner(v, &op)
}

fn hn_comments_inner(v: &serde_json::Value, op: &str) -> Vec<Comment> {
    let Some(children) = v.get("children").and_then(|c| c.as_array()) else { return Vec::new() };
    children
        .iter()
        .filter_map(|c| {
            let replies = hn_comments_inner(c, op);
            let text = c.get("text").and_then(|t| t.as_str()).unwrap_or("");
            let author = c.get("author").and_then(|a| a.as_str());
            // Deleted, with nobody answering: gone
            if author.is_none() && text.is_empty() && replies.is_empty() {
                return None;
            }
            let html = if text.is_empty() {
                "<p>[deleted]</p>".to_string()
            } else if text.starts_with('<') {
                text.to_string()
            } else {
                // Algolia's text: the first paragraph without a <p>
                format!("<p>{text}")
            };
            // `id` (a number) in the answer for a story with its comments;
            // `objectID` (text) where Algolia searches
            let comment_id = c
                .get("id")
                .and_then(|v| v.as_u64().map(|n| n.to_string()).or_else(|| v.as_str().map(String::from)))
                .or_else(|| c.get("objectID").and_then(|v| v.as_str()).map(String::from))
                .unwrap_or_default();
            let author_str = author.unwrap_or("[deleted]").to_string();
            let is_op = !op.is_empty() && author_str == op;
            Some(Comment {
                id: if comment_id.is_empty() { comment_id } else { format!("hn:{comment_id}") },
                op: is_op,
                author: author_str,
                when: c.get("created_at").and_then(|d| d.as_str()).and_then(crate::feed::date).unwrap_or_default(),
                score: None,
                title: None,
                html,
                replies,
            })
        })
        .collect()
}

/// A Slashdot story's comments: its `comments.pl` page with every comment
fn slashdot_comments(link: &str) -> Option<Vec<Comment>> {
    let page = String::from_utf8_lossy(&crate::source::http_get(link).ok()?).to_string();
    let sid = regex::Regex::new(r"discussion_id\((\d+)\)").ok()?.captures(&page)?[1].to_string();
    let host = link.split("://").nth(1)?.split('/').next()?;
    let url = format!("https://{host}/comments.pl?sid={sid}&threshold=-1&mode=nested&commentsort=0");
    let html = String::from_utf8_lossy(&crate::source::http_get(&url).ok()?).to_string();
    Some(parse_slashdot(&html))
}

/// Slashdot's comments: `ul#commentlisting`, a `li.comment` per comment,
/// its replies in the `ul` after it
pub fn parse_slashdot(html: &str) -> Vec<Comment> {
    use scraper::{ElementRef, Html, Selector};
    let sel = |s: &str| Selector::parse(s).expect("a selector");
    let doc = Html::parse_document(html);
    let Some(list) = doc.select(&sel("ul#commentlisting")).next() else { return Vec::new() };
    fn text(e: ElementRef) -> String {
        e.text().collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
    }
    fn comments(ul: ElementRef, sel: &dyn Fn(&str) -> Selector) -> Vec<Comment> {
        let mut out = Vec::new();
        for li in ul.children().filter_map(ElementRef::wrap) {
            let v = li.value();
            let Some(id) = v.attr("id").and_then(|i| i.strip_prefix("tree_")) else { continue };
            // Below the threshold: no text on the page
            let Some(body) = li.select(&sel(&format!("#comment_body_{id}"))).next() else { continue };
            let one = |s: String| li.select(&sel(&s)).next().map(text).filter(|t| !t.is_empty());
            let author = one(format!("#comment_top_{id} .by a")).unwrap_or_else(|| "Anonymous Coward".into());
            let title = one(format!("#comment_link_{id}"));
            let score = one(format!("#comment_score_{id}")).map(|s| s.trim_matches(['(', ')', ' ']).to_string());
            let when = one(format!("#comment_otherdetails_{id}"))
                .map(|w| w.trim_start_matches("on ").split(" (").next().unwrap_or("").trim().to_string())
                .unwrap_or_default();
            let replies =
                li.select(&sel(&format!("#commtree_{id}"))).next().map(|ul| comments(ul, sel)).unwrap_or_default();
            out.push(Comment {
                id: format!("slashdot:{id}"),
                author,
                when,
                score,
                title,
                html: body.inner_html(),
                replies,
                op: false,
            });
        }
        out
    }
    comments(list, &sel)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sites() {
        assert_eq!(site_of("https://news.ycombinator.com/"), Some(Site::Hn("")));
        assert_eq!(site_of("news.ycombinator.com/news"), Some(Site::Hn("")));
        assert_eq!(site_of("https://news.ycombinator.com/newest"), Some(Site::Hn("newest")));
        assert_eq!(site_of("https://news.ycombinator.com/item?id=1"), None);
        assert_eq!(hn_item_of("https://news.ycombinator.com/item?id=42"), Some(42));
        assert_eq!(site_of("https://slashdot.org/"), Some(Site::Slashdot));
        assert_eq!(site_of("https://rss.slashdot.org/Slashdot/slashdotMain"), Some(Site::Slashdot));
        assert_eq!(site_of("https://tech.slashdot.org/story/26/12/03/x"), None);
        assert_eq!(hn_list("new").as_deref(), Some("https://news.ycombinator.com/newest"));
        assert_eq!(hn_list("").as_deref(), Some("https://news.ycombinator.com/"));
        assert_eq!(epoch_of("1970-01-02 00:00"), Some(86400.0));
    }
}
