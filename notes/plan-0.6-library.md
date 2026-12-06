# Plan: the library, downloads, and a welcome page

Status: **agreed** (2026-12-06); nothing is built yet. The previous plan
(the shape of the code) is in
[notes/plan-0.5-architecture.md](notes/plan-0.5-architecture.md).

Decisions (from going over the proposal with Jeroen):

- The library gets **two columns**: a sidebar (Continue reading; Yours:
  Books, Feeds, Reference, Web; Discover: Free books, Ebook catalogs, API
  docs) and a list, as Spotify's Your Library has its filters beside it.
- "On this computer" is **Reference**: man pages, tldr pages, info
  manuals, and the API docs you downloaded. Wikipedia, arXiv, GitHub, and
  the news sites are **Web**, not "Your books".
- **Downloads apart from the cache**: what you choose to keep (`O` in the
  library, `:download` in the reader) is downloaded whole and kept until
  you remove it, in the data directory; the cache is automatic, may go,
  and has a cap (`cache_size = "500 MB"`). API docs, EPUBs from the
  catalogs, and feeds' archives are downloads.
- Marks: `●` works offline (downloaded, or on your disk), `◐` partly
  (cached), `○` needs the web. A filter shows only what works offline.
- A **welcome page**: `:welcome` and `g w`; the page the first time tomes
  starts.
- Counts right-aligned, in the library and the outline (the outline's
  are, since b535525).

## 0. What this plan covers

| | What | Why |
|---|---|---|
| A | **Downloads and the cache** apart: two directories, a download of a whole book, the cache's cap | A download you chose shouldn't go when macOS empties the cache; a cache should have a cap |
| B | **The library in two columns** | Your books, feeds, references, and the web are different things; what you have and what you don't are too |
| C | **The welcome page** | A place to start, and to come back to: what you were reading, the keys to know, things to try |

## 1. Steps

Each step ends as usual: `cargo test` (all, incl. tests/e2e), `cargo fmt`,
`cargo clippy --all-targets` without warnings, snapshots identical unless
the step changes what pages look like (then only that), CHANGELOG,
the user guide, a commit. Startup stays instant (the library's first
frame too).

1. **A.1** Two directories: `data_dir` beside `cache_dir`; API docs,
   EPUBs from catalogs, feeds' archives move there (once, on start-up,
   from the cache).
2. **A.2** Downloading a book: a download task, with progress; what
   "whole" means per kind of source; kept up to date.
3. **A.3** The cache's cap, and `tomes cache`.
4. **B.1** The library's model: sections and items as data (what's
   yours, of which kind, offline or not), apart from drawing.
5. **B.2** The two columns: the sidebar, the list, the keys and mouse.
6. **B.3** Marks, the offline filter, sorting, Continue reading.
7. **C** The welcome page.
8. The website (the user guide's library and getting-started pages, new
   captures).

In parallel: A.1–A.3 with B.1 (B.1 needs only "is it offline", which
A.1 can answer with a function stubbed until then); C with B.2.

---

## A. Downloads and the cache

### What's there now

Everything tomes keeps from the web is in `cache_dir()`
(`~/Library/Caches/tomes`, or `$XDG_CACHE_HOME/tomes`, or `TOMES_HOME/cache`):
books on the web (each page as it was read, `cache_days` fresh), Wikipedia
articles, Hacker News discussions, covers, search results, DevDocs docs
(downloaded on purpose, up to 70 MB), EPUBs from the catalogs, feeds'
archives (the items that dropped off a feed). macOS may empty Caches when
the disk is full; `tomes cache --clear` empties it all. There's no cap.

### A.1 Two directories

- `data_dir()`: `~/Library/Application Support/tomes`
  (`$XDG_DATA_HOME/tomes`, `~/.local/share/tomes`; `TOMES_HOME/data`).
  Tests: their own (as config's test home does).
- Downloads live there: `downloads/<cache-name>/` for books (the same
  names as the cache's), `devdocs/`, `epubs/`, `feeds/` (archives).
- On start-up, once: what's in the cache's `devdocs/`, `epubs/`, and the
  feeds' archives moves to `data_dir` (a rename; a marker file says it's
  done). It must not slow the first frame: on a thread, and sources look
  in both places until it's done.
- A source reads a page from its download first, then the cache, then
  the web.

### A.2 Downloading a book

- `O` in the library (on an item), `:download` in the reader (this book):
  a task (src/tasks.rs) that fetches every page of the book and its images
  into `downloads/`, with progress in the status line ("Downloading R for
  Data Science · 12 of 29 pages") and in the library (on the item); Esc in
  the popup is not needed (it's in the background); `:download` again
  while it runs says how far it is. A failed page is tried again later;
  the book is "downloaded" when every page is there.
- What "whole" means:
  - a book on the web (UrlSource): every page in its order, its images;
  - a feed: already kept (its archive); `O` on a feed downloads its
    items' full articles (`gf`'s pages) — or not offered; decide;
  - Wikipedia: the article and its images (not the articles it links to);
  - an arXiv paper: the abstract, the HTML version, its images;
  - a GitHub repo: its README and docs;
  - API docs: already a download (Enter downloads, as now);
  - EPUB: already whole.
- Kept up to date: a download older than `cache_days`, when online, is
  refreshed page by page in the background (the old copy stays until the
  new one is whole).
- `D` on a download in the library: remove it (asks first, with its size).
  The book stays in Your books (as a book on the web).

### A.3 The cache's cap

- `cache_size = "500 MB"` (default; `0`: no cap). When the cache is over
  it, the oldest files (by last use) go, on a thread, at start-up and
  after a download.
- `tomes cache`: the cache's size, the downloads' size, the biggest
  books; `--clear` empties the cache (not the downloads).

### A.4 Tests

A source reads download → cache → web; the move of docs/epubs/archives
(and that it runs once); a download completes, with progress messages,
and a page that failed comes again; the cap removes the oldest first;
`D` removes a download. Startup e2e still under its limit.

---

## B. The library in two columns

### What's there now

The library page (src/libpage/) has tabs: Your books, Feeds, On this
computer, Docs, Discover; Tab and `←`/`→` move between them; a list or a
grid of covers. Your books mixes books, Wikipedia, and downloaded docs;
nothing says what works offline.

### B.1 The model

- Items as data, by kind: `Book` (on disk, EPUB, on the web), `Feed`
  (incl. All unread, Starred), `Reference` (man, tldr, info, an API doc
  you have), `Web` (Wikipedia, arXiv, GitHub, Hacker News, Lobsters,
  Slashdot), `Catalog` (a free book, an ebook from a catalog, a DevDocs
  doc you don't have).
- Each item: title, kind, where you are (progress), offline state
  (`●`/`◐`/`○` from A), last opened, and what Enter does.
- Sections: Continue reading (items in progress, any kind, newest first),
  Yours/Books, Yours/Feeds, Yours/Reference, Yours/Web,
  Discover/Free books, Discover/Ebook catalogs, Discover/API docs.
  `[sources]` hides what's off.
- libpage/ splits into the model (sections, items, filtering, sorting)
  and drawing.

### B.2 The two columns

```
 Library                                          / filter    ⊙ offline   ↕ recent
 ─────────────────────────┬──────────────────────────────────────────────────────────
 ▸ Continue reading     4 │ ● Data Science at the Command Line     ch. 5 of 11  Quarto
                          │ ● R for Data Science (2e)              ch. 2 of 29  Quarto
   Yours                  │ ○ Python for Data Analysis             not started  Quarto
   ▸ Books             12 │ ● The Rust Book                        ✓            mdBook
     Feeds              5 │
     Reference          6 │
     Web                3 │
                          │
   Discover               │
     Free books        46 │
     Ebook catalogs       │
     API docs         247 │
 ─────────────────────────┴──────────────────────────────────────────────────────────
 ← → sidebar and list · ↑↓ move · Enter open · O download · o offline · s sort · v grid
```

- `←`/`→` (and `h`/`l`) move between the sidebar and the list; `↑`/`↓`
  within; Tab still goes to the next section. In the list, `→` on an
  API doc family opens its versions (as now), `←` closes it or goes to
  the sidebar.
- Mouse: a click on a section shows it; on an item opens it; the wheel
  scrolls the column it's over.
- The sidebar's counts right-aligned; it's as wide as its longest name.
- The grid of covers (`v`) stays, in the list's column.
- A narrow terminal (under ~80 columns): the sidebar over the list (as
  the outline does), `←` shows it.

### B.3 Marks, filter, sort, Continue reading

- `●`/`◐`/`○` before each item (style keys, like the other marks).
- `o`: only what works offline (`●`, and books on disk); shown as a chip
  in the header (`⊙ offline`), clickable.
- `s`: sort — recent (default), title, progress; the header says which.
- `/` filters the current section (as now); a URL or an address after `/`
  opens it (as now).
- Continue reading: what you're in the middle of, newest first (a book
  started and not finished; a feed with unread items isn't "in the
  middle" — it's in Feeds).

### B.4 Tests

The model (which section an item is in; offline state from A's
directories; sorting; the filter; Continue reading); keys between the
columns; clicks; the narrow layout; e2e: the library opens at once, a
section, Enter on a book, `O` starts a download (local server).

---

## C. The welcome page

### What it is

A page of its own (`tomes:welcome`, a source that builds its page as the
model: `Source::page`), so links, search, and Backspace work as anywhere:

```
  tomes · read books in your terminal

  Continue                     Try
  ● Data Science at the…       Space o   the library: your books, free books
  ● R for Data Science         Ctrl-p    search the book, your library, or the web
                               :hn       Hacker News, with the comments
  Keys to know                 :wikipedia Tilburg
  Space (wait)  every key      :man ls · :tldr tar · :doc python
  Space E       the outline
  ?             all keys       Your settings: ~/.config/tomes/config.toml
  Backspace     back           (tomes config shows them)
```

- Continue: the last 3–5 books, links (Enter or a click).
- Keys to know: the six that matter on the first day (the keymap's real
  keys, so changed ones show as changed).
- Try: links that open things (Hacker News, a Wikipedia article, `man
  ls`, a free book from the list); only sources that are on.
- Opens with `:welcome` and `g w`; the first time tomes starts (no book
  read yet) it's the start page (instead of the library); afterwards
  `start = "welcome"` is a choice besides `"last"` and `"library"`.
- In dsatcl: its own book first in Continue, and its name in the title.

### Tests

The page's content (Continue from the state; keys from the keymap; Try
without sources that are off); `:welcome`, `g w`; the first start; e2e:
start with an empty home → the welcome page → Enter on a Try link opens it.

## 2. Not in this plan

- Syncing downloads between computers.
- Pinning items in the library (Spotify has it; maybe later).
