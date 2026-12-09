# Frequently asked questions

Something that doesn't work, like images or copying, is in [Troubleshooting](troubleshooting.md).

## Why not a Neovim plugin?

tomes is for anyone with a terminal, not only people who use Neovim. `uvx tomes` works on a fresh computer, with no editor and no configuration, and the keys are Vim's by default.

A book isn't a text file. It has chapters, an outline, images and math, terminal output in its own colors, tables that scroll sideways, footnotes in popups, and right-to-left text. An editor shows lines of text you can change; a reader has to lay out a document, and do it again whenever the window changes size. tomes is built around that layout, not around an editor's buffer.

tomes also does things that aren't about text at all: it fetches books and keeps them for offline reading, keeps a library, and reads feeds and discussions. And a book can be built into a program of its own, as `uvx dsatcl` is. That needs a program, not a plugin.

If you live in Neovim, you can still have both. Run tomes in a terminal inside Neovim (`:terminal tomes`), or beside it in a tmux pane, and send commands from the book with `s`. The command line (`tomes -b BOOK toc`, `cat`, `search`) also gives a plugin something to build on, if someone wants to write one.

## Which books can it read?

Books made with Quarto, bookdown, Jupyter Book, and mdBook, on the web or on your computer; documentation made with Sphinx, MkDocs, pkgdown, Quarto, and Great Docs; EPUBs; man pages, tldr pages, and info manuals; Wikipedia, arXiv, feeds, and Hacker News. Any other web page is read as an article. See [Supported formats](formats.md).

## Can I read without a connection?

Yes. A book from the web is kept in the cache once you've read it, so it opens again without a connection. The cache can be emptied, though (by you, or by your system when the disk is full). To keep a whole book, with its images, press `O` in the library or type `:download` while you read; a download stays until you remove it (`D` in the library). See [Downloads](configuration.md#downloads).

## Does tomes send anything about me?

No. It fetches what you open, and a few things in the background: the list of free books from this website (at most once a week; `library_url = ""` turns that off), your feeds when you open the library, the list of DevDocs' API docs when you look at it, and today's stories when you open Explore. There's no analytics and no update check. `[sources]` turns off what you don't use.

## Where does tomes keep its files?

| What | Where |
|----|----|
| Your settings | `~/.config/tomes/config.toml` |
| Where you are in each book, your bookmarks, notes, and choices | `~/.local/state/tomes/state.json` |
| The cache (books you've read, images) | `~/Library/Caches/tomes` on macOS, `~/.cache/tomes` on Linux |
| Downloads (books you keep, API docs, EPUBs) | `~/Library/Application Support/tomes` on macOS, `~/.local/share/tomes` on Linux |

Set `TOMES_HOME` to keep them all in one directory instead. `tomes cache` says how much space the cache and the downloads take.

## I don't use Vim. Can I still use tomes?

Yes. The arrow keys, Page Up and Page Down, Home and End, Backspace, and the mouse work as you'd expect, and `?` lists every command. `keys_preset = "less"` gives you the keys of `less` (Space for the next page, `b` back). Any key can be changed in `[keys]`. See [Configuration](configuration.md).

## Can I change the leader key?

Yes: `leader = ","` in `[keys]`. It's Space by default, and `,` with the `less` preset.

## Does it work over SSH?

Yes, tomes runs wherever the terminal is. To copy to the clipboard of the computer you're sitting at, set `clipboard = "osc52"`; most terminals pass that on.

## Does it work on Windows?

There's a Windows build in the [releases](https://github.com/jeroenjanssens/tomes/releases), and `uv tool install tomes` installs it. It's tested less than on macOS and Linux, and sending code to a tmux pane needs tmux, which Windows doesn't have.

## Why is the download 8 MB?

tomes brings what it needs with it: an HTTP client, an HTML parser, syntax highlighting for many languages, image decoding, EPUB support, and Unicode's tables for right-to-left text. Nothing else needs to be installed. On disk it takes about 17 MB.

## Can I build a book into a program of its own?

Yes. tomes is also a Rust library, and [dsatcl](https://pypi.org/project/dsatcl/) does this for *Data Science at the Command Line*: `uvx dsatcl` opens that book at once, also offline. See [the homepage](../index.md#one-book-built-in).

## How do I get a book into the list of free books?

Open an issue or a pull request on [GitHub](https://github.com/jeroenjanssens/tomes); how to add a book is in [CONTRIBUTING.md](https://github.com/jeroenjanssens/tomes/blob/main/CONTRIBUTING.md). A book that's free to read online and made with one of the formats above is a good fit.
