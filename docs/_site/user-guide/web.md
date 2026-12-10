# Web reading

tomes reads several kinds of web content: Wikipedia articles, arXiv papers, GitHub repositories, RSS and Atom feeds, Hacker News, Lobsters, Slashdot, and web articles in reader mode. Each is a book: it has an outline, keeps your place, and works with the same keys.

## Wikipedia

``` bash
tomes wikipedia Rust programming language
tomes wikipedia fr:Paris                      # another language
tomes https://de.wikipedia.org/wiki/Berlin
```

An article reads like a page of a book: its sections are in the outline, the infobox is a table, and footnotes open with `K`. A link to another article opens it in tomes (`Ctrl-o` comes back), and `gx` opens it in the browser. A title that isn't an article's exact name goes to the first one Wikipedia finds; `:wikipedia TITLE` opens another one while you read. Articles you've read are in the cache for offline reading.

Infoboxes and large tables (more than 8 rows) start folded. `za` on the fold line opens them; `zR` opens everything.

## arXiv

``` bash
tomes arxiv 2401.04088
tomes https://arxiv.org/abs/2401.04088
```

A paper opens at its HTML version, when arXiv has one (most papers since December 2023): the sections in the outline, the math as math, figures, and the bibliography. Its abstract (with the authors, the date, and the categories) is the page before it, and the only one for a paper without an HTML version; it links to the PDF. `:arxiv NUMBER` opens one while you read.

## GitHub repos

``` bash
tomes github.com/BurntSushi/ripgrep
```

`tomes github.com/user/repo` reads a repo's docs as a book: the README first, then the other Markdown files at the top (the changelog last), then the ones in `docs/` (or `doc/`, `documentation/`, `guide/`), nested by folder. Links between them work, and images show. Everything is cached, so the repo opens offline later. Only public repos work.

## Feeds

RSS and Atom feeds and JSON Feeds read like a book: the outline lists the items, newest first, and `✓` marks the ones you've opened. An item's page is the text that the feed has of it, with who wrote it and when; `gf` fetches the full article from the web and shows it in reader mode (`gf` again goes back).

``` bash
tomes https://jvns.ca/atom.xml        # a feed, by its address
tomes feeds                           # your feeds, with what you haven't read
tomes feeds --import subscriptions.opml
```

Keep your feeds in your own `library.toml` (next to `config.toml`), and the library shows them under "Feeds" with how many items you haven't read. `tomes feeds --import FILE.opml` adds the feeds of an OPML file, which other feed readers export. `tomes feeds --export FILE.opml` (or `--export -` for stdout) writes your feeds as OPML with their tags as folders.

When you open a web page that has a feed linked in its `<head>`, tomes shows a toast "This site has a feed · :subscribe adds it". `:subscribe` adds that feed to your `library.toml`; `:subscribe URL` subscribes to any feed by URL. `d` in the Feeds section of the library removes a feed you added.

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

tomes fetches a feed again when it's more than an hour old; `gr` (or `:refresh`) does it now. `gR` refreshes all your feeds at once. It keeps items it has seen even after they drop out of the feed.

### Read and unread

`gu` marks the current item unread; `gU` marks the whole feed read (or unread again if everything is already read); `ga` marks all feeds read. `gh` toggles hiding read items in the feed.

The Feeds section has an "All unread" entry at the top. Opening it shows every unread item from all your feeds, newest first. `feeds:unread` opens it directly; `feeds:unread:TAG` shows only items from feeds tagged TAG.

### Starred items

`gs` on a feed item stars or unstars it. A "Starred" book appears at the top of the Feeds section. `feeds:starred` opens it directly.

### Feeds from a script

`url = "exec:~/bin/myfeed"` runs the script and uses its stdout as the feed (RSS, Atom, or JSON Feed). The output is cached like any fetched feed. A script runs only from a `[[feed]]` in your own `library.toml`, never from a link.

``` toml
[[feed]]
title = "My custom feed"
url = "exec:~/bin/myfeed --format=rss"
```

### Hiding items

`ignore = [...]` in a `[[feed]]` entry hides matching items. `[feeds] ignore = [...]` in `config.toml` applies to all feeds. Patterns: `title:word`, `author:name`, `link:domain`, or plain text (matches the title). Ignored items don't appear and don't count as unread.

### Attachments

If an item has attached files (a podcast episode, a PDF), they appear at the bottom of the item's page as links with their type and size. Enter opens the link, the same way any other link works.

## Hacker News, Slashdot, and Lobsters

``` bash
tomes hn                 # Hacker News, at the front page
tomes hn ask             # … at Ask HN (or: new, show)
tomes slashdot
tomes lobsters
tomes https://news.ycombinator.com/item?id=42   # one story
```

Hacker News is one book: the outline has the front page, New, Ask HN, and Show HN, with their stories below each. Slashdot and Lobsters read the same way. A story's page has its points or summary, a link to the article (`gf` reads it in reader mode), a link to the story on the site, and the threaded comments. All three are in the library under Web.

**Threads**: each comment is indented under its parent. The original poster's comments are highlighted. The outline shows the top-level comments with their reply counts, the path to the comment you're reading, and its direct replies.

**Folding**: `za` or a click on the author line folds or unfolds a comment and all its replies. `[-]` on the author line means it is open; `[+N]` shows how many comments are hidden. `zM` and `zR` fold and unfold the whole thread.

**Navigation**:

| Key  | What                       |
|------|----------------------------|
| `]n` | Next top-level comment     |
| `[n` | Previous top-level comment |
| `[p` | Parent comment             |
| `]r` | Root comment               |

In the outline, `l` or `→` on a comment opens its replies in the outline without going there; `h` or `←` closes them or goes to the parent.

The stories and comments are fetched again after ten minutes; `gr` fetches them now. `Ctrl-p` searches story titles and the comments of stories you've opened.

## Web articles

A web page that isn't a book, like a blog post or a news article, is read in reader mode: only the article, with its title, author, and date, and without the menus, sidebars, and footers. tomes follows a page that redirects to another address.

``` bash
tomes https://jvns.ca/blog/2023/08/03/behind--hello-world/
```
