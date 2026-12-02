//! Where a book comes from: embedded in the binary, a directory with
//! Quarto's output, or a website (cached for offline use).

use std::path::{Path, PathBuf};

pub trait Source: Send + Sync {
    /// Read a file, relative to the book root
    fn read(&self, path: &str) -> Option<Vec<u8>>;
    /// Shown in the status line and used as the key for saved state
    fn key(&self) -> String;
    /// The page that opens first
    fn start(&self) -> String {
        "index.html".to_string()
    }
    /// The URL of a page on the web, if known
    fn web_url(&self, _path: &str) -> Option<String> {
        None
    }
    /// A local file for a path (to open in another program)
    fn local_path(&self, _path: &str) -> Option<PathBuf> {
        None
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
        let dir = dirs::cache_dir()?.join(crate::config::app_name()).join("embedded");
        let file = dir.join(path);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent).ok()?;
        }
        std::fs::write(&file, data).ok()?;
        Some(file)
    }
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

/// A book on the web. Every file is cached, so it also works offline later.
pub struct UrlSource {
    base: String,
    start: String,
    cache: Option<PathBuf>,
}

impl UrlSource {
    pub fn new(url: &str) -> Self {
        let (base, start) = if url.ends_with('/') {
            (url.to_string(), "index.html".to_string())
        } else if let Some((b, f)) = url.rsplit_once('/') {
            if f.contains('.') {
                (format!("{b}/"), f.to_string())
            } else {
                (format!("{url}/"), "index.html".to_string())
            }
        } else {
            (format!("{url}/"), "index.html".to_string())
        };
        let host_path: String = base
            .split("://")
            .nth(1)
            .unwrap_or(&base)
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' })
            .collect();
        let cache = dirs::cache_dir().map(|d| d.join(crate::config::app_name()).join("online").join(host_path));
        UrlSource { base, start, cache }
    }
}

impl Source for UrlSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        let cached = self.cache.as_ref().map(|c| c.join(path));
        let url = format!("{}{}", self.base, path);
        let fetched = (|| -> anyhow::Result<Vec<u8>> {
            let mut resp = ureq::get(&url).header("User-Agent", concat!("tomes/", env!("CARGO_PKG_VERSION"))).call()?;
            Ok(resp.body_mut().with_config().limit(64 * 1024 * 1024).read_to_vec()?)
        })();
        match fetched {
            Ok(data) => {
                if let Some(c) = &cached {
                    if let Some(parent) = c.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let _ = std::fs::write(c, &data);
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
    if location.starts_with("http://") || location.starts_with("https://") {
        return Ok(std::sync::Arc::new(UrlSource::new(location)));
    }
    let expanded = match location.strip_prefix("~/") {
        Some(rest) => dirs::home_dir().map(|h| h.join(rest)).unwrap_or_else(|| PathBuf::from(location)),
        None => PathBuf::from(location),
    };
    if !expanded.exists() {
        anyhow::bail!("{location}: no such file or directory, and not a URL");
    }
    Ok(std::sync::Arc::new(DirSource::new(&expanded)?))
}

/// The key of the welcome page (`tomes` without a book)
pub const WELCOME: &str = "tomes:welcome";

/// A page with the books from the library, for when there's no book yet
pub struct WelcomeSource;

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

impl Source for WelcomeSource {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        if path != "index.html" {
            return None;
        }
        let mut items = String::new();
        for e in crate::library::BOOKS {
            let by =
                if e.publisher.is_empty() { e.authors.to_string() } else { format!("{} ({})", e.authors, e.publisher) };
            items.push_str(&format!(
                "<li><a href=\"tomes:open:{}\">{}</a> by {}</li>\n",
                escape(e.url),
                escape(e.title),
                escape(&by)
            ));
        }
        let html = format!(
            r#"<html><head><title>tomes</title></head><body><main id="quarto-document-content">
<header id="title-block-header"><h1 class="title">tomes</h1>
<p class="subtitle">Read books made with Quarto in your terminal</p></header>
<p>Press <code>Space o</code> to pick a book, or follow one of the links below (<code>Tab</code> and <code>Enter</code>, <code>f</code>, or a click). You can also start <code>tomes</code> with a URL or a path, like <code>tomes https://r4ds.hadley.nz/</code> or <code>tomes ./_book</code>.</p>
<p>Press <code>?</code> for all keys and <code>q</code> to quit.</p>
<h2>Free books made with Quarto</h2>
<ul>
{items}</ul>
<p>Data Science at the Command Line is also available on its own, with the book built in: <code>uvx dsatcl</code>.</p>
</main></body></html>"#
        );
        Some(html.into_bytes())
    }
    fn key(&self) -> String {
        WELCOME.to_string()
    }
}
