# The library

The library lists the books you've read, your feeds, reference docs, and free books to discover. `Space o` opens it, also while you read. `tomes library` opens it from the command line; `start = "library"` in your configuration opens it on every launch.

## The tab bar

A one-line bar at the top shows five tabs:

| Tab         | What                                  |
|-------------|---------------------------------------|
| `⌂ Start`   | The welcome page                      |
| `▤ Library` | Your books, feeds, and reference docs |
| `● <title>` | The book you are reading              |
| `✦ Explore` | Things to read that you haven't yet   |
| `? Help`    | Key bindings and commands             |

Click a tab to switch, or press `g 1`-`g 5` or `Alt-1`-`Alt-5`. The bar shows when the terminal has at least 24 lines. Set `tabs = "always"` or `tabs = "never"` in your configuration to override.

Each tab remembers where you were: Library remembers its section and selection; the reading tab remembers your page and position.

### The welcome page

The Start tab opens the welcome page: the keys to know, links to try, and where your config file is. `:welcome` or `g w` opens it any time. `start = "welcome"` in your configuration opens it on every launch.

tomes

``` term-output
tomes "$TOMES_DOCS_ROOT/tests/fixtures/quarto-book/_book"
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book                    │                                                                         
  Preface                        │ Fixture Book
▸ Part One                     2 │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
                                 │
                                 │ Preface
                                 │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
                                 │
                                 │ This is a fixture with a footnote¹ and a link to 1  Tables.
                                 │
                                 │ ────────────────────
                                 │ Footnotes
                                 │
                                 │ 1. The footnote text, with code.
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
 Welcome! Press ? for every command, Space E for the outline,… ▶ terminal  term  1 min · 2 min left  1/3  All 
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 tomes                           │                                                                           █
▾ tomes                          │ tomes · a terminal reader for books, articles, and docs                   █
├─  Continue                     │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  █
├─  Keys to know                 │                                                                           █
╰─  Try                          │ Continue                                                                  █
                                 │ ────────                                                                  █
                                 │                                                                           █
                                 │ • Fixture Book                                                            █
                                 │                                                                           █
                                 │ Keys to know                                                              █
                                 │ ────────────                                                              █
                                 │                                                                           █
                                 │ ┌──────────────┬───────────────────────────────────────────┐              █
                                 │ │ Space (wait) │ every key that follows it, as you type    │              █
                                 │ │ Space E      │ the outline                               │              █
                                 │ │ Space o      │ the library: your books, free books       │              █
                                 │ │ Ctrl-p       │ search the book, your library, or the web │              █
                                 │ │ ?            │ every key on one page                     │              █
                                 │ │ Backspace    │ back                                      │              █
                                 │ └──────────────┴───────────────────────────────────────────┘              █
                                 │                                                                           █
                                 │ Try                                                                       │
                                 │ ───                                                                       │
                                 │                                                                           │
                                 │ • Hacker News -- stories and discussions                                   │
                                 │ • man ls -- man page for ls                                                │
                                 │ • tldr tar -- common uses of tar                                           │
                                 │ • Wikipedia: Unix -- Wikipedia article                                     │
 tomes · Space o opens the library                                     ▶ terminal  term  1 min left  1/1  Top 
```

### Explore

The Explore tab shows things to read that you haven't opened yet: a few free books from the curated list, today's top stories from Hacker News and Lobsters (fetched in the background), Wikipedia's random and featured article, and your feeds with unread items. Each is a link. Only sections for sources that are on appear; the tab opens at once and fills in as content arrives.

### Help

The Help tab shows every key binding, by group. The outline lists the groups so you can jump to one; search works on it. At the bottom is a link to the user guide.

## The two columns

The library has two columns. The left sidebar lists sections with their item counts; the right shows the books for the selected section.

`←`/`h` and `→`/`l` move focus between sidebar and list; `↑`/`↓` and `j`/`k` move within the focused column. `Tab` goes to the next section (`Shift-Tab` back); `Enter` in the sidebar moves focus to the list. On a narrow terminal (below about 80 columns) the sidebar is hidden; press `h` or `←` to show it as an overlay.

## Sections

### Yours

**Continue reading** appears above Books when you're in the middle of one or more books.

**Books** shows the books you've opened, newest first, with how far you are (`ch. 5 of 29`) and a `✓` when you've reached the last chapter. It also includes books in your own list and books in the cache.

**Feeds** lists your RSS and Atom feeds with how many items you haven't read, plus "All unread" and "Starred" at the top. See [Web reading: feeds](web.md#feeds).

**Reference** shows man pages, tldr pages, info manuals (see [Local docs](local.md)), the API docs you've downloaded (see [api-docs.qmd](api-docs.md)), and the package documentation sites you've opened. Each shows its kind (e.g. `pkgdown`, `Sphinx`) as a label.

**Web** shows Wikipedia articles, arXiv papers, GitHub pages you've opened, and the three built-in news sites (Hacker News, Lobsters, Slashdot) -- always visible here even before you open one.

### Discover

**Free books** is the curated list: good books that are free to read online, from R and Python to Rust, statistics, and the command line, plus the GNU manuals. The [Books](../books/index.md) page shows them all with their covers. Type a title or author after `/` and press `Enter` when nothing in the list matches (or `S` when something does) to also search Project Gutenberg and Standard Ebooks.

**Ebook catalogs** shows search results from Project Gutenberg and Standard Ebooks. `Enter` on one downloads its EPUB into the cache and opens it.

**API docs** shows API documentation from DevDocs. See [api-docs.qmd](api-docs.md).

## Keys in the library

| Key | What |
|----|----|
| `j` `k` | Move down, up |
| `Enter` | Open the selected book; in the sidebar, move focus to the list |
| `g x` | Open the selected book in the browser |
| `o` | Show only books you can read offline (`●`) |
| `s` | Cycle sort: by when you last read it, by title, by progress |
| `/` | Filter by title, author, publisher, or topic as you type |
| `t` | Pick a topic to filter by |
| `F` | Pick a format to filter by |
| `L` | Pick a language to filter by |
| `Esc` | Clear filters |
| `O` | Download a web book for offline use |
| `D` | On a fully downloaded book: remove the download (asks first) |
| `d` | Remove a book from your list (where you were in it stays in state) |
| `v` | Switch between the list and a grid of covers |
| `Tab` / `Shift-Tab` | Next / previous section |

Before each item, a mark shows whether you can read it offline: `●` yes (the book is local or fully downloaded), `◐` partly (some pages are in the cache), `○` no.

The grid (`v`) shows cover images. A book without a cover gets one in a color of its own. `cover_width = 20` in your configuration sets the width of a cover in columns.

## Your own list

Put books of your own (private ones, local books) in a `library.toml` next to your `config.toml`:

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

Books appear under "Books" in the library; feeds (see [Feeds](web.md#feeds)) appear under "Feeds". `tomes config --check` says what's wrong with the file, if anything.

## The curated list

tomes has the curated list built in and fetches the latest one from `https://tomes.jeroenjanssens.com/library.toml` at most once every `cache_days` (7 days by default), so new books show up without a new release. That request sends nothing about you. Set `library_url = ""` in your configuration to turn it off.

Know a good free book? The list is [`library.toml`](https://github.com/jeroenjanssens/tomes/blob/main/library.toml) in the repository: add it there, or [open an issue](https://github.com/jeroenjanssens/tomes/issues).
