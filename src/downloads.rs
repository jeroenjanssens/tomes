//! Downloading a whole book into the data directory.
//!
//! What the user chooses to keep (`O` in the library, `:download` in the
//! reader) is fetched page by page into `data_dir/downloads/<name>/` — the
//! same naming as the cache, so the source finds it without extra bookkeeping.
//! The download survives `tomes cache --clear` and macOS emptying the cache.
//!
//! A download is "complete" when every page is there and a `.manifest` marker
//! file has been written. A failed page is retried on the next `:download`.
//!
//! When a complete download is older than `cache_days`, tomes refreshes it
//! page by page in the background when the book is opened. The old pages
//! serve until each new one arrives.
//!
//! # API for the library
//!
//! ```ignore
//! use tomes::downloads;
//!
//! // Start a download (returns a TaskHandle; drop it to cancel)
//! let handle = downloads::start(key, title, pages, base_url, tx);
//!
//! // Query progress (in-flight or complete)
//! if let Some(s) = downloads::status(&key) {
//!     println!("{}/{} pages, complete={}", s.done, s.total, s.complete);
//! }
//!
//! // Size and removal
//! let bytes = downloads::size(&key);
//! downloads::remove(&key)?;
//! ```

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use crate::tasks::{self, Cancel, TaskHandle};

/// Marker file that means every page was fetched successfully
const MANIFEST: &str = ".manifest";

/// In-memory progress for running (or just-finished) downloads
static PROGRESS: LazyLock<Mutex<HashMap<String, (usize, usize)>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

// ------------------------------------------------------------------ directory

/// Directory name for a web book's download: `r4ds.hadley.nz_`
/// (same scheme as the cache; `key` is the base URL with trailing slash)
fn dir_name(key: &str) -> String {
    crate::source::cache_name(key)
}

/// The download directory for a book by key (regardless of whether it exists).
pub fn download_dir(key: &str) -> Option<PathBuf> {
    Some(crate::config::data_dir()?.join("downloads").join(dir_name(key)))
}

/// The download directory, only when it already has at least the manifest.
pub fn download_dir_if_exists(key: &str) -> Option<PathBuf> {
    let dir = download_dir(key)?;
    // We consider the download "usable" when the directory exists, even if
    // the manifest hasn't been written yet (the pages fetched so far are good).
    dir.exists().then_some(dir)
}

/// True when every page was fetched and the manifest is written.
pub fn is_complete(key: &str) -> bool {
    download_dir(key).is_some_and(|d| d.join(MANIFEST).exists())
}

/// True when the manifest is older than `cache_days` (the download needs a refresh).
pub fn needs_refresh(key: &str) -> bool {
    let days = crate::source::cache_days();
    if days == 0 {
        return true;
    }
    download_dir(key)
        .and_then(|d| std::fs::metadata(d.join(MANIFEST)).and_then(|m| m.modified()).ok())
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|age| age >= Duration::from_secs(days * 86400))
}

// ------------------------------------------------------------------ public API

/// The status of a download: how far it is and whether it is complete.
pub struct Status {
    pub done: usize,
    pub total: usize,
    pub complete: bool,
}

/// The status of a download started in this session, or `None` if unknown.
///
/// When the download was started before this session, returns a `Status` with
/// `complete = true` if the manifest exists (and `done`/`total` are 0).
pub fn status(key: &str) -> Option<Status> {
    if let Ok(map) = PROGRESS.lock() {
        if let Some(&(done, total)) = map.get(key) {
            return Some(Status { done, total, complete: is_complete(key) });
        }
    }
    if is_complete(key) {
        return Some(Status { done: 0, total: 0, complete: true });
    }
    None
}

/// Remove the download for `key` (the whole directory).
// Used by the library page (src/libpage/); not yet wired up.
#[allow(dead_code)]
pub fn remove(key: &str) -> std::io::Result<()> {
    let dir =
        download_dir(key).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no data directory"))?;
    if dir.exists() {
        std::fs::remove_dir_all(dir)?;
    }
    // Remove from in-memory progress so status() reflects the removal
    if let Ok(mut map) = PROGRESS.lock() {
        map.remove(key);
    }
    Ok(())
}

/// Disk size of the download for `key` (0 when there is no download).
// Used by the library page (src/libpage/); not yet wired up.
#[allow(dead_code)]
pub fn size(key: &str) -> u64 {
    let Some(dir) = download_dir(key).filter(|d| d.exists()) else { return 0 };
    dir_size(&dir)
}

fn dir_size(dir: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else { return 0 };
    entries
        .flatten()
        .map(|e| {
            let p = e.path();
            if p.is_dir() {
                dir_size(&p)
            } else {
                e.metadata().map(|m| m.len()).unwrap_or(0)
            }
        })
        .sum()
}

// ------------------------------------------------------------------ starting

/// Start downloading all pages of a web book.
///
/// `key` is the book's base URL (e.g. `"https://r4ds.hadley.nz/"`).
/// `title` is used for the status-line messages.
/// `pages` is the ordered list of page hrefs (e.g. `"index.html"`,
/// `"chapter1.html"`, …).
/// Progress goes to `tx` as `Msg::DownloadProgress` and `Msg::DownloadDone`.
///
/// Dropping the returned handle cancels the task.
pub fn start(
    key: String,
    title: String,
    pages: Vec<String>,
    base_url: String,
    tx: Sender<crate::app::Msg>,
) -> TaskHandle {
    // Record initial progress so status() shows something immediately
    if let Ok(mut map) = PROGRESS.lock() {
        map.insert(key.clone(), (0, pages.len()));
    }
    tasks::spawn(move |cancel| run(key, title, pages, base_url, cancel, tx, false))
}

/// Fetch every page of a downloaded book again, quietly (no progress
/// messages). A page is replaced only when its new copy has arrived; at the
/// end comes `Msg::DownloadRefreshed`.
pub fn refresh(
    key: String,
    title: String,
    pages: Vec<String>,
    base_url: String,
    tx: Sender<crate::app::Msg>,
) -> TaskHandle {
    tasks::spawn(move |cancel| run(key, title, pages, base_url, cancel, tx, true))
}

// ------------------------------------------------------------------ task

fn run(
    key: String,
    title: String,
    pages: Vec<String>,
    base_url: String,
    cancel: Cancel,
    tx: Sender<crate::app::Msg>,
    refresh: bool,
) {
    let Some(dir) = download_dir(&key) else { return };
    if let Err(e) = std::fs::create_dir_all(&dir) {
        let _ = tx.send(crate::app::Msg::DownloadFailed(key, title, e.to_string()));
        return;
    }

    let total = pages.len();
    let mut done = 0;
    let mut failed = 0;
    let progress = |done: usize| {
        if let Ok(mut map) = PROGRESS.lock() {
            map.insert(key.clone(), (done, total));
        }
        if !refresh {
            let _ = tx.send(crate::app::Msg::DownloadProgress(key.clone(), title.clone(), done, total));
        }
    };

    for page in &pages {
        if cancel.is_cancelled() {
            return;
        }

        let page_path = dir.join(page);

        // If the page is already there (from a previous partial download or
        // a currently-running refresh), count it and move on.
        // (A refresh fetches it again.)
        if page_path.exists() && !refresh {
            done += 1;
            progress(done);
            continue;
        }

        // Create parent directory for nested paths like `chapter1/index.html`
        if let Some(parent) = page_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let url = format!("{base_url}{page}");
        match crate::net::get(&url, &cancel) {
            Ok(data) => {
                // Download images referenced in this page before marking
                // it done, so the page opens fully offline.
                download_images(&data, page, &base_url, &dir, &cancel);

                if cancel.is_cancelled() {
                    return;
                }
                // Write next to it and rename, so the old copy serves
                // until the new one is whole
                let tmp = page_path.with_extension("part");
                if std::fs::write(&tmp, data).and_then(|_| std::fs::rename(&tmp, &page_path)).is_ok() {
                    done += 1;
                } else {
                    let _ = std::fs::remove_file(&tmp);
                    failed += 1;
                }
            }
            Err(_) if cancel.is_cancelled() => return,
            Err(_) => failed += 1, // the next :download tries it again
        }
        progress(done);
    }

    if cancel.is_cancelled() {
        return;
    }
    if let Ok(mut map) = PROGRESS.lock() {
        map.remove(&key);
    }
    if failed == 0 {
        // Every page is there: the manifest says so, and when
        let _ = std::fs::write(dir.join(MANIFEST), b"");
    }
    let msg = if refresh {
        crate::app::Msg::DownloadRefreshed(key)
    } else if failed == 0 {
        crate::app::Msg::DownloadDone(key, title)
    } else {
        let why = format!("{failed} of {total} pages didn't come; :download tries them again");
        crate::app::Msg::DownloadFailed(key, title, why)
    };
    let _ = tx.send(msg);
}

// ------------------------------------------------------------------ images

/// Download images referenced in `html` and save them next to `page_href`
/// in the download `dir`, using `base_url` to construct the full URLs.
fn download_images(html: &[u8], page_href: &str, base_url: &str, dir: &Path, cancel: &Cancel) {
    for src in extract_image_srcs(html) {
        if cancel.is_cancelled() {
            return;
        }
        let Some(rel_path) = resolve_image_path(page_href, &src) else { continue };
        let dest = dir.join(&rel_path);
        if dest.exists() {
            continue; // already have it
        }
        if let Some(parent) = dest.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let url = format!("{base_url}{rel_path}");
        if let Ok(data) = crate::net::get(&url, cancel) {
            let _ = std::fs::write(&dest, data);
        }
    }
}

/// Extract `src` values from `<img>` tags in HTML.
fn extract_image_srcs(html: &[u8]) -> Vec<String> {
    // A simple byte-scan: find `<img` then look for `src=` within the tag.
    // Not a full HTML parser, but correct for well-formed book HTML.
    let text = match std::str::from_utf8(html) {
        Ok(s) => s,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(tag_start) = text[pos..].find("<img").map(|i| pos + i) {
        // Find end of tag
        let tag_end = text[tag_start..].find('>').map(|i| tag_start + i + 1).unwrap_or(text.len());
        let tag = &text[tag_start..tag_end];
        if let Some(src) = extract_attr(tag, "src") {
            out.push(src);
        }
        pos = tag_end;
    }
    out
}

/// Extract the value of `attr` from an HTML open tag string.
fn extract_attr(tag: &str, attr: &str) -> Option<String> {
    // Look for ` attr=` or ` attr =` (case-insensitive)
    let needle = format!("{attr}=");
    let lower = tag.to_ascii_lowercase();
    let idx = lower.find(needle.as_str())?;
    let after = &tag[idx + needle.len()..];
    let after = after.trim_start();
    let (quote, rest) = if let Some(r) = after.strip_prefix('"') {
        ('"', r)
    } else if let Some(r) = after.strip_prefix('\'') {
        ('\'', r)
    } else {
        // Unquoted attribute; read until whitespace or `>`
        let end = after.find(|c: char| c.is_ascii_whitespace() || c == '>').unwrap_or(after.len());
        return Some(after[..end].to_string());
    };
    let end = rest.find(quote).unwrap_or(rest.len());
    Some(rest[..end].to_string())
}

/// Resolve an image `src` relative to `page_href`, returning the path that
/// should be used under the download directory.
///
/// Returns `None` for absolute URLs, protocol-relative URLs, data URIs, or
/// anything that would escape the download directory.
fn resolve_image_path(page_href: &str, src: &str) -> Option<String> {
    // Strip query and fragment
    let src = src.split('?').next().unwrap_or(src);
    let src = src.split('#').next().unwrap_or(src);

    if src.starts_with("http://")
        || src.starts_with("https://")
        || src.starts_with("//")
        || src.starts_with("data:")
        || src.is_empty()
    {
        return None; // external or inline — skip
    }

    let resolved = if src.starts_with('/') {
        // Absolute path relative to site root
        src.trim_start_matches('/').to_string()
    } else {
        // Relative to the page's directory
        let page_dir = page_href.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
        if page_dir.is_empty() {
            src.to_string()
        } else {
            format!("{page_dir}/{src}")
        }
    };

    normalize_path(&resolved)
}

/// Collapse `.` and `..` segments. Returns `None` if the path would escape
/// the root (i.e. starts with `..`).
fn normalize_path(path: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    for seg in path.split('/') {
        match seg {
            ".." => {
                if parts.is_empty() {
                    return None; // would escape the download root
                }
                parts.pop();
            }
            "." | "" => {}
            s => parts.push(s),
        }
    }
    if parts.is_empty() {
        return None;
    }
    Some(parts.join("/"))
}

// ------------------------------------------------------------------ tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::Source;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;

    /// A minimal HTTP server that serves a fixed set of (path → body) pairs.
    /// All other requests get 404.
    fn serve_pages(pages: Vec<(&'static str, &'static [u8])>) -> (String, Arc<std::sync::Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://127.0.0.1:{}/", listener.local_addr().unwrap().port());
        let pages: std::collections::HashMap<&str, &[u8]> = pages.into_iter().collect();
        let requested: Arc<std::sync::Mutex<Vec<String>>> = Arc::new(std::sync::Mutex::new(Vec::new()));
        let req_clone = requested.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let pages = pages.clone();
                let req = req_clone.clone();
                std::thread::spawn(move || {
                    let mut buf = [0u8; 4096];
                    let n = stream.read(&mut buf).unwrap_or(0);
                    let request = String::from_utf8_lossy(&buf[..n]);
                    let path = request.split_whitespace().nth(1).unwrap_or("/").trim_start_matches('/').to_string();
                    let path = path.split('?').next().unwrap_or(&path).to_string();
                    let path = if path.is_empty() { "index.html".to_string() } else { path };
                    req.lock().unwrap().push(path.clone());
                    let response = if let Some(body) = pages.get(path.as_str()) {
                        let mut r =
                            format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len())
                                .into_bytes();
                        r.extend_from_slice(body);
                        r
                    } else {
                        b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()
                    };
                    let _ = stream.write_all(&response);
                });
            }
        });
        (url, requested)
    }

    // Helper: wait for DownloadDone on the channel, with a 10-second timeout.
    fn wait_done(rx: &std::sync::mpsc::Receiver<crate::app::Msg>, key: &str) -> bool {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while std::time::Instant::now() < deadline {
            match rx.recv_timeout(std::time::Duration::from_millis(100)) {
                Ok(crate::app::Msg::DownloadDone(k, _)) if k == key => return true,
                Ok(crate::app::Msg::DownloadFailed(_, _, e)) => panic!("download failed: {e}"),
                _ => {}
            }
        }
        false
    }

    // Helper: wait for the download to reach a terminal state (done or failed or progress).
    fn wait_terminal(rx: &std::sync::mpsc::Receiver<crate::app::Msg>, key: &str) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while std::time::Instant::now() < deadline {
            match rx.recv_timeout(std::time::Duration::from_millis(50)) {
                Ok(crate::app::Msg::DownloadDone(k, _)) if k == key => return,
                Ok(crate::app::Msg::DownloadFailed(k, _, _)) if k == key => return,
                Ok(crate::app::Msg::DownloadProgress(k, _, done, total)) if k == key && done == total => return,
                _ => {}
            }
        }
    }

    #[test]
    fn download_completes_and_manifest_written() {
        // No with_test_home: the background task uses the shared test RUN_HOME.
        let (url, requested) = serve_pages(vec![
            ("index.html", b"<html><body><p>Hello</p></body></html>"),
            ("ch1.html", b"<html><body><p>Chapter 1</p></body></html>"),
        ]);
        let (tx, rx) = std::sync::mpsc::channel();
        let pages = vec!["index.html".to_string(), "ch1.html".to_string()];
        let key = url.clone();
        let handle = start(key.clone(), "Test Book".to_string(), pages, url.clone(), tx);

        assert!(wait_done(&rx, &key), "DownloadDone message not received");
        drop(handle);

        assert!(is_complete(&key), "manifest not written");

        // Both pages were fetched
        let reqs = requested.lock().unwrap();
        assert!(reqs.contains(&"index.html".to_string()), "index.html not fetched");
        assert!(reqs.contains(&"ch1.html".to_string()), "ch1.html not fetched");

        // Pages are on disk in the download dir
        let dir = download_dir(&key).unwrap();
        assert!(dir.join("index.html").exists(), "index.html not saved");
        assert!(dir.join("ch1.html").exists(), "ch1.html not saved");

        // Cleanup
        let _ = remove(&key);
    }

    #[test]
    fn failed_page_retried_on_next_start() {
        // First download: ch1.html is missing (404)
        let (url, _) = serve_pages(vec![("index.html", b"<html><body>Hello</body></html>")]);
        let (tx, rx) = std::sync::mpsc::channel();
        let pages = vec!["index.html".to_string(), "ch1.html".to_string()];
        let key = url.clone();
        let handle = start(key.clone(), "Test Book".to_string(), pages.clone(), url.clone(), tx);

        // Wait until the task finishes (progress done=1 out of 2, since ch1 failed)
        wait_terminal(&rx, &key);
        drop(handle);

        // Manifest not written (not all pages fetched)
        assert!(!is_complete(&key), "manifest should not be written when a page failed");

        let dir = download_dir(&key).unwrap();
        assert!(dir.join("index.html").exists(), "index.html should be saved");
        assert!(!dir.join("ch1.html").exists(), "ch1.html should not exist (404)");

        // Second download: now serve ch1.html too
        let (url2, _) = serve_pages(vec![
            ("index.html", b"<html><body>Hello</body></html>"),
            ("ch1.html", b"<html><body>Chapter 1</body></html>"),
        ]);
        // Use the same key (pointing to the same dir) but different URL for the fetch
        let (tx2, rx2) = std::sync::mpsc::channel();
        let handle2 = start(key.clone(), "Test Book".to_string(), pages, url2, tx2);

        assert!(wait_done(&rx2, &key), "DownloadDone not received on retry");
        drop(handle2);
        assert!(is_complete(&key), "manifest not written after retry");
        assert!(dir.join("ch1.html").exists(), "ch1.html should exist after retry");

        // Cleanup
        let _ = remove(&key);
    }

    #[test]
    fn remove_deletes_download() {
        let (url, _) = serve_pages(vec![("index.html", b"<html><body>Hello</body></html>")]);
        let (tx, rx) = std::sync::mpsc::channel();
        let pages = vec!["index.html".to_string()];
        let key = url.clone();
        let handle = start(key.clone(), "Test Book".to_string(), pages, url.clone(), tx);

        assert!(wait_done(&rx, &key), "DownloadDone not received");
        drop(handle);

        let dir = download_dir(&key).unwrap();
        assert!(dir.exists(), "download dir should exist before remove");
        remove(&key).unwrap();
        assert!(!dir.exists(), "download dir should be gone after remove");
        assert!(!is_complete(&key), "should not be complete after remove");
    }

    #[test]
    fn status_reports_progress() {
        let (url, _) = serve_pages(vec![
            ("index.html", b"<html><body>Hello</body></html>"),
            ("ch1.html", b"<html><body>Chapter 1</body></html>"),
        ]);
        let key = url.clone();

        let (tx, rx) = std::sync::mpsc::channel();
        let pages = vec!["index.html".to_string(), "ch1.html".to_string()];
        let handle = start(key.clone(), "Test Book".to_string(), pages, url.clone(), tx);

        assert!(wait_done(&rx, &key), "DownloadDone not received");
        drop(handle);

        // After download: status shows complete
        let s = status(&key).expect("status should be Some after download");
        assert!(s.complete, "status.complete should be true");

        // Cleanup
        let _ = remove(&key);
    }

    #[test]
    fn offline_read_from_download() {
        // First: download the page
        let (url, _) = serve_pages(vec![(
            "index.html",
            b"<html><head><title>Test</title></head><body><p>Hello offline</p></body></html>",
        )]);
        let (tx, rx) = std::sync::mpsc::channel();
        let pages = vec!["index.html".to_string()];
        let key = url.clone();
        let handle = start(key.clone(), "Test Book".to_string(), pages, url.clone(), tx);

        assert!(wait_done(&rx, &key), "DownloadDone not received");
        drop(handle);
        assert!(is_complete(&key));

        // UrlSource reads the downloaded page without hitting the network
        let source = crate::source::UrlSource::new(&url);
        let data = source.read("index.html").expect("should read from download");
        let text = String::from_utf8_lossy(&data);
        assert!(text.contains("Hello offline"), "page read from download: {text}");

        // Cleanup
        let _ = remove(&key);
    }

    #[test]
    fn image_src_extraction() {
        let html = br#"<html><body>
            <img src="images/fig1.png" alt="a">
            <img src='figures/plot.svg'>
            <img src=plain.jpg>
            <img src="https://cdn.example.com/remote.png">
            <img src="data:image/png;base64,abc">
        </body></html>"#;
        let srcs = extract_image_srcs(html);
        assert_eq!(
            srcs,
            vec![
                "images/fig1.png",
                "figures/plot.svg",
                "plain.jpg",
                "https://cdn.example.com/remote.png",
                "data:image/png;base64,abc"
            ]
        );
    }

    #[test]
    fn image_path_resolution() {
        // Relative to root page
        assert_eq!(resolve_image_path("index.html", "images/fig.png"), Some("images/fig.png".into()));
        // Relative to a chapter
        assert_eq!(resolve_image_path("ch1/index.html", "images/fig.png"), Some("ch1/images/fig.png".into()));
        // Parent traversal from chapter
        assert_eq!(resolve_image_path("ch1/index.html", "../images/fig.png"), Some("images/fig.png".into()));
        // Absolute path in site
        assert_eq!(resolve_image_path("ch1/index.html", "/images/fig.png"), Some("images/fig.png".into()));
        // External: skip
        assert_eq!(resolve_image_path("index.html", "https://cdn.example.com/img.png"), None);
        // Data URI: skip
        assert_eq!(resolve_image_path("index.html", "data:image/png;base64,abc"), None);
        // Would escape root: skip
        assert_eq!(resolve_image_path("index.html", "../escape.png"), None);
    }

    #[test]
    fn normalize_paths() {
        assert_eq!(normalize_path("a/b/../c"), Some("a/c".into()));
        assert_eq!(normalize_path("a/./b"), Some("a/b".into()));
        assert_eq!(normalize_path("a/b/c"), Some("a/b/c".into()));
        assert_eq!(normalize_path("../escape"), None);
        assert_eq!(normalize_path(""), None);
    }

    #[test]
    fn a_refresh_fetches_the_pages_again() {
        let (url, _) = serve_pages(vec![("index.html", b"<html><body>Old</body></html>")]);
        let key = url.clone();
        let dir = download_dir(&key).unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("index.html"), b"stale").unwrap();
        std::fs::write(dir.join(MANIFEST), b"").unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let handle = refresh(key.clone(), "T".into(), vec!["index.html".into()], url.clone(), tx);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let mut refreshed = false;
        while !refreshed && std::time::Instant::now() < deadline {
            match rx.recv_timeout(std::time::Duration::from_millis(50)) {
                Ok(crate::app::Msg::DownloadRefreshed(k)) if k == key => refreshed = true,
                Ok(crate::app::Msg::DownloadProgress(..)) => panic!("a refresh is quiet"),
                _ => {}
            }
        }
        drop(handle);
        assert!(refreshed);
        assert_eq!(std::fs::read(dir.join("index.html")).unwrap(), b"<html><body>Old</body></html>");
        assert!(!dir.join("index.part").exists());
        let _ = remove(&key);
    }

    #[test]
    fn a_download_with_a_missing_page_ends_with_a_message() {
        let (url, _) = serve_pages(vec![("index.html", b"<html><body>Hello</body></html>")]);
        let key = url.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let pages = vec!["index.html".to_string(), "gone.html".to_string()];
        let handle = start(key.clone(), "T".into(), pages, url.clone(), tx);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let mut why = None;
        while why.is_none() && std::time::Instant::now() < deadline {
            if let Ok(crate::app::Msg::DownloadFailed(k, _, e)) = rx.recv_timeout(std::time::Duration::from_millis(50))
            {
                if k == key {
                    why = Some(e);
                }
            }
        }
        drop(handle);
        assert_eq!(why.as_deref(), Some("1 of 2 pages didn't come; :download tries them again"));
        assert!(status(&key).is_none(), "no longer in progress");
        let _ = remove(&key);
    }
}
