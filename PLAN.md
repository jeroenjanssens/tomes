# Plan: the shape of the code (before the next features)

Status: **done** (2026-12-06), apart from the release. E.2 (`Search`,
`FeedView`, `View` out of `App`) isn't a step of its own: each comes out
the next time that code is worked on anyway (see the end of section 3).
How it turned out is in "3. What turned out differently" at the end.
Decisions:

- Addresses are an **enum** (C): the sources are a closed set, in the
  crate; a `match` that has to handle every kind makes the compiler find
  every place a new source needs. Each kind's behavior stays in its
  source's module (`Address::open` calls `man::open`, …).
- `App` in parts (E): **`History`, `Loader`, and `Outline` first**; then
  decide on `Search`, `FeedView`, and `View` (the riskiest: its fields are
  used nearly everywhere).
- The end-to-end tests (A) need no changes to the program: the web's
  answers come from a local server, or from the cache in the test's own
  `TOMES_HOME` (fresh files there aren't fetched again).

The previous plan (discussions, feeds, search with scopes, going back,
sources, DevDocs' versions) is in
[notes/plan-0.4-reader.md](notes/plan-0.4-reader.md); how the crate is
organized, and two reviews of it, are in
[notes/architecture.md](notes/architecture.md).

## 0. What this plan covers

The last plan added a lot, fast, and in parallel. Most of the bugs found on
the way had the same few causes: state shared through flags and globals,
the same dispatch on location strings in several places, and work on
threads that nothing tracks. This plan changes the shape of the code so
the next features are cheaper and those bugs can't come back. It changes
nothing users see, apart from Esc really stopping a download (D) and a
smaller, safer state file (F).

| | What | Why | Size |
|---|---|---|---|
| A | **End-to-end tests** of the main flows, in a terminal of their own | The safety net for everything below; most of last week's bugs only showed in the real reader | medium |
| B | **No globals between modules**: cache days, "download the next book again", the sources that are on, passed explicitly | Action at a distance; wrong when two things happen at once | small |
| C | **Addresses as a type**: an `Address` parsed once, one definition per kind of source | The same prefix dispatch is in 54 places in 16 files; a new source means edits in five | large |
| D | **Background tasks**: one way to start work on a thread, with an id, cancelling, and the result as a message | 20 `thread::spawn`s, three counters against stale results, nothing can be stopped | medium |
| E | **`App` in parts**: the outline, the history, loading, search, and feeds own their state | `App` has 87 fields; its 17 files can all touch all of it; flags like `going_back` and `pending_goto` are protocols nobody wrote down | large |
| F | **The state file**: a version, sets instead of lists, saved when it changed | `state.json` is rewritten whole 34 ways, its lists only grow, and nothing says which format it is | medium |
| G | **Pages made as the model**, not as HTML parsed again | Feeds, man pages, discussions, DevDocs, … write HTML strings for `formats/html.rs` to read back | large |

## 1. Steps

Each step ends as usual: `cargo test` (all, including the new end-to-end
tests and `tests/startup.rs`), `cargo fmt`, `cargo clippy --all-targets`
without warnings, **snapshots identical** (these are refactors; say so in
the commit), CHANGELOG only where users notice something, a commit.
dsatcl's API (`tomes::main`, `Profile`, `Companion`) stays as it is.

1. **B**: no globals between modules.
2. **F**: the state file.
3. **A**: end-to-end tests (B, F, and A at the same time: A touches only
   `tests/`).
4. **C.1–C.3**: the `Address` type and source kinds; `open_location`,
   `key_of`, `describe`, `service_of` go through it.
5. **C.4**: the rest of the 54 prefix checks.
6. **D**: background tasks, and **G.1**: the model builder (discussions
   and feeds first), at the same time.
7. **G.2**: man pages, info, tldr, DevDocs, arXiv, help.
8. **E.1**: `History`, `Loader`, `Outline` out of `App`.
9. Decide on E.2 (`Search`, `FeedView`, `View`).

---

## A. End-to-end tests

### What's there now

`tests/startup.rs` runs the program in a pty (portable-pty and avt are
dependencies already), with a web server in the test that answers when
the test says so, and reads the screen. Everything else is unit tests and
the snapshots (`scripts/snapshot.sh`: every fixture page as `cat` prints
it). The bugs found by trying the reader by hand last week (forward lost
across books, "All unread" saying "all read", a feed fetched twice, the
first Tab in the library seeming lost) were all in flows between screens,
which neither kind of test drives.

### A.1 What

- A `tests/e2e/` harness from what `tests/startup.rs` has: start the
  program in a pty with its own `TOMES_HOME` (and `library.toml`,
  `config.toml`), press keys, wait for text on the screen, read the
  screen; a local HTTP server that serves `tests/fixtures/` (books, a
  feed) with a switch for "slow" and "offline". What comes from fixed
  addresses (Hacker News, Wikipedia's search) comes from the cache in the
  test's `TOMES_HOME`: written fresh before the test, it isn't fetched.
- `tests/startup.rs` moves onto the harness.
- Flows:
  - opening: a book from the library, with `:open`, a missing one, Esc
    while it loads;
  - going back: book → library → book → back → back → forward;
  - the outline: `Space E`, `j`/`k`, Enter, `/` filter, the scrollbar;
  - search: `Ctrl-p`, typing, `Ctrl-r` through the scopes, Enter in
    another book, Backspace back; a far scope with the local server;
  - feeds: the Feeds tab refreshing in the background (counts change),
    "All unread", `gu`/`gU`/`gh`, `:subscribe` writing library.toml;
  - discussions: a thread from the local server, `za`, `[p`/`]n`, the
    outline following;
  - sources off: a tab gone, a command saying so;
  - which-key: `Space`, wait, the panel.
- Fast: each flow in a second or two; all of them under half a minute;
  no network.

### A.2 Tests of the tests

Each flow is checked once against a broken build (a bug put back on
purpose), to see that it fails, as the startup test was.

---

## B. No globals between modules

### What's there now

`source.rs` has `CACHE_DAYS` (set once from the configuration) and
`REFRESH` (`refresh_next()` sets it before `open_location`, and the
source that's made takes it: the same pattern as the feed state that was
removed last week). `config.rs` has `ENABLED` (the sources that are on).
`reader.rs` has `TERMINAL_SET_UP` and `UNANSWERED`, `cli.rs` the
`COMPANION`. Caches (`OnceLock`s of regexes, the syntax set, HTTP agents)
are fine and stay.

### B.1 What

- An `Env` (or `Settings`) value made once at start-up from the
  configuration and the command line: cache days, the sources that are
  on, the built-in book, the base addresses (A.1). Sources get it when
  they're made (C: `Kind::open(&location, &env, &opts)`).
- `REFRESH` goes: "download it again" is an option of opening
  (`OpenOptions { refresh: bool }`), passed with the address.
- The terminal's statics stay in `reader.rs` (they're about the process:
  restoring the terminal from the panic hook).
- Tests stop needing `config::with_test_home` for most things: they pass
  an `Env` with their own directories.

---

## C. Addresses as a type

### What's there now

What you type (`tomes man ls`, `:open feed:https://…`, a link) is a
string, and every place that needs to know what it is asks again:
`source::open_location` (a long chain of `if`s), `key_of` and
`key_from_address` (the same chain, to know the key without opening),
`describe` (again, for "Loading …"), `service_of` (again, for
`[sources]`), `libpage` (which tab an entry belongs to), the search scopes,
the commands. 54 `strip_prefix`/`starts_with` on `PREFIX` constants, in 16
files. Adding a source means finding all of them.

### C.1 The type

(`Address`, not `Location`: `config::Location` is where you are in a book.)

```rust
pub enum Address {
    Dir(PathBuf), File(PathBuf), Epub(PathBuf), InfoFile(PathBuf),
    Web(Url), WebEpub(Url),
    Feed(FeedLoc),            // a URL, `exec:`, a news site, an HN story
    River(Option<String>),    // "All unread", or one tag
    Starred,
    Man(Option<String>), InfoManuals(Option<String>), Tldr(Option<String>),
    Docs { slug: String, entry: Option<String> },
    Help(String), Arxiv(String), Wikipedia { lang: String, title: String },
    GitHub(String), BuiltIn, NoBook,
}
```

- `Address::parse(&str) -> Result<Address>` in one place (what
  `open_location`'s `if`s do now, in the same order), and `Display` the
  other way (what's saved in the state and `library.toml` stays the same
  text: no change for users).
- Per kind (a `match` in one module per source, or a small trait
  `SourceKind`): `key()`, `describe()`, `service()`, `open(&env, &opts)`,
  and whether opening is quick (local) or slow (a thread, the popup).

### C.2 Steps

1. `Address` with `parse`/`Display`, and a test that every location in
   the tests, the docs' examples, and `library.toml` round-trips.
2. `open_location(&str)` becomes `Address::parse(s)?.open(...)`;
   `key_of`, `describe`, `service_of` become methods. Snapshots identical.
3. The rest: libpage, commands, search scopes, feeds, cli take an
   `Address` (or parse once at the edge) instead of matching prefixes.
   The `PREFIX` constants stay only in `parse`/`Display`.

### C.3 Tests

Round-trip; each kind's key/describe/service against what the old
functions returned (a table test, written before the change and kept).

---

## D. Background tasks

### What's there now

20 `std::thread::spawn` in 15 files: opening books, pages, images,
covers, the catalogs, the web's search scopes, feeds, DevDocs' catalog,
the list of books, man pages, the terminal. Each feature has its own way
to drop a result nobody wants anymore (`book_gen`, `opening_id`,
`far_search_gen`), or none. Nothing can be stopped: Esc on "Loading …"
hides the popup, but the download goes on, and so does a search you
typed past.

### D.1 What

- `tasks::spawn(kind, id, job) -> TaskHandle`: a job gets a `Cancel`
  token (checked between steps, and by the HTTP client between chunks:
  downloads stop), and its result comes back as one
  `Msg::Done(TaskId, Result)`. A handle dropped or cancelled: the result
  is dropped, in one place. At most N at once per kind (feeds: 4; images:
  as now).
- The HTTP client (one `ureq::Agent`, now in two `OnceLock`s) in one
  module, with the timeouts there are now, a user agent, and the cancel
  token.
- Opening a book, the far search scopes, feeds' refresh, covers, and
  DevDocs' catalog use it; the counters go.

### D.2 Tests

A cancelled task's result never arrives; a newer search's result wins; Esc
on a slow book (the end-to-end server holding the answer) stops the
download (the server sees the connection close).

---

## E. `App` in parts

### What's there now

`App` has 87 fields. Its methods are in 17 files by area since last week,
but every file can read and change every field, and several features
coordinate through flags that one place sets and another reads later:
`going_back` (set around a call so the history isn't added to),
`pending_goto` and `pending_picker` (where to go once a book is open),
`startup` (what the command line asked for), `opening`, `asked_docs`,
`asked_feeds`, `needs_clear`, `layout_dirty`. Two of last week's bugs were
such flags read at the wrong time.

### E.1 What

Parts with their own state and methods, which `App` holds and coordinates:

| Part | State it owns (from `App`) | What it decides |
|---|---|---|
| `Loader` | `opening`, `opening_id`, `startup`, `pending_goto`, `pending_picker`, `fatal` | opening a book on a task; what to do when it's open (go to a place, a picker, the startup's chapter); errors |
| `History` | `history`, `history_idx`, `going_back` | back, forward, what goes in (as `record(entry, why)`, not a flag) |
| `Outline` | `sidebar_*` (14 fields) | items, selection, filter, scroll, folding comments in it |
| `Search` | the picker's scope, `last_search_scope`, `far_search_gen` | scopes, far results (with D) |
| `FeedView` | `pending_feed`, `asked_feeds`, read state | marks, refresh, hide read |
| `View` | `top`, `cursor`, `layout`, `layout_dirty`, folds, hscroll | the page as shown |

- The flags become values: "opened from the history" is part of the
  `Loader`'s request (`OpenRequest { location, then: AfterOpen, from:
  History | Library | Link | … }`), not `going_back` set around a call.
- The parts don't see `App`; `App` passes them what they need, and what
  they return says what to do next (e.g. `History::back() ->
  Option<Place>`; `App` opens or goes there).
- `ui.rs` draws from the parts (it reads `App`'s fields now).

### E.2 Steps

Move one part at a time (each its own commit, snapshots identical, the
end-to-end tests passing): `History` and `Loader` first (the flags), then
`Outline`, `Search`, `FeedView`, `View`. Each part gets unit tests of its
own, without an `App` (history and outline are pure logic).

---

## F. The state file

### What's there now

`state.json` (`config::State`) is a map of books with what you've read
(`visited`, `unread_marked`, `starred`: lists that only grow, and are
searched with `contains`), where you were, bookmarks, highlights; and
settings you chose. It's rewritten whole from 34 places (`save_state`,
`state.save()`), and has no version.

### F.1 What

- `version = 2` in the file; reading a file without one reads it as
  version 1 (the format now) and writes version 2.
- `visited`, `unread_marked`, `starred` are sets (`BTreeSet`, saved as
  sorted lists: the same JSON shape).
- A feed's `visited` only keeps items still in its archive (the archive
  keeps at most `max_items`), so it stops growing.
- Saved when it changed (a dirty flag), at most every few seconds, and on
  quit; written to a temporary file and renamed, as now.
- Highlights and notes stay as they are (they're yours, and exported).

### F.2 Tests

Reading a version-1 file; round-trip; a feed's visited shrinks to its
archive; saving twice without a change writes once.

---

## G. Pages made as the model

### What's there now

Sources whose pages are made by tomes (feeds, "All unread", "Starred",
discussions, man pages, info, tldr, DevDocs, arXiv, help) write HTML
strings (`format!("<h2>…")`, in 10 modules), and `formats/html.rs` reads
them back into the model. That gives `cat`, search, and the layout for
free, but it's indirect: comments travel as `<article
class="tomes-comment">` so the converter can find them again, escaping is
done by hand in each module, and big pages (all man pages, a long thread)
are written and parsed for nothing.

### G.1 What

- `Source::page(&self, path) -> Option<Page>` (a model page) next to
  `read` (bytes); `Book` asks for the page first, and reads HTML only
  when a source has none (books on disk and the web).
- A small builder for the model (`PageBuilder`: headings, paragraphs with
  runs, lists, links, code, comments) so making a page is as short as
  the `format!`s are now, with escaping not needed at all.
- Discussions build `Block::Comment` directly; `discussion_html` and
  the `tomes-comment` class go. Feeds' index and item pages next. An
  item's own HTML (what the feed has) still goes through `formats/html.rs`
  — that's HTML from the web.
- `cat`, search, and the snapshots don't change.

### G.2 Then

Man pages, info, tldr, DevDocs, arXiv, help, one per commit. Where a
source has HTML from elsewhere (DevDocs' pages, arXiv's HTML version), it
stays HTML; only what tomes writes itself goes.

### G.3 Tests

Each converted source: its pages equal (as `cat` prints them) to before
the change (a test that renders a few pages both ways during the step,
then the snapshots after).

---

## 2. Not in this plan

- New features (they wait for this, apart from fixes).
- Splitting `src/tests.rs` (3,200 lines) into modules: worth doing while
  moving tests for E, but not a step of its own.
- Making math and images optional features to make the binary smaller
  (16.2 MB): only if wheel size starts to matter.

## 3. What turned out differently

- **B**: the first version moved the globals into one `Env` with atomics
  and setters, so they could still change at any time (and a test that
  turned a source off could be seen by another test). `Env` is made once
  (`env::init`, after the command line) and doesn't change; a test sets
  its own for its own thread (`env::set_test_env`). "Download it again" is
  `OpenOptions { refresh }`.
- **F**: saving only happened when the reader was idle, so while keys kept
  coming nothing was written; and "All unread" and "Starred" read the
  state from the file. Now the check runs every time round the loop, and
  the state is written before a book opens.
- **A**: 28 flows. They found two things the reader did wrong, which the
  first version of the tests worked around: `Backspace` and `Alt-→` did
  nothing in the library (and `back()` closed the library over a book
  instead of going back), and an address after `/` in the library was
  searched for. Both fixed; the tests check the right behavior. The
  harness keeps Esc and the next key apart itself (a test pausing by hand
  failed once under load).
- **C**: `Address` in `src/address.rs`; 54 prefix checks became 12 (in
  the sources' own parsers and the state's feed keys). `key()` without
  opening was wrong for project folders (the key is their `_book`) and
  folders with one Markdown file; a test compares it with the opened
  book's key for every fixture.
- **D**: `tasks::spawn`, and one HTTP client (`net.rs`). The first
  version's 200 ms timeout per read (so a held download could be
  cancelled) covered the response's headers too, and broke every server
  slower than that (Hacker News): it's 30 s now, and cancelling works
  between chunks. The token reaches `net` as a thread-local that only
  `tasks::spawn` sets.
- **G**: `Source::page` and `model::build::PageBuilder`; discussions,
  feed items, man pages' indexes, info nodes, tldr's indexes, DevDocs'
  indexes, arXiv's abstract, and help pages are built as the model. Still
  HTML: feeds' index and list pages (the outline is read from them), and
  everything that is HTML from elsewhere (mandoc, groff, LaTeXML,
  DevDocs' pages, the web). On the way: a discussion's comments were at
  the end of the outline (after every story); they're under the story now.
- **E.1**: `History`, `Loader` (one `OpenRequest { from, then }` instead
  of `pending_goto`, `pending_picker`, `startup`, `going_back`), and
  `Outline` (most fields private); `App` went from 87 fields to 68.
- **E.2** (decided 2026-12-06): not now. `Search` would take seven fields
  (the book's and the library's indexes, the last scope, the far search's
  handle, Hacker News' order), three of them used only in
  `app/search_picker.rs` already; search's bugs weren't where the others
  were, and five end-to-end flows cover it. It comes out of `App` the next
  time search is worked on (a new scope, ranking). `FeedView` likewise;
  `View` (`top`, `cursor`, the layout, folds) is used nearly everywhere,
  and isn't worth it.

