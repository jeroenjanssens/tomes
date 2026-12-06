//! One-time migration of downloads from the cache to the data directory.
//!
//! Before A.1, DevDocs docs, EPUBs from catalogs, and feed archives all lived
//! in the cache (`cache_dir()`). They now live in the data directory
//! (`data_dir()`). On first start after the upgrade, this module moves them
//! across on a background thread so the first frame isn't delayed.
//!
//! A marker file (`data_dir/migrated-v1`) records that the migration ran.
//! Until it completes, `config::kept_path` finds files in either location.

use std::path::Path;

const MARKER: &str = "migrated-v1";

/// Whether the migration has already run (marker file present).
#[allow(dead_code)]
pub fn done() -> bool {
    crate::config::data_dir().is_some_and(|d| d.join(MARKER).exists())
}

/// Start the migration on a background thread (returns immediately).
pub fn migrate_downloads_to_data_dir_in_background() {
    std::thread::spawn(migrate_downloads_to_data_dir);
}

/// Move `devdocs/`, `epubs/`, and `feeds/` from `cache_dir` to `data_dir`,
/// then write the marker. Runs once; a second call is a no-op.
pub fn migrate_downloads_to_data_dir() {
    let (Some(cache), Some(data)) = (crate::config::cache_dir(), crate::config::data_dir()) else {
        return;
    };
    if data.join(MARKER).exists() {
        return;
    }
    for name in &["devdocs", "epubs", "feeds"] {
        let src = cache.join(name);
        if !src.exists() {
            continue;
        }
        let dst = data.join(name);
        // Don't overwrite an existing destination.
        if dst.exists() {
            continue;
        }
        if let Some(parent) = dst.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        // Try a rename first (same filesystem); fall back to copy+remove.
        if std::fs::rename(&src, &dst).is_err() {
            let _ = copy_dir(&src, &dst);
            let _ = std::fs::remove_dir_all(&src);
        }
    }
    // Write the marker so we don't run again.
    let _ = std::fs::create_dir_all(&data);
    let _ = std::fs::write(data.join(MARKER), b"");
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

            // And something in the cache with the same name.
            let src_dir = cache.join("devdocs");
            std::fs::create_dir_all(&src_dir).unwrap();
            std::fs::write(src_dir.join("other.txt"), b"other").unwrap();

            migrate_downloads_to_data_dir();

            // Existing data_dir entry untouched.
            assert!(dst_dir.join("existing.txt").exists(), "existing file preserved");
            // Cache entry left as is (dst already existed).
            assert!(src_dir.join("other.txt").exists(), "cache not removed when dst existed");
        });
    }

    #[test]
    fn kept_path_finds_file_in_data_dir_first() {
        crate::config::with_test_home(|home| {
            let data = home.join("data");
            let cache = home.join("cache");

            // File in data_dir only.
            std::fs::create_dir_all(data.join("devdocs")).unwrap();
            std::fs::write(data.join("devdocs").join("index.json"), b"{}").unwrap();

            let p = crate::config::kept_path(std::path::Path::new("devdocs/index.json"));
            assert!(p.is_some());
            assert!(p.unwrap().starts_with(&data));

            // File in cache_dir only (data_dir copy absent).
            std::fs::create_dir_all(cache.join("epubs")).unwrap();
            std::fs::write(cache.join("epubs").join("book.epub"), b"PK").unwrap();

            let p = crate::config::kept_path(std::path::Path::new("epubs/book.epub"));
            assert!(p.is_some());
            assert!(p.unwrap().starts_with(&cache));
        });
    }
}
