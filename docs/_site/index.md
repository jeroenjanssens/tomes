![Logo](assets/logo.png)

tomes

A terminal reader for books, articles, and docs: Quarto, bookdown, Jupyter Book, mdBook, Sphinx, MkDocs, pkgdown, EPUB, man pages, Wikipedia, arXiv, and feeds

**tomes is a terminal reader for books, articles, and docs:** books made with [Quarto](https://quarto.org), [bookdown](https://bookdown.org), [Jupyter Book](https://jupyterbook.org), and [mdBook](https://rust-lang.github.io/mdBook/), documentation sites, EPUBs, man pages, Wikipedia, arXiv, and feeds. Code keeps its colors, and you can copy it or run it in a terminal next to the book.

``` bash
uvx tomes https://r4ds.hadley.nz/
```

[Download the recording](demos/hero.cast) (asciicast) and play it with `asciinema play hero.cast`.

### Why read a book in the terminal?

When a book is about code, the terminal is where you run that code. With tomes, the book is next to it: copy a command with `yc`, or send it to a tmux pane with `s`. tomes starts at once, works offline once it has read a book, and works over SSH.

### What it reads

- **Books on the web or on your computer** made with Quarto, bookdown, Jupyter Book, or mdBook. tomes recognizes the format and uses the book's own chapters and sections.
- **Documentation**: Sphinx, MkDocs, pkgdown, Quarto websites, and Great Docs sites (an R or Python package's docs, for example), and a GitHub repository's README and docs. API docs from [DevDocs](https://devdocs.io).
- **On your computer**: man pages, tldr pages, info manuals, a command's `--help`, EPUBs, and Markdown files.
- **The web**: Wikipedia, arXiv papers with their math, feeds, and Hacker News, Lobsters, and Slashdot with their comments. Any other web page is read as an article.

A link to something tomes reads opens in tomes; other links open in your browser. Arabic, Hebrew, and other right-to-left books read right to left. See [Supported formats](https://tomes.jeroenjanssens.com/user-guide/formats.html).

### Reading

- **Colors.** Code keeps its syntax colors, and terminal output made with [quarto-term](https://quarto-term.jeroenjanssens.com) keeps its own. Use your terminal's colors, the book's, or one of 29 color schemes, light or dark.
- **Images, math, and tables.** Images and math are drawn as images in terminals that can (kitty, iTerm2, Sixel), and otherwise as colored blocks and Unicode. Wide tables and code scroll sideways.
- **The outline** (`Space e`) shows the chapters and the sections you're in, and can also list figures, tables, code blocks, callouts, and equations.
- **Search** the page (`/`), the book (`Ctrl-p`), or all your books (`Space /`).
- **Links, cross-references, and footnotes** work: `Enter` follows a link, `f` labels every link on screen, and `K` shows a footnote in a popup.
- **Fold** sections, callouts, and long output with `za`. Go back with `Backspace` or `Ctrl-o`, set marks and bookmarks, and see how long the chapter takes to read.
- **Zen mode** (`Space z`) shows only the text and dims all but the paragraph you're reading.

### Following along with code

`yc` copies the commands of the code block at the cursor, without prompts. `s` sends them to another tmux pane or to a terminal inside tomes (`Space t`), and `S` also runs them. `⧉ copy` and `▶ send` do the same with the mouse. See [Following along](https://tomes.jeroenjanssens.com/user-guide/following-along.html).

### Your library

`Space o` opens the library: the books you're reading, with how far you are; your feeds, reference (man pages, API docs, package docs), and web pages; and [free books](https://tomes.jeroenjanssens.com/books/), ebook catalogs (Project Gutenberg, Standard Ebooks), and API docs to discover. `●` marks what you can read offline, and `O` downloads a book to keep. Every book remembers where you were.

The tabs at the top go to the welcome page, the library, the book you're reading, Explore (books to try, today's stories, new items in your feeds), and Help (every key). Press `g 1` to `g 5`, or click them.

### Notes and highlights

`v` selects lines, `h` highlights them, and `n` adds a note. `tomes notes` writes them as Markdown (also for Obsidian or Readwise), and `tomes review` brings a few back to read again.

### Make it yours

The keys are Vim's; `?` lists every command and key, and any key can be changed. The mouse works too (`Space u m` turns it off). Change what any element looks like, or start from a preset (`Space S`). Choose how the cursor looks: a line, the paragraph, the sentence, a mark in the margin, or none.

`tomes config --init` writes an example to `~/.config/tomes/config.toml`, and `tomes config --check` checks it. See [Configuration](https://tomes.jeroenjanssens.com/user-guide/configuration.html) and [Styling](https://tomes.jeroenjanssens.com/user-guide/styling.html).

### Install

``` bash
uv tool install tomes      # or: pipx install tomes, cargo install tomes
```

Or download a binary from the [releases](https://github.com/jeroenjanssens/tomes/releases). See [Installation](https://tomes.jeroenjanssens.com/user-guide/installation.html).

### On the command line

``` bash
tomes                            # where you left off, or the welcome page
tomes https://r4ds.hadley.nz/    # a book on the web
tomes ./_book                    # a book on your computer
tomes book.epub                  # an EPUB
tomes man jq                     # a man page
tomes docs python                # API docs from DevDocs
tomes wikipedia Rust             # a Wikipedia article
tomes hn                         # Hacker News, with the comments
tomes -b ./_book toc             # the outline
tomes -b ./_book cat 3 | less -R # print chapter 3
tomes search --all 'left join'   # search all your books
```

See [the command line](https://tomes.jeroenjanssens.com/user-guide/command-line.html).

### One book, built in

tomes is also a Rust library: build a book into a program of its own, which opens it at once, also offline. [dsatcl](https://pypi.org/project/dsatcl/) does that for *Data Science at the Command Line*:

``` bash
uvx dsatcl
```

Give `tomes::main` a `Profile` with a `Companion`: the files of the rendered book (from `rust-embed`, for example) and where the book is on the web. See the documentation of the `tomes` crate, and [dsatcl](https://github.com/jeroenjanssens/data-science-at-the-command-line/tree/main/dsatcl) for a complete example.

### Contributing

Bug reports, ideas, books for the library, and pull requests are welcome on [GitHub](https://github.com/jeroenjanssens/tomes). How to build and test tomes, and how to add a book, is in [CONTRIBUTING.md](https://github.com/jeroenjanssens/tomes/blob/main/CONTRIBUTING.md). The code is MIT licensed.
