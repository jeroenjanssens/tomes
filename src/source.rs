//! Where a book comes from: embedded in the binary, a directory with
//! a book's output, or a website (cached, for speed and for offline use).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

/// How many days a book from the web is read from the cache before tomes
/// checks the web again (0: always check). From the configuration.
static CACHE_DAYS: AtomicU64 = AtomicU64::new(7);

pub fn set_cache_days(days: u64) {
    CACHE_DAYS.store(days, Ordering::Relaxed);
}

pub fn cache_days() -> u64 {
    CACHE_DAYS.load(Ordering::Relaxed)
}

/// Feed read state to apply to the next FeedSource: (visited, unread_marked, hide_read)
static FEED_STATE: std::sync::Mutex<Option<(Vec<String>, Vec<String>, bool)>> = std::sync::Mutex::new(None);

/// Set the read state for the next feed opened (visited hrefs, explicitly
/// unread hrefs, and whether to hide read items)
pub fn set_next_feed_state(visited: Vec<String>, unread_marked: Vec<String>, hide_read: bool) {
    if let Ok(mut g) = FEED_STATE.lock() {
        *g = Some((visited, unread_marked, hide_read));
    }
}

/// Take the read state for the next feed (used once)
pub fn take_feed_state() -> Option<(Vec<String>, Vec<String>, bool)> {
    FEED_STATE.lock().ok().and_then(|mut g| g.take())
}

/// Download the next book from the web again, instead of reading the cache
static REFRESH: AtomicBool = AtomicBool::new(false);

/// Whether the next book is to be downloaded again (and that's used up)
pub fn take_refresh() -> bool {
    REFRESH.swap(false, Ordering::Relaxed)
}

pub fn refresh_next() {
    REFRESH.store(true, Ordering::Relaxed);
}

/// The stamp in a book's cache directory: when the book was last downloaded
const FETCHED: &str = ".fetched";

/// Where books from the web are cached
pub fn online_cache_dir() -> Option<PathBuf> {
    crate::config::cache_dir().map(|d| d.join("online"))
}

/// A web request that gives up instead of hanging when there's no internet
pub fn http_get(url: &str) -> anyhow::Result<Vec<u8>> {
    static AGENT: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new();
    let agent = AGENT.get_or_init(|| {
        ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(5)))
            .timeout_global(Some(Duration::from_secs(120)))
            .user_agent(concat!("tomes/", env!("CARGO_PKG_VERSION"), " (a terminal reader)"))
            .build()
            .into()
    });
    let mut resp = agent.get(url).call()?;
    Ok(resp.body_mut().with_config().limit(256 * 1024 * 1024).read_to_vec()?)
}

pub trait Source: Send + Sync {
    /// Read a file, relative to the book root
    fn read(&self, path: &str) -> Option<Vec<u8>>;
    /// Shown in the status line and used as the key for saved state
    fn key(&self) -> String;
    /// The page that opens first
    fn start(&self) -> String {
        "index.html".to_string()
    }
    /// The page the location asked for (`tldr:tar` in the book of all tldr
    /// pages), which wins over where you left off
    fn wanted(&self) -> Option<String> {
        None
    }
    /// Whether a page loads in the background (for `Ctrl-p`): not the
    /// 20,000 library functions among the man pages
    fn preload(&self, _path: &str) -> bool {
        true
    }
    /// The URL of a page on the web, if known
    fn web_url(&self, _path: &str) -> Option<String> {
        None
    }
    /// A local file for a path (to open in another program)
    fn local_path(&self, _path: &str) -> Option<PathBuf> {
        None
    }
    /// For the "all unread" river: the original (feed_key, item_href) for
    /// this item href, so that marking it read propagates to the right feed
    fn river_item_origin(&self, _href: &str) -> Option<(String, String)> {
        None
    }
    /// An EPUB: its format comes from the file, not from the HTML
    fn is_epub(&self) -> bool {
        false
    }
}

/// A book built into the program (dsatcl builds in Data Science at the
/// Command Line): files from a function, e.g. what `rust-embed` provides
pub struct StaticSource {
    /// What it's called in the saved state and the list of books
    pub key: &'static str,
    /// Where the same book is on the web
    pub url: &'static str,
    pub files: fn(&str) -> Option<std::borrow::Cow<'static, [u8]>>,
}

impl Source for StaticSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        (self.files)(path).map(|d| d.into_owned())
    }
    fn key(&self) -> String {
        self.key.to_string()
    }
    fn web_url(&self, path: &str) -> Option<String> {
        Some(format!("{}{}", self.url, path))
    }
    fn local_path(&self, path: &str) -> Option<PathBuf> {
        // Write the file to the cache, so another program can open it
        let data = self.read(path)?;
        let dir = crate::config::cache_dir()?.join("embedded");
        let file = dir.join(path);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent).ok()?;
        }
        std::fs::write(&file, data).ok()?;
        Some(file)
    }
}

/// An EPUB file: a ZIP, read into memory when it's opened
pub struct EpubSource {
    path: PathBuf,
    files: std::collections::HashMap<String, Vec<u8>>,
    start: String,
}

impl EpubSource {
    pub fn new(path: &Path) -> anyhow::Result<Self> {
        let path = path.canonicalize()?;
        let data = std::fs::read(&path)?;
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(data))
            .map_err(|e| anyhow::anyhow!("{}: not an EPUB ({e})", path.display()))?;
        let mut files = std::collections::HashMap::new();
        for i in 0..zip.len() {
            let Ok(mut f) = zip.by_index(i) else { continue };
            if f.is_dir() {
                continue;
            }
            let name = f.name().to_string();
            let mut buf = Vec::new();
            if std::io::Read::read_to_end(&mut f, &mut buf).is_ok() {
                files.insert(name, buf);
            }
        }
        let mut src = EpubSource { path: path.clone(), files, start: String::new() };
        if crate::formats::epub::has_drm(&src) {
            anyhow::bail!("{}: this EPUB is protected with DRM; tomes can't read it", path.display());
        }
        let Some(pkg) = crate::formats::epub::package(&src) else {
            anyhow::bail!("{}: not an EPUB (no META-INF/container.xml or OPF file)", path.display());
        };
        src.start = pkg.spine.first().cloned().unwrap_or_default();
        if src.start.is_empty() {
            anyhow::bail!("{}: this EPUB has no pages", path.display());
        }
        Ok(src)
    }
}

impl Source for EpubSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        let p = path.trim_start_matches("./");
        self.files.get(p).or_else(|| self.files.get(&crate::formats::epub::percent_decode(p))).cloned()
    }
    fn key(&self) -> String {
        self.path.display().to_string()
    }
    fn start(&self) -> String {
        self.start.clone()
    }
    fn local_path(&self, path: &str) -> Option<PathBuf> {
        // Extract the file, so another program (or the image code) can open it
        let data = self.read(path)?;
        let hash = self
            .path
            .display()
            .to_string()
            .bytes()
            .fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
        let file = crate::config::cache_dir()?.join("epub").join(format!("{hash:016x}")).join(path);
        if !file.starts_with(crate::config::cache_dir()?) {
            return None;
        }
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent).ok()?;
        }
        std::fs::write(&file, data).ok()?;
        Some(file)
    }
    fn is_epub(&self) -> bool {
        true
    }
}

/// Markdown files: one, or a directory of them. A `.md` page is read as
/// HTML (made by `formats::markdown`); everything else (images) as it is.
pub struct MarkdownSource {
    root: PathBuf,
    /// The files, in reading order: (path, title)
    files: Vec<(String, String)>,
    start: String,
}

fn is_markdown(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("md") || e.eq_ignore_ascii_case("markdown"))
}

impl MarkdownSource {
    /// A file, or the Markdown files in a directory (README or index first)
    pub fn new(path: &Path) -> anyhow::Result<Self> {
        let path = path.canonicalize()?;
        let (root, mut names) = if path.is_file() {
            let root = path.parent().unwrap_or(Path::new("/")).to_path_buf();
            (root, vec![path.file_name().unwrap().to_string_lossy().to_string()])
        } else {
            let mut names: Vec<String> = std::fs::read_dir(&path)?
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_file() && is_markdown(p))
                .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
                .collect();
            names.sort_by_key(|n| {
                let l = n.to_lowercase();
                (!(l.starts_with("readme") || l.starts_with("index")), l)
            });
            (path.clone(), names)
        };
        if names.is_empty() {
            anyhow::bail!("{}: no Markdown files", path.display());
        }
        let files: Vec<(String, String)> = names
            .drain(..)
            .map(|n| {
                let text = std::fs::read_to_string(root.join(&n)).unwrap_or_default();
                let title = crate::formats::markdown::title_of(&text).unwrap_or_else(|| n.clone());
                (n, title)
            })
            .collect();
        let start = files[0].0.clone();
        Ok(MarkdownSource { root, files, start })
    }
}

impl Source for MarkdownSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        let p = self.root.join(path);
        if !p.starts_with(&self.root) {
            return None;
        }
        let data = std::fs::read(&p).ok()?;
        if is_markdown(&p) {
            // The start page lists the files, for the outline
            let files: &[(String, String)] = if path == self.start { &self.files } else { &[] };
            return Some(crate::formats::markdown::to_html(&String::from_utf8_lossy(&data), files).into_bytes());
        }
        Some(data)
    }
    fn key(&self) -> String {
        if self.files.len() == 1 {
            self.root.join(&self.start).display().to_string()
        } else {
            self.root.display().to_string()
        }
    }
    fn start(&self) -> String {
        self.start.clone()
    }
    fn local_path(&self, path: &str) -> Option<PathBuf> {
        let p = self.root.join(path);
        p.exists().then_some(p)
    }
}

/// A directory with Markdown files and no book's HTML
fn markdown_dir(dir: &Path) -> bool {
    let has_html = ["index.html", "_book/index.html", "_site/index.html", "book/index.html", "_build/html/index.html"]
        .iter()
        .any(|p| dir.join(p).exists())
        || std::fs::read_dir(dir)
            .map(|r| r.flatten().any(|e| e.path().extension().is_some_and(|x| x == "html")))
            .unwrap_or(false);
    !has_html && std::fs::read_dir(dir).map(|r| r.flatten().any(|e| is_markdown(&e.path()))).unwrap_or(false)
}

/// The one EPUB in a directory that has no book of its own
fn single_epub(dir: &Path) -> Option<PathBuf> {
    if dir.join("index.html").exists() {
        return None;
    }
    let epubs: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("epub")))
        .collect();
    (epubs.len() == 1).then(|| epubs[0].clone())
}

pub struct DirSource {
    root: PathBuf,
    start: String,
}

impl DirSource {
    pub fn new(path: &Path) -> anyhow::Result<Self> {
        let path = path.canonicalize()?;
        if path.is_file() {
            let root = path.parent().unwrap_or(Path::new("/")).to_path_buf();
            let start = path.file_name().unwrap().to_string_lossy().to_string();
            return Ok(DirSource { root, start });
        }
        // A project: look for its output directory (Quarto, bookdown,
        // Jupyter Book, mdBook)
        let mut root = path.clone();
        if !root.join("index.html").exists() {
            for out in ["_book", "_site", "docs", "_output", "_build/html", "book"] {
                if root.join(out).join("index.html").exists() {
                    root = root.join(out);
                    break;
                }
            }
        }
        if !root.join("index.html").exists() {
            let first = std::fs::read_dir(&root)?
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .filter(|n| n.ends_with(".html"))
                .min();
            match first {
                Some(f) => return Ok(DirSource { root, start: f }),
                None => anyhow::bail!("no HTML files in {}", path.display()),
            }
        }
        Ok(DirSource { root, start: "index.html".into() })
    }
}

impl Source for DirSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        let p = self.root.join(path);
        if !p.starts_with(&self.root) {
            return None;
        }
        std::fs::read(p).ok()
    }
    fn key(&self) -> String {
        self.root.display().to_string()
    }
    fn start(&self) -> String {
        self.start.clone()
    }
    fn local_path(&self, path: &str) -> Option<PathBuf> {
        let p = self.root.join(path);
        p.exists().then_some(p)
    }
}

/// A book on the web. Every file is cached. For `cache_days` after a book
/// was downloaded, it's read from the cache (only missing files are
/// downloaded); after that, from the web, with the cache for when that fails.
pub struct UrlSource {
    base: String,
    start: String,
    cache: Option<PathBuf>,
    /// Read from the cache first
    fresh: bool,
    /// Only from the cache, never from the web (searching your books)
    offline: bool,
}

impl UrlSource {
    pub fn new(url: &str) -> Self {
        let (base, start) = split_url(url);
        let cache = online_cache_dir().map(|d| d.join(cache_name(&base)));
        let days = CACHE_DAYS.load(Ordering::Relaxed);
        let refresh = take_refresh();
        let fresh = !refresh
            && days > 0
            && cache.as_ref().is_some_and(|c| {
                fetched_at(c).and_then(|t| t.elapsed().ok()).is_some_and(|age| age < Duration::from_secs(days * 86400))
            });
        UrlSource { base, start, cache, fresh, offline: false }
    }

    /// A book from the cache only (nothing is downloaded), if it's there
    pub fn cached_only(url: &str) -> Option<Self> {
        // Not `new`: that would use up a `--refresh` meant for the book being read
        let (base, start) = split_url(url);
        let cache = online_cache_dir().map(|d| d.join(cache_name(&base)));
        let s = UrlSource { base, start, cache, fresh: true, offline: true };
        s.cache.as_ref().is_some_and(|c| c.join(&s.start).exists()).then_some(s)
    }
}

/// The base URL (ending in `/`) and the start page
fn split_url(url: &str) -> (String, String) {
    // Just the host: `https://r4ds.hadley.nz`
    let after_scheme = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    if url.ends_with('/') || !after_scheme.contains('/') {
        let base = if url.ends_with('/') { url.to_string() } else { format!("{url}/") };
        return (base, "index.html".to_string());
    }
    if url.ends_with('/') {
        (url.to_string(), "index.html".to_string())
    } else if let Some((b, f)) = url.rsplit_once('/') {
        if f.contains('.') {
            (format!("{b}/"), f.to_string())
        } else {
            (format!("{url}/"), "index.html".to_string())
        }
    } else {
        (format!("{url}/"), "index.html".to_string())
    }
}

/// The directory name for a book's cache: `r4ds.hadley.nz_`
fn cache_name(base: &str) -> String {
    base.split("://")
        .nth(1)
        .unwrap_or(base)
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' })
        .collect()
}

/// The cache directory of a book on the web, if it has one
pub fn cache_dir_of(url: &str) -> Option<PathBuf> {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return None;
    }
    let dir = online_cache_dir()?.join(cache_name(&split_url(url).0));
    dir.exists().then_some(dir)
}

/// The key that a book at this location is saved under (without reading it,
/// and without downloading anything)
pub fn key_of(location: &str) -> Option<String> {
    match key_from_address(location) {
        Some(k) => k,
        None => open_location(location).ok().map(|s| s.key()),
    }
}

/// The key of a book from its address alone (nothing is opened): for the
/// name of a book that's loading. A book on disk: its path (as its key
/// usually is).
pub fn key_of_address(location: &str) -> Option<String> {
    match key_from_address(location) {
        Some(k) => k,
        None => expand(location).canonicalize().ok().map(|p| p.display().to_string()),
    }
}

fn expand(location: &str) -> PathBuf {
    match location.strip_prefix("~/") {
        Some(rest) => dirs::home_dir().map(|h| h.join(rest)).unwrap_or_else(|| PathBuf::from(location)),
        None => PathBuf::from(location),
    }
}

/// What to call a book that isn't open yet, from its location:
/// `Hacker News`, `man ls`, `r4ds.hadley.nz`, `_book`
pub fn describe(location: &str) -> String {
    let l = location.trim();
    if let Some(site) = crate::news::site_of(l) {
        return match site {
            crate::news::Site::Hn(_) => "Hacker News",
            crate::news::Site::Slashdot => "Slashdot",
            crate::news::Site::Lobsters => "Lobsters",
        }
        .to_string();
    }
    if crate::news::hn_item_of(l).is_some() {
        return "Hacker News".to_string();
    }
    if let Some(id) = crate::arxiv::paper_of(l).filter(|_| !Path::new(l).exists()) {
        return format!("arXiv {id}");
    }
    if let Some((_, title)) = crate::wikipedia::article_of(l) {
        return title.replace('_', " ");
    }
    if let Some(repo) = crate::github::repo_of(l) {
        return repo;
    }
    // Unread river
    if l == crate::feed::unread::UNREAD_PREFIX {
        return "All unread".to_string();
    }
    if let Some(tag) = l.strip_prefix(&format!("{}:", crate::feed::unread::UNREAD_PREFIX)) {
        return format!("All unread: {tag}");
    }
    let prefixed = [
        (crate::man::PREFIX, "man", "the man pages"),
        (crate::tldr::PREFIX, "tldr", "the tldr pages"),
        (crate::info::PREFIX, "info", "the GNU manuals"),
        (crate::devdocs::PREFIX, "the docs of", "DevDocs"),
        (crate::cmdhelp::PREFIX, "the help of", "the help"),
    ];
    for (prefix, what, all) in prefixed {
        if let Some(rest) = l.strip_prefix(prefix) {
            let rest = rest.trim();
            return if rest.is_empty() { all.to_string() } else { format!("{what} {rest}") };
        }
    }
    let l = l.strip_prefix(crate::feed::PREFIX).unwrap_or(l);
    if let Some(rest) = l.strip_prefix("https://").or_else(|| l.strip_prefix("http://")) {
        let rest = rest.strip_prefix("www.").unwrap_or(rest);
        let rest = rest.split(['?', '#']).next().unwrap_or(rest).trim_end_matches('/');
        let rest = rest.strip_suffix("/index.html").unwrap_or(rest);
        return rest.to_string();
    }
    let path = expand(l);
    let path = path.canonicalize().unwrap_or(path);
    path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| l.to_string())
}

/// The key of a book on the web from its address alone (opening it would
/// download it); `None` when the address doesn't tell (a book on disk is
/// quick to open). In the order `open_location` tries them.
fn key_from_address(location: &str) -> Option<Option<String>> {
    if let Some(b) = built_in() {
        if location == b.key || location == b.url {
            return None;
        }
    }
    if let Some(id) = crate::arxiv::paper_of(location).filter(|_| !Path::new(location).exists()) {
        return Some(Some(format!("{}{id}", crate::arxiv::PREFIX)));
    }
    if let Some((lang, _)) = crate::wikipedia::article_of(location) {
        return Some(Some(format!("{}{lang}", crate::wikipedia::PREFIX)));
    }
    let feed = |url: &str| {
        let site = crate::news::site_of(url).or(crate::news::hn_item_of(url).map(|_| crate::news::Site::Hn("")));
        let url = match site {
            Some(crate::news::Site::Hn(_)) => crate::news::address(crate::news::Site::Hn("")),
            Some(s) => crate::news::address(s),
            None => url.to_string(),
        };
        format!("{}{url}", crate::feed::PREFIX)
    };
    if crate::news::site_of(location).is_some() || crate::news::hn_item_of(location).is_some() {
        return Some(Some(feed(location)));
    }
    if crate::catalog::is_epub_url(location) {
        // The downloaded file's (none before it's downloaded)
        let file = crate::catalog::epub_file(location)?;
        return Some(file.canonicalize().ok().map(|p| p.display().to_string()));
    }
    if let Some(repo) = crate::github::repo_of(location) {
        return Some(Some(format!("{}{repo}", crate::github::PREFIX)));
    }
    if location.starts_with("http://") || location.starts_with("https://") {
        return Some(Some(split_url(location).0));
    }
    if location.starts_with(crate::man::PREFIX) {
        return Some(Some(crate::man::PREFIX.to_string()));
    }
    if let Some(url) = location.strip_prefix(crate::feed::PREFIX) {
        return Some(Some(feed(url)));
    }
    if location.starts_with(crate::tldr::PREFIX) {
        return Some(Some(crate::tldr::PREFIX.to_string()));
    }
    if let Some(spec) = location.strip_prefix(crate::info::PREFIX) {
        if !Path::new(spec).is_file() {
            return Some(Some(crate::info::PREFIX.to_string()));
        }
    }
    None
}

/// When the book in this cache directory was last downloaded
pub fn fetched_at(dir: &Path) -> Option<SystemTime> {
    std::fs::metadata(dir.join(FETCHED)).and_then(|m| m.modified()).ok()
}

impl Source for UrlSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        let cached = self.cache.as_ref().map(|c| c.join(path));
        if self.offline {
            return cached.and_then(|c| std::fs::read(c).ok());
        }
        if self.fresh {
            if let Some(data) = cached.as_ref().and_then(|c| std::fs::read(c).ok()) {
                return Some(data);
            }
        }
        let mut got = http_get(&format!("{}{}", self.base, path));
        // `…/the-year-in-science` isn't a directory with an `index.html`
        // but the page itself (an article)
        if got.is_err() && path == "index.html" && path == self.start {
            got = http_get(self.base.trim_end_matches('/'));
        }
        match got {
            Ok(data) => {
                if let Some(c) = &cached {
                    if let Some(parent) = c.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let _ = std::fs::write(c, &data);
                    if path == self.start {
                        if let Some(dir) = &self.cache {
                            let _ = std::fs::write(dir.join(FETCHED), "");
                        }
                    }
                }
                Some(data)
            }
            Err(_) => cached.and_then(|c| std::fs::read(c).ok()),
        }
    }
    fn key(&self) -> String {
        self.base.clone()
    }
    fn start(&self) -> String {
        self.start.clone()
    }
    fn web_url(&self, path: &str) -> Option<String> {
        Some(format!("{}{}", self.base, path))
    }
    fn local_path(&self, path: &str) -> Option<PathBuf> {
        let c = self.cache.as_ref()?.join(path);
        c.exists().then_some(c)
    }
}

static BUILT_IN: std::sync::OnceLock<std::sync::Arc<StaticSource>> = std::sync::OnceLock::new();

/// The book built into this program, if any
pub fn set_built_in(source: StaticSource) {
    let _ = BUILT_IN.set(std::sync::Arc::new(source));
}

pub fn built_in() -> Option<std::sync::Arc<StaticSource>> {
    BUILT_IN.get().cloned()
}

/// Which `Service` a book's key or location belongs to, if it belongs to one
pub fn service_of(location: &str) -> Option<crate::config::Service> {
    use crate::config::Service;
    if location.starts_with(crate::man::PREFIX) {
        return Some(Service::Man);
    }
    if location.starts_with(crate::tldr::PREFIX) {
        return Some(Service::Tldr);
    }
    if location.starts_with(crate::info::PREFIX) {
        return Some(Service::Info);
    }
    if location.starts_with(crate::devdocs::PREFIX) {
        return Some(Service::Devdocs);
    }
    if location.starts_with(crate::cmdhelp::PREFIX) {
        return Some(Service::Help);
    }
    if location.starts_with(crate::arxiv::PREFIX) {
        return Some(Service::Arxiv);
    }
    if location.starts_with(crate::wikipedia::PREFIX) {
        return Some(Service::Wikipedia);
    }
    if location.starts_with(crate::github::PREFIX) {
        return Some(Service::Github);
    }
    if let Some(url) = location.strip_prefix(crate::feed::PREFIX) {
        // The curated news sites
        if crate::news::site_of(url).is_some() {
            match crate::news::site_of(url) {
                Some(crate::news::Site::Hn(_)) => return Some(Service::HackerNews),
                Some(crate::news::Site::Slashdot) => return Some(Service::Slashdot),
                Some(crate::news::Site::Lobsters) => return Some(Service::Lobsters),
                None => {}
            }
        }
        return Some(Service::Feeds);
    }
    None
}

/// A book from a location: a URL, a directory or HTML file, or the key of
/// the book built into the program
pub fn open_location(location: &str) -> anyhow::Result<std::sync::Arc<dyn Source>> {
    if let Some(b) = built_in() {
        if location == b.key || location == b.url {
            // Built without the book's files: read it from the web
            if (b.files)("index.html").is_none() {
                return Ok(std::sync::Arc::new(UrlSource::new(b.url)));
            }
            return Ok(b);
        }
    }
    use crate::config::{enabled, Service};
    // An arXiv paper: its abstract, and its HTML version (`2401.04088` alone
    // only when there's no such file here)
    if let Some(id) = crate::arxiv::paper_of(location).filter(|_| !Path::new(location).exists()) {
        if enabled(Service::Arxiv) {
            return Ok(std::sync::Arc::new(crate::arxiv::ArxivSource::new(&id)?));
        }
        // Off: open as a plain web page (the arxiv: prefix has no URL to fall through to)
        if let Some(url) = location.strip_prefix(crate::arxiv::PREFIX) {
            return Ok(std::sync::Arc::new(UrlSource::new(&format!("https://arxiv.org/abs/{url}"))));
        }
        // arxiv URL — fall through to UrlSource below
    }
    // Wikipedia: an article, in the book of its language
    if let Some((lang, title)) = crate::wikipedia::article_of(location) {
        if enabled(Service::Wikipedia) {
            return Ok(std::sync::Arc::new(crate::wikipedia::WikipediaSource::new(&lang, &title)?));
        }
        // Off: open the Wikipedia article as a plain web page
        return Ok(std::sync::Arc::new(UrlSource::new(&format!("https://{lang}.wikipedia.org/wiki/{title}"))));
    }
    // Hacker News and Slashdot: their stories, with the discussions
    if let Some(site) = crate::news::site_of(location) {
        let svc = match site {
            crate::news::Site::Hn(_) => Service::HackerNews,
            crate::news::Site::Slashdot => Service::Slashdot,
            crate::news::Site::Lobsters => Service::Lobsters,
        };
        if enabled(svc) {
            return Ok(std::sync::Arc::new(crate::feed::FeedSource::new(location, false, take_refresh())?));
        }
        // Off: fall through to UrlSource below
    } else if crate::news::hn_item_of(location).is_some() && enabled(Service::HackerNews) {
        return Ok(std::sync::Arc::new(crate::feed::FeedSource::new(location, false, take_refresh())?));
        // HN item with hacker-news off: fall through to UrlSource below
    }
    // An EPUB on the web (from a catalog): downloaded once
    if crate::catalog::is_epub_url(location) {
        return Ok(std::sync::Arc::new(EpubSource::new(&crate::catalog::download_epub(location)?)?));
    }
    // A GitHub repo: its README and docs
    if let Some(repo) = crate::github::repo_of(location) {
        if enabled(Service::Github) {
            return Ok(std::sync::Arc::new(crate::github::GitHubSource::new(&repo)?));
        }
        // Off: fall through to UrlSource below (github.com URLs work)
    }
    if location.starts_with("http://") || location.starts_with("https://") {
        return Ok(std::sync::Arc::new(UrlSource::new(location)));
    }
    if let Some(spec) = location.strip_prefix(crate::man::PREFIX) {
        Service::Man.require()?;
        return Ok(std::sync::Arc::new(crate::man::ManSource::new(spec)?));
    }
    // The "all unread" river: `feeds:unread` or `feeds:unread:TAG`
    if location == crate::feed::unread::UNREAD_PREFIX
        || location.starts_with(&format!("{}:", crate::feed::unread::UNREAD_PREFIX))
    {
        Service::Feeds.require()?;
        let state = crate::config::State::load();
        return crate::feed::unread::open(location, &state);
    }
    if let Some(url) = location.strip_prefix(crate::feed::PREFIX) {
        Service::Feeds.require()?;
        // `full_text = true` in your list: items open as their article
        let full_text = crate::library::books().0.iter().any(|e| e.url == url && e.full_text == Some(true));
        return Ok(std::sync::Arc::new(crate::feed::FeedSource::new(url, full_text, take_refresh())?));
    }
    if let Some(spec) = location.strip_prefix(crate::devdocs::PREFIX) {
        Service::Devdocs.require()?;
        return Ok(std::sync::Arc::new(crate::devdocs::DocSource::new(spec)?));
    }
    if let Some(cmd) = location.strip_prefix(crate::cmdhelp::PREFIX) {
        Service::Help.require()?;
        return Ok(std::sync::Arc::new(crate::cmdhelp::HelpSource::new(cmd)?));
    }
    if let Some(name) = location.strip_prefix(crate::tldr::PREFIX) {
        Service::Tldr.require()?;
        return Ok(std::sync::Arc::new(crate::tldr::TldrSource::new(name)?));
    }
    if let Some(spec) = location.strip_prefix(crate::info::PREFIX) {
        Service::Info.require()?;
        // A file is a book of its own; a name, or none, is all manuals
        if Path::new(spec).is_file() {
            return Ok(std::sync::Arc::new(crate::info::InfoSource::new(spec)?));
        }
        return Ok(std::sync::Arc::new(crate::info::InfoCollection::new(spec)?));
    }
    let expanded = expand(location);
    if !expanded.exists() {
        anyhow::bail!("{location}: no such file or directory, and not a URL");
    }
    if expanded.is_file() && expanded.extension().is_some_and(|e| e.eq_ignore_ascii_case("epub")) {
        return Ok(std::sync::Arc::new(EpubSource::new(&expanded)?));
    }
    if let Some(epub) = expanded.is_dir().then(|| single_epub(&expanded)).flatten() {
        return Ok(std::sync::Arc::new(EpubSource::new(&epub)?));
    }
    let name = expanded.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    if expanded.is_file() && (name.ends_with(".info") || name.ends_with(".info.gz")) {
        return Ok(std::sync::Arc::new(crate::info::InfoSource::new(&expanded.display().to_string())?));
    }
    if expanded.is_file() && is_markdown(&expanded) || expanded.is_dir() && markdown_dir(&expanded) {
        return Ok(std::sync::Arc::new(MarkdownSource::new(&expanded)?));
    }
    Ok(std::sync::Arc::new(DirSource::new(&expanded)?))
}

/// The key of the empty book behind the library, when no book was read yet
pub const NO_BOOK: &str = "tomes:none";

/// An empty book, for when there's no book yet: the library is shown over it
pub struct NoBook;

impl Source for NoBook {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        (path == "index.html").then(|| {
            b"<html><head><title>tomes</title></head><body><main><p>Space o opens the library.</p></main></body></html>"
                .to_vec()
        })
    }
    fn key(&self) -> String {
        NO_BOOK.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_and_cache_names() {
        assert_eq!(split_url("https://r4ds.hadley.nz/"), ("https://r4ds.hadley.nz/".into(), "index.html".into()));
        assert_eq!(split_url("https://r4ds.hadley.nz"), ("https://r4ds.hadley.nz/".into(), "index.html".into()));
        assert_eq!(split_url("https://x.org/book/intro.html"), ("https://x.org/book/".into(), "intro.html".into()));
        assert_eq!(cache_name("https://otexts.com/fpp3/"), "otexts.com_fpp3_");
    }

    #[test]
    fn keys_without_opening_the_books() {
        // As the books' own keys (opening these would download them)
        assert_eq!(key_of("https://r4ds.hadley.nz/intro.html").as_deref(), Some("https://r4ds.hadley.nz/"));
        assert_eq!(key_of("https://r4ds.hadley.nz").as_deref(), Some("https://r4ds.hadley.nz/"));
        let hn = Some("feed:https://news.ycombinator.com/");
        assert_eq!(key_of("https://news.ycombinator.com/newest").as_deref(), hn);
        assert_eq!(key_of("https://news.ycombinator.com/item?id=42").as_deref(), hn);
        assert_eq!(key_of("feed:https://news.ycombinator.com/ask").as_deref(), hn);
        assert_eq!(key_of("feed:https://example.org/rss").as_deref(), Some("feed:https://example.org/rss"));
        assert_eq!(key_of("https://lobste.rs/").as_deref(), Some("feed:https://lobste.rs/"));
        assert_eq!(key_of("arxiv:2401.04088").as_deref(), Some("arxiv:2401.04088"));
        assert_eq!(key_of("https://github.com/jqlang/jq").as_deref(), Some("github:jqlang/jq"));
        assert_eq!(key_of("man:ls").as_deref(), Some("man:"));
        assert_eq!(key_of("tldr:tar").as_deref(), Some("tldr:"));
        // A book on disk: opened (that's quick)
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/mdbook/book");
        assert_eq!(key_of(dir), Some(open_location(dir).unwrap().key()));
        assert_eq!(key_of_address(dir), key_of(dir));
    }

    #[test]
    fn names_of_books_that_are_loading() {
        assert_eq!(describe("https://news.ycombinator.com/"), "Hacker News");
        assert_eq!(describe("https://news.ycombinator.com/item?id=42"), "Hacker News");
        assert_eq!(describe("https://lobste.rs/"), "Lobsters");
        assert_eq!(describe("https://r4ds.hadley.nz/"), "r4ds.hadley.nz");
        assert_eq!(describe("https://www.example.org/book/index.html"), "example.org/book");
        assert_eq!(describe("man:ls"), "man ls");
        assert_eq!(describe("man:"), "the man pages");
        assert_eq!(describe("tldr:tar"), "tldr tar");
        assert_eq!(describe("arxiv:2401.04088"), "arXiv 2401.04088");
        assert_eq!(describe("github:jqlang/jq"), "jqlang/jq");
        assert_eq!(describe("tests/fixtures/mdbook/book"), "book");
    }
}
