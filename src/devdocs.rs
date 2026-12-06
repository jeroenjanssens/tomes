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

use crate::model::build::{linked, PageBuilder};
use crate::model::{Block, Run, Style};
use crate::source::Source;

/// Locations like `devdocs:python~3.14`
pub const PREFIX: &str = "devdocs:";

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
    /// `Python 3.14`, `CMake 4.5` (uses version_label: version if set, else release)
    pub fn title(&self) -> String {
        match self.version_label() {
            Some(v) => format!("{} {v}", self.name),
            None => self.name.clone(),
        }
    }

    /// The family name: "Python", "CMake", "GCC" (the `name` field)
    pub fn family(&self) -> &str {
        &self.name
    }

    /// The version label: `version` if set, else `release`, else `None`.
    /// "3.14" for Python 3.14, "4.5" for CMake (the newest, whose slug has
    /// no version), "5.3" for Bash.
    pub fn version_label(&self) -> Option<&str> {
        self.version.as_deref().filter(|v| !v.is_empty()).or_else(|| self.release.as_deref().filter(|r| !r.is_empty()))
    }
}

/// A family of docs sharing a name: "Python" with 3.15, 3.14, … under it
#[derive(Clone, Debug)]
pub struct DocFamily {
    pub name: String,
    /// Versions in catalog order (newest first)
    pub versions: Vec<Doc>,
}

impl DocFamily {
    /// The newest version label
    pub fn newest_label(&self) -> Option<&str> {
        self.versions.first().and_then(|d| d.version_label())
    }
}

/// Group the catalog by family (name), keeping catalog order within each
/// family (newest first) and family order by first appearance.
pub fn group_catalog(docs: &[Doc]) -> Vec<DocFamily> {
    let mut order: Vec<String> = Vec::new();
    let mut map: HashMap<String, Vec<Doc>> = HashMap::new();
    for doc in docs {
        let name = doc.name.clone();
        if !map.contains_key(&name) {
            order.push(name.clone());
        }
        map.entry(name).or_default().push(doc.clone());
    }
    order
        .into_iter()
        .map(|name| {
            let versions = map.remove(&name).unwrap_or_default();
            DocFamily { name, versions }
        })
        .collect()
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

/// Where DevDocs downloads go (a download you chose to keep)
pub fn devdocs_dir() -> Option<PathBuf> {
    crate::config::data_dir().map(|d| d.join("devdocs"))
}

fn cache() -> Option<PathBuf> {
    devdocs_dir()
}

/// A download that gives up when there's no connection (and has time for
/// Rust's 70 MB)
fn get(url: &str) -> Option<Vec<u8>> {
    crate::net::get(url, &crate::net::no_cancel()).ok()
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
/// downloaded (else in the catalog), `python~3.14` or `python@3.14` itself.
pub fn resolve(name: &str, catalog: &[Doc]) -> Option<String> {
    // `python@3.12` → `python~3.12`
    let name = name.trim().to_lowercase();
    let name = if let Some((base, ver)) = name.split_once('@') { format!("{base}~{ver}") } else { name };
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

/// Resolve a family name to "your version": last read (from `docs_versions`),
/// else the newest downloaded, else the newest in the catalog.
pub fn resolve_your_version<'a>(
    family: &str,
    docs_versions: &std::collections::HashMap<String, String>,
    catalog: &'a [Doc],
) -> Option<&'a Doc> {
    let family_lc = family.to_lowercase();
    // 1. Last read
    if let Some(slug) = docs_versions.get(&family_lc) {
        if let Some(d) = catalog.iter().find(|d| d.slug == *slug) {
            return Some(d);
        }
    }
    let have = downloaded();
    let have_slugs: std::collections::HashSet<&str> = have.iter().map(|(s, _)| s.as_str()).collect();
    // 2. Newest downloaded
    if let Some(d) =
        catalog.iter().find(|d| d.family().to_lowercase() == family_lc && have_slugs.contains(d.slug.as_str()))
    {
        return Some(d);
    }
    // 3. Newest in catalog
    catalog.iter().find(|d| d.family().to_lowercase() == family_lc)
}

/// The catalog from the fixture file for tests
#[cfg(test)]
pub fn catalog_fixture() -> Vec<Doc> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/devdocs/docs.json");
    serde_json::from_slice(&std::fs::read(path).expect("devdocs fixture")).expect("parse fixture")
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

/// Decode HTML entities like `&copy;` → `©`
fn decode_html(s: &str) -> String {
    let doc = scraper::Html::parse_fragment(s);
    doc.root_element().text().collect()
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
    fn page(&self, path: &str) -> Option<crate::model::Page> {
        if path == "index.html" {
            let mut pb = PageBuilder::new(path);
            pb = pb.h(1, self.meta.title());
            let mut items = Vec::new();
            for t in self.types() {
                let pages = self.pages_of(&t);
                if pages.is_empty() {
                    continue;
                }
                let tp = format!("types/{}.html", slug(&t));
                let idx = pb.internal(&tp);
                let runs = vec![linked(&t, idx), Run::plain(format!(": {} pages", pages.len()))];
                items.push(vec![Block::Para(runs)]);
            }
            pb = pb.list(false, items);
            if let Some(a) = &self.meta.attribution {
                pb = pb.para(vec![Run {
                    text: decode_html(a),
                    style: Style { italic: true, ..Default::default() },
                    link: None,
                }]);
                pb = pb.para(vec![Run {
                    text: "From DevDocs (devdocs.io)".to_string(),
                    style: Style { italic: true, ..Default::default() },
                    link: None,
                }]);
            }
            return Some(pb.build());
        }
        if let Some(t) = path.strip_prefix("types/").and_then(|p| p.strip_suffix(".html")) {
            let kind = self.types().into_iter().find(|k| slug(k) == t)?;
            let mut pb = PageBuilder::new(path);
            pb = pb.h(1, &kind);
            let mut items = Vec::new();
            for e in self.index.entries.iter().filter(|e| e.kind == kind) {
                let (p, a) = page_of(&e.path);
                let href = match a {
                    Some(a) => format!("../{p}#{a}"),
                    None => format!("../{p}"),
                };
                let idx = pb.internal(&href);
                let name_run =
                    Run { text: e.name.clone(), style: Style { code: true, ..Default::default() }, link: Some(idx) };
                items.push(vec![Block::Para(vec![name_run])]);
            }
            pb = pb.list(false, items);
            return Some(pb.build());
        }
        None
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

    #[test]
    fn doc_family_and_version_label() {
        let docs = catalog_fixture();
        // Python 3.14 has name "Python", version "3.14"
        let py = docs.iter().find(|d| d.slug == "python~3.14").unwrap();
        assert_eq!(py.family(), "Python");
        assert_eq!(py.version_label(), Some("3.14"));

        // CMake (newest, no version): version_label falls back to release
        let cmake = docs.iter().find(|d| d.slug == "cmake").unwrap();
        assert_eq!(cmake.family(), "CMake");
        assert_eq!(cmake.version_label(), Some("4.5"));

        // Bash (no version, release only)
        let bash = docs.iter().find(|d| d.slug == "bash").unwrap();
        assert_eq!(bash.family(), "Bash");
        assert_eq!(bash.version_label(), Some("5.3"));
    }

    #[test]
    fn group_catalog_families_and_order() {
        let docs = catalog_fixture();
        let groups = group_catalog(&docs);

        // 4 families: Python, CMake, GCC, Bash
        assert_eq!(groups.len(), 4);
        assert_eq!(groups[0].name, "Python");
        assert_eq!(groups[1].name, "CMake");
        assert_eq!(groups[2].name, "GCC");
        assert_eq!(groups[3].name, "Bash");

        // Python has 4 versions; newest first
        let python = &groups[0];
        assert_eq!(python.versions.len(), 4);
        assert_eq!(python.versions[0].slug, "python~3.15");
        assert_eq!(python.versions[3].slug, "python~3.12");

        // CMake: first entry (newest) has empty version, uses release
        let cmake = &groups[1];
        assert_eq!(cmake.versions[0].slug, "cmake");
        assert_eq!(cmake.newest_label(), Some("4.5"));

        // GCC: variants (16 CPP) are under GCC alongside 16
        let gcc = &groups[2];
        let slugs: Vec<&str> = gcc.versions.iter().map(|d| d.slug.as_str()).collect();
        assert!(slugs.contains(&"gcc~16"));
        assert!(slugs.contains(&"gcc~16_cpp"));

        // Bash has 1 version
        assert_eq!(groups[3].versions.len(), 1);
    }

    #[test]
    fn resolve_at_syntax() {
        let docs = catalog_fixture();
        // `python@3.12` resolves to `python~3.12` slug
        let slug = resolve("python@3.12", &docs);
        assert_eq!(slug.as_deref(), Some("python~3.12"));

        // `python~3.14` works directly
        let slug2 = resolve("python~3.14", &docs);
        assert_eq!(slug2.as_deref(), Some("python~3.14"));

        // `cmake` resolves to the newest (slug = "cmake")
        let slug3 = resolve("cmake", &docs);
        assert_eq!(slug3.as_deref(), Some("cmake"));
    }
}
