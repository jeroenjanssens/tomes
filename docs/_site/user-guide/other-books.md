# Other books

tomes reads books made with Quarto, bookdown, Jupyter Book, and mdBook, EPUBs, Texinfo manuals, and man pages (see [Supported formats](formats.md)):

``` bash
tomes https://r4ds.hadley.nz/     # on the web
tomes ~/projects/mybook/_book     # the output on your computer
tomes ~/projects/mybook           # the project: tomes finds _book, _site, …
tomes page.html                   # a single page
tomes ~/Books/frankenstein.epub   # an EPUB
```

## The welcome page

The first time you start tomes, a welcome page opens with the keys to know, links to try, and the path to your config file. `:welcome` or `g w` opens it any time. `start = "welcome"` in your config shows it on every launch.

------------------------------------------------------------------------

`Space o` opens the library, also while you read (and `tomes library` from the command line, and always with `start = "library"` in the configuration).

The library has two columns. The left sidebar lists sections with their counts; the right shows the books for the selected section. `←`/`h` and `→`/`l` move focus between sidebar and list; `↑`/`↓` and `j`/`k` move within the focused column. `Tab` goes to the next section (`Shift-Tab` back); `Enter` in the sidebar moves focus to the list. On a narrow terminal (below 80 columns) the sidebar is hidden; press `h` or `←` to show it as an overlay.

The sections under **Yours**:

- **Books**: the ones you've read, newest first, with how far you are (`ch. 5 of 29`, and `✓` when you've reached the last chapter), and the ones in your own list and in the cache. When you're in the middle of one or more, **Continue reading** appears above Books.
- **Feeds**: your RSS/Atom feeds and the ones you opened, with how many items you haven't read; plus "All unread" and "Starred" at the top (see [Feeds](#feeds)).
- **Reference**: the man pages, the tldr pages, and the info manuals (each one a book, with the page you were on, `at jq(1)`), the API docs you downloaded from DevDocs (see [API docs](#api-docs)), and the package documentation sites you've opened -- pkgdown, Great Docs, Quarto website, Sphinx, and MkDocs sites. Each shows its kind (e.g. `pkgdown`, `Sphinx`) as a label on the right.
- **Web**: Wikipedia articles, arXiv papers, GitHub pages you've opened, and the three built-in news sites (Hacker News, Lobsters, Slashdot) when they're enabled -- always visible here even before you open one.

Under **Discover**:

- **Free books**: the list of free books. Type a title or author after `/` and press `Enter` when nothing in the list matches (or `S` when something does) to also search [Project Gutenberg](https://www.gutenberg.org) and [Standard Ebooks](https://standardebooks.org); `Enter` on one of their books downloads its EPUB into the cache and opens it.
- **Ebook catalogs**: search results from Project Gutenberg and Standard Ebooks.
- **API docs**: all of DevDocs (see [API docs](#api-docs)).

`j` and `k` move, `Enter` opens a book, and `x` opens it in the browser.

Before each item, a mark says whether you can read it offline: `●` yes (the book is local, or fully downloaded), `◐` partly (some pages are in the cache, or the download is incomplete), `○` no. `o` shows only what you can read offline (● only); `s` sorts by when you last read it, by title, or by how far you are. `/` filters by title, author, publisher, and topic as you type; `t` picks a topic, `F` a format, and `L` a language; `Esc` clears the filters. Type a URL or a path after `/` and press `Enter` to open any other book. `d` removes a book from your books (where you were in it). `O` on a web book downloads it for offline use; while it downloads, the row shows the progress ("12/29"). `D` on a fully downloaded book removes the download (it asks first with the size); the book stays in your list.

`v` switches between the list and a grid of covers (`h` `j` `k` `l` move), and tomes remembers which you chose. The covers come from the list, or from the book's start page; they're downloaded only when the grid shows them, and cached. A book without a cover gets one in a color of its own, with its title on it, and so does every book with `images = "none"`. `cover_width = 20` in the configuration sets the width of a cover, in columns.

tomes

``` term-output
tomes https://r4ds.hadley.nz/
```

tomes

``` term-screen
 R for Data Science (2e)         │                                                                           ┃
▸Welcome                         │ R for Data Science (2e)                                                   ┃
 Preface to the second edition   │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  ┃
 Introduction                    │                                                                           ┃
 Whole game                      │ Welcome                                                                   ┃
 1  Data visualization           │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  ┃
 2  Workflow: basics             │                                                                           ┃
 3  Data transformation          │                ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▀▀▄▄▄▄▄▄▀▄▄▄                  ┃
 4  Workflow: code style         │                  ▀▀▀▀▀▀▀▀▀                  ▄▄▀▀▀▀▄▀▀▄▀▀                  ┃
 5  Data tidying                 │                  ▄▄▄▄▄▄▄▄▄                    ▄▄▀▄▄▀▄▀▀▄                  ┃
 6  Workflow: scripts and proj…  │                  ▀▀▀▀▀ ▀▀▀      ▀▀▀▀▀▀   ▀▀▀    ▄▄▀▄▄▄▄                   │
 7  Data import                  │                   ▀▀▀▄ ▄▄▀▀▄▀▀▀▄ ▄▄▄▄▀▀▄▀▀▄▀▀▄▀▀  ▄▄▀▀                    │
 8  Workflow: getting help       │                  ▄▄▄▄▀ ▄▄▄▀▀▄▄▄ ▄▄▀▀▄▄▀▀▀▄▄▀▄▀▀▄    ▄▄▀▀                  │
 Visualize                       │                  ▀▀▀▀  ▄▀▀▄▄▄▄▄  ▄▄▄▄ ▄▄▄▄▄▄▄▄▄▄      ▄▄                  │
 9  Layers                       │                  ▄▄▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▄▀▀▀▀▀                                 │
 10  Exploratory data analysis   │                  ▀▀▀▄▄▀▀▀▄▄▄▀▄▄▄▄▄▀▀▀▄▀▄▄                                 │
 11  Communication               │                  ▀▀▄▀▀▀▄▀▀▀▄▀▀▀▀▀▀▀▄▀▀▄▀▀▀▀                               │
 Transform                       │                  ▄▄▄▄▄▀▀▀▄▄▀▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▀                              │
 12  Logical vectors             │                  ▄▄▄▄▄▄▄▄▄▄▄▄▄  ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀                         │
 13  Numbers                     │                              ▀▀▀▀▀▄▄▀▀▄▄▄▄▄▀▄▀▀▀▀▀                        │
 14  Strings                     │                            ▀▀▀▄▄▄▄▄▄▄▄▄▄▄▀▄▄▄▀▀▀▄▀▀                       │
 15  Regular expressions         │                           ▀▀▀▄▄▀▀▄▄▄▄▀▄▀▄▀▄▄▄▄▄▄▀▄▄                       │
 16  Factors                     │                         ▀▀▀▄▄▄▄▀▄▀▄▄▄▄▄▄▀▀▀▄▄▄▄▄▄▄▄                       │
 17  Dates and times             │                        ▀▀▀▀▀▀▀▀▀▀▄▄▄▀▀▀▄▄▀▄▄▄ ▄▄▄                         │
 18  Missing values              │                       ▀▀▀▀▀▀▀▀▄▄▀▄▄▄▄▄▀▄▄▄▄                               │
 19  Joins                       │                       ▄▄▀▄▀▄▄▄▄▀▀▄▀▀▄▄▄▄▄   ▀▀▀                           │
 Import                          │                       ▀▀▀▀▄▄▄▄▄▄▄▄▄▀▀▀▀▀▀ ▀▀▀▄▄                           │
 20  Spreadsheets                │                      ▀▀▀▀▄▄▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▄                           │
 21  Databases                   │                ▀▀▀▀▀▀▀▀▀▀▀▀▀▄▄▄▀▄▄▄▀▀▀▀▀▀▀▄▄▄▄▄                           │
 Welcome                                                       ▶ terminal  term  2 min · 10 h left  1/38  Top 
```

tomes

``` term-screen
 R for Data Science (2e)         │                                                                           ┃
▸Welcome                         │ R for Data Science (2e)                                                   ┃
 Preface to the second edition   │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  ┃
 Introduction                    │                                                                           ┃
 Whole game                      │ Welcome                                                                   ┃
 1  Data visualization           │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  ┃
 2  Workflow: basics             │                                                                           ┃
 3  Data transformation          │                ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▀▀▄▄▄▄▄▄▀▄▄▄                  ┃
 4  Workflow: code style         │                  ▀▀▀▀▀▀▀▀▀                  ▄▄▀▀▀▀▄▀▀▄▀▀                  ┃
 5  Data tidying                 │                  ▄▄▄▄▄▄▄▄▄                    ▄▄▀▄▄▀▄▀▀▄                  ┃
 6  Workflow: scripts and proj…  │                  ▀▀▀▀▀ ▀▀▀      ▀▀▀▀▀▀   ▀▀▀    ▄▄▀▄▄▄▄                   │
 7  Data import                  │                   ▀▀▀▄ ▄▄▀▀▄▀▀▀▄ ▄▄▄▄▀▀▄▀▀▄▀▀▄▀▀  ▄▄▀▀                    │
 8  Workflow: getting help       │                  ▄▄▄▄▀ ▄▄▄▀▀▄▄▄ ▄▄▀▀▄▄▀▀▀▄▄▀▄▀▀▄    ▄▄▀▀                  │
 Visualize                       │                  ▀▀▀▀  ▄▀▀▄▄▄▄▄  ▄▄▄▄ ▄▄▄▄▄▄▄▄▄▄      ▄▄                  │
 9  Layers                       │                  ▄▄▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▄▀▀▀▀▀                                 │
 10  Exploratory data analysis   │                  ▀▀▀▄▄▀▀▀▄▄▄▀▄▄▄▄▄▀▀▀▄▀▄▄                                 │
 11  Communication               │                  ▀▀▄▀▀▀▄▀▀▀▄▀▀▀▀▀▀▀▄▀▀▄▀▀▀▀                               │
 Transform                       │                  ▄▄▄▄▄▀▀▀▄▄▀▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▀                              │
 12  Logical vectors             │                  ▄▄▄▄▄▄▄▄▄▄▄▄▄  ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀                         │
 13  Numbers                     │                              ▀▀▀▀▀▄▄▀▀▄▄▄▄▄▀▄▀▀▀▀▀                        │
 14  Strings                     │                            ▀▀▀▄▄▄▄▄▄▄▄▄▄▄▀▄▄▄▀▀▀▄▀▀                       │
 15  Regular expressions         │                           ▀▀▀▄▄▀▀▄▄▄▄▀▄▀▄▀▄▄▄▄▄▄▀▄▄                       │
 16  Factors                     │                         ▀▀▀▄▄▄▄▀▄▀▄▄▄▄▄▄▀▀▀▄▄▄▄▄▄▄▄                       │
 17  Dates and times             │                        ▀▀▀▀▀▀▀▀▀▀▄▄▄▀▀▀▄▄▀▄▄▄ ▄▄▄                         │
 18  Missing values              │                       ▀▀▀▀▀▀▀▀▄▄▀▄▄▄▄▄▀▄▄▄▄                               │
 19  Joins                       │                       ▄▄▀▄▀▄▄▄▄▀▀▄▀▀▄▄▄▄▄   ▀▀▀                           │
 Import                          │                       ▀▀▀▀▄▄▄▄▄▄▄▄▄▀▀▀▀▀▀ ▀▀▀▄▄                           │
 20  Spreadsheets                │                      ▀▀▀▀▄▄▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▄                           │
 21  Databases                   │                ▀▀▀▀▀▀▀▀▀▀▀▀▀▄▄▄▀▄▄▄▀▀▀▀▀▀▀▄▄▄▄▄                           │
 Welcome                                                space  ▶ terminal  term  2 min · 10 h left  1/38  Top 
```

Every book remembers where you were. tomes without arguments opens the book you read last.

## Man pages

tomes reads the man pages on your computer as one book: the outline lists them by section (commands, file formats, …), `SEE ALSO` links open the other page, and `Ctrl-o` comes back. `Ctrl-p` searches the text of the commands, file formats, overviews, and administration pages (sections 1, 5, 7, and 8), which load in the background; the first time takes a minute, after that they come from the cache. The 20,000 or so library functions (sections 2, 3, …) are in the outline, but not searched.

``` bash
tomes man                    # all man pages
tomes man jq                 # the book, open at jq (or: tomes man 1 printf)
tomes -b man:jq cat          # print a page
```

In the reader, `:man jq` opens a page (`:man` all of them), `Space M` lists every man page there is (type to filter), and `gm` opens the man page of a command on the line you're on, like a tool's name in *Data Science at the Command Line*; `Ctrl-o` goes back to the book. tomes uses `mandoc` (macOS, BSD) or `groff` to render the page, and reads what `man` prints when neither is there.

## tldr pages

[tldr pages](https://tldr.sh) show a command's common uses in a few examples. tomes reads all of them as one book: the outline lists the commands by platform (the common ones first, then your computer's), and `Ctrl-p` searches every page.

``` bash
tomes tldr                   # all pages
tomes tldr tar               # the book, open at tar (or: tomes tldr git commit)
```

The pages come from the cache of [tealdeer](https://github.com/tealdeer-rs/tealdeer) (with your custom pages) or another tldr client. Without one, tomes downloads all pages once (3.5 MB), and fetches a page that's newer than that from tldr-pages; both stay in its cache, so they open offline.

Each example's command is a code block without the `{ }` around its placeholders, so `yc` copies it and `s` sends it to a terminal, where you fill in the paths. In the reader, `:tldr tar` opens a page (`:tldr` all of them), and `ge` opens the tldr page of a command on the line you're on; `Ctrl-o` goes back.

## GitHub repos

`tomes github.com/user/repo` reads a repo's docs as a book: the README first, then the other Markdown files at the top (the changelog last), then the ones in `docs/` (or `doc/`, `documentation/`, `guide/`), nested by folder. Links between them work, and images show.

``` bash
tomes github.com/BurntSushi/ripgrep
```

tomes asks GitHub for the list of files and reads the files themselves; everything is cached, so the repo opens offline later. Only public repos work.

## Feeds

RSS and Atom feeds and JSON Feeds read like a book: the outline lists the items, newest first, and `✓` marks the ones you've opened. An item's page is the text that the feed has of it, with who wrote it and when; `gf` fetches the full article from the web and shows it in reader mode (`gf` again goes back).

``` bash
tomes https://jvns.ca/atom.xml        # a feed, by its address
tomes feeds                           # your feeds, with what you haven't read
tomes feeds --import subscriptions.opml
```

Keep your feeds in your own `library.toml` (next to `config.toml`), and the library shows them under "Feeds", with how many items you haven't read. `tomes feeds --import FILE.opml` adds the feeds of an OPML file, which other feed readers export. `tomes feeds --export FILE.opml` (or `--export -` for stdout) writes your feeds as OPML, with their tags as folders, so you can move them to another reader.

When you open a web page that has a feed linked in its `<head>`, tomes shows a toast "This site has a feed · :subscribe adds it". `:subscribe` adds that feed to your `library.toml`; `:subscribe URL` subscribes to any feed by URL. `d` in the Feeds section removes a feed you added. Hacker News, Lobsters, and Slashdot are shown under Web, not Feeds.

``` toml
[[feed]]
title = "Julia Evans"
url = "https://jvns.ca/atom.xml"

[[feed]]
title = "The Guardian: Science"
url = "https://www.theguardian.com/science/rss"
full_text = true        # items open as their full article
tags = ["news"]         # optional tags for filtering
max_items = 200         # keep at most this many items (default 1 000)
```

tomes fetches a feed again when it's more than an hour old; `gr` (or `:refresh`, or `tomes --refresh`) does it now. `gR` refreshes all your feeds at once (and the Feeds tab does so in the background when it opens). It keeps the items it has seen, also after they drop out of the feed.

**Marking items**: `gu` marks the current item unread (useful after re-reading something you want to come back to); `gU` marks the whole feed read, or unread again if everything is already read; `ga` marks all feeds read. In the Feeds tab, `gU` on a selected feed does the same. `gh` toggles hiding read items in the feed (`H` in the Feeds tab); when on, the index only lists what you haven't read yet.

**All unread**: the Feeds tab has an "All unread" entry at the top. Opening it shows every unread item from all your feeds, newest first, with each item's feed name. Reading an item there marks it read in its own feed. `feeds:unread` opens it directly; `feeds:unread:TAG` shows only items from feeds tagged TAG.

**Stars**: `g s` on a feed item stars or unstars it (`m` is taken for Vim-style marks, so the key is `g s`). A "Starred" book appears at the top of the Feeds tab, below "All unread". `feeds:starred` opens it directly.

**Script feeds**: `url = "exec:~/bin/myfeed"` runs the script and uses its stdout as the feed (RSS, Atom, or JSON Feed). The output is cached like any fetched feed (refreshed after an hour, or with `g r`). If the script fails, the most recent cached copy is shown. A script runs only from a `[[feed]]` in your own `library.toml`, never from the list on the website or from a link.

``` toml
[[feed]]
title = "My custom feed"
url = "exec:~/bin/myfeed --format=rss"
```

**Filtering**: `ignore = [...]` in a `[[feed]]` entry hides matching items from that feed. `[feeds] ignore = [...]` in `config.toml` applies to all feeds. Patterns: `title:word`, `author:name`, `link:domain`, or plain text (matches the title). Ignored items don't appear and don't count as unread.

``` toml
[[feed]]
title = "Example"
url = "https://example.com/feed.rss"
ignore = ["title:Sponsored", "author:promo-bot"]

[feeds]
ignore = ["link:tracking.example.com"]
```

**Enclosures**: if an item has attached files (a podcast episode, a video, a PDF), they appear at the bottom of the item's page as links with their type and size. Enter on a link opens it, the same way any other link works in the reader (browser, `mpv` for audio and video).

## API docs

Discover → API docs has two kinds of entries.

**Package documentation sites**: a built-in list of R and Python package docs -- dplyr, ggplot2, tidyr, purrr, readr, stringr, usethis, devtools, gt, great_tables, FastAPI, Typer, requests, Polars, pandas, NumPy, and Shiny for Python. Each shows its kind label (`pkgdown`, `MkDocs`, etc.). Press `Enter` to open one, `O` to download it for offline use, and `D` to remove the download. Once you open one, it moves to Yours → Reference.

**DevDocs**: the documentation of a language or a library, from [DevDocs](https://devdocs.io): Python, Rust, Git, Bash, pandas, R, PostgreSQL, the web, and 840 more. A doc is downloaded once (from 1 MB for Bash to 70 MB for Rust) and then works offline; tomes gets it again when DevDocs has a newer one. It reads like a book: the outline has its kinds of entries (Built-in Functions, Modules, …) with their pages, and `Ctrl-p` searches it.

``` bash
tomes docs python              # download and read Python's documentation
tomes docs python open         # … at open()
tomes docs rust Vec::push
tomes docs                     # the docs you have
tomes docs --all               # every doc DevDocs has
```

To look something up while you read: `gK` takes the words on the cursor line (the ones before a `(` first) and opens the first that's an entry, in the docs you're reading, or those for the language of the code block (of the ones you downloaded), or the ones you used last. `:doc open` does the same for a name you type, and `:doc rust push` in other docs. When several entries fit, a list shows them. The library's Docs tab (`Space o`, then `Tab`) has the docs you downloaded, then all of DevDocs: type to filter, `Enter` downloads and opens one.

## Wikipedia

``` bash
tomes wikipedia Rust programming language
tomes wikipedia fr:Paris                      # another language
tomes https://de.wikipedia.org/wiki/Berlin
```

An article reads like a page of a book: its sections are in the outline, the infobox is a table, and footnotes open with `K`. A link to another article opens it in tomes (`Ctrl-o` comes back), and `gx` opens it in the browser. A title that isn't an article's goes to the first one Wikipedia finds for it; `:wikipedia TITLE` opens another one while you read. Articles you've read are in the cache, also for offline.

Infoboxes and large tables (more than 8 rows) start folded, to keep the article readable. `za` on the fold line opens them; `zR` opens everything.

## arXiv

``` bash
tomes arxiv 2401.04088
tomes https://arxiv.org/abs/2401.04088
```

A paper opens at its HTML version, when arXiv has one (most papers since December 2023): the sections in the outline, the math as math, figures, and the bibliography. Its abstract (with the authors, the date, and the categories) is the page before it, and the only one for a paper without an HTML version; it links to the PDF. `:arxiv NUMBER` opens one while you read.

## Hacker News, Slashdot, and Lobsters

``` bash
tomes hn                 # Hacker News, at the front page
tomes hn ask             # … at Ask HN (or: new, show)
tomes slashdot
tomes lobsters
tomes https://news.ycombinator.com/item?id=42   # one story
```

Hacker News is one book: the outline has the front page, New, Ask HN, and Show HN, with their stories below each. Slashdot is its stories. A story's page has its points or summary, links to the article (`gf` reads it in reader mode) and to the story on the site, and the threaded comments. Both are in the library under Feeds, with how many stories you haven't read.

Lobsters reads the same way, with its points, tags, and comments.

**Threads**: each comment is indented under its parent, with a vertical guide line on the left. The original poster's comments are highlighted. Each reply has a blank line before its author line, to separate it from the comment above. The outline shows the top-level comments with their reply counts, the path to the comment you're reading, and its direct replies.

**Folding**: `za` or a click on the author line folds or unfolds a comment and all its replies. `[-]` on the author line means it is open; `[+N]` shows how many comments are hidden inside it. Folded comments show `▸` in the outline. `zM` and `zR` fold and unfold the whole thread.

**Navigation**: `]n` goes to the next top-level comment, `[n` to the previous one, `]r` back to the root comment, `[p` to the parent. In the outline, `l` or `→` on a comment opens its replies in the outline without going there; `h` or `←` closes them or goes to the parent comment.

The stories and the comments are fetched again after ten minutes, and `gr` fetches them now. The comments come when you open a story (not in the background), so `Ctrl-p` searches the titles of the stories, and the comments of the stories you've opened.

## Books made with other tools

A book made with bookdown, like *Mastering Shiny*:

tomes

``` term-output
tomes https://mastering-shiny.org/ -c 1
```

tomes

``` term-screen
 Mastering Shiny                 │                                                                           ┃
 Welcome                         │ 1  Your first Shiny app                                                   │
 Preface                         │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  │
 Getting started                 │                                                                           │
 Introduction                    │ 1.1 Introduction                                                          │
▸1  Your first Shiny app         │ ────────────────                                                          │
   1.1 Introduction              │                                                                           │
   1.2 Create app directory an…  │ In this chapter, we'll create a simple Shiny app. I'll start by showing   │
   1.3 Running and stopping      │ you the minimum boilerplate needed for a Shiny app, and then you'll       │
   1.4 Adding UI controls        │ learn how to start and stop it. Next you'll learn the two key components  │
   1.5 Adding behaviour          │ of every Shiny app: the UI (short for user interface) which defines how   │
   1.6 Reducing duplication wi…  │ your app looks, and the server function which defines how your app        │
   1.7 Summary                   │ works. Shiny uses reactive programming to automatically update outputs    │
   1.8 Exercises                 │ when inputs change so we'll finish off the chapter by learning the third  │
 2  Basic UI                     │ important component of Shiny apps: reactive expressions.                  │
 3  Basic reactivity             │                                                                           │
 4  Case study: ER injuries      │ If you haven't already installed Shiny, install it now with:              │
 Shiny in action                 │                                                                           │
 Introduction                    │  r                                                              ⧉ copy    │
 5  Workflow                     │  install.packages("shiny")                                                │
 6  Layout, themes, HTML         │                                                                           │
 7  Graphics                     │                                                                           │
 8  User feedback                │ If you've already installed Shiny, use packageVersion("shiny") to check   │
 9  Uploads and downloads        │ that you have version 1.6.0 or greater.                                   │
 10  Dynamic UI                  │                                                                           │
 11  Bookmarking                 │ Then load in your current R session:                                      │
 12  Tidy evaluation             │                                                                           │
 Mastering reactivity            │  r                                                              ⧉ copy    │
 Introduction                    │  library(shiny)                                                           │
 Welcome! Press ? for every command, Space e for the outlin… ▶ terminal  term  11 min · 5.0 h left  4/29  Top 
```

A notebook in Jupyter Book, like *Think Python*: every cell is followed by its output.

tomes

``` term-output
tomes https://allendowney.github.io/ThinkPython/ -c 1
```

tomes

``` term-screen
 Think Python                    │                                                                           ┃
 Think Python, 3rd edition       │ You can order print and ebook versions of Think Python 3e from            │
 Front Matter                    │ Bookshop.org and Amazon (affiliate links).                                │
 Preface                         │                                                                           │
 Chapters                        │ If you find this book useful, please consider supporting free, open       │
▸1  Programming as a way of th…  │ educational materials from Green Tea Press.                               │
   1.1 Arithmetic operators      │                                                                           │
   1.2 Expressions               │ And you might like this new book-in-progress by Allen Downey, You Would   │
   1.3 Arithmetic functions      │ Choose Now: Measuring America's Progress Toward Fairness and Tolerance.   │
   1.4 Strings                   │                                                                           │
   1.5 Values and types          │ 1  Programming as a way of thinking                                       │
   1.6 Formal and natural lang…  │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  │
   1.7 Debugging                 │                                                                           │
   1.8 Glossary                  │ Run this notebook on Colab                                                │
   1.9 Exercises                 │                                                                           │
     1.9.1 Ask a virtual assis…  │ The first goal of this book is to teach you how to program in Python.     │
     1.9.2 Exercise              │ But learning to program means learning a new way to think, so the second  │
     1.9.3 Exercise              │ goal of this book is to help you think like a computer scientist. This    │
     1.9.4 Exercise              │ way of thinking combines some of the best features of mathematics,        │
     1.9.5 Exercise              │ engineering, and natural science. Like mathematicians, computer           │
 2  Variables and Statements     │ scientists use formal languages to denote ideas - specifically            │
 3  Functions                    │ computations. Like engineers, they design things, assembling components   │
 4  Functions and Interfaces     │ into systems and evaluating trade-offs among alternatives. Like           │
 5  Conditionals and Recursion   │ scientists, they observe the behavior of complex systems, form            │
 6  Return Values                │ hypotheses, and test predictions.                                         │
 7  Iteration and Search         │                                                                           │
 8  Strings and Regular Expres…  │ We will start with the most basic elements of programming and work our    │
 9  Lists                        │ way up. In this chapter, we'll see how Python represents numbers,         │
 10  Dictionaries                │ letters, and words. And you'll learn to perform arithmetic operations.    │
 1  Programming as a way of thinking                         ▶ terminal  term  14 min · 4.6 h left  3/23  Top 
```

tomes

``` term-screen
 Think Python                    │                                                                           ┃
 Think Python, 3rd edition       │ And you might like this new book-in-progress by Allen Downey, You Would   │
 Front Matter                    │ Choose Now: Measuring America's Progress Toward Fairness and Tolerance.   │
 Preface                         │                                                                           │
 Chapters                        │ 1  Programming as a way of thinking                                       │
▸1  Programming as a way of th…  │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  │
   1.1 Arithmetic operators      │                                                                           │
   1.2 Expressions               │ Run this notebook on Colab                                                │
   1.3 Arithmetic functions      │                                                                           │
   1.4 Strings                   │ The first goal of this book is to teach you how to program in Python.     │
   1.5 Values and types          │ But learning to program means learning a new way to think, so the second  │
   1.6 Formal and natural lang…  │ goal of this book is to help you think like a computer scientist. This    │
   1.7 Debugging                 │ way of thinking combines some of the best features of mathematics,        │
   1.8 Glossary                  │ engineering, and natural science. Like mathematicians, computer           │
   1.9 Exercises                 │ scientists use formal languages to denote ideas - specifically            │
     1.9.1 Ask a virtual assis…  │ computations. Like engineers, they design things, assembling components   │
     1.9.2 Exercise              │ into systems and evaluating trade-offs among alternatives. Like           │
     1.9.3 Exercise              │ scientists, they observe the behavior of complex systems, form            │
     1.9.4 Exercise              │ hypotheses, and test predictions.                                         │
     1.9.5 Exercise              │                                                                           │
 2  Variables and Statements     │ We will start with the most basic elements of programming and work our    │
 3  Functions                    │ way up. In this chapter, we'll see how Python represents numbers,         │
 4  Functions and Interfaces     │ letters, and words. And you'll learn to perform arithmetic operations.    │
 5  Conditionals and Recursion   │                                                                           │
 6  Return Values                │ You will also start to learn the vocabulary of programming, including     │
 7  Iteration and Search         │ terms like operator, expression, value, and type. This vocabulary is      │
 8  Strings and Regular Expres…  │ important - you will need it to understand the rest of the book, to       │
 9  Lists                        │ communicate with other programmers, and to use and understand virtual     │
 10  Dictionaries                │ assistants.                                                               │
 1  Programming as a way of thinking                          ▶ terminal  term  14 min · 4.6 h left  3/23  4% 
```

## The list

The library's list has good books that are free to read online, from R and Python to Rust, statistics, and the command line, and the GNU manuals; the [Books](../books/index.md) page shows them all, with their covers.

Know a good one? The list is [`library.toml`](https://github.com/jeroenjanssens/tomes/blob/main/library.toml): add it there (see [Adding a book](https://github.com/jeroenjanssens/tomes/blob/main/CONTRIBUTING.md#adding-a-book)), or [open an issue](https://github.com/jeroenjanssens/tomes/issues).

tomes has a copy of the list built in, and fetches the latest one from `https://tomes.jeroenjanssens.com/library.toml` at most once a week (with `cache_days`), so new books show up without a new release. That request sends nothing about you. `library_url = ""` in the configuration turns it off.

### Your own list

Put books of your own (private ones, books on your computer) in a `library.toml` next to your `config.toml`:

``` toml
[[book]]
title = "My Thesis"
authors = ["Me"]
url = "~/thesis/_book"

[[book]]
title = "The Team Handbook"
authors = ["Our Team"]
url = "https://handbook.example.com/"

[[feed]]
title = "Julia Evans"
url = "https://jvns.ca/atom.xml"
```

Books appear under "Your books" in the library, and feeds (see [Feeds](#feeds)) under "Feeds". `tomes config --check` says what's wrong with the file, if anything.

## Books on the web

tomes downloads a page when you open it, and the rest of the book in the background (for searching). Everything it downloads is kept in your cache folder, so a book you've read opens without the internet too.
