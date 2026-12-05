# Architecture notes

A snapshot of how the crate is organised and what to improve, written after
splitting `app.rs` into submodules (2026-12-05).

---

## How the crate is organised

**Sources and books.** `address.rs` defines `pub enum Address` — every kind
of location you can open (a path, a URL, `man:ls`, `tldr:tar`, a feed, …).
`Address::parse(&str)` turns a raw location string into a typed address;
`Address::open(&OpenOptions)` opens it into a `Source`; `Address::key()`,
`describe()`, and `service()` replace the old PREFIX-based helpers.
`source.rs` defines the `Source` trait (read a file by path, give the start
page, its key, a web URL) and thin wrappers `open_location` /
`open_location_with` that delegate to `Address`. The `OpenOptions` struct
carries per-call options (currently just `refresh: bool`); callers that need
to bypass the cache pass `OpenOptions { refresh: true }` directly instead of
going through a global flag. There are many sources: on disk (`DirSource`,
`MarkdownSource`, `EpubSource`), on the web (`UrlSource`, with a disk cache),
built in (`StaticSource`), and ones whose pages are made in memory
(`ManSource`, `InfoCollection`, `InfoSource`, `TldrSource`, `HelpSource`,
`DocSource` for DevDocs, `FeedSource`, `GitHubSource`, `WikipediaSource`,
`ArxivSource`), plus `NoBook`, the empty book behind the library. `book.rs`
takes a source, detects the format, reads the outline, and parses pages on
demand (all of them on a thread); a `Book` owns its source and a map of
`Arc<Page>`.

**Settings that don't change.** `env.rs` holds `Env`: how long books
from the web come from the cache, and the sources that are on. It's made
once, after the command line is read (`env::init`), and doesn't change
after that; everything reads it with `env::get()` (`config::enabled` and
`source::cache_days` are short ways to). A test gets its own, for its own
thread (`env::set_test_env`), so tests can't change what other tests see.
The built-in book (dsatcl) is set once by `main`, before the configuration
is read (`env::set_built_in`). Opening a book again from the web is an
option of opening (`source::OpenOptions { refresh }`), not a flag.

**Background work.** `tasks.rs`: `tasks::spawn(job)` runs a job on a
thread with a `Cancel` token, and returns a `TaskHandle`; dropping or
cancelling the handle sets the token, and a job that finds it set doesn't
send its result. Opening a book (Esc in the popup), the web's search
scopes (a newer query cancels the older), feeds' refresh (four at a time),
the library's search index, DevDocs' catalog, and the list of books use
it. `net.rs` is the one HTTP client: `net::get` reads in chunks and checks
the token between them (with a short timeout per read, so a server that
holds its answer doesn't hold the check), so a cancelled download really
stops. The token reaches `net` as a thread-local that only `tasks::spawn`
sets (and clears) and only `net` reads, like a task-local: passing it
would mean a parameter through `Address::open` and every source's
requests. Plain threads remain where there's nothing to cancel or they
live as long as what they serve: the terminal pane's reader, the image
decoders, `Book::load_all`'s pages, man pages' rendering, `--help` pages.

**Formats.** `formats/mod.rs` defines the `Format` trait (detect, book_info,
content). Every format is a struct that implements it: `quarto`, `bookdown`,
`jupyterbook`, `mdbook`, `generic` (generic HTML), `epub`, `man`, `texinfo`,
`sphinx`, `markdown`, `texinfo`, `feed`, `wikipedia`, `arxiv`. The shared HTML→model conversion is
in `html.rs` (1017 lines); CSS colour parsing is in `css.rs`;
syntax-highlighting is in `highlight.rs`.

**Model.** `model.rs` is the format-independent document model: `Block`
(paragraph, heading, code, table, callout, …), `Run` (a piece of inline text
with a `Style`), `Link`, `Page` (blocks, links, footnotes, the page's
chapters), `Chapter` (the outline entry). Nothing here knows about HTML or
terminals.

**Layout.** `layout.rs` (1727 lines) converts a `Page` into `Line`s at a
given width. It applies folds, sideways-scroll state for wide blocks, and
image placement. Each `Line` records its `unit` (block id), which heading or
target it belongs to, and whether it wraps. The result is a `Layout` that
does not change until the width, folds, or image settings do.

**UI and app.** `ui.rs` (1485 lines) draws everything: the text, the outline,
images, the terminal pane, the status line, and all the overlays (popups,
pickers, hints, help, dialogs). It reads `App`'s public fields and calls a
handful of its `pub` methods; it never mutates state. `app/` holds the state
machine. `app/mod.rs` has the types (messages, modes, pickers, the `App`
struct) and `App::new`. The 15 submodules group the methods by what they do:
`geometry` (layout geometry and scrolling), `navigation` (go to page, jump
list), `folding`, `search`, `copy` (yanking and sending), `hints` (letter
labels), `popups`, `pickers`, `colors` (colour mode, settings, scheme and
style pickers), `books` (opening and switching books), `sidebar` (the
outline), `messages` (`on_msg`), `keys` (`on_key` through the `action`
function), `commands` (`run_command`), `mouse`.

**Library.** `library.rs` parses `library.toml` (books and feeds) and owns
the `Entry` type.
`libpage.rs` (1376 lines) is the library page: its state, drawing, and mouse
handling, all in one file. `libsearch.rs` indexes the books you have read and
runs cross-library search with nucleo.

**Config, style, and theme.** `config.rs` reads `config.toml` and
`state.json`. The state file is version 2 (a missing version key is treated
as version 1 and upgraded on the next write). `BookState::visited`,
`unread_marked`, and `starred` are `BTreeSet<String>` (serialised as sorted
JSON arrays). The state is written at most once every five seconds and always
on quit; a file from a newer version of tomes is never overwritten. `style.rs`
(1861 lines) registers every styleable element, its properties and defaults,
all the presets, and the loading logic. `theme.rs` maps the current colour
mode and style sheet to ratatui styles at draw time; switching colours is
instant because layout stores semantic `Role` values, not colours.

**Search.** `search.rs` holds the in-book fuzzy index (`nucleo`) and the
`flat_layout` helper that lays out a page without folds for search and
`words_of`. `libsearch.rs` is the cross-book version.

**CLI and runner.** `cli.rs` (1453 lines) parses the command line (`clap`),
runs all the non-reader subcommands (`cat`, `toc`, `search`, `man`, …), sets
up the terminal and ratatui, and runs the main event loop. `main.rs` calls
`tomes::main` with a `Profile`; a companion program (like dsatcl) also calls
it.

**Smaller modules.** `keys.rs` (698 lines) defines every `Action` and the
`Keymap`. `images.rs` renders images (Kitty, iTerm2, Sixel, half-blocks).
`termpane.rs` embeds a terminal inside the reader. `schemes.rs` has the 29
colour schemes. `unimath.rs` and `mathjax.rs` render math as Unicode or
images. `feed.rs`, `news.rs`, `arxiv.rs`, `wikipedia.rs`, `github.rs`,
`devdocs.rs`, `catalog.rs`, `man.rs`, `info.rs`, `tldr.rs` fetch and format
external content. `clipboard.rs`, `cmdhelp.rs`, `notes.rs` are utilities.

---

## Improvements

Ranked: **Now** means it is in the way of PLAN.md work or is easy with high
payoff; **Later** means it is worth doing but not urgent.

### 1. Split `cli.rs` — Done

`cli.rs` (1453 lines) did three things: parse arguments, run non-reader
subcommands, and run the main event loop (`run()`). The event loop alone is
~600 lines. The upcoming search-with-scopes work (PLAN.md D) adds more logic
to `run()`.

Split: `src/reader.rs` now holds the event loop, terminal setup, image picker,
and `no_query` / `detect_dark`; `cli.rs` keeps argument parsing and subcommands.
Snapshot before and after identical.

### 2. Split `libpage.rs` — Done

`libpage.rs` (1376 lines) mixed the library page's state machine, drawing,
and mouse handling, all in one file.

Split: `libpage/mod.rs` has state and logic, `libpage/draw.rs` has drawing
(`draw`, `draw_list`, `draw_footer`, `draw_grid`, `generated_cover`, `wrap`,
`Grid`, `draw_chooser`), `libpage/mouse.rs` has mouse handling. `looks_like_location`
stays in `mod.rs` (called by both key handling and draw). Snapshot before and after identical.

### 3. Layout of `Block::Comment` will make `layout.rs` larger — Done

`layout.rs` was 1727 lines. PLAN.md A adds `Block::Comment` with
per-level guide lines, folding, and an outline entry per comment. That adds
roughly 100–150 lines to `layout.rs`. Table layout and code-block layout
have been extracted into `layout/table.rs` and `layout/code.rs` to keep the file
manageable.

`layout/table.rs`: `fn table`, `RuleChars`, `TableChars`, `table_chars`, `rule_chars`.
`layout/code.rs`: `fn add_buttons`, `fn term`. `BoxChars` and `box_chars` stay in
`mod.rs` (used by `block()` for headings and callouts). Snapshot before and after identical.

### 4. The `action` function in `app/keys.rs` — Later

`action` is about 290 lines and matches every `Action` variant. As PLAN.md
adds new actions (feed reader, library.toml, search scopes, comments), it
will grow. Consider splitting it by functional group (navigation actions,
copy actions, settings actions, search actions) with helper functions, keeping
them all in `keys.rs`. Not urgent; `keys.rs` at 968 lines is still navigable.

### 5. `style.rs` presets in a separate file — Later

`style.rs` (1861 lines) contains the element and property registry AND all
the preset definitions. The presets are long (`DefaultPreset`, `MinimalPreset`,
etc.), each ~80 lines. Moving them to `style/presets.rs` would leave
`style.rs` at ~1000 lines. No behaviour change; low risk.

### 6. The `App` struct has too many fields — Later

The `App` struct has ~55 fields. Many cluster naturally: sidebar fields
(`sidebar_visible`, `sidebar_width`, `sidebar_sel`, `sidebar_scroll`,
`sidebar_items`, `sidebar_rows`, `sidebar_wrap`, `sidebar_marks`,
`sidebar_kept`, `sidebar_scrolled`), terminal pane fields (`term`,
`term_visible`, `term_ratio`, `send_to`, `tmux_pane`, `pending_send`), and
animation/drag state. Grouping them into sub-structs (`SidebarState`,
`TermState`) would make `App` easier to read and reduce the boilerplate in
`new()`. Risk: touches many files. Worth doing before PLAN.md A adds
comment-folding state.

### 7. No shared abstraction for external content — Later

`man.rs`, `info.rs`, `tldr.rs`, `news.rs`, `feed.rs`, `arxiv.rs`,
`wikipedia.rs`, `github.rs`, `devdocs.rs` all do similar work: fetch
something from the network or disk and return a `Book` or a `Page`. Each has
its own ad-hoc URL scheme and source type. A shared `RemoteContent` trait or
at least a shared `BuiltSource` helper for "a source whose pages are built in
memory, not from files" would reduce repetition. This is a larger refactor;
worth noting for when new content types are added (PLAN.md B.5, subscribe to
a feed from a site).

### 8. `Book::open` owns format detection — Later

`Book::open` (in `book.rs`) tries every format and picks the highest
`detect()` score. This is a good approach, but the detection logic is
embedded in `open`; there is no way to test detection separately. A
`formats::detect(doc: &Html) -> &'static dyn Format` function would be easy
to test and would let `open` call it once. Small change, low risk.

### 9. `app/colors.rs` mixes colour logic and picker opening — Later

At 835 lines, `app/colors.rs` holds colour-mode switching AND settings
management (save, reload) AND the opening of scheme, style, toggles, chapters,
bookmarks, and targets pickers. The picker-opening functions are conceptually
closer to `app/pickers.rs`. Moving them there would put all picker setup in
one place and trim `colors.rs` to ~600 lines. Low risk; worth doing before
the settings UI grows (PLAN.md D adds a search-scope picker).

---

## Second review (2026-12-05)

Applied after the first round of splits. All items are refactors; snapshots
before and after are identical, all tests pass.

**Done:**

1. **`query_cache_name` now uses FNV-1a** (`src/scopes/mod.rs`). The old
   `DefaultHasher` wasn't stable across Rust versions; old cache files are
   silently ignored (they still expire normally).

2. **`ensure_book_indexed` extracted** (`src/app/search_picker.rs`). The
   "index the book's pages that aren't indexed yet" block was duplicated in
   `open_search` and `switch_scope`; now one private function.

3. **`cli.rs` far-scope dispatch simplified** (`src/cli.rs`). The 13-string
   pattern guard and second dispatch match are replaced by
   `Scope::from_name(s).is_some_and(|s| s.is_far())` and a match on `Scope`
   variants, so a new scope is added in one place.

4. **`book_aware_scope` uses `crate::news::site_of`** (`src/app/search_picker.rs`)
   instead of a hard-coded `starts_with("feed:https://news.ycombinator.com")`.
   **`service_of` calls `site_of` once** (`src/source.rs`) via `if let Some(site)`.

5. **`update_find` removed** (`src/app/pickers.rs`). Two callers updated to
   call `update_search` directly.

6. **`going_back` narrowed to `pub(crate)`** (`src/app/mod.rs`). The other
   `pub` fields on `App` are either read by `ui.rs` (which is in the same
   crate but not in `app/`) or are part of the public library API; narrowing
   them is left for later.

7. **`Mode::Popup(Box<Popup>)`** (`src/app/mod.rs`). Fixes the
   `large_enum_variant` clippy warning. All creation sites wrap with
   `Box::new`; `ui.rs` and `mouse.rs` use auto-deref.

8. **`highlighted_words` moved to the test module** (`src/scopes/mod.rs`).
   The `#[allow(dead_code)]` is gone. The other `allow(dead_code)` attributes
   in the crate are on `impl` blocks or deserialized structs whose fields are
   read by serde, not Rust; not removed.

9. **`service_of` test added** (`src/tests.rs`, `mod sources`): every prefix
   → `Service` mapping, including the three curated-news cases. The existing
   `back_and_forward_across_books_and_the_library` test now also asserts
   `page.href` to verify that `navigate_to_entry`'s `pending_goto` path
   restores both book and page.

10. **Four clippy warnings fixed**: `css.rs` MSRV `is_multiple_of` →
    `% 10 == 0`; `layout/table.rs` manual checked division →
    `checked_div(...).unwrap_or(0)`; `ui.rs` `unwrap` after `is_some` →
    `if let Some(fill_color)`; `tests.rs` collapsible `if` → match guard.
    `cargo clippy --all-targets` is now clean.

11. **Feed: mark-read logic consolidated** (`src/feed/mod.rs`,
    `src/app/feeds.rs`). `toggle_feed_read(state, key) -> Option<String>` and
    `mark_all_feeds_read(state) -> usize` are now in `src/feed/mod.rs`; the
    three copies of the loop in `app/feeds.rs` (`mark_feed_read`,
    `mark_feed_read_by_key`, `mark_all_feeds_read_fn`) are gone. The
    `App::mark_feed_read` and `App::mark_all_feeds_read` methods call the
    new functions; `Outcome::MarkFeedRead` and `Outcome::MarkAllFeedsRead` in
    `app/books.rs` do too. HashSets replace `Vec::contains` in both new
    functions to avoid O(N²) on large read lists.

12. **Feed: throttled refresh extracted** (`src/app/feeds.rs`).
    `spawn_feed_refreshes(urls, tx)` replaces the identical busy-wait
    semaphore blocks in `refresh_all_feeds` and `open_library`. The new
    function uses a fixed pool of 4 worker threads pulling from an mpsc
    channel, so there is no polling sleep.

13. **`ASKED_DOCS`/`ASKED_FEEDS` statics moved to App fields**
    (`src/app/mod.rs`, `src/app/books.rs`). The `static AtomicBool` values
    in `open_library` are now `asked_docs: bool` and `asked_feeds: bool` on
    `App`, so they reset between sessions in tests and don't depend on test
    execution order.

14. **`!is_some()` → `is_none()`** (`src/app/feeds.rs`). Both occurrences in
    `refresh_all_feeds` now use `crate::news::site_of(...).is_none()`.

15. **Feed tests added** (`src/feed/mod.rs`, `src/tests.rs`). Pure-function
    tests for `toggle_feed_read` (all-unread→read, all-read→unread, no
    archive), `mark_all_feeds_read` (count across two feeds, no duplicate
    visits), and `is_read` with `unread_marked`. Integration tests for
    `mark_visited` recording feed-item visits and `toggle_star`
    adding/removing stars, using `FeedSource::from_bytes`.

**Left for later (noted by the reviewer, not done here):**

- `tests.rs` is 3 000+ lines with little structure; split into modules by
  section.
- `BookState::visited` is a `Vec` with O(n) lookups; use a `HashSet` in the
  struct (the extracted mark functions already build temporary sets per call).

---

## PLAN.md B done (2026-12-05)

**No globals between modules.**

- `src/env.rs` added: `Env` (a `OnceLock<Env>`) holds `cache_days`
  (`AtomicU64`), per-service `enabled` flags (`[AtomicBool; 15]`), `built_in`
  (`OnceLock<Arc<StaticSource>>`), and `companion`
  (`OnceLock<&'static Companion>`). All set once at start-up; atomics so tests
  can mutate `enabled` and `cache_days` under their existing `Mutex` guards.
  Thin wrappers in `config.rs` (`enabled`, `set_enabled`) and `source.rs`
  (`cache_days`, `set_cache_days`, `built_in`, `set_built_in`) keep all
  call sites unchanged.
- `source::REFRESH` / `refresh_next` / `take_refresh` removed.
  `open_location_with(location, &OpenOptions { refresh })` added;
  `open_location` delegates to it with `refresh: false`. Callers that need
  refresh (`app/books.rs`'s `:refresh`, `cli.rs`'s `--refresh`) pass
  `OpenOptions { refresh: true }` directly.
- Snapshots before and after identical; all tests pass; clippy clean.

---

## PLAN.md G.1 done (2026-12-05)

**Generated pages made as model, without an HTML round-trip.**

Previously, sources that generated their own pages (feeds, discussions,
unread river, starred list) built HTML strings and fed them through
`formats::parse_page`.  G.1 adds a second path: `Source::page(&self, path)
-> Option<Page>` alongside `read()`.  `Book::page()`, `Book::open_following()`,
and `Book::load_all()` check `source.page()` first; `read()` is the fallback.

**`src/model/build.rs`** — new `PageBuilder` for constructing pages block by
block.  Key methods: `h(level, text)`, `para(runs)`, `rule()`, `list(ordered,
items)`, `push(block)`, `link/internal/external(&mut self) -> usize` to
register links and get back an index for `Run.link`, and
`append_page(page: Page)` which remaps all link indices from the absorbed page
into the builder's growing link table.  Helper free functions: `linked(text,
idx)`, `dim(text)`, `code_run(text)`.

**Discussions** — `news::discussion_html()` removed.  `discussion_blocks()`
builds `Block::Comment` trees directly from `Vec<Comment>`.  The JSON cache
(`.json` files, `serde_json` for `Vec<Comment>`) replaces the old HTML cache.
The `tomes-comment` class and `tomes_comment()` in `formats/html.rs` are
gone.  `news::html_to_page(html)` converts the comment *body* HTML (from the
site) into a `Page`, used by `comment_block()`.

**Feeds** — `FeedSource::item_page()`, `UnreadSource::page()`, and
`StarredSource::page()` build items via `PageBuilder`.  Index pages
(`index.html`, `list/X.html`) still use HTML so `book_info` / format
detection work normally.  `full/X.html` pages are still fetched from the web.

**G.3** — two tests compare the new path against the expected output.
`g3_feed_item_model_matches_html_path` reconstructs the old HTML string in
the test and compares text with the model page; both are identical.
`g3_discussion_page_has_expected_content` checks all expected comment
headings, body text, and guide characters against the model page.

Snapshots before and after identical; all 265 tests pass; clippy clean.

## PLAN.md G.2 done (2026-12-05)

**Remaining generated pages made as model, without an HTML round-trip.**

G.2 extends G.1 to all remaining sources that wrote HTML strings with
`format!()` for `formats/html.rs` to parse back.  One commit per
source; snapshots before/after identical; all tests pass; clippy clean.

**Sources converted:**

- **`man.rs` (ManSource)** — index.html and section-N.html pages.
  Actual man page content from mandoc/groff/man command stays HTML
  (it comes from an external tool, not tomes).
- **`info.rs` (InfoSource / InfoCollection)** — node pages and the
  manuals list.  Headings detected from underlines, menus as lists,
  examples as code blocks, table entries as DefLists, footnotes
  linked and collected.  Cross-manual *Note links resolved to
  absolute book-root paths.  For node pages, `read()` returns `None`
  so `book.page()` goes straight to `page()`.  The start page
  (`index.html` for InfoCollection, Top node HTML for InfoSource) still
  returns HTML from `read()` so `book_info` can extract the outline.
- **`tldr.rs` (TldrSource)** — index.md and {platform}/index.md.
  Descriptions with backtick code get code-styled runs.  Actual
  command pages (Markdown files) go through `formats/markdown.rs`
  unchanged.
- **`devdocs.rs` (DocSource)** — index.html and types/{type}.html.
  HTML entities in the attribution string decoded via `scraper`.
  Entry pages from db.json stay as HTML.
- **`arxiv.rs` (ArxivSource)** — abs.html.  Byline built from
  `Paper.authors`, `.published`, and the arXiv ID.  paper.html from
  LaTeXML stays as HTML.
- **`cmdhelp.rs` (HelpSource)** — index.html.  New `to_page()` mirrors
  `to_html()`: options → DefList, code → Code, headings → Heading,
  paragraphs → Para.

**Still HTML (and why):**

- Feed index and list pages (`feed/mod.rs`): `book_info` / format
  detection reads the HTML nav to build the outline.  Covered in
  G.1 notes.
- `formats/markdown.rs`'s `to_html()`: converts Markdown to HTML
  via pulldown_cmark.  A direct Markdown→model converter is a
  separate, larger step (outside G scope).
- Man pages themselves (mandoc/groff HTML output), Info `read()` for
  the start pages, DevDocs entry pages (db.json HTML), arXiv paper
  HTML (LaTeXML), full feed items fetched from the web: all come
  from external tools or sites, not generated by tomes.

**G.3 tests added:**

`g3_man_index_and_section_pages`, `g3_info_node_pages`,
`g3_tldr_index_pages`, `g3_devdocs_index_pages`,
`g3_arxiv_abstract_page`, `g3_cmdhelp_page` — each compares the
model page (via `source.page()`) against the HTML round-trip
(via `source.read()` + `formats::parse_page()`) at 100 columns.

---

## PLAN.md E.1 done (2026-12-05)

**Three sub-structs extracted from `App` as pure refactors.**

`App` had ~87 fields. Three clusters were moved to their own files in
`src/app/`; each has private or public fields (pub because `App` and
submodules set them directly), unit tests that run without `App`, and
`#[derive(Default)]`.

### `History` (`src/app/history.rs`)

Owns the unified navigation history (session-only, not saved): an
`entries: Vec<HistoryEntry>` and `idx: usize` (both private). App holds
`pub history: History`.

Public API: `new()`, `record(entry)` (adds entry, deduplicates consecutive
duplicates, caps at 100), `anchor_tip(entry)` (inserts a new tip entry when
at tip and entries differ — called by `back()` to save position before going
back), `step_back() -> Option<HistoryEntry>`, `step_forward() ->
Option<HistoryEntry>`, `at_tip() -> bool`, `idx()`, `set_idx(usize)`,
`entries() -> &[HistoryEntry]`, `len()`, `is_empty()`.

The `going_back: bool` field is gone. `load_book()` takes a `from_history:
bool` parameter instead, and `switch_book()` matches on it to decide whether
to call `goto_location` (suppress history recording) or `pick` (record normally).

8 unit tests; 3 fields removed from App.

### `Loader` (`src/app/loader.rs`)

Owns: `opening: Option<Opening>`, `startup: Option<Startup>`,
`pending_goto: Option<PickAction>`, `pending_picker: Option<Picker>`,
`fatal: Option<String>`. App holds `pub loader: Loader`.

Public API: `new()`, `is_loading() -> bool`.

1 unit test; 5 fields removed from App.

### `Outline` (`src/app/outline.rs`)

Owns the 14 `sidebar_*` fields: `visible`, `width`, `sel`, `scroll`,
`comment_id`, `comment_cache`, `kept`, `scrolled`, `items`, `rows`, `wrap`,
`marks`, `filter`, `typing`. App holds `pub outline: Outline`.

Public API: `new(visible, width, wrap, marks)`, `visible_items() ->
Vec<usize>` (filtering logic), `current_item(page_href, cursor, top) ->
usize` (scrollspy). Building items and drawing stay in `App` and `ui.rs`.

4 unit tests; 14 fields removed from App.

### Field count

App went from ~87 fields to ~68 fields (87 → 84 → 79 → 68, one commit per
sub-struct). Snapshots identical before and after each commit; `cargo
clippy --all-targets` clean throughout.

### What's left in App

Fields that don't cluster as tightly or need `App` context to do their
work: terminal pane (`term`, `term_visible`, `term_ratio`, `send_to`,
`tmux_pane`, `pending_send`), search (`index`, `search`, `last_search_scope`,
`far_search_handle`, `hn_sort`), display state (`top`, `cursor`, `hscroll`,
`width`, `geo`, `folded`, `folded_comments`, `toggled`), UI state (`mode`,
`focus`, `drag`, `anim`, `pending`, `count`, `toast`, `screen_links`,
`selected_link`, `which_key_start`), book (`book`, `page`, `layout`,
`layout_dirty`, `book_gen`), and misc (`config`, `state`, `theme`, `keymap`,
`images`, `covers`, `schemes`, `lib_index`, `lib_total`, `lib_done`).
E.2 (Search, FeedView, View) is feasible but lower priority now that the
three biggest clusters are out.

## Left for later (2026-12-06)

- `Search` out of `App` (the book's and the library's indexes, the last
  scope, the far search's handle, Hacker News' order): when search is
  worked on next. `FeedView` likewise. `View` stays in `App`.
- Feeds' index and list pages are still HTML (the outline is read from
  their `<nav>`); `formats/markdown.rs` makes HTML from Markdown.
- `src/tests.rs` is long and flat; split it into modules when it's worked
  on.
