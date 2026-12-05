# Plan: discussions, feeds, search with scopes, going back, and the outline

Status: **done** (2026-12-05): steps 1–12, apart from the release. How it
turned out is in "3. What turned out differently" at the end. Decisions
from going over the draft:

- No worrying about breaking changes. `books.toml` goes: your list, the
  built-in one, and the website's are all `library.toml`, with `[[book]]`
  for books and `[[feed]]` for feeds (C).
- Search gets **scopes**, as atuin's filter modes: section, page, book,
  library, and the web's (Wikipedia, arXiv, DevDocs, Hacker News, ebook
  catalogs), switched in the search itself (D). Wikipedia search is one
  scope of it.
- Moving to the outline gets **a key of its own** (`Space E`); `Space e`
  stays a plain toggle (G).
- Everything else as drafted, including every feed idea in B.2 (but sync,
  notifications, and a podcast queue stay out).
- Replies in the outline: one level at a time (A.4); guide lines in colors
  per level (A.1).
- A setting for which sources you want (Hacker News, Lobsters, Wikipedia,
  man pages, …), as a list to include or to exclude, so you choose whether
  new sources come on by themselves; the rest don't show up anywhere, and
  their addresses open as plain web pages (H).
- DevDocs' versions of a doc are one book in the library (Python, not 27
  Pythons), with its versions under it, and the reader switches between
  them in place (I).

The previous plan (the library, EPUB, man pages, color schemes, styles,
math) is in [notes/plan-0.3-library.md](notes/plan-0.3-library.md).

## 0. What this plan covers

| | What | Why |
|---|---|---|
| A | **Discussions as threads**: every reply in the outline (the branch you're on opens), replies that look like comments (indented, not quotes), folding a comment with its replies | Hacker News, Lobsters, and Slashdot read like they do on the site |
| B | **Feeds next to newsboat**: what's missing, and what's worth adding | tomes is a feed reader too now |
| C | **Your list in its own file**: `library.toml` with `[[book]]` and `[[feed]]` | A feed isn't a book; `format = "feed"` on every entry is odd |
| D | **Search with scopes**: section, page, book, library, Wikipedia, arXiv, … — in the reader and on the command line | One search for everything; Wikipedia is a book too big to have on disk |
| E | **Going back** with Backspace, everywhere | Back to whatever you were looking at before, also another book |
| F | **Code block labels**: the language, or nothing (not `highlighter-rouge`) | A label should say something |
| G | **The outline with the keyboard**: easier to get to | It works (`Ctrl-w h`), but nobody finds it |
| H | **Which sources you want**: `[sources]` in the configuration, to include or to exclude | Not everyone wants Hacker News, Slashdot, or arXiv in their library and search |
| I | **DevDocs' versions as one book**: Python, with 3.14, 3.13, … under it | 853 docs are 247 names; CMake alone is 29 entries |

Order of the steps (section 1): the small, separate fixes first (F, G, E),
then the discussions (A), the list (C), the sources (H, before the search,
whose scopes are sources too), search with scopes (D), and the feed
features (B) last.

## 1. Steps

Each step ends as usual: `cargo test`, `cargo fmt`, clippy clean for new
code, snapshots before and after (identical unless the step means to change
what pages look like, and then the diff is only that), CHANGELOG under
Unreleased, the user guide, a commit.

1. **F**: code block labels (small).
2. **G**: the outline with the keyboard (small).
3. **E**: going back (medium).
4. **A.1–A.3**: comments as a block of their own; folding (large).
5. **A.4**: replies in the outline (medium).
6. **C**: `library.toml` (medium).
7. **H**: which sources you want (medium).
8. **I**: DevDocs' versions as one book (medium).
9. **D.1–D.3**: search with scopes: the scopes on disk (section, page,
   book, library), one search instead of `Ctrl-p` and `Space /` (large).
10. **D.4**: the web's scopes: Wikipedia first, then arXiv, DevDocs, Hacker
   News, the ebook catalogs (medium; one step each after Wikipedia).
11. **D.5**: scopes on the command line (small).
12. **B**: the feed features, one step each, in the order of B.2.

---

## A. Discussions as threads

### What's there now

`news::discussion_html` (src/news.rs) writes a discussion as HTML:

- `<h2>Comments (71)</h2>`, then an `<h3>` per top-level comment (its
  author), so `za` folds a thread and the outline lists the threads;
- every reply is `<p><strong>author</strong> · when</p>` and its text, in a
  `<blockquote>` one deeper than its parent (at most 6 deep).

That's why only top-level comments are in the outline (the outline takes
headings of level 2 and 3 from the page, `build_sidebar`), and why replies
look like quotes: they *are* `Block::Quote`, styled as `blockquote` (italic
and dimmed in the default style).

### A.1 What it should look like

Like Hacker News: every comment, top-level or reply, looks the same; a reply
is indented under its parent, with a thin line down its left side that
shows which comment it belongs to; each comment has a fold marker.

```
 0xbadcafebee · 2026-12-05 08:13 · 7 replies                    [–]
 The best case scenario is Google continuing to lock down its
 platform, proving it's a monopoly, …

 │ 2362727457 · 2026-12-05 08:37                                [–]
 │ What qualifies as without issues here? I can buy whatever a
 │ "Motorola Moto G Play LTE" is for $99 on Amazon …
 │
 │ │ itake · 08:51                                              [+3]
 │
 │ leosang · 09:02                                              [–]
 │ …
```

- The author line: the author in bold (in the accent color for the story's
  submitter, like HN's "op"), the time and score dimmed, then how many
  replies, and on the right `[–]` (open) or `[+N]` (folded, N comments
  hidden). The text: the normal text style, not italic, not dimmed.
- Indentation: 2 columns and a guide line per level, at most 8 levels
  deep; deeper replies stay at 8 (so the text keeps room), as now at 6.
- Each guide line gets the color of its level (palette colors in turn,
  dimmed), so you can tell levels apart in a long thread. A style key per
  part (below), so the plain look is one setting away.

### A.2 How: a `Block::Comment`

Quotes can't do this (they can't fold, have no author line, and aren't in
the outline), and headings for every reply would be big titles. So
discussions get a block of their own:

```rust
Block::Comment {
    id: String,             // `hn:4242`: an anchor, and the key for folding
    author: Vec<Run>,
    meta: Vec<Run>,         // when · score · replies
    op: bool,               // the story's submitter
    body: Vec<Block>,
    replies: Vec<Block>,    // more Block::Comment
}
```

- **Where it comes from**: `discussion_html` writes
  `<article class="tomes-comment" id="…" data-op>` with a
  `<header>` (author, meta) and the body, replies nested inside;
  `formats/html.rs` turns that into `Block::Comment`. (HTML stays the
  pages' format, so the cache, `cat`, and search keep working; only our own
  pages use the class.)
- **Layout** (`layout.rs`): the author line, then the body and the replies
  with a prefix per level (the guide lines, like `Quote` has its `│`).
  Each comment is a unit, so it can fold (A.3), and gets an entry in
  `layout.headings` with `kind: Comment` and `level` = its depth, without
  heading styles; that's how it gets into the outline (A.4) and how `[[`
  and `]]` move between comments.
- **Style** (`style.rs`, `assets/style.toml`): `comment.author`,
  `comment.op`, `comment.meta`, `comment.guide` (with `colors = [...]` for
  the levels), `comment.fold`. The presets get them too.
- **`cat`**: the same, with the guide lines; `tomes cat` of a story looks
  like the reader.
- **Search** (`Ctrl-p`, `search::flat_layout`): a match in a reply shows
  `author › author` as its section.
- **Slashdot and Lobsters** use the same block (they already go through
  `discussion_html`).

### A.3 Folding

- `za` on a comment (anywhere in it) folds it and its replies to its author
  line, with `[+N]`; `za` again opens it. A click on `[–]`/`[+N]`, or on the
  author line, does the same. `zM` folds every top-level comment; `zR`
  opens everything (they exist for headings; they take comments too).
- Folding is kept per story while the program runs (like headings now,
  `App::folded` by unit). Units change when new comments come in, so
  comments are folded by `id` instead of unit (a `HashSet<String>` per
  page next to `folded`).
- `zo` and `zc` open and close the comment you're in (they do that for
  headings now). Moving in a thread, like HN's links: `[p` to the parent
  comment, `]n`/`[n` to the next and previous comment at the same level
  ("next", "prev"), `]r` to the root of the thread; `]]`/`[[` (next and
  previous section) go from comment to comment. (`[p`, `]n`, `]r` are free
  now; to check again when it's built.)

### A.4 Replies in the outline

The outline shows a tree that opens along the branch you're on, as a file
tree does:

```
▸  Google Play Integrity locks…
     Comments (71)
       0xbadcafebee            (7)
         2362727457
           itake               (3)
         leosang
       Spivak                  (12)
       itake
```

- Always: the top-level comments, with how many replies they have.
- The comment you're on (the cursor in the text, or the selection when the
  outline has the focus), its replies (one level), and the comments on the
  way to it from the top, with their replies (one level): so moving into a
  reply shows the replies next to it, and the outline follows.
- `l`/`→` on a comment in the outline opens its replies without going there;
  `h`/`←` closes them, or goes to the parent. Enter goes to the comment.
- A folded comment (A.3) shows `▸` and no replies, as folded headings do.
- Code: `SidebarItem` gets `comment: Option<id>`, `build_sidebar` makes the
  tree from `layout.headings` (`kind: Comment`), and the outline is built
  again when the comment you're on changes (not on every cursor move:
  `sidebar_current` already tells). 500 comments are 500 items at most, so
  that's quick.
- `sidebar_kept` (from the scrollbar work) keeps the outline where you
  scrolled it; it only scrolls when the comment you're on changes.

### A.5 Tests

- `discussion_html` → `Block::Comment` (nesting, op, ids) on a saved HN
  thread in `tests/fixtures/` (a JSON answer from the API, written once).
- Layout: guide lines per level, the deepest level kept at 8, the fold line
  with `[+N]`.
- The outline: which comments it shows for a cursor at the top, in a reply
  3 deep, and in a folded thread.
- Folding stays when the comments are fetched again with one more comment.
- Snapshots: only discussion pages change (the fixtures have none yet; the
  new fixture is the first).

---

## B. Feeds next to newsboat

### What tomes has

Feeds as books (RSS, Atom, JSON Feed); the items, newest first, with `✓` for
the ones you opened; how many unread, in the library and with `tomes
feeds`; items kept after they drop out of the feed; fetched again after an
hour, `gr` now; `gf` for the full article (reader mode: newsboat doesn't
have that); OPML import; search in a feed (`Ctrl-p`); your keys and colors;
highlights and notes on items; Hacker News, Lobsters, and Slashdot with
their discussions.

### B.1 What newsboat (and others) have that tomes doesn't

| Feature | newsboat | Others | tomes | Worth it? |
|---|---|---|---|---|
| Mark an item read / unread, a feed read (`A`), all read (`C`) | yes | all | Read = opened; no way to mark | **Yes**: the basic chore of a feed reader |
| Hide what's read (`show-read-articles`, `show-read-feeds`) | yes | all | no | **Yes**, a toggle in the outline and the Feeds tab |
| Refresh all feeds (`R`), in the background, every N minutes (`reload-time`, `auto-reload`) | yes | all | One feed, when you open it | **Yes**: Feeds tab counts are only right after a refresh |
| Tags / folders; a view per tag | yes (`urls` tags) | all (folders) | no (OPML folders are dropped on import) | **Yes**: `tags = [...]` in `[[feed]]` (C), the Feeds tab by tag |
| Query feeds: one view of all unread items, of a tag, of a search | yes | "All items", smart folders | no | **Yes**: "All unread" as a book whose items come from every feed (a "river"); one per tag |
| Search across all feeds' items | yes (`/` in the feed list) | yes | Per feed; "Find all" (`Space /`) skips feeds | **Yes**: feeds in Find all |
| Star / flag items, and a view of them | flags | stars | Bookmarks, highlights (per book) | Maybe: `m` on an item, and a "Starred" book like "All unread" |
| Kill file / filters (`ignore-article`: hide items by title, author, …) | yes | some | no | Maybe: `ignore = ["title =~ 'Sponsored'"]`, simple matches only |
| OPML export | yes | all | Import only | **Yes**, small: `tomes feeds --export` |
| Find the feed of a site (`<link rel="alternate">`) | no (but most others) | yes | no: a site's address opens the site | **Yes**: `tomes https://jvns.ca` offers its feed; `:subscribe` adds it to your list |
| Subscribe from the reader | `newsboat -i`, edit `urls` | a button | `tomes feeds --import`, or edit the file | **Yes**: `:subscribe` (the feed you're reading, or the one found on the page) and `d` in the Feeds tab to drop one |
| Enclosures (podcasts, video) and a download queue (podboat) | yes | some | Not shown | A little: show an item's enclosures as links (play in the browser or `mpv`); no queue |
| Scripts as feeds (`exec:`, `filter:`) | yes | rare | no | Maybe: `url = "exec:~/bin/myfeed"`, cheap to add |
| Limits: `max-items`, `keep-articles-days` | yes | yes | Keeps everything | Yes, small: a default of, say, 1,000 items per feed |
| Sync with Miniflux, FreshRSS, Tiny Tiny RSS, Nextcloud News, Inoreader, Feedbin, … | yes | yes | no | Later, if ever: a lot of work; Miniflux/FreshRSS (Google Reader API) would cover most self-hosters |
| Notifications of new items (`notify-program`) | yes | yes | no | No: tomes isn't running in the background |
| URL view (`u`: the links of an item, by number) | yes | — | Hints (`f`), links are clickable | Have it |
| Macros, a command line, key bindings, colors | yes | — | Keys, commands, styles | Have it |
| Save an item to a file (`s`) | yes | — | `yc` copies, notes export | Small: `:save` writes the page as Markdown |

### B.2 What to build

All of these (agreed), in this order, each one step:

1. Read and unread: `gu` marks the item unread, `gU` the whole feed read
   (or unread), in the Feeds tab too; `ga` all feeds read. Saved as now
   (`visited`), plus `unread_marked`.
2. Refresh all: `tomes feeds --refresh`, `gR` in the reader, and the Feeds
   tab fetching stale feeds in the background (threads, at most 4 at once)
   when it opens; counts update as they come in.
3. "All unread" (a river): a book with the unread items of every feed,
   newest first, each with its feed's name; reading one marks it read in
   its own feed. One per tag after C.
4. Feeds in Find all.
5. Find a site's feed, and `:subscribe`.
6. OPML export (and import keeping folders as tags, after C).
7. Hide read items (a toggle: `g h` in the reader, since `zh` scrolls
   sideways; `H` in the Feeds tab).
8. Limits (`max_items` per feed, default 1,000).
9. Enclosures as links.
10. Stars (`m` on an item, and a "Starred" book like "All unread").
11. Filters: `ignore = [...]` per feed and for all, simple matches on
    title, author, and link.
12. Scripts as feeds: `url = "exec:~/bin/myfeed"` (its output is the feed).
13. `:save`: the page as Markdown, into a file.

Not now: sync services, notifications, a podcast queue.

---

## C. Your list in its own file: `library.toml`

### What's there now

Your own list is `books.toml` next to `config.toml`, in the same format as
the curated list (`[[book]]` entries); a feed is a `[[book]]` with `format
= "feed"` (and maybe `full_text = true`). `tomes feeds --import` adds to it.
The curated list (built in, and from the website) has a few feeds too.

### C.1 The new format

One file for your library, with a section per kind:

```toml
version = 1

[[book]]
title = "Hands-On Programming with R"
url = "~/Books/hopr.epub"

[[feed]]
title = "Julia Evans"
url = "https://jvns.ca/atom.xml"
tags = ["programming"]

[[feed]]
title = "The Guardian: Science"
url = "https://www.theguardian.com/science/rss"
full_text = true
```

- **Why one file, not `feeds.toml` beside a list of books**: it's what the
  library page shows (your books and your feeds, one place to edit), and
  the curated list on the website stays one file too. Two files would mean
  two places to look for "where did I put that". (If Jeroen prefers two
  files, the code is the same; only the paths differ.)
- **The name**: `library.toml`, since it's the library's list (books,
  feeds, and later maybe docs and collections you pin).
- `[[feed]]` takes `title`, `url`, `tags`, `full_text`, and later
  `max_items`, `ignore`. No `format`: a feed is a feed.

### C.2 Every list is `library.toml`

- One format, one name, for all three lists: the one built into the
  program (`library.toml` in the repository, was `books.toml`), the one on
  the website (`https://tomes.jeroenjanssens.com/library.toml`, the new
  default `library_url`), and yours, next to `config.toml`. Books are
  `[[book]]`, feeds `[[feed]]`; the feeds now in the curated list move to
  `[[feed]]`.
- No compatibility: `books.toml` isn't read any more (yours or the
  website's), `format = "feed"` is gone, and the list's `version` goes to 2
  (0.3.0 keeps reading the old `books.toml` on the website until it's
  taken down; nothing is kept for it).
- `tomes feeds --import` writes `[[feed]]` into `library.toml`; OPML
  folders become `tags` (B.2, 6).
- The docs (other-books.qmd, "Feeds" and "Your own list", and the
  website's page for adding a book), the default configuration notes,
  `library_url` in the configuration, and dsatcl (it reads the same
  library; no API change).

### C.3 Tests

- Parsing `library.toml` with books and feeds (and the built-in list
  parses, with its feeds as `[[feed]]`); import writes `[[feed]]` with
  tags.

---

## D. Search with scopes

### What's there now

Two searches: `Ctrl-p` searches the book (every page, with `#headings`,
`$code`, `@tools`, `!figures`, `^footnotes`, and `>` for commands), and
`Space /` (Find all) searches your books, indexed on a thread. `/` searches
the page as you read (Vim-like, with `n`/`N`). `tomes search` searches a
book from the command line. Wikipedia: `tomes wikipedia Rust` opens the
best match for a title (`rest.php/v1/search/title`, `limit=1`); `Ctrl-p`
in a Wikipedia book only finds the articles you've opened.

### D.1 One search, with scopes

Like atuin, where `Ctrl-r` switches between searching this session, this
directory, this host, and everywhere: one search, and a key that changes
where it looks. The scopes, from near to far:

| Scope | Searches | Where it comes from |
|---|---|---|
| Section | The section you're in (from its heading to the next one at its level) | The page's layout |
| Page | The page (a chapter, mostly) | The page's layout |
| Book | Every page of the book (`Ctrl-p` now) | `search::Index` |
| Library | Your books, the feeds, the collections and docs you've opened (`Space /` now, plus feeds) | `libsearch` |
| Wikipedia | Wikipedia, in the book's language or yours | Wikipedia's search API |
| arXiv | Papers: title, authors, abstract | arXiv's API (`export.arxiv.org/api/query?search_query=`) |
| DevDocs | Entries of the docs you downloaded, then of all of them | Their indexes (`index.json`), the catalog |
| Hacker News | Stories and comments | Algolia's HN search (`hn.algolia.com/api/v1/search`) |
| Ebooks | Project Gutenberg, Standard Ebooks | `catalog::search` (the library's `S` now) |

- **The picker**: the scopes are a row at the top, the current one
  highlighted, with how many it found where that's known:

  ```
   Search  Section · Page · [Book 42] · Library · Wikipedia · arXiv · DevDocs · HN · Ebooks
   > pipeline_
   ──────────────────────────────────────────────────────────────
   # 8.2 Parallel pipelines                       Chapter 8
     … a pipeline of tools that each do one thing …  Chapter 1
  ```

- **Keys**: `Ctrl-r` goes to the next scope and `Ctrl-Shift-r` (or
  `Ctrl-e`, where terminals can't tell) to the previous one, as in atuin;
  `Tab`/`Shift-Tab` too when the list has no selection to move. A prefix
  picks one directly: `w:` Wikipedia, `a:` arXiv, `d:` DevDocs, `h:` HN,
  `e:` ebooks, `b:` book, `l:` library, `p:` page, `s:` section. The
  filters (`#`, `$`, `@`, `!`, `^`) keep working where they make sense
  (Section to Library); `>` is still commands.
- **Keys that open it**: `Ctrl-p` opens it at the book (as now); `Space /`
  at the library (as now); `Space w` at Wikipedia. A setting chooses
  where `Ctrl-p` starts: `search_scope = "book"` in the configuration
  (atuin's `filter_mode`); and the scope you switched to last is kept for
  the next search while the program runs (`search_scope = "last"` keeps it
  across runs too).
- **The text stays**: switching scope searches the same words again.
- **Scopes that fit the book**: in a Wikipedia book `Ctrl-p` starts at
  Wikipedia's scope after the book's own (the articles you've opened come
  first, then Wikipedia's results); in DevDocs, DevDocs; in Hacker News, HN.
  (`search_scope = "book"` overrides that.)
- **Enter** opens a match: in this book it goes there; in another book it
  opens it there (going back with Backspace, E); a Wikipedia article,
  paper, doc entry, story, or ebook opens as its book, at the matching place
  when the scope says where (Wikipedia's excerpt is found in the article).
- `/` (searching the page as you read, with `n`/`N`) stays as it is: it's
  for moving, not finding.

### D.2 Code

- A `Scope` trait: `fn search(&self, query, tx)`, results sent as
  `Msg::Found(scope, query, Vec<Hit>)`; the near scopes answer at once,
  the far ones on a thread, after 300 ms without typing, and a newer query
  wins (as the catalogs' search in the library does now, `Msg::Catalog`).
- `Hit`: a title, a line of text (with the matched words), what it is
  (icon), and what Enter does (`PickAction`: a place in this book, a
  location and place in another).
- `PickerKind::Find` and `FindAll` become one `PickerKind::Search { scope }`;
  their code moves into the Section/Page/Book/Library scopes.
- The far scopes cache their answers for a day (a query and its results,
  in `cache/search/`), so going back and forth is quick and works a little
  offline. Offline, the list says so ("Wikipedia can't be reached").
- No network in the tests: each far scope's client is behind a function
  the tests replace, and the parsing is tested on saved answers.

### D.3 The scopes on disk

- Section and Page: from the layout (the text as shown, with the section
  each line is in). Book and Library: as `Ctrl-p` and `Space /` now.
- Library gets the feeds (their archived items) and the collections you've
  opened (man, info, tldr: their indexes, without rendering every page).

### D.4 The web's scopes

- **Wikipedia**: full-text search (`rest.php/v1/search/page?q=…&limit=20`),
  titles with an excerpt (`<span class="searchmatch">` becomes the matched
  words, in bold); in the book's language (`wikipedia:fr` searches fr), or
  `language` in the configuration. Enter opens the article in the
  Wikipedia book, at the excerpt.
- **arXiv**: `search_query=all:…`, titles, authors, year; Enter opens the
  paper (abstract and HTML, as `tomes arxiv` does).
- **DevDocs**: entries of the docs you have (their index), then the docs
  in the catalog whose names match; Enter opens the entry (downloading the
  doc first, with the popup from the start-up work).
- **Hacker News**: Algolia's search, stories and comments, newest or best
  first (`Ctrl-s` switches); Enter opens the story in the HN book, at the
  comment.
- **Ebooks**: the catalogs' search, as the library's `S` (that one goes
  through this scope too then).
- Lobsters and Slashdot have no search API worth using: not scopes.

### D.5 On the command line

```bash
tomes search pipeline                    # the book (as now)
tomes search --in page -c 8 pipeline      # one chapter
tomes search --in library pipeline       # your books
tomes search --in wikipedia "rust compiler"
tomes search --in arxiv "mixture of experts" -n 5
tomes search --in hn "rust in the kernel"
```

- `--in` takes the scope names (and their one-letter prefixes); without it,
  the book. Output like `tomes search` now: on a terminal, the section or
  title and the excerpt with the matched words; piped,
  `title<TAB>location<TAB>text`, so `tomes "$(… | fzf | cut -f2)"` opens
  one.
- `tomes wikipedia --search …` isn't needed then (`--in wikipedia`).

### D.6 Tests

- Switching scopes keeps the words and searches them again; `Ctrl-r`
  goes round, the prefixes pick; `search_scope` decides where `Ctrl-p`
  starts, and `"last"` keeps it.
- Section and Page find only what's in them; Library finds a feed item.
- Each far scope on a saved answer (fixtures): what it shows, what Enter
  opens; a late answer to an older query is dropped.
- The command line: `--in` for each scope on disk; `--in wikipedia` with
  the client replaced.

## E. Going back, with Backspace

### What's there now

Backspace already is `back` (in both presets), as are `Ctrl-o` and
`Alt-←` (and `Ctrl-i`/`Alt-→` go forward). It goes back through the jump list (links, `gg`/`G`, searches,
`gf`, pages), and from the first entry to the book you came from, but only
when tomes remembered that book: after `gm`, `gK`, `:man`, `:tldr`, `:doc`,
and a few more (`remember_book`, 13 places). Opening a book from the
library, with `:open`, from Find all, or by a link to another book doesn't
remember the book you were in, so Backspace there says "Nothing to go back
to".

### E.1 What it should do

Backspace goes back to whatever you looked at before, whatever it was:

- another place in this book (as now);
- another book (every way of opening one remembers where you were: that's
  `load_book` doing it, not each caller);
- the library, when you opened a book from it (Backspace in a book you
  picked in the library takes you back to the library, at that book);
- an overlay or page that isn't a book (help, the library, a picker):
  Backspace closes it, like Esc, where Backspace isn't editing text.

**Forward**: `Ctrl-i` and `Alt-→`, as now, through the same history;
`Shift-Backspace` too, where the terminal tells it apart from Backspace.

`g Backspace` (or `:history`) shows the history as a list, to jump back
further in one go (books and places, newest first).

### E.2 Code

- One history for the whole session: entries are (book location, place in
  it) or "the library at this item"; the jump list within a book becomes
  part of it (`jumps` and `book_back` merged). Kept to 100 entries.
- `load_book` pushes where you are (unless the move came from going back or
  forward).
- The library page knows it was opened from history (to put back its
  section and selection).
- Saved with the state? (Plan: no: a new session starts with no history,
  as browsers do across restarts; the place in each book is saved anyway.)

### E.3 Tests

- Book A → library → book B → Backspace → library (at B) → Backspace →
  A, at the same line; forward again.
- `:open`, Find all, `gm` all go back the same way; a book that can't be
  opened isn't in the history.

---

## F. Code block labels

### What's there now

A code block's label is `code_language` (src/formats/html.rs): the first
class that isn't on a list of classes that aren't languages
(`sourceCode`, `highlight`, …). Jekyll (kramdown with Rouge) writes
`<div class="language-python highlighter-rouge">`, and for a block without
a language just `<div class="highlighter-rouge">`, so the label is
`highlighter-rouge`. GitHub's `highlight highlight-source-python` gives
`highlight-source-python`.

### F.1 What it should do

- `language-X` (and `lang-X`, `highlight-source-X`, `brush: X`) anywhere in
  the classes wins, whatever comes first.
- Known non-languages are skipped: add `highlighter-rouge`, `rouge-*`,
  `prettyprint`, `linenums`, `codehilite`, `chroma`, `shiki`, `notranslate`,
  `wp-block-code`, `code-block`, … (a list from looking at real sites).
- Otherwise a class counts as a language only if it is one: syntect knows
  the name or extension (`find_syntax_by_token`), or it's on a short list of
  languages syntect doesn't have (`r`, `julia`, `console`, `shell-session`,
  `text`). No label rather than a wrong one.
- `text`, `plain`, `plaintext`, `none`, `nohighlight`: no label.

### F.2 Tests

- The existing `code_languages` test, plus: `highlighter-rouge` alone (none),
  `language-python highlighter-rouge` (python), `highlighter-rouge
  language-python` (python), `highlight highlight-source-rust` (rust),
  `prettyprint lang-js` (js), `wp-block-code` (none), `foo` (none).
- Snapshots: only labels change (the fixtures may not have any of these;
  check with a Jekyll site, e.g. a GitHub Pages blog).

---

## G. The outline with the keyboard

### What's there now

It works: `Ctrl-w h` (or `Ctrl-w ←`) moves to the outline; there `j`/`k`
and the arrows move, `g`/`G` go to the top and bottom, `Ctrl-d`/`Ctrl-u`
by 10, Enter or `o` opens and goes back to the text, `l` opens and stays,
`h` goes to the chapter, `za`/Space folds; Esc, Tab, `q`, or `Ctrl-w l`
go back to the text. But
`Ctrl-w h` is Vim's window key, and the help and hints don't point to it,
so it's not found.

### G.1 What it should do

- **`Space E`** moves to the outline (showing it if it's hidden), and
  back to the text when you're in it. `Space e` stays as it is: show or
  hide. `Ctrl-w h` keeps working. (`Space E` is free; capitals are the
  variants of their lower-case key, as `Space C`, `Space S`, `Space M`.)
- **A click** in the outline gives it the focus (now a click opens the item
  and the focus stays in the text).
- In the outline: `/` filters the items as you type (like the library),
  `zM`/`zR` fold and open all of them (Space and `za` fold one already);
  the status line says "Outline · j k move · Enter open · Esc back to the
  text".
- The help (`?`) lists the outline's keys in a section of their own, and
  the welcome toast mentions `Space E`.

### G.2 Tests

- `Space E` from the text (outline hidden, and shown) focuses it; again
  goes back to the text; `Space e` still only shows and hides.
- Keys in the outline (a test per key that moves), and that A.4's replies
  open with `l` and close with `h`.

## H. Which sources you want

### What's there now

Every source is always there: the library's Feeds tab has Hacker News,
Lobsters, and Slashdot (from the curated list); "On this computer" has the
man pages, tldr pages, and info manuals; the Docs tab has all of DevDocs;
Discover has the curated books and searches Project Gutenberg and Standard
Ebooks. The commands (`tomes hn`, `:wikipedia`, `:arxiv`, …), the keys
(`gm` for a man page, `gK` for an API doc), the command palette, and the
help list them all. Only the curated list can be turned off
(`library_url = ""`, and then only the website's copy).

### H.1 The setting

Two ways, and you pick: a list of what you want, or of what you don't.

```toml
[sources]
# Only these (a source a later version adds stays off until you add it):
include = ["books", "feeds", "wikipedia", "man", "tldr", "devdocs", "github"]

# Or everything but these (a new source comes on by itself):
# exclude = ["hacker-news", "slashdot", "lobsters"]
```

The names (`tomes sources` lists them, with what each is and whether it's
on):

| Name | What |
|---|---|
| `books` | The curated list of free books (Discover) |
| `gutenberg`, `standard-ebooks` | The ebook catalogs (searched from Discover, and a search scope) |
| `feeds` | Your feeds (the Feeds tab); with `[[feed]]`s in your list |
| `hacker-news`, `lobsters`, `slashdot` | The news sites, with their discussions |
| `wikipedia` | Wikipedia |
| `arxiv` | arXiv papers |
| `github` | GitHub repositories (their README and docs) |
| `devdocs` | API docs (the Docs tab, `gK`, `:doc`) |
| `man`, `info`, `tldr` | The collections on this computer |
| `help` | A command's `--help` as a page (`:help rg`) |

- **No `[sources]`** means all of them, also the ones a later version adds.
  **`include`** means only those, so a source added later stays off until
  you add it; **`exclude`** means all but those, so it comes on. Both: the
  ones in `include` that aren't in `exclude`. `tomes sources` and the
  changelog say when there's a new one.
- A wrong name is an error, with the names (`tomes config --check` says so
  too).
- The built-in book of a program built on tomes (dsatcl) is always on;
  books on your computer and addresses of books on the web are always on
  (they aren't sources).

### H.2 What "off" means

A source that's off isn't offered anywhere, and tomes doesn't contact it:

- **The library**: its entries and tabs aren't there (no Docs tab without
  `devdocs`; no "On this computer" without `man`, `info`, and `tldr`; the
  news sites' entries in the Feeds tab go, and the curated list's other
  feeds go with `feeds`). No downloads for it (DevDocs' catalog, the
  curated list from the website with `books` off, which replaces
  `library_url = ""`).
- **Search**: its scope isn't in the row (D.1); Find all skips it.
- **Commands and keys**: `:hn`, `:wikipedia`, … aren't in the command
  palette, `:help`'s list, or the completion; `gm`, `gK` aren't in `?`'s
  list. Typed anyway, they say "Hacker News is off (sources in
  config.toml)".
- **The command line**: `tomes hn`, `tomes wikipedia`, … are hidden from
  `tomes --help` (as dsatcl's commands are hidden from tomes), and say the
  same when used.
- **Links and addresses**: a Hacker News address you type or a link to
  Wikipedia from a book: these do open, as a web page (a plain
  `UrlSource`), not as the source's book. You asked for that page; you
  turned off the source's features. (Agreed.)
- **Your state**: books from a source that's off stay in your state (where
  you were), but not in "Your books" until it's on again.

### H.3 Code

- `Config.sources: Sources { include: Option<Vec<Service>>, exclude:
  Vec<Service> }` (`Service` an enum, serde names as above; not `Source`,
  that's the trait books are read through) and
  `config::enabled(Service) -> bool`, set once at start-up like
  `set_cache_days` (a static), so `source::open_location`, the library,
  and the search can ask without a `Config` at hand.
- `open_location` checks it for each source it recognizes (an address of a
  source that's off is a `UrlSource`); `libpage` filters its tabs and
  entries; the palette, `:help`, and `?` filter their lists; `cli.rs` hides
  the subcommands.
- A source's entries in the curated list get `source = "hacker-news"`
  (feeds that are a site's front page), so the library knows which entries
  belong to which source.

### H.4 Tests

- Parsing (`include`, `exclude`, both, a wrong name, none); `enabled` for
  each, also a source missing from `include` (off) and from `exclude`
  (on).
- The library without `devdocs` has no Docs tab, without `hacker-news` no
  Hacker News feed; Find all and the search scopes skip a source that's
  off.
- `:hn` with `hacker-news` off says so; `tomes hn` too, and `tomes --help`
  doesn't list it; a Hacker News address opens as a web page.
- `tomes sources` lists them all, with on and off.

## I. DevDocs' versions as one book

### What's there now

DevDocs' catalog has 853 docs, but only 247 names: 99 docs come in several
versions (705 entries). CMake has 29, GCC 26, Fish 24, Angular 20, NumPy 19,
Django 18. Each version is a doc of its own (`python~3.14`,
`python~3.13`, …; the newest is sometimes without a version, `cmake`), and
some "versions" are variants: GCC has `16` and `16 CPP`. The library's
Docs tab lists every one of them, so Python is a page of Pythons. `tomes
docs python` takes the version you downloaded, else the newest
(`devdocs::resolve`).

### How others do it

- **DevDocs**: in its list of docs to turn on, a doc with versions is one
  row (Python) that opens to its versions; you turn on the versions you
  want, and each one you turned on is in the sidebar on its own, with its
  version (Python 3.12). Its search can take a doc's name as a prefix
  (`python 3.12` in the search goes to that doc).
- **Dash**: one docset per language, normally its newest version; you can
  download an older version instead (or next to it), and a docset's search
  keyword (`python:`) goes to the one you chose.

Both: one name in the list, the versions under it, and one version that is
"yours" by default.

### I.1 In the library

The Docs tab has one row per name, with what you have and what's newest:

```
 ▸ Python                3.12 downloaded · newest 3.14 · 9 versions
 ▾ CMake                 4.5 downloaded · 29 versions
     4.5 (newest)        downloaded, works offline · 12 MB
     4.4                 Enter downloads it · 12 MB
     3.31                Enter downloads it · 11 MB
     …
   Bash                  downloaded, works offline
```

- `l`/`→` opens a row's versions, `h`/`←` closes them (as the outline,
  A.4); a doc with one version has no `▸`.
- Enter on the name opens **your version**: the one you read last, else
  the newest one you downloaded, else the newest. Enter on a version opens
  that one (downloading it first, with the popup).
- `D` on a version removes its download; on the name, all of them (asks
  first, with their sizes).
- Variants are versions too: GCC's `16 CPP` is under GCC, next to `16`.
- Filtering (`/`) matches the name; `/python 3.12` (or `python~3.12`)
  matches one version.
- "Your books" has one entry per doc (where you are in your version), not
  one per version.

### I.2 In the reader

- The book is the doc in one version: the title says it ("Python 3.12"),
  and the status line shows the version.
- **Switching versions**: `:doc version` (or `g v`, which is free)
  shows the versions (downloaded ones first) and opens the one you pick
  **at the same page** if it's there (DevDocs' pages have the same paths
  across versions: `library/functions` in 3.12 and 3.13), else at the
  start; Backspace goes back to the version before (E). The one you
  switch to becomes your version.
- An older version you're reading says so once: "Python 3.12 · 3.14 is the
  newest (g v switches)".
- `gK` and `:doc open` look in your version of each doc.

### I.3 On the command line

```bash
tomes docs                      # one line per doc you have, with its versions
tomes docs --all                # one line per name: Python  3.14 3.13 3.12 …
tomes docs python               # your version (or the newest)
tomes docs python@3.12          # that one (python~3.12 works too)
tomes docs python@3.12 open
```

### I.4 Code

- `devdocs::Doc` gets `family()` (its `name`) and `version_label()` (its
  `version`, or `release` for the newest without one); the catalog is
  grouped by family, versions ordered as the catalog has them (newest
  first).
- "Your version" per family in the state (`docs_versions: {"python":
  "python~3.12"}`), set when you open or switch.
- The state of where you are stays per version (pages can differ), but
  "Your books" and the Docs tab show the family.
- `libpage`: the Docs tab's items become a tree (a family and its versions),
  with `l`/`h`; the library's other tabs stay flat.
- The search scope for DevDocs (D.4) lists families, and searches the
  entries of your versions.

### I.5 Tests

- Grouping a saved catalog (a fixture cut down to a few families):
  Python's versions under Python, GCC's `16 CPP` under GCC, the newest
  without a version first.
- Your version: read last, else newest downloaded, else newest.
- Switching keeps the page when the other version has it, and falls back
  to the start when it doesn't; Backspace comes back.
- `python@3.12` and `python~3.12` give the same doc.

## 2. Not in this plan

- Sync with feed services, notifications, a podcast download queue (B.1):
  later, if people ask.
- Writing comments or voting on Hacker News (needs logging in).
- Wikipedia offline (dumps): far too big.

## 3. What turned out differently

- **The code was reorganized first.** Several people worked on this at
  once (in git worktrees), so the big files were split before the steps
  that change them: `app.rs` into `src/app/` (16 files), the reader's loop
  into `src/reader.rs`, `libpage.rs` and `layout.rs` into modules. Two
  reviews of the whole crate are in `notes/architecture.md`; their fixes
  are in (clippy has no warnings now).
- **Going back** (E) found two problems the first tests didn't: a book
  opened on a thread from the history added to the history when it was
  open (so forward was lost), and a book opened from the library added
  the book you left as well as the library. One `record` adds to the
  history now, and a test opens books on their thread as the reader does.
- **Sources** (H): the check for a source that's off was first written at
  every command (29 times, three wordings); a `Service` knows its command
  and how to say it's off now, and `tomes help`, `:help`, and `:info`
  alone aren't the sources.
- **Discussions** (A): as planned, with `HeadingKind::Comment` in the
  layout's headings, so the outline, `]]`, and search see comments.
- **Search** (D): `Ctrl-p` and `Space /` are one picker (`PickerKind::
  Search`), the web's scopes are modules in `src/scopes/`; their cache
  names use a stable hash (FNV-1a), not Rust's, which changes between
  versions. Excerpts are read as HTML (entities, paragraphs).
- **Feeds** (B): what you've read is passed to a feed
  (`Source::set_read_state`), not through a global, and a change (`gu`,
  `gh`) shows the feed again from memory instead of fetching it. The
  Feeds tab's refresh in the background counts "All unread" again, and
  doesn't fetch the feed you're reading a second time. Scripts as feeds
  (`exec:`) run only from your own `library.toml`: the list on the
  website could otherwise make tomes run a program. Stars are `g s` (`m`
  is for marks). `:save` became the page as Markdown; settings are
  `:settings`.
- **DevDocs' versions** (I): the Docs tab's code is in
  `src/libpage/docs.rs`.

