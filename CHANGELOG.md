# Changelog

## 0.4.0 (2026-12-29)

- **Wikipedia's reference marks are links**: a `[1]` in an article (shown
  as `¹`) goes to its reference in the list at the end (`Ctrl-o` comes
  back), and `K` shows the reference in a popup. Before, the mark was only
  text.

- **Code blocks without their header**: `code_header = false` (or
  `Space u h`) hides a code block's language and its `⧉ copy` and `▶ send`
  buttons; `yc` and `s` still copy and send.

- **Code blocks with round corners**: `code_blocks = "rounded"` draws a code
  block as a block with round corners in its own background color, with no
  gap between a border and the code. The corners are new in Unicode (16), so
  not every terminal and font has them yet; kitty does. `Space u k` cycles
  through background, border, and round corners, and `:code rounded` sets
  it.

- **No `cb2`, `cb25`, … in the outline**: Quarto gives every code block an
  id, and a Python code block with one was taken for a function of an API
  page. Only a dotted Python name (`pandas.DataFrame.merge`) is one now.

- **An address bar**: `Space u a` (or `address_bar = true`) shows where you
  are at the top: a web page's address with the section you're in, or the
  address tomes opens again (`man:ls.1`, a file's path). `y u` copies it,
  also without the bar, and `Ctrl-l` or a click on the bar opens it on the
  command line to change it. Style `address_bar`.

- **Line numbers**: `line_numbers = "absolute"`, `"relative"`, or `"both"`
  (Vim's `number` and `relativenumber` together) shows them beside the
  text; `Space u n` cycles through them, `:set line_numbers relative` sets
  one. Styles `line_number` and `line_number.current`.
- **`:set` takes a space too**: `:set cursor block`, as the user guide said,
  works now, as `:set cursor=block` did.

- **Web and email addresses are links**, also where a page has them as
  plain text (a man page's SEE ALSO and AUTHORS, a README's contact line):
  colored as links and followed like them; an email address opens your mail
  app. The punctuation after an address isn't part of it. Not in code or
  terminal output.

- **Keys overhauled** (breaking changes; existing `[keys]` config still works
  with a warning for removed actions):

  **Leader**: `[keys] leader = "space"` (default; use `","` for less-like
  bindings, or any single key token).

  **Tabs**: `g t` / `g T` now go to the next/previous tab (wrapping); a
  count (`3 g t`) goes to that tab (like Vim's `3gt`). `g 1`–`g 5` and
  `Alt-1`–`Alt-5` are unchanged.

  **Chapters**: `>` / `<` and `] C` / `[ C` for next/previous chapter.
  `g t` / `g T` no longer go to chapters.

  **History forward**: `Shift-Backspace` removed. `Ctrl-i` kept (works when
  the terminal supports the kitty keyboard protocol). `Alt-→` unchanged.

  **Toggles moved to `Space u`** (the "UI" group):
  - `Space u m` mouse (was `Space m`)
  - `Space u i` images (was `Space i`)
  - `Space u k` code-block style (was `Space k`)
  - `Space u C` colors: book or terminal (was `Space c`)
  - `Space u l` light/dark (was `Space l`)
  - `Space u w` wrap long titles in the outline (was in `Space T` picker)
  - `Space u r` reading marks ✓ in the outline (was in `Space T` picker)
  - `Space u c` cycle cursor look (unchanged)
  - `Space u o` outline kinds (unchanged)
  - `Space u O` book-kind outline (was `Space u b`)
  - `Space u f` cycle focus (unchanged)
  - `Space u u` all toggles picker (was `Space T`)
  - `Space T` removed (use `Space u u`).

  **Links**: `F` now opens a link in the browser (was copy-URL hints).
  `y f` copies a link's URL (was `F`). `f` unchanged (follow link in tomes).

  **`h` / `l`** scroll wide code and tables sideways (like arrow keys and
  `z h` / `z l`), when focus is in the text.

  **Library**: `g x` opens the selected book in the browser (was `x`). `g h`
  hides/shows read feed items (was `H`). `O` to download a book works in the
  reader too.

  **Removed duplicates**: `y t` (same as `y b`), `Space p` (same as `?`),
  `Space =` (same as `Space +`).

- **Images in READMEs and pkgdown pages show**: an image on its own (on a
  line of its own, or as the only thing in a link) is drawn as an image,
  not its alt text; badges in a line stay text. pkgdown's examples show
  their plots, between the code that makes them, and keep the code's
  indent.

- **Right-to-left books work**: tomes reads Arabic, Hebrew, Persian, and other
  RTL books correctly. The direction comes from the page's `<html dir="rtl">`
  or `lang` attribute (ar, he, fa, ur, …). Arabic letters are converted to
  their contextual joining forms (ba, jim, lam, … in isolated/initial/medial/
  final shape, plus lam-alef ligatures), and each line is reordered to visual
  order using the Unicode Bidirectional Algorithm. Paragraphs are right-aligned;
  code blocks, math, and terminal output stay left-to-right. A new
  `bidi = "tomes"` setting (the default) lets you switch to `"terminal"` for
  bidi-capable terminals (GNOME Terminal / VTE, Konsole, mlterm, iTerm2 with
  its bidi option) or `"off"` to leave text in logical order.

- **Links open in tomes when tomes reads what they point to**: on Start,
  Explore, and Help every link does (books, stories, Wikipedia, `man ls`,
  API docs); in a book, a link to another book (a Quarto, bookdown, or
  mdBook book, package docs, …: tomes looks at the page first), Wikipedia,
  arXiv, a news site, or `devdocs:` does too, and only other web pages go
  to the browser.
  Backspace comes back to Start, Explore, or Help.

- **Nothing in the outline is dimmed** anymore: sections, parts, chapters
  you've read, and the icons look like the chapters. Only the tree's lines
  stay dim.

- **The outline's lines have rounded corners** (`╰─`). `[outline] guides =
  "square"` gives the old ones (`└─`), and `"none"` only the indent;
  `:set guides …` tries one while you read.
- **The outline keeps the sections you're in at its top**: scroll down
  and the chapter and sections the top rows belong to stay there, on a
  background of their own (`style.sidebar.pinned`); a click goes to one.
  `[outline] sticky = false` turns it off.
- **A title that wraps in the outline keeps its lines**: its second line
  carries the line down to its children (for an open group), and an
  entry's icon keeps its column there, so the text lines up.

Tabs:

- **Explore tab** (`g 4`, `:explore`): a page of things to read that you
  haven't opened yet. Shows up to five free books from the curated list,
  today's top stories from Hacker News and Lobsters (fetched in the background;
  shown as "Loading…" until they arrive), Wikipedia's random and featured
  article links, and your feeds with unread items. Only sections for sources
  that are on appear. Opens at once with no network; stories fill in when
  they're ready.
- **Help tab** (`g 5`, `:help`, `?` still opens the quick popup): a full
  reference page of every key binding, by group. The outline lists the groups
  (Moving, Searching, Links and references, …) so you can jump straight to
  one; search works on it. At the bottom, a link to the user guide at
  tomes.jeroenjanssens.com. Keys you remap in your config show your bindings.
- Both pages have an outline that lists their sections.

Formats:

- **Quarto websites**: Documentation sites built with Quarto's website (not
  book) project type now read as books. The outline comes from the sidebar,
  grouped by section header. Try `tomes https://quarto.org/docs/guide/`.
- **Great Docs sites**: tomes' own documentation site and other sites built
  with Great Docs (Quarto + `gd-` assets) are detected ahead of plain Quarto
  websites. The outline assembles Home, User Guide (from the sidebar), any
  additional navbar sections, Reference (quartodoc API docs when present), and
  Changelog. Try `tomes https://tomes.jeroenjanssens.com`.
- **quartodoc API reference**: Python package documentation built with
  quartodoc (on top of Quarto) now shows the reference index as grouped
  entries under a Reference section. Function pages show Usage as a code
  block.
- **Sphinx and MkDocs improvements**:
  - Autodoc API pages (`dl.py.function`, `dl.py.class`, `dl.py.method`) render
    each signature as a Python code block, preceded by an anchor for the
    definition id. The docstring and parameter descriptions follow as plain text.
  - `¶`, `#`, and `¤` permalink glyphs no longer appear in headings or text.
  - `[source]` viewcode links are hidden, as are other Sphinx UI elements.
  - **Deep links re-root to the site**: opening a URL that points to a page deep
    inside a Sphinx site (e.g. a pandas or NumPy API page) now redirects to the
    site's root so the full table of contents is loaded. Sphinx uses
    `_static/documentation_options.js` as the anchor; Material for MkDocs uses
    the `a.md-logo` href.
  - **pydata-sphinx-theme** (pandas, NumPy): the root page's toctree is often
    empty; tomes now falls back to the top nav bar (`ul.bd-navbar-elements`) to
    build the outline.
- **pkgdown sites**: R package documentation built with pkgdown now reads as a
  book. The outline has Home, Get started (the vignette named after the
  package), Reference (each function page under its group heading), Articles,
  and News. Reference pages show Usage as a code block, Arguments as a
  definition list, and Examples with their R output. Try
  `tomes https://dplyr.tidyverse.org`.

Outline kinds and icons:

- **Functions and classes in the outline** (`OutlineKind::Function`, icon `ƒ`):
  Sphinx autodoc pages (pandas, NumPy, FastAPI, …) now show each function,
  class, and method as a named outline entry under the heading it's in.
  The entry is labelled with the short name: `run`, `Fixture`,
  `Fixture.execute`. Clicking or pressing Enter jumps to the definition.
  - Enabled by default (`"functions"` in `[outline] show`). Only appears on
    pages that actually have autodoc entries, so other books are unaffected.
  - Styled via `[style.sidebar.icon_function]` (default: `ƒ`, dimmed).
  - pkgdown R reference pages are skipped: each function there is its own page,
    not an autodoc block, so there is nothing to extract.
- **Search scope `ƒ:` (Functions)**: search function names across all parsed
  pages of the current book. Type `ƒ:merge` to find `DataFrame.merge` and
  similar. Cycled through last in the scope ring (after the web scopes).
- **Figures, tables, code blocks, callouts, and equations in the outline**: the
  outline can now show entries for block elements on the current page, each under
  the heading it's in. Labels come from captions, the first line of code, callout
  titles, or equation tags.
- **`[outline] show`**: controls which kinds appear. Default is now
  `["headings", "comments", "functions"]`. Add `"figures"`, `"tables"`,
  `"code"`, `"callouts"`, or `"equations"` to include those.
- **Icons** (`▣ ▦ ❮ ⓘ ∑ ✎ ƒ`) before block entries, styled via
  `[style.sidebar.icon_figure]` etc. Set `icons = false` under `[outline]` to
  turn them off.
- **Chips row** at the top of the outline (below the title) shows which block
  entry kinds are on the page; click to open the toggle picker.
- **`t` in the outline** opens a picker to toggle each kind on or off.
- **`Space u o`** does the same from anywhere.
- **`Space u`** is now the outline group in the leader menu.
- Entering or clicking a block entry jumps to it; the scrollspy updates too.

Directories:

- **Downloads go to the data directory**: API docs (DevDocs), EPUBs from
  catalogs, and feed archives are things you chose to keep. They now live in
  `~/Library/Application Support/tomes` on macOS and `~/.local/share/tomes`
  on Linux (or `TOMES_HOME/data`), not in the cache. The cache is for pages
  tomes fetches automatically; the OS may empty it when the disk is full.
  Your downloads won't be cleared.
- **`tomes cache --clear` leaves downloads alone**: it empties the web cache
  as before, and prints where your downloads are.
- **Existing downloads move over by themselves**: the first time the new
  version starts, the `devdocs/`, `epubs/`, and `feeds/` in the cache move
  to the data directory.
- **The cache has a cap**: `cache_size = "500 MB"` (default) keeps the cache
  from growing without bound. At start-up, the oldest files go first until
  the cache is under the cap. Set `"0"` to remove the cap. The downloads
  folder is never touched.
- **`tomes cache` shows sizes**: it now prints the cache size and the
  downloads size, the cap, and the five biggest entries in each.

Downloading books:

- **`:download` saves a book for offline use**: in the reader, `:download`
  fetches every page of the current web book and its images into the data
  directory (`downloads/<book>/`). Progress shows in the status line
  ("Downloading R for Data Science · 12 of 38 pages"); the final toast says
  "Downloaded R for Data Science".
- **Downloaded pages are read first**: once a page is in the download directory,
  tomes serves it from there — no network needed. The download directory takes
  priority over the cache and the web.
- **Incomplete downloads are topped up, not restarted**: if a page failed to
  fetch the first time, `:download` picks up only the missing pages on the
  next run.
- **Downloads stay up to date**: when you open a book whose download is older
  than `cache_days`, tomes refreshes it page by page in the background.
- **`:download` on other source types**: API docs and EPUBs show "already
  downloaded"; feeds show "Feeds keep their items already"; local books
  show "Can't download this kind of book".
- **`O` in the library starts a download**: press `O` on a web book in the
  library list to download it in the background without leaving the library.
  The row shows live progress ("12/29") while the download runs. `O` on a
  non-web book shows the same message as `:download`.
- **`D` in the library removes a download**: press `D` on a fully downloaded
  book to remove its download. A confirmation prompt shows the size ("Remove
  the download of R for Data Science (26 MB)?"). The book stays in the
  library; only the offline copy is removed.
- **Offline marks reflect downloads**: a web book with a complete download
  shows ● (fully offline); a partial download shows ◐. Feeds with an archive
  show ◐; built-in news sites show ○. The `o` filter in the library keeps
  only books showing ●.

The reader:

- **Tab bar**: a one-line bar at the top shows five tabs — `⌂ Start`,
  `▤ Library`, `● <book title>`, `✦ Explore`, `? Help`. The active tab
  is highlighted. Click a tab to switch, or press `g 1`–`g 5` or `Alt-1`–`Alt-5`.
  Each tab remembers where you were: Library remembers its section and
  selection; the reading tab remembers your page and position; the Start tab
  remembers your scroll position on the welcome page. `tabs = "auto"` (default)
  shows the bar when the terminal has at least 24 lines; `"always"` and
  `"never"` override this. The `[style.tabs]` and `[style.tabs.current]` keys
  control the appearance.
- **Six cursor looks** (`cursor = "line"` default): `line` highlights only the
  cursor line; `block` shades the whole paragraph or list item; `sentence`
  shades the sentence the cursor is on (only behind its words); `text` makes
  the paragraph bold, with no background; `margin` puts a `▎` in the left
  margin beside the paragraph;
  `none` turns the cursor off and makes `j`/`k` scroll the view. Cycle with
  `Space u c`; set permanently with `:set cursor <kind>` and `:settings`.
- **`(` and `)` move by sentence**: like Vim, `(` goes to the previous
  sentence and `)` to the next, crossing paragraph boundaries.
- **`y p` copies the paragraph** and **`y s` copies the sentence** at the
  cursor (English-aware sentence splitting: abbreviations, initials, numbers,
  inline code, and closing quotes are not sentence boundaries).
- **Zen mode** (`Space z`): hides the tab bar, status line, outline, and
  scrollbar, and centers the text at its configured width. Press `Space z`
  again to leave. Set `[zen] enabled = true` to start in Zen. The `[zen]`
  section controls which elements remain visible (`tabs`, `status`, `outline`,
  `scrollbar`), and the default cursor and focus inside Zen
  (`cursor = "none"`, `focus = "paragraph"`). `:zen` toggles from the
  command line. While in Zen, the status line reappears for search, command
  input, and toasts.
- **Focus** (`focus = "paragraph"` default in Zen): dims everything outside
  the focused block so the text you're reading stands out. Options: `"none"`,
  `"paragraph"`, `"sentence"`, `"line"`. With `cursor = "none"`, the focus
  anchor is the reading line (middle of the screen). Cycle with `Space u f`.
  The `[style.unfocused]` key controls the dimming color (default
  `color = "mix:40"`).

- **Welcome page**: the first time you start tomes (and any time with
  `start = "welcome"` in your config), a welcome page opens with the keys
  to know, links to try, and the path to your config file. `:welcome` or
  `g w` opens it any time. `start = "last"` (default), `"library"`, and
  `"welcome"` control what shows on startup without a book argument.
- **Thicker scrollbars**: the text's scrollbar thumb and the outline's are
  now `█` (full block) instead of `┃`, making them easier to see and to
  grab. A click one column to the left of the text's scrollbar also counts.
- **Shift-drag resizes the outline from anywhere on its edge**: a drag on
  the outline's edge normally scrolls the outline when on the thumb and
  resizes it elsewhere. With Shift held, a drag anywhere on the edge
  (including the thumb) resizes. Note: some terminals intercept Shift-drag
  for text selection; in those, tomes won't see it.
- **Library two-column layout**: the library page now shows a sidebar on
  the left (sections with counts) and a list on the right, replacing the
  old five tabs. The sections are: Continue reading, Books, Feeds,
  Reference, Web (group Yours); Free books, Ebook catalogs, API docs
  (group Discover). `←`/`→` and `h`/`l` move focus between sidebar and
  list; `↑`/`↓` and `j`/`k` move within the focused column; Tab/Shift-Tab
  go to the next/previous section; Enter in the sidebar moves to the list.
  `o` toggles an "offline only" filter (shows books with ● cached); `s`
  cycles the sort order (recent/title/progress). The offline availability
  of each book is shown as ●/◐/○ before the icon. Below 80 columns the
  sidebar is hidden; `h`/`←` or mouse click on the sidebar area shows it
  as an overlay.
- **Hacker News, Lobsters, and Slashdot are under Web, not Feeds**: the
  three built-in news sites appear in the Web section of the library,
  alongside Wikipedia, arXiv, and GitHub. Web is now always visible in the
  sidebar when at least one news site is enabled — you don't need to open
  one first. Feeds keeps only your RSS/Atom subscriptions, "All unread",
  and "Starred". The story/unread counts still appear on each news-site row.

- **Package docs land in Reference, not Books**: when you open a pkgdown
  site, a Great Docs site, a Quarto website, a Sphinx site, or a MkDocs
  site, it appears under Yours → Reference in the library instead of Yours
  → Books. The format name (e.g. `pkgdown`, `Sphinx`) shows as a kind label
  on the right, the same as `Quarto` or `Epub` on a book row.
- **Curated package docs in Discover → API docs**: tomes ships a built-in
  list of R and Python package documentation sites. They appear alongside
  DevDocs under Discover → API docs, each with its kind label. The list
  includes dplyr, ggplot2, tidyr, purrr, readr, stringr, usethis, devtools,
  and gt (R); and great_tables, FastAPI, Typer, requests, Polars, pandas,
  NumPy, and Shiny (Python). `O` downloads a site for offline use; `D` removes the
  download. ●/◐/○ marks show availability, as with web books.

- **Outline as a tree**: the outline sidebar now shows the chapter and
  section hierarchy as a file-explorer-style tree with guide lines
  (`├─`, `└─`, `│`). Groups (parts and chapters with sub-chapters or
  sections) show `▸` when closed and `▾` when open, with a child count
  when closed. `l`/`→` opens a closed group or moves into the first
  child of an open one; `h`/`←` closes an open group or jumps to its
  parent; `zM`/`zR` close and open everything. Only the branch to the
  current page is open by default; your open/close choices stay while
  the book is open. The guide lines use the new `sidebar.guide` style
  (dim by default). With a filter (`/`), matching items and all their
  ancestors are shown regardless of fold state.
- **Which-key follows focus**: the which-key panel now shows context-
  correct entries when `Ctrl-w` is pending in the outline (`l`/`→` go to
  text, `w`/`j`/`↓` go to the terminal or text) or in the terminal (`.`
  sends `Ctrl-w`, `c`/`q` close, `h`/`←` go left).
- **Clearer key and command labels**: `s` and `S` ("send to target" and
  "send and run") have precise which-key labels. `:subscribe` and
  `:refresh` are now in the command palette (`Ctrl-p`, then `>`).
- **Clickable scopes**: clicking a scope label in the search picker's
  scope row switches to that scope. Clicking a tab in the library
  switches to that section.
- **Wikipedia article sections in the outline**: following a link to
  another Wikipedia article now shows its sections in the outline, the
  same as the starting article.
- **arXiv math with paper-specific macros**: LaTeXML expands custom
  macros (`\colim`, `\Real`, `\FinReal`, …) in the MathML even when the
  LaTeX alttext still uses the original macro names. tomes now detects
  these unknown macros and builds TeX from the MathML instead, so
  formulas like `\colim` render as `\operatorname{colim}` and sans-serif
  names like `\FinReal` render as `\mathsf{FinReal}`. Formulas whose
  alttext uses only standard commands are unchanged.

Breaking changes:

- **`library.toml` instead of `books.toml`**: your list next to
  `config.toml`, the one built in, and the website's are `library.toml`
  (version 2), with `[[book]]` for books and `[[feed]]` for feeds
  (`title`, `url`, `tags`, `full_text`, `max_items`, `ignore`). To keep
  your list, rename it, and make its feeds `[[feed]]` without `format =
  "feed"`.
- `:save` and `:w` save the page as Markdown now; `:settings` saves your
  settings to `config.toml` (that was `:save`).
- `Ctrl-p` and `Space /` are one search (with scopes, below).

The reader:

- **Tables fold**: `za` on a table folds it to one line showing the caption
  or first header cells and the row and column count. `zM` and `zR` include
  tables. Click the fold line to open it.
- **Wikipedia: infoboxes and large tables start folded**: infoboxes, sidebars,
  and tables with more than 8 rows are folded when the article opens.
  `za` on the fold line opens them; `zR` opens everything.
- **Which-key**: press `Space` (or `g`, `z`, `[`, `]`, `Ctrl-w`) and wait,
  and a panel lists the keys that can follow, with what they do (`+name`
  for a group of keys). `Backspace` goes up a level, `Esc` closes it;
  typing fast never shows it. `which_key = false` turns it off,
  `which_key_delay` (300 ms) is the wait.
- **It starts at once**, however long the book takes: a popup with a
  spinner says what's loading ("Loading Hacker News …"), and `Esc` stops
  it (the download too). Opening a book from the library or with `:open` works the same way,
  and the reader keeps responding meanwhile. The library opens at once
  too. Every page loads the same way: following a link to an uncached web
  page, another Wikipedia article, a Hacker News discussion, a full feed
  article, or a paper on arXiv shows the popup instead of hanging the
  reader. Other keys work while it loads; a newer navigation cancels the
  older one.
- `start = "library"` in the configuration: `tomes` without a book shows
  the library, instead of the book you read last.
- **Going back**: `Backspace` goes back to whatever you looked at before,
  in this book, another one, or the library (also from the library);
  `Shift-Backspace`, `Ctrl-i`, or `Alt-→` goes forward. `g Backspace` (or `:history`) lists where you've
  been.
- **The outline**: `Space E` goes to it and back (`Space e` still shows
  and hides it); a click on an item goes there; `/` there filters it, and
  `zM`/`zR` fold and open everything. It has a scrollbar on its edge when
  it's longer than the screen (drag it; drag the edge elsewhere to make
  it wider), and stays where you scrolled it.
- `state.json` is version 2, smaller, and written every few seconds and
  on quit instead of after every page; a file from a newer tomes isn't
  overwritten.
- Code blocks are labeled with their language, or not at all (not
  Jekyll's `highlighter-rouge`).
- `:save` (or `:save FILE`) writes the page as Markdown.

Discussions:

- **Blank line before each reply**: each reply's author line is preceded by
  a blank line that continues the guide lines from its parent, separating it
  from the comment or body text above.
- **Threads**: Hacker News, Lobsters, and Slashdot discussions look like
  they do on the site: every comment the same (not replies in quotes),
  with an author line (the story's submitter stands out, the time, the
  score, how many replies) and its replies indented under it, a guide
  line per level in a color per level. `za` (or a click on the author
  line or on `[–]`) folds a comment with its replies (`[+N]`). `[p` goes
  to the parent comment, `]n` and `[n` to the next and previous one at
  its level, `]r` to the start of the thread. The outline has the
  comments, and opens along the branch you're on (`l` and `h` there).
  Styles: `comment.author`, `comment.op`, `comment.meta`,
  `comment.guide`, `comment.fold`.

Search:

- **One search, with scopes**: `Ctrl-p` searches the section you're in,
  the page, the book (where it starts), your library, Wikipedia, arXiv,
  DevDocs, Hacker News, or the ebook catalogs. `Ctrl-r` goes to the next
  scope and `Ctrl-e` back (as atuin does), keeping the words; `w:`, `a:`,
  `d:`, `h:`, `e:`, `s:`, `p:`, `b:`, `l:` pick one. `Space /` starts at
  your library, `Space w` at Wikipedia, and in a Wikipedia, DevDocs, or
  Hacker News book `Ctrl-p` asks that site too. What the web's scopes find
  is kept a day. `search_scope` in the configuration says where `Ctrl-p`
  starts (`"last"`: where you were last).
- `tomes search --in SCOPE WORDS`: the same on the command line
  (`--in wikipedia`, `--in arxiv`, …).

Feeds:

- **Read and unread**: `gu` marks an item unread, `gU` a whole feed read
  (or unread again), `ga` all your feeds; `gh` hides what you've read (`H`
  in the Feeds tab).
- **All unread**: one book with the unread items of all your feeds,
  newest first, at the top of the Feeds tab (and one per tag:
  `feeds:unread:TAG`). **Starred**: `g s` stars an item; they're together
  in "Starred".
- **Fetched in the background**: the Feeds tab fetches your feeds again
  when it opens (four at a time), and its counts follow; `gR` or `tomes
  feeds --refresh` does it now.
- **Subscribing**: a web page with a feed says so, and `:subscribe` adds
  it to your `library.toml` (`:subscribe URL` any feed); `d` in the Feeds
  tab removes one.
- **Filters**: `ignore = ["title:Sponsored", "author:bot"]` in a
  `[[feed]]` (or `[feeds] ignore` in the configuration for all) leaves
  items out. `max_items` keeps a feed's archive to that many (1,000 by
  default).
- **Scripts as feeds**: `url = "exec:~/bin/myfeed"`: what the script
  prints is the feed (only from your own `library.toml`).
- Attachments (podcast episodes, videos) are links on an item's page,
  with their type and size.
- `tomes feeds --export` writes your feeds as OPML, with their tags as
  folders; `--import` makes an OPML file's folders tags.
- Your feeds' items are in the library search.

The library:

- An address after `/` (`feeds:unread`, `man:ls`, a URL, a path) opens
  it, instead of searching for it.
- **Which sources you want**: `[sources]` in the configuration, with
  `include = [...]` (only these; new ones stay off) or `exclude = [...]`
  (all but these; new ones come on). One that's off isn't offered
  anywhere and isn't contacted: its tabs, entries, commands, and keys go,
  and its addresses open as plain web pages. `tomes sources` lists them.
- **DevDocs' versions as one book**: the Docs tab has a row per doc
  (Python, not 27 Pythons), with its versions under it (`l`). Enter opens
  your version (the one you read last); `g v` (or `:doc version`)
  switches versions at the same page. `tomes docs python@3.12` opens a
  version; `D` removes a download, or all of a doc's.

- **API docs** from DevDocs (853 of them: Python, Rust, Git, pandas, …):
  `tomes docs python` downloads a doc once and reads it like a book;
  `tomes docs python open`, `:doc open`, and `gK` on a word look things
  up. The library has a Docs tab. `tomes docs --all` lists them.
- Terms in definition lists with an `id` (Sphinx's, DevDocs') are anchors,
  so links and look-ups land on them.
- Requests to Wikipedia and arXiv give up when there's no connection.
- Reddit is gone again: it can only be read with an API key of your own,
  which is more trouble than it's worth. `[reddit]` in `config.toml` is
  now an error (`tomes config --check` says so).

## 0.3.0 (2026-12-04)

- **All tldr pages as one book**: `tomes tldr` (or `:tldr`) has every
  page, by platform in the outline, and `Ctrl-p` searches them all;
  `tomes tldr tar` opens it at tar. Without a tldr client, tomes
  downloads the pages once.
- **All man pages as one book**: `tomes man` (or `:man`) has every man
  page on your computer, by section in the outline; `Ctrl-p` searches the
  text of the commands, file formats, overviews, and administration pages.
  Rendered pages are cached, so that's quick after the first time.
  `tomes man jq` opens the book at jq.
- **All info manuals as one book**: `tomes info` (or `:info` with a
  name) has every manual, with their chapters in the outline; `Ctrl-p`
  searches all of them, and references to another manual are links.
- **On this computer**, a part of the library (`Space o`, then `Tab`):
  the man pages, the tldr pages, and the info manuals, one entry each,
  with the page you were on. Man pages and tldr pages you read no longer
  show up one by one under Your books.
- **Reader mode for web articles**: a page that isn't a book (a blog post,
  a news article) shows only the article, with its title, author, and
  date, without the menus, sidebars, share buttons, comments, and
  footers. A page that redirects elsewhere is followed, and an address
  without `.html` (`…/2026/dec/02/a-story`) is read as the page itself.
- **Feeds**: RSS, Atom, and JSON Feed. A feed reads like a book: the
  items, newest first, with `✓` for the ones you've opened; `gf` fetches
  an item's full article in reader mode. Keep feeds in your `books.toml`
  (`format = "feed"`, and `full_text = true` to always get the full
  article); the library shows them under Feeds with how many you haven't
  read. `tomes feeds` lists them, and `tomes feeds --import FILE.opml`
  adds the ones another feed reader exported. Feeds are fetched again
  when they're more than an hour old, and items are kept after they drop
  out of the feed.
- **GitHub repos**: `tomes github.com/user/repo` reads the README and the
  other docs (the Markdown files at the top, and those in `docs/`) as a
  book, cached.
- **Free ebook catalogs**: in the library's Discover, `/` and a title or
  an author, then `Enter` (or `S`), also searches Project Gutenberg and
  Standard Ebooks; `Enter` on a book downloads its EPUB and opens it.
  `tomes URL-OF-AN-EPUB` works too.
- **Highlights and notes**: `v` selects lines, then `h` highlights them
  (whole paragraphs, so they survive a change of width) or `n` adds a
  note (also `:note TEXT`). `Space h` lists them, and `tomes notes` prints
  them as Markdown. Their colors are the style elements `highlight` and
  `highlight.note`.
- **Hacker News and Slashdot**: `tomes hn` (the front page, New, Ask HN,
  and Show HN in one book; `tomes hn ask` opens it there) and `tomes
  slashdot`, also `:hn` and `:slashdot`. A story's page has the comments,
  a heading per thread (`za` folds it), replies in quotes. Both are in the
  library under Feeds. An address like `news.ycombinator.com/item?id=…`
  opens that story.
- **A command palette**: `Ctrl-p`, then `>` (or `Space p`), lists every
  command and setting with its name, keys, and whether it's on; type to
  narrow it down, `Enter` runs one. The ones you used last come first. `?` opens it too, with every command
  by group; `F1` shows the keys on one page, as `?` did. Light or dark is in `Space T` now too.
- **`[keys]` is written action = keys**: `next-chapter = ["ctrl-n", "g
  t"]` gives the action these keys instead of its own, and `[]` none. The
  way 0.2.0 had it (`"ctrl-n" = "next-chapter"`) still works and adds a
  key; `tomes config --check` shows the new way.
- More settings in the reader and the palette: `:set hyperlinks=off`,
  `:set terminal=right`, `:set clipboard=osc52`, `:set keys=less`, with
  what they are now. `:save` writes the settings you changed into
  `config.toml` (only those lines).
- `tomes keys` lists every action with its keys. `tomes config --check`
  says when a key keeps others from working (`g` alone hides `gg`), and
  when an action lost all its keys.
- **Lobsters and Reddit**, like Hacker News: `tomes lobsters` and `tomes
  reddit rust` (or `r/rust`, a reddit.com address), with the comments.
  Reddit needs an API key of your own in `config.toml` (`[reddit]`); tomes
  says how to get one.
- **Wikipedia**: `tomes wikipedia Rust`, `tomes wikipedia fr:Paris`, or a
  Wikipedia address: the article (its sections in the outline, without
  the navigation boxes and edit links), links to other articles open in
  tomes; `:wikipedia TITLE`.
- **arXiv**: `tomes arxiv 2401.04088` (or an arxiv.org address): the
  paper's HTML version, with its sections, math, and figures, and its
  abstract.
- Math in MathML (arXiv's, Wikipedia's, EPUBs') is shown as math.
- **Sphinx and MkDocs** sites read as books (Python's documentation,
  pytest, requests, Typer, MkDocs' own): the outline is the site's table
  of contents. `format = "sphinx"` and `"mkdocs"` in `books.toml`.
- **`tomes help rg`**: a command's `--help` as a page, with its options as
  a list (`:help rg` while you read).
- A link to a folder (`guide/`) is that folder's `index.html`.
- **Reading time**: the status line says how long the rest of the chapter
  and of the book take to read (`8 min · 3.4 h left`); `Space T` or
  `reading_time = false` turns it off.
- **Highlights out, and back**: `tomes notes --format obsidian` (front
  matter, a file per book with `--out DIR`) and `--format readwise` (its
  CSV). `tomes review` shows a few highlights again, at growing intervals
  (1, 2, 4, … days).
- **Read aloud**: `Space a` reads the page from the cursor (not its code)
  with the system's speech (`say`, `espeak-ng`, `spd-say`); again stops.
- `gr` fetches the book again now (a feed, Hacker News, a book on the
  web), like `:refresh`.
- Images on other sites (in web articles and feeds) are shown, and cached.
- Books with a very long outline (like the man pages) open quickly: the
  outline was slow to build for 29,000 entries.
- When you jump to a page that's out of view in the outline, the outline
  puts it in the middle.

## 0.2.0 (2026-12-04)

- **The list of books is `books.toml`.** It's built in, and tomes fetches
  the latest version from the website once a week (in the background), so
  new books don't need a release. `library_url` points elsewhere, or `""`
  turns that off. Covers, topics, and descriptions are in the list too.
- **A library page** replaces the welcome page and the `Space o` picker.
  It shows your books (with how far you are, and `✓` for finished ones)
  and the list of free books, filtered as you type after `/`, or by topic
  (`t`), format (`F`), and language (`L`). `v` switches to a grid of
  covers (`cover_width`), fetched in the background and cached; books
  without a cover get a generated one. `tomes library` opens it.
- **Color schemes**: the 29 of quarto-term (22 dark, 7 light), and your
  own in `schemes/` (CSS or TOML). `Space c` goes from the terminal's colors
  to the book's (if it has its own) to a scheme; `Space C` picks a scheme,
  previewed on the page as you move; `:scheme NAME`, `--scheme NAME`, and
  `dark_scheme` / `light_scheme` in the configuration. `tomes schemes`
  lists them. A book without its own palette now goes straight from the
  terminal's colors to a scheme.
- **Styles**: `[style]` in `config.toml` changes what any element looks
  like: colors and text attributes, alignment, margins, indents, case,
  prefixes, rules under headings, boxes around headings and callouts,
  table borders and stripes, bullets, bars, and number formats
  (`"Chapter {n}: "`). The default is `assets/style.toml`; `tomes config
  --check` says what's wrong with yours, with the line. `:reload` reads it
  again (`:refresh` still downloads the book again).
- **Style presets**: `minimal`, `high-contrast`, `classic`, `boxed`,
  `compact`, `markdown`, `no-color` (chosen by itself with `NO_COLOR`), and
  `ascii`. `Space S` picks one, previewed on the page as you move;
  `:style NAME`, `--style NAME`, and `preset = "…"` in `[style]` choose one.
  Your own go in `styles/` (a preset can `extend` another). `tomes styles`
  lists them, `tomes config --style NAME` prints one with everything filled
  in, and `tomes config --reference` prints every element and property.
- **EPUB**: `tomes book.epub` reads EPUB 2 and 3, with the outline from
  the book's table of contents (also several chapters in one file),
  footnotes and endnotes in the `K` popup, code colors, images, and the
  cover in the library. EPUBs from Quarto and bookdown keep their callouts
  and tabsets. One with DRM gives a clear message.
- **Outline entries inside a page**: `>` and `<` go from entry to entry,
  also within a page, and the outline marks the one you're in.
- **Search all your books**: `Space /` (and `Ctrl-p` in the library)
  searches every book that opens without downloading, and opens the book at
  the result; `tomes search --all QUERY` on the command line. `Space /` used
  to search the current book, like `Ctrl-p` still does.
- **Man pages**: `tomes man jq`, `:man jq`, `Space M` (a list of every
  man page), and `gm` (the man page of a command on the line). `SEE ALSO`
  links open the other page; `Ctrl-o` goes back to the book you came from.
  Rendered with mandoc or groff, or read from `man`'s output.
- **Texinfo manuals** as HTML, split by node or as one page: the GNU
  manuals on gnu.org read like books, with their numbered outline. The
  library has seven of them: Bash, Coreutils, Gawk, Make, sed, grep, and
  Emacs.
- **Math as images**: in terminals with an image protocol, display math is
  drawn with MathJax (built in, run in QuickJS on a thread of its own, only
  when a page has math), in the text color and at the size of the text, and
  cached. Until it's drawn, and where images can't be shown, it's TeX. `yc`
  copies the TeX, `Enter` shows it larger.
- **Math as Unicode**: inline math, and display math without images, is
  shown as Unicode where it can be: Greek letters, operators, relations,
  super- and subscripts, `\frac`, `\sqrt`, `\mathbb`, accents, and
  equations over several lines. The rest stays TeX; search still finds
  the TeX.
- **`Space T`**: a list of settings to switch on and off while you read
  (images, the mouse, the outline, code borders, smooth scrolling, and two
  new ones: wrap long titles in the outline instead of cutting them off,
  and the `✓` after chapters you've read). `Space 0` sets the text width
  back.
- **Scrolling sideways** is for one block at a time: only code, output, or
  a table that's wider than the text scrolls, `zh` and `zl` the one at the
  cursor, the mouse the one under it. It gets a scroll bar at its bottom,
  and the line with its language and buttons stays put.
- **Info files**: `tomes info bash` (or `tomes sed.info`) reads the
  manuals that `info` and Emacs read, also split ones, with their
  outline, menus and cross-references as links, examples, tables, and
  footnotes.
- **tldr pages**: `tomes tldr tar`, `:tldr tar`, and `ge` (the tldr page
  of a command on the line), from tealdeer's cache or else from
  tldr-pages on the web. The commands are code blocks, ready for `yc` and
  `s`.
- **Markdown files**: `tomes notes.md`, or a directory of Markdown files
  as a book (a page per file).
- **Your own list**: a `books.toml` next to `config.toml` adds private
  books and books on your computer to `Space o`.
- `tomes config --check` reports problems in the configuration, the keys,
  and your list of books.
- CONTRIBUTING.md explains how to add a book.
- **A cache first.** A book from the web is downloaded once and then read
  from the cache for a week (`cache_days`), so it opens at once, also
  offline. `:refresh` and `--refresh` download it again, and `tomes cache`
  lists (or `--clear`s) the cached books. Downloads give up after 5 seconds
  without a connection instead of hanging. `TOMES_HOME` holds the cache too.
- **More formats.** tomes reads books made with bookdown (GitBook and
  `bs4_book`), Jupyter Book 1, and mdBook, besides Quarto. It finds out the
  format by itself, and `:info` shows which one it found.
  - bookdown: the outline with parts, `rmdnote`-style callouts, and
    `bs4_book`'s footnotes (popovers on the web).
  - Jupyter Book: Pygments' colors, notebook output (also with ANSI colors,
    HTML tables, and images), admonitions, and footnotes.
  - mdBook: code colored by tomes, hidden lines (`za` shows them, `yc`
    copies them), nested chapters, alerts, and both kinds of footnotes.
- Twenty more free books in the list, such as *Mastering Shiny*, *Tidy
  Modeling with R*, *Advanced R*, *Think Python*, and *The Rust Programming
  Language*. `Space o` shows how each is made.
- In a project directory, tomes also finds `_build/html` and `book`.
- Code blocks no longer show `downlit` (from R books) as their language.
- Three more free books in the list: *Forecasting: Principles and Practice*,
  *Feature Engineering and Selection*, and *Dive into Deep Learning*.

## 0.1.0 (2026-12-02)

First release.

- Read books and websites made with Quarto in the terminal: from the web, or
  from a directory with Quarto's output.
- Code and terminal output keep their colors; your terminal's palette or the
  book's, light or dark.
- The outline, search across the book, links, cross-references, footnotes,
  folding, marks and bookmarks, tables, images (Kitty, iTerm2, Sixel, or half
  blocks), Vim keys and the mouse.
- Copy code, or send it to a tmux pane or to a terminal inside the reader.
- A list of free books made with Quarto (`Space o`).
- `cat`, `toc`, `search`, and `commands` on the command line.
- A library API to build a book into your own program (`tomes::main` with a
  `Companion`), as dsatcl does for Data Science at the Command Line.
