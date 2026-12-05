//! API documentation from DevDocs (devdocs.io): 853 docs (Python, Rust,
//! Git, Bash, pandas, …), each one a book. A doc is downloaded once into
//! the cache (its `index.json`: the entries by name and type; its
//! `db.json`: every page's HTML), and again when DevDocs has a newer one.
//! Entries can be looked up by name (`tomes docs python~3.14 open`, `:doc`,
//! `gK`).

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use serde::Deserialize;

use crate::source::Source;

/// Locations like `devdocs:python~3.14`
pub const PREFIX: &str = "devdocs:";

const UA: &str = concat!("tomes/", env!("CARGO_PKG_VERSION"), " (a terminal reader)");

/// A doc in DevDocs' catalog
#[derive(Clone, Debug, Deserialize)]
pub struct Doc {
    pub name: String,
    pub slug: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub release: Option<String>,
    #[serde(default)]
    pub mtime: u64,
    #[serde(default)]
    pub db_size: u64,
    #[serde(default)]
    pub attribution: Option<String>,
}

impl Doc {
    /// `Python 3.14`
    pub fn title(&self) -> String {
        match self.version.as_deref().filter(|v| !v.is_empty()) {
            Some(v) => format!("{} {v}", self.name),
            None => self.name.clone(),
        }
    }
}

/// An entry of a doc: `open` (Built-in Functions) at `library/functions#open`
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Entry {
    pub name: String,
    pub path: String,
    #[serde(rename = "type", default)]
    pub kind: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Index {
    pub entries: Vec<Entry>,
    #[serde(default)]
    pub types: Vec<serde_json::Value>,
}

fn cache() -> Option<PathBuf> {
    crate::config::cache_dir().map(|d| d.join("devdocs"))
}

/// A download that gives up when there's no connection (and has time for
/// Rust's 70 MB)
fn get(url: &str) -> Option<Vec<u8>> {
    static AGENT: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new();
    let agent = AGENT.get_or_init(|| {
        ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_global(Some(Duration::from_secs(600)))
            .user_agent(UA)
            .build()
            .into()
    });
    let mut resp = agent.get(url).call().ok()?;
    resp.body_mut().with_config().limit(512 * 1024 * 1024).read_to_vec().ok()
}

/// DevDocs' catalog: from the cache when it's younger than a week
pub fn catalog() -> Vec<Doc> {
    // Tests never fetch it (or write it into anyone's cache)
    if cfg!(test) {
        return Vec::new();
    }
    let file = catalog_file();
    let fresh = catalog_is_fresh();
    let cached = || file.as_ref().and_then(|f| std::fs::read(f).ok());
    let data = if fresh { cached() } else { None }.or_else(|| {
        let d = get("https://devdocs.io/docs.json")?;
        if let Some(f) = &file {
            let _ = std::fs::create_dir_all(f.parent().unwrap_or(std::path::Path::new(".")));
            let _ = std::fs::write(f, &d);
        }
        Some(d)
    });
    data.or_else(cached).and_then(|d| serde_json::from_slice(&d).ok()).unwrap_or_default()
}

fn catalog_file() -> Option<PathBuf> {
    cache().map(|c| c.join("docs.json"))
}

/// Whether the catalog in the cache is new enough (a week old at most)
pub fn catalog_is_fresh() -> bool {
    catalog_file()
        .and_then(|f| f.metadata().ok()?.modified().ok()?.elapsed().ok())
        .is_some_and(|a| a < Duration::from_secs(7 * 86400))
}

/// The catalog as it is in the cache, however old (nothing is downloaded:
/// for the library page, which must open at once)
pub fn catalog_cached() -> Vec<Doc> {
    if cfg!(test) {
        return Vec::new();
    }
    catalog_file().and_then(|f| std::fs::read(f).ok()).and_then(|d| serde_json::from_slice(&d).ok()).unwrap_or_default()
}

/// The docs downloaded into the cache: (slug, title)
pub fn downloaded() -> Vec<(String, String)> {
    let Some(dir) = cache() else { return Vec::new() };
    let mut v: Vec<(String, String)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("db.json").exists())
        .filter_map(|e| {
            let meta: Doc = serde_json::from_slice(&std::fs::read(e.path().join("meta.json")).ok()?).ok()?;
            Some((meta.slug.clone(), meta.title()))
        })
        .collect();
    v.sort();
    v
}

/// A doc's slug from what people type: `python` is the newest Python
/// downloaded (else in the catalog), `python~3.14` itself
pub fn resolve(name: &str, catalog: &[Doc]) -> Option<String> {
    let name = name.trim().to_lowercase();
    let have = downloaded();
    if have.iter().any(|(s, _)| *s == name) || catalog.iter().any(|d| d.slug == name) {
        return Some(name);
    }
    // `python`: `python~3.14` (the first in the catalog is the newest)
    let base = |s: &str| s.split('~').next().unwrap_or(s).to_string();
    have.iter()
        .map(|(s, _)| s.clone())
        .find(|s| base(s) == name)
        .or_else(|| catalog.iter().find(|d| base(&d.slug) == name).map(|d| d.slug.clone()))
}

/// Download a doc (or a newer one) into the cache; its directory
pub fn download(doc: &Doc) -> anyhow::Result<PathBuf> {
    let dir = cache().ok_or_else(|| anyhow::anyhow!("no cache directory"))?.join(&doc.slug);
    let meta_file = dir.join("meta.json");
    let have: Option<u64> = std::fs::read(&meta_file)
        .ok()
        .and_then(|d| serde_json::from_slice::<serde_json::Value>(&d).ok())
        .and_then(|v| v.get("mtime").and_then(|m| m.as_u64()));
    if have.is_some_and(|m| m >= doc.mtime) && dir.join("db.json").exists() {
        return Ok(dir);
    }
    let base = format!("https://documents.devdocs.io/{}", doc.slug);
    let index = get(&format!("{base}/index.json?{}", doc.mtime))
        .ok_or_else(|| anyhow::anyhow!("can't download {}", doc.slug))?;
    let db =
        get(&format!("{base}/db.json?{}", doc.mtime)).ok_or_else(|| anyhow::anyhow!("can't download {}", doc.slug))?;
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join("index.json"), index)?;
    std::fs::write(dir.join("db.json"), db)?;
    let meta = serde_json::json!({
        "name": doc.name, "slug": doc.slug, "version": doc.version, "release": doc.release,
        "mtime": doc.mtime, "db_size": doc.db_size, "attribution": doc.attribution,
    });
    std::fs::write(meta_file, meta.to_string())?;
    Ok(dir)
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// `library/functions#open`: the page (`library/functions.html`) and the
/// anchor
pub fn page_of(path: &str) -> (String, Option<String>) {
    let (p, a) = match path.split_once('#') {
        Some((p, a)) => (p, Some(a.to_string())),
        None => (path, None),
    };
    (format!("{p}.html"), a)
}

/// The entries that are `name`: the same name first, then ones that end in
/// it (`str.split` for `split`, `Vec::push` for `push`), then that start
/// with it
pub fn lookup<'a>(entries: &'a [Entry], name: &str) -> Vec<&'a Entry> {
    (0..3).map(|level| lookup_at(entries, name, level)).find(|f| !f.is_empty()).unwrap_or_default()
}

/// How closely: 0 the same name, 1 also one that ends in it (`str.split`
/// for `split`), 2 also one that starts with it
pub fn lookup_at<'a>(entries: &'a [Entry], name: &str, level: u8) -> Vec<&'a Entry> {
    let n = name.trim().trim_end_matches("()").to_lowercase();
    if n.is_empty() {
        return Vec::new();
    }
    let lower = |e: &Entry| e.name.to_lowercase().trim_end_matches("()").to_string();
    let found: Vec<&Entry> = match level {
        0 => entries.iter().filter(|e| lower(e) == n).collect(),
        1 => entries
            .iter()
            .filter(|e| {
                let l = lower(e);
                [".", "::", "#", " ", "/"].iter().any(|sep| l.ends_with(&format!("{sep}{n}")))
            })
            .collect(),
        _ => entries.iter().filter(|e| lower(e).starts_with(&n)).take(50).collect(),
    };
    found
}

/// A doc as a book
pub struct DocSource {
    meta: Doc,
    index: Index,
    pages: HashMap<String, String>,
    wanted: Option<String>,
}

impl DocSource {
    /// A doc by its slug (downloaded when it isn't, or when there's a newer
    /// one), open at an entry if asked (`python~3.14 open`)
    pub fn new(spec: &str) -> anyhow::Result<Self> {
        let (doc, entry) = match spec.trim().split_once(char::is_whitespace) {
            Some((d, e)) => (d, Some(e.trim())),
            None => (spec.trim(), None),
        };
        let catalog = catalog();
        let slug = resolve(doc, &catalog)
            .ok_or_else(|| anyhow::anyhow!("no doc {doc:?} in DevDocs (`tomes docs --all` lists them)"))?;
        let dir = match catalog.iter().find(|d| d.slug == slug) {
            Some(d) => download(d)?,
            // Offline, or a doc DevDocs dropped: the one in the cache
            None => cache()
                .map(|c| c.join(&slug))
                .filter(|d| d.join("db.json").exists())
                .ok_or_else(|| anyhow::anyhow!("{slug}: not downloaded"))?,
        };
        let mut s = Self::from_dir(&dir)?;
        // `@library/functions#open`: that entry's page
        if let Some(path) = entry.and_then(|e| e.strip_prefix('@')) {
            s.wanted = Some(page_of(path).0);
        } else if let Some(e) = entry {
            let found = lookup(&s.index.entries, e);
            let first = found.first().ok_or_else(|| anyhow::anyhow!("nothing called {e:?} in {}", s.meta.title()))?;
            s.wanted = Some(page_of(&first.path).0);
        }
        Ok(s)
    }

    /// A doc from its files (`meta.json`, `index.json`, `db.json`)
    pub fn from_dir(dir: &std::path::Path) -> anyhow::Result<Self> {
        let meta: Doc = serde_json::from_slice(&std::fs::read(dir.join("meta.json"))?)?;
        let index: Index = serde_json::from_slice(&std::fs::read(dir.join("index.json"))?)?;
        let pages: HashMap<String, String> = serde_json::from_slice(&std::fs::read(dir.join("db.json"))?)?;
        Ok(DocSource { meta, index, pages, wanted: None })
    }

    pub fn entries(&self) -> &[Entry] {
        &self.index.entries
    }

    /// The types, in DevDocs' order
    fn types(&self) -> Vec<String> {
        let mut v: Vec<String> =
            self.index.types.iter().filter_map(|t| t.get("name").and_then(|n| n.as_str()).map(String::from)).collect();
        for e in &self.index.entries {
            if !v.contains(&e.kind) {
                v.push(e.kind.clone());
            }
        }
        v
    }

    /// The pages of a type, each once: (page, its first entry's name)
    fn pages_of(&self, kind: &str) -> Vec<(String, String)> {
        let mut seen = std::collections::HashSet::new();
        self.index
            .entries
            .iter()
            .filter(|e| e.kind == kind)
            .filter_map(|e| {
                let (p, _) = page_of(&e.path);
                seen.insert(p.clone()).then(|| (p, e.name.clone()))
            })
            .collect()
    }

    fn page(&self, title: &str, nav: &str, body: &str) -> Vec<u8> {
        format!(
            "<html><head><meta name=\"generator\" content=\"tomes markdown\"><title>{}</title></head><body>{nav}<main>{body}</main></body></html>",
            escape(title)
        )
        .into_bytes()
    }
}

/// Links within a doc (`library/functions#open`) as pages of the book
fn link_pages(html: &str) -> String {
    let re = regex::Regex::new(r##"href="([^"#:]+?)(\.html)?(#[^"]*)?""##).expect("a regex");
    re.replace_all(html, |c: &regex::Captures| {
        let p = &c[1];
        if p.starts_with('/') {
            return c[0].to_string();
        }
        format!("href=\"{p}.html{}\"", c.get(3).map(|m| m.as_str()).unwrap_or(""))
    })
    .to_string()
}

fn slug(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect()
}

impl Source for DocSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        if path == "index.html" {
            // The outline: the types, their pages below
            let mut nav = String::from("<nav id=\"tomes-files\"><ul>");
            nav.push_str(&format!(
                "<li data-depth=\"0\"><a href=\"index.html\">{}</a></li>",
                escape(&self.meta.title())
            ));
            let mut body = format!("<h1>{}</h1><ul>", escape(&self.meta.title()));
            for t in self.types() {
                let pages = self.pages_of(&t);
                if pages.is_empty() {
                    continue;
                }
                let tp = format!("types/{}.html", slug(&t));
                nav.push_str(&format!("<li data-depth=\"0\"><a href=\"{tp}\">{}</a></li>", escape(&t)));
                body.push_str(&format!("<li><a href=\"{tp}\">{}</a>: {} pages</li>", escape(&t), pages.len()));
                for (p, name) in pages {
                    nav.push_str(&format!(
                        "<li data-depth=\"1\"><a href=\"{}\">{}</a></li>",
                        escape(&p),
                        escape(&name)
                    ));
                }
            }
            nav.push_str("</ul></nav>");
            body.push_str("</ul>");
            if let Some(a) = &self.meta.attribution {
                body.push_str(&format!("<p><em>{a}</em></p><p><em>From DevDocs (devdocs.io)</em></p>"));
            }
            return Some(self.page(&self.meta.title(), &nav, &body));
        }
        if let Some(t) = path.strip_prefix("types/").and_then(|p| p.strip_suffix(".html")) {
            let kind = self.types().into_iter().find(|k| slug(k) == t)?;
            let mut body = format!("<h1>{}</h1><ul>", escape(&kind));
            for e in self.index.entries.iter().filter(|e| e.kind == kind) {
                let (p, a) = page_of(&e.path);
                let href = match a {
                    Some(a) => format!("../{p}#{a}"),
                    None => format!("../{p}"),
                };
                body.push_str(&format!("<li><a href=\"{}\"><code>{}</code></a></li>", escape(&href), escape(&e.name)));
            }
            body.push_str("</ul>");
            return Some(self.page(&kind, "", &body));
        }
        let key = path.strip_suffix(".html")?;
        let html = self.pages.get(key)?;
        // Links relative to the page's folder stay that way
        Some(self.page(key.rsplit('/').next().unwrap_or(key), "", &link_pages(html)))
    }
    fn key(&self) -> String {
        format!("{PREFIX}{}", self.meta.slug)
    }
    fn wanted(&self) -> Option<String> {
        self.wanted.clone()
    }
    fn web_url(&self, path: &str) -> Option<String> {
        Some(format!(
            "https://devdocs.io/{}/{}",
            self.meta.slug,
            path.trim_end_matches(".html").trim_end_matches("index")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_links_and_lookup() {
        assert_eq!(page_of("library/functions#open"), ("library/functions.html".into(), Some("open".into())));
        assert_eq!(
            link_pages(r##"<a href="library/os#os.walk">walk</a> <a href="#x">x</a> <a href="https://a.org/">a</a>"##),
            r##"<a href="library/os.html#os.walk">walk</a> <a href="#x">x</a> <a href="https://a.org/">a</a>"##
        );
        let e = |name: &str| Entry { name: name.into(), path: "p".into(), kind: "t".into() };
        let entries = vec![e("open()"), e("os.open()"), e("str.split()"), e("splitlines"), e("Vec::push")];
        assert_eq!(lookup(&entries, "open").iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["open()"]);
        assert_eq!(lookup(&entries, "split").iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["str.split()"]);
        assert_eq!(lookup(&entries, "push").iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["Vec::push"]);
        assert_eq!(lookup(&entries, "splitl").iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["splitlines"]);
    }
}
