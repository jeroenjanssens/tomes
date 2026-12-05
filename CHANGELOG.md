# Changelog

## Unreleased

- **Find and subscribe to feeds**: when you open a web page that has an RSS,
  Atom, or JSON Feed link in its `<head>`, tomes shows a toast "This site has
  a feed · :subscribe adds it". `:subscribe` adds that feed to your
  `library.toml` with the feed's title; `:subscribe URL` subscribes to any
  feed URL. `d` in the Feeds tab removes a feed from your `library.toml`
  (only feeds you added yourself, not system ones like Hacker News).

- **Save page as Markdown**: `:save` (or `:save FILE`, `:w`) writes the
  current page as Markdown to a file. The default file name is the page
  title slugified, in the current directory; tomes reports where it wrote
  the file. Uses the document model, so the result is clean prose with
  headings, links, code blocks, and tables. `:settings` saves style
  settings to `config.toml` (previously `:save`).

- **Scripts as feeds**: `url = "exec:~/bin/myfeed"` in a `[[feed]]` entry
  runs the script and treats its stdout as the feed (RSS, Atom, or JSON
  Feed). The output is cached like a fetched feed (refreshed after an
  hour or with `g r`); if the script fails, the cached copy is used.

- **Feed filters**: `ignore = ["title:Sponsored", "author:bot"]` in a
  `[[feed]]` entry hides matching items from that feed; `[feeds] ignore =
  [...]` in `config.toml` applies to all feeds. Patterns: `title:word`,
  `author:name`, `link:domain`, or plain text (matches the title).
  Ignored items don't appear and don't count as unread.

- **Stars**: `g s` on a feed item stars or unstars it (`m` is taken for
  Vim-style marks). A "Starred" book appears at the top of the Feeds tab,
  showing all starred items from every feed. Stars are saved in state.

- **Enclosures**: an item's attached files (podcast episodes, videos, PDFs)
  are shown at the bottom of its page as links with their type and size.
  Enter opens them the same way any link opens — in the browser, or with
  `mpv` for audio and video.

- **Web search scopes**: `Ctrl-p` opens search at Wikipedia, arXiv,
  DevDocs, Hacker News, or Ebooks in addition to the local scopes.
  Prefixes `w:` `a:` `d:` `h:` `e:` jump straight there. `Space w` opens
  search at Wikipedia. When you're in a Wikipedia, DevDocs, or HN book,
  `Ctrl-p` starts at that book's scope. Far scopes fire after a 300 ms
  pause on a background thread and their results land without interrupting
  typing; results are cached for one day. `Ctrl-s` toggles HN Newest /
  Best. `tomes search --in SCOPE QUERY` prints results on the terminal
  (title, location, and excerpt, tab-separated when piped).
- **Feed item limit**: `max_items = 200` in a `[[feed]]` entry caps how
  many items tomes keeps for that feed (default 1 000). Useful for
  high-volume feeds where old items pile up.

- **OPML export**: `tomes feeds --export FILE.opml` (or `--export -` for
  stdout) writes your feeds as an OPML file with their tags as folders,
  for importing into another feed reader.

- **Feed items in library search**: the Library scope (`Space /`) searches
  your feeds' archived items along with your books — no network access.

- **"All unread" river**: `feeds:unread` is a virtual book of every unread
  item from your feeds, newest first, each labeled with its feed's name.
  Reading an item marks it read in its own feed. The Feeds tab shows it
  at the top. `feeds:unread:TAG` filters to one tag.

- **Refresh all feeds**: `tomes feeds --refresh` fetches all your feeds
  now, then lists them. `gR` does the same in the reader. When you open
  the Feeds tab, stale feeds are refreshed in the background (at most 4
  at a time); the unread counts update as each one comes in.

- **Read and unread for feeds**: `gu` marks the current item unread;
  `gU` marks the whole feed read (or unread if everything is already
  read); `ga` marks all feeds read. In the Feeds tab, `gU` on a feed
  does the same. `gh` toggles hiding read items in the current feed
  (also `H` in the Feeds tab). Read state is saved with the book's
  state.

- **Search with scopes**: `Ctrl-p` opens one search with a row of scopes
  at the top — Section, Page, Book, Library. `Ctrl-r` goes to the next
  scope; `Ctrl-e` to the previous. Tab and Shift-Tab switch scope when
  there is nothing to move in the list. A prefix picks a scope directly:
  `s:` section, `p:` page, `b:` book, `l:` library. Switching scope
  keeps the words and searches again. `Space /` opens at Library.
  `search_scope` in `config.toml` sets where `Ctrl-p` starts (`"book"`
  by default; `"last"` keeps the scope across runs). The design reserves
  `w:` `a:` `d:` `h:` `e:` for the web scopes in D.4.
- **`[sources]` in the configuration**: choose which sources to use.
  `include = ["books", "wikipedia", "man", ...]` turns on only those;
  `exclude = ["hacker-news", "slashdot"]` turns everything off but those.
  A source that's off isn't offered anywhere and tomes doesn't contact it:
  its library tabs and entries go, its commands and keys are hidden, and
  its addresses open as plain web pages. `tomes sources` lists them all
  with whether each is on. The names: `books`, `gutenberg`,
  `standard-ebooks`, `feeds`, `hacker-news`, `lobsters`, `slashdot`,
  `wikipedia`, `arxiv`, `github`, `devdocs`, `man`, `info`, `tldr`, `help`.
- **DevDocs' versions as one book**: the Docs tab has a row per doc
  (Python, not 27 Pythons), with what you have and the newest version;
  `l` shows its versions under it (GCC's `16 CPP` is one too). Enter opens
  your version (the one you read last). In the reader, `g v` (or `:doc
  version`) switches versions at the same page, and Backspace goes back.
  `tomes docs python@3.12` opens a version; `D` removes a download, or all
  of a doc's. Your books has a doc once, at your version.
- **Discussions as threaded comments**: Hacker News, Lobsters, and
  Slashdot discussions now show as a nested comment tree with per-level
  guide lines (│ at each depth). Each comment has an author line showing
  name, timestamp, score, and reply count, right-aligned fold marker
  `[–]`. Folding: `za` on a comment folds or unfolds it; `zM`/`zR` fold
  or unfold all; `zo`/`zc` open or close. Navigate between comments:
  `[p` jumps to the parent comment, `]n`/`[n` to the next/previous
  comment at the same level, `]r` to the root comment of the current
  thread. Style keys: `comment.author`, `comment.op` (the original
  poster, in yellow by default), `comment.meta`, `comment.guide`,
  `comment.fold`.
- **Unified navigation history**: `Backspace` goes back (books, chapters,
  the library), `Shift-Backspace` goes forward. Every page you open is
  remembered automatically; `g Backspace` (or `:history`) shows the full
  history as a list. History is per session and capped at 100 entries.
- **`Space E` focuses the outline** (or returns to the text if you're
  already in it). `Space e` still only shows and hides it. `Ctrl-w h`
  still moves to it. A click in the outline gives it the focus so you
  can navigate with the keyboard. In the outline: `/` filters items as
  you type (Esc clears and exits), `zM`/`zR` fold or unfold all sections.
  The status line shows "Outline · j k move · Enter open · / filter · Esc
  back to the text" when the outline has the focus. `?` lists the outline
  keys in their own section.
- **The reader starts at once**, however long the book takes: a popup
  with a spinner says what's loading ("Loading Hacker News …"), and `Esc`
  stops it. Opening a book from the library or with `:open` works the same
  way, and the reader keeps responding meanwhile.
- `start = "library"` in the configuration: `tomes` without a book shows
  the library, instead of the book you read last.
- The outline has a scrollbar, on its edge, when it's longer than the
  screen: drag it to scroll the outline (drag the edge elsewhere to change
  its width, as before).
- Scrolling the outline with the mouse no longer jumps back to the
  chapter you're reading (on a Hacker News story, you couldn't get to the
  comments below it).
- The library opens at once too: it no longer waits for DevDocs' list of
  docs (that comes in on a thread) or for `manpath`.
- Code blocks are labeled with their language, or not at all: Jekyll's
  `highlighter-rouge`, GitHub's `highlight-source-python`, and other
  classes that aren't a language no longer show as the label.
- **`library.toml` instead of `books.toml`** (a breaking change): your
  list next to `config.toml`, the one built in, and the website's are
  `library.toml` (version 2), with `[[book]]` for books and `[[feed]]` for
  feeds (`title`, `url`, `tags`, `full_text`). To keep your list, rename
  it, and make its feeds `[[feed]]` without `format = "feed"`.
  `tomes feeds --import` writes `[[feed]]`s, with an OPML file's folders as
  their tags.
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
