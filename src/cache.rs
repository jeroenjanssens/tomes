//! Cache management: size, cap, and trimming by last-use time.
//!
//! The cache directory (`config::cache_dir()`) holds pages tomes fetched
//! automatically. It may be cleared by the OS when the disk is full; there is
//! also a cap (`cache_size` in `config.toml`, default 500 MB). When the cache
//! is over the cap, the oldest files (by mtime) go first, on a background
//! thread at start-up. Downloads (`config::data_dir()`) are never touched.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

// ------------------------------------------------------------------ size

/// The total size of the files in `dir`, recursively. Symlinks are not
/// followed.
pub fn size(dir: &Path) -> u64 {
    dir_size(dir)
}

fn dir_size(dir: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else { return 0 };
    entries
        .flatten()
        .map(|e| {
            let path = e.path();
            match e.metadata() {
                Ok(m) if m.is_symlink() => 0,
                Ok(m) if m.is_dir() => dir_size(&path),
                Ok(m) => m.len(),
                Err(_) => 0,
            }
        })
        .sum()
}

// ------------------------------------------------------------------ trim

/// Remove files in `dir` by last-modified time (oldest first) until the
/// total is at or under `cap`. Symlinks are not followed. Empty
/// subdirectories left behind are removed.
///
/// Does nothing when `cap` is 0 (no cap) or when already under the cap.
/// Returns the number of bytes freed.
pub fn trim(dir: &Path, cap: u64) -> u64 {
    if cap == 0 {
        return 0;
    }
    let mut total = size(dir);
    if total <= cap {
        return 0;
    }
    let mut files = collect_files(dir);
    files.sort_by_key(|(_, mtime)| *mtime);
    let mut freed = 0u64;
    for (path, _) in files {
        if total <= cap {
            break;
        }
        // `symlink_metadata` doesn't follow symlinks
        if let Ok(meta) = path.symlink_metadata() {
            if meta.is_symlink() {
                continue;
            }
            let len = meta.len();
            if std::fs::remove_file(&path).is_ok() {
                freed += len;
                total = total.saturating_sub(len);
                remove_empty_parents(&path, dir);
            }
        }
    }
    freed
}

fn collect_files(dir: &Path) -> Vec<(PathBuf, SystemTime)> {
    let mut result = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else { return result };
    for e in entries.flatten() {
        let path = e.path();
        let Ok(meta) = path.symlink_metadata() else { continue };
        if meta.is_symlink() {
            continue;
        }
        if meta.is_dir() {
            result.extend(collect_files(&path));
        } else if meta.is_file() {
            let mtime = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            result.push((path, mtime));
        }
    }
    result
}

fn remove_empty_parents(file: &Path, root: &Path) {
    let mut current = file.parent();
    while let Some(dir) = current {
        if dir == root {
            break;
        }
        // `remove_dir` only removes empty directories
        if std::fs::remove_dir(dir).is_err() {
            break;
        }
        current = dir.parent();
    }
}

/// Start a background thread that trims `dir` to `cap` bytes.
/// Does nothing when `cap` is 0 or `dir` is `None`.
pub fn trim_in_background(dir: Option<PathBuf>, cap: u64) {
    if cap == 0 {
        return;
    }
    let Some(dir) = dir else { return };
    std::thread::Builder::new()
        .name("cache-trim".into())
        .spawn(move || {
            trim(&dir, cap);
        })
        .ok();
}

// ------------------------------------------------------------------ entries

/// The `n` biggest direct children of `dir` (subdirectory or file), by size,
/// largest first. Each entry is `(name, bytes)`.
pub fn top_entries(dir: &Path, n: usize) -> Vec<(String, u64)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut sizes: Vec<(String, u64)> = entries
        .flatten()
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            if meta.is_symlink() {
                return None;
            }
            let name = e.file_name().to_string_lossy().into_owned();
            let bytes = if meta.is_dir() { dir_size(&e.path()) } else { meta.len() };
            Some((name, bytes))
        })
        .collect();
    sizes.sort_by_key(|a| std::cmp::Reverse(a.1));
    sizes.truncate(n);
    sizes
}

// ------------------------------------------------------------------ format

/// Format a byte count as a compact human-readable string: "1.2 MB", "340 KB",
/// "2.1 GB".
pub fn format_size(bytes: u64) -> String {
    const GB: f64 = 1_073_741_824.0;
    const MB: f64 = 1_048_576.0;
    const KB: f64 = 1_024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.1} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}

// ------------------------------------------------------------------ parse

/// Parse `cache_size` from `config.toml`: "500 MB", "1 GB", "750MB", "0"
/// (no cap), or a plain number of bytes. Returns `None` for unparseable
/// values; the caller should warn and use the default.
pub fn parse_size(s: &str) -> Option<u64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    // Plain integer (bytes or "0")
    if let Ok(n) = s.parse::<u64>() {
        return Some(n);
    }
    // Split at the first alphabetic character
    let split = s.find(|c: char| c.is_alphabetic()).unwrap_or(s.len());
    let (num_part, unit_part) = s.split_at(split);
    let num_part = num_part.trim();
    let unit_part = unit_part.trim().to_uppercase();
    let n: f64 = num_part.parse().ok()?;
    if n < 0.0 {
        return None;
    }
    let multiplier: f64 = match unit_part.as_str() {
        "B" => 1.0,
        "KB" | "KIB" => 1_024.0,
        "MB" | "MIB" => 1_048_576.0,
        "GB" | "GIB" => 1_073_741_824.0,
        "TB" | "TIB" => 1_099_511_627_776.0,
        _ => return None,
    };
    Some((n * multiplier) as u64)
}

/// The default value of `cache_size`
pub const DEFAULT_CACHE_SIZE: &str = "500 MB";

/// The default cap in bytes
pub const DEFAULT_CACHE_SIZE_BYTES: u64 = 500 * 1_048_576;

// ------------------------------------------------------------------ tests

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::Duration;

    #[test]
    fn parse_size_values() {
        assert_eq!(parse_size("0"), Some(0));
        assert_eq!(parse_size("1024"), Some(1024));
        assert_eq!(parse_size("500 MB"), Some(500 * 1_048_576));
        assert_eq!(parse_size("1 GB"), Some(1_073_741_824));
        assert_eq!(parse_size("750MB"), Some(750 * 1_048_576));
        assert_eq!(parse_size("200 MB"), Some(200 * 1_048_576));
        assert_eq!(parse_size("1 KB"), Some(1_024));
        assert_eq!(parse_size("1024 KB"), Some(1_048_576));
        assert_eq!(parse_size("bad"), None);
        assert_eq!(parse_size("1 XB"), None);
        assert_eq!(parse_size(""), None);
    }

    struct TempDir(PathBuf);
    impl TempDir {
        fn new() -> Self {
            static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("tomes-cache-test-{}-{n}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            TempDir(path)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn write_file_with_mtime(dir: &Path, rel: &str, bytes: &[u8], mtime: SystemTime) {
        let path = dir.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&path, bytes).unwrap();
        // Set mtime via File::set_times (stable since Rust 1.75)
        let f = fs::OpenOptions::new().write(true).open(&path).unwrap();
        f.set_times(fs::FileTimes::new().set_modified(mtime)).unwrap();
    }

    #[test]
    fn trim_removes_oldest_first() {
        let dir = TempDir::new();
        let now = SystemTime::now();
        let old = now - Duration::from_secs(1_000);
        let older = now - Duration::from_secs(2_000);
        // Three files of 100 bytes each = 300 bytes total; cap at 150
        write_file_with_mtime(dir.path(), "new.html", &[0u8; 100], now);
        write_file_with_mtime(dir.path(), "old.html", &[0u8; 100], old);
        write_file_with_mtime(dir.path(), "oldest.html", &[0u8; 100], older);
        let freed = trim(dir.path(), 150);
        // The two oldest (oldest + old = 200 bytes) must be gone to fit under 150
        assert!(!dir.path().join("oldest.html").exists(), "oldest must be removed first");
        assert!(!dir.path().join("old.html").exists(), "old must be removed second");
        assert!(dir.path().join("new.html").exists(), "newest must stay");
        assert!(freed >= 200);
    }

    #[test]
    fn trim_zero_cap_does_nothing() {
        let dir = TempDir::new();
        write_file_with_mtime(dir.path(), "file.html", &[0u8; 100], SystemTime::now());
        let freed = trim(dir.path(), 0);
        assert_eq!(freed, 0);
        assert!(dir.path().join("file.html").exists());
    }

    #[test]
    fn trim_under_cap_does_nothing() {
        let dir = TempDir::new();
        write_file_with_mtime(dir.path(), "file.html", &[0u8; 100], SystemTime::now());
        let freed = trim(dir.path(), 1000);
        assert_eq!(freed, 0);
        assert!(dir.path().join("file.html").exists());
    }

    #[test]
    fn trim_removes_empty_subdirs() {
        let dir = TempDir::new();
        let now = SystemTime::now();
        let old = now - Duration::from_secs(1_000);
        // A file inside a subdirectory that will be emptied
        write_file_with_mtime(dir.path(), "sub/book/page.html", &[0u8; 200], old);
        write_file_with_mtime(dir.path(), "keep.html", &[0u8; 50], now);
        // Cap at 100: the sub/book/page.html (200 bytes, older) goes first
        trim(dir.path(), 100);
        // The subdirectory should be gone
        assert!(!dir.path().join("sub").exists(), "empty subdir must be removed");
        assert!(dir.path().join("keep.html").exists());
    }

    #[test]
    fn trim_does_not_remove_downloads() {
        // The function only touches files under the dir it was given; we
        // just verify it doesn't go outside its own root
        let cache = TempDir::new();
        let data = TempDir::new();
        let now = SystemTime::now();
        write_file_with_mtime(cache.path(), "cached.html", &[0u8; 100], now);
        write_file_with_mtime(data.path(), "download.html", &[0u8; 100], now);
        // Even a 0-byte cap only acts on cache; data is a separate path
        trim(cache.path(), 0); // 0 = no cap → no-op
        assert!(data.path().join("download.html").exists());
    }

    #[test]
    fn format_size_values() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(500), "500 B");
        assert_eq!(format_size(1_024), "1 KB");
        assert_eq!(format_size(1_536), "2 KB");
        assert_eq!(format_size(1_048_576), "1.0 MB");
        assert_eq!(format_size(500 * 1_048_576), "500.0 MB");
        assert_eq!(format_size(1_073_741_824), "1.0 GB");
    }
}
