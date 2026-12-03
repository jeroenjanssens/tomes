![Logo](assets/logo.svg) ![Logo](assets/logo-dark.svg)

tomes

Read books in your terminal: Quarto, bookdown, Jupyter Book, mdBook, EPUB, GNU manuals, and man pages

**tomes reads books made with [Quarto](https://quarto.org), [bookdown](https://bookdown.org), [Jupyter Book](https://jupyterbook.org), and [mdBook](https://rust-lang.github.io/mdBook/), EPUBs, the GNU manuals, and man pages in your terminal.** Code and terminal output keep their colors. Search the whole book, follow links and footnotes, copy code, and run it in a terminal next to the book.

``` bash
uvx tomes https://r4ds.hadley.nz/
```

[Download the recording](demos/hero.cast) (asciicast) and play it with `asciinema play hero.cast`.

### Why read a book in the terminal?

When a book is about code, the terminal is where the code runs. With tomes the book is right there: copy a command with `yc`, or send it to a tmux pane or to a terminal inside the reader with `s`. Everything is one key away, and Vim users feel at home. It starts in milliseconds, works offline once it has read a book, and also works over SSH.

### What it does

- **Colors as on the website.** Code keeps its syntax colors, and the output of terminal sessions made with [quarto-term](https://quarto-term.jeroenjanssens.com) keeps its colors. Use your terminal's palette, the book's, or one of 29 color schemes, in light or dark.
- **Your style.** Change what any element looks like, or start from a preset like `minimal`, `classic`, or `boxed`. See [Styling](user-guide/styling.md).
- **Getting around.** The outline follows you as you read. Fold sections, jump back with `Ctrl-o`, set marks and bookmarks.
- **Search.** `/` on the page, `Ctrl-p` in the whole book, straight to the line.
- **Links, cross-references, and footnotes** work, and `K` shows them in a popup.
- **Images** with the Kitty, iTerm2, or Sixel protocol, and colored blocks everywhere else. **Tables** fit the width or scroll sideways.
- **Math** drawn as images where the terminal shows them, and as Unicode everywhere else.
- **A library.** `Space o` shows your books, with how far you are, and [free books](books/index.md) like *R for Data Science*, *Mastering Shiny*, *Think Python*, and *The Rust Programming Language*, as a list or as covers. Books on your computer work too.
- **More to read**: EPUBs (`tomes book.epub`), the GNU manuals, and man pages (`tomes man jq`). `Space /` searches all your books at once.
- **On the command line**, too: `cat`, `toc`, `search`, and `commands`.

### Install

``` bash
uv tool install tomes      # or: pipx install tomes, cargo install tomes
```

Or download a binary from the [releases](https://github.com/jeroenjanssens/tomes/releases). See [Installation](user-guide/installation.md).

### One book, built in

tomes is also a Rust library: build a book into a program of its own, which opens it right away, also offline. [dsatcl](https://pypi.org/project/dsatcl/) does that for *Data Science at the Command Line*:

``` bash
uvx dsatcl
```
