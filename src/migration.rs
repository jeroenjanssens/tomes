//! Moving the downloads out of the cache, once.
//!
//! API docs, EPUBs from catalogs, and feeds' archives used to be in the
//! cache (`cache_dir()`); they're kept in the data directory (`data_dir()`)
//! now. On start-up, once, what's still in the cache moves over. Both are
//! on the same disk as a rule, so that's a rename of each entry and takes no
//! time; only when a rename fails (another disk) the copy runs on a thread.
//! An entry that's in both places stays where it is in the data directory;
//! the cache's copy goes.
//!
//! A marker file (`data_dir/migrated-v1`) records that it's done.

use std::path::Path;

const MARKER: &str = "migrated-v1";
const KEPT: [&str; 3] = ["devdocs", "epubs", "feeds"];

/// Whether the move has run (the marker is there)
#[cfg(test)]
fn done() -> bool {
    crate::config::data_dir().is_some_and(|d| d.join(MARKER).exists())
}

/// Move the downloads out of the cache, if that hasn't happened yet.
/// Renames happen now (they're instant); copies, if any, on a thread.
pub fn migrate_downloads_to_data_dir_in_background() {
    let copies = migrate();
    if !copies.is_empty() {
        std::thread::spawn(move || finish(copies));
    }
}

/// Move the downloads out of the cache, all of it before returning
#[cfg(test)]
fn migrate_downloads_to_data_dir() {
    let copies = migrate();
    finish(copies);
}

/// Rename what can be renamed; return the (from, to) pairs that need a copy
fn migrate() -> Vec<(std::path::PathBuf, std::path::PathBuf)> {
    let mut copies = Vec::new();
    let (Some(cache), Some(data)) = (crate::config::cache_dir(), crate::config::data_dir()) else {
        return copies;
    };
    if data.join(MARKER).exists() {
        return copies;
    }
    for name in KEPT {
        let src = cache.join(name);
        let Ok(entries) = std::fs::read_dir(&src) else { continue };
        let dst = data.join(name);
        let _ = std::fs::create_dir_all(&dst);
        for e in entries.flatten() {
            let to = dst.join(e.file_name());
            if to.exists() {
                continue; // the data directory's copy wins
            }
            if std::fs::rename(e.path(), &to).is_err() {
                copies.push((e.path(), to));
            }
        }
    }
    if copies.is_empty() {
        remove_old(&cache);
        let _ = std::fs::create_dir_all(&data);
        let _ = std::fs::write(data.join(MARKER), b"");
    }
    copies
}

/// Copy what couldn't be renamed, then remove the cache's copies and mark it done
fn finish(copies: Vec<(std::path::PathBuf, std::path::PathBuf)>) {
    if copies.is_empty() {
        return;
    }
    for (from, to) in &copies {
        let ok = if from.is_dir() { copy_dir(from, to).is_ok() } else { std::fs::copy(from, to).is_ok() };
        if !ok {
            return; // try again next time
        }
    }
    if let (Some(cache), Some(data)) = (crate::config::cache_dir(), crate::config::data_dir()) {
        remove_old(&cache);
        let _ = std::fs::create_dir_all(&data);
        let _ = std::fs::write(data.join(MARKER), b"");
    }
}

fn remove_old(cache: &Path) {
    for name in KEPT {
        let _ = std::fs::remove_dir_all(cache.join(name));
    }
}

/// Recursively copy `src` to `dst`.
fn copy_dir(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)?.flatten() {
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir(&from, &to)?;
        } else {
            std::fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_moves_directories_and_writes_marker() {
        crate::config::with_test_home(|home| {
            let cache = home.join("cache");
            let data = home.join("data");

            // Populate the cache with the three directories.
            for name in &["devdocs", "epubs", "feeds"] {
                let dir = cache.join(name);
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(dir.join("file.txt"), b"content").unwrap();
            }

            assert!(!done(), "marker should not exist before migration");
            migrate_downloads_to_data_dir();
            assert!(done(), "marker should exist after migration");

            // Files moved to data_dir.
            for name in &["devdocs", "epubs", "feeds"] {
                assert!(data.join(name).join("file.txt").exists(), "{name}/file.txt in data_dir");
                // Removed from cache_dir.
                assert!(!cache.join(name).exists(), "{name} removed from cache_dir");
            }
        });
    }

    #[test]
    fn migration_runs_only_once() {
        crate::config::with_test_home(|home| {
            let cache = home.join("cache");

            // Run migration with nothing in the cache.
            migrate_downloads_to_data_dir();
            assert!(done());

            // Now put something in the cache and run again: should not be moved
            // (marker already exists).
            let dir = cache.join("devdocs");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("new.txt"), b"new").unwrap();

            migrate_downloads_to_data_dir();

            // The file must still be in the cache (migration didn't run again).
            assert!(cache.join("devdocs").join("new.txt").exists(), "not moved on second run");
        });
    }

    #[test]
    fn migration_does_not_overwrite_existing_data() {
        crate::config::with_test_home(|home| {
            let cache = home.join("cache");
            let data = home.join("data");

            // Something already in data_dir (e.g. user has a fresh install).
            let dst_dir = data.join("devdocs");
            std::fs::create_dir_all(&dst_dir).unwrap();
            std::fs::write(dst_dir.join("existing.txt"), b"keep").unwrap();

            // And something else in the cache's devdocs
            let src_dir = cache.join("devdocs");
            std::fs::create_dir_all(&src_dir).unwrap();
            std::fs::write(src_dir.join("other.txt"), b"other").unwrap();

            migrate_downloads_to_data_dir();

            // Existing data_dir entry untouched, the other one moved over
            assert!(dst_dir.join("existing.txt").exists(), "existing file preserved");
            assert_eq!(std::fs::read(dst_dir.join("other.txt")).unwrap(), b"other");
            assert!(!src_dir.exists(), "the cache's copy is gone");
        });
    }
}
