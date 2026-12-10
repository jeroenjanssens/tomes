# Offline reading

tomes downloads pages when you open them and keeps them in a cache, so a book you've read opens without the internet too. For books you want to keep permanently, download them explicitly.

## The cache

A book from the web is downloaded once and kept in your cache folder (`~/Library/Caches/tomes` on macOS, `~/.cache/tomes` on Linux). For `cache_days` (7 days by default) after that, tomes reads it from there: it opens at once and without the internet. After that, tomes checks the web again and uses the cache when it can't reach it.

- `cache_days = 30` changes the period; `cache_days = 0` always checks the web.
- `cache_size = "500 MB"` sets the maximum cache size; when the cache exceeds it, the oldest files are removed at start-up. Use `"1 GB"`, `"200 MB"`, or a number of bytes; `"0"` removes the cap.
- `:refresh` in the reader, or `--refresh` on the command line, downloads the book again now.
- `tomes cache` shows the cache size and the biggest entries; `tomes cache --clear` removes the cache.

## Downloads

DevDocs API docs, EPUBs from catalogs, and feed archives are downloads you choose to keep. They go in your data folder (`~/Library/Application Support/tomes` on macOS, `~/.local/share/tomes` on Linux), not the cache. The OS won't clear them when the disk is full, and `tomes cache --clear` leaves them alone.

To download a web book for offline use: press `O` in the library on the book, or type `:download` in the reader. tomes fetches every page and its images into the data directory. The status line shows progress; when it finishes, the book opens from the data directory. If pages were missed on a previous run, `:download` fetches only those.

When you open a book whose download is older than `cache_days`, tomes refreshes it in the background. `D` in the library on a fully downloaded book asks to remove the download (it shows the size first).

## The offline filter

`o` in the library shows only the books you can read right now without the internet (`●` only). The marks before each item:

| Mark | Meaning                                                            |
|------|--------------------------------------------------------------------|
| `●`  | Works offline: local, fully downloaded, or a local reference doc   |
| `◐`  | Partly: some pages are in the cache, or the download is incomplete |
| `○`  | Requires the network                                               |
