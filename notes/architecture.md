# Architecture notes

A snapshot of how the crate is organised and what to improve, written after
splitting `app.rs` into submodules (2026-12-05).

---

## How the crate is organised

**Sources and books.** `source.rs` defines the `Source` trait (read a file by
path, give the start page, its key, the page asked for, a web URL) and
`open_location`, which turns what you type (a path, a URL, `man:ls`,
`tldr:tar`, a Hacker News address, …) into a source. There are many sources:
on disk (`DirSource`, `MarkdownSource`, `EpubSource`), on the web
(`UrlSource`, with a disk cache), built in (`StaticSource`), and ones whose
pages are made in memory (`ManSource`, `InfoCollection`, `InfoSource`,
`TldrSource`, `HelpSource`, `DocSource` for DevDocs, `FeedSource`,
`GitHubSource`, `WikipediaSource`, `ArxivSource`), plus `NoBook`, the empty
book behind the library. `book.rs` takes a source, detects the format,
reads the outline, and parses pages on demand (all of them on a thread);
a `Book` owns its source and a map of `Arc<Page>`.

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
`state.json`. `style.rs` (1861 lines) registers every styleable element, its
properties and defaults, all the presets, and the loading logic. `theme.rs`
maps the current colour mode and style sheet to ratatui styles at draw time;
switching colours is instant because layout stores semantic `Role` values, not
colours.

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

### 1. Split `cli.rs` — Now

`cli.rs` (1453 lines) does three things: parse arguments, run non-reader
subcommands, and run the main event loop (`run()`). The event loop alone is
~600 lines. The upcoming search-with-scopes work (PLAN.md D) adds more logic
to `run()`.

Split: a `runner.rs` or `app/runner.rs` for the event loop; `cli.rs` keeps
argument parsing and the subcommands. The event loop takes a built `App` and
returns. (`tests/startup.rs` runs the whole program in a pty, so it doesn't depend on
where the loop lives.)

### 2. Split `libpage.rs` — Now

`libpage.rs` (1376 lines) mixes the library page's state machine, drawing,
and mouse handling, all in one file. The sources setting (PLAN.md H), DevDocs'
versions (I), and the feed features (B) all change it; it is hard to work
on in parallel in separate worktrees in its current state.

Split along the same line as `app.rs` / `ui.rs`: a `libpage/mod.rs` for
state and logic, and a `libpage/draw.rs` for drawing. Mouse handling can go
in `libpage/mouse.rs`. The drawing functions already take `&Library` and a
ratatui `Buffer`; they do not mutate state. The split is mechanical and
low-risk.

### 3. Layout of `Block::Comment` will make `layout.rs` larger — Now

`layout.rs` is already 1727 lines. PLAN.md A adds `Block::Comment` with
per-level guide lines, folding, and an outline entry per comment. That adds
roughly 100–150 lines to `layout.rs`. Before starting on that work, extract
table layout (around `layout_table`, ~200 lines) and code-block layout (~120
lines) into `layout/table.rs` and `layout/code.rs` to keep the file
manageable.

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
