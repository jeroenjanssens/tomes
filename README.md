# tomes: a terminal reader for books, articles, and docs

<!-- Made from docs/index.qmd by docs/build.sh: change that, not this. -->

A terminal reader for books, articles, and docs: books made with
[Quarto](https://quarto.org), [bookdown](https://bookdown.org), [Jupyter
Book](https://jupyterbook.org), and
[mdBook](https://rust-lang.github.io/mdBook/), documentation sites,
EPUBs, man pages, Wikipedia, arXiv, and feeds. Code keeps its colors,
and you can copy or run it in a terminal next to the book.

``` bash
uvx tomes https://r4ds.hadley.nz/
```

The [website](https://tomes.jeroenjanssens.com) shows it at work.

## Why read a book in the terminal?

When a book is about code, the terminal is where you run that code. With
tomes, the book is next to it: copy a command with `yc`, send it to a
tmux pane with `s`. tomes starts at once, works offline once it has read
a book, and runs over SSH.

## What it reads

- Books on the web or on your computer made with Quarto, bookdown,
  Jupyter Book, and mdBook; documentation sites made with Sphinx,
  MkDocs, pkgdown, and Great Docs; a GitHub repository’s README and
  docs.
- Man pages, tldr pages, info manuals, a command’s `--help`, EPUBs, and
  Markdown files.
- Wikipedia, arXiv papers, feeds, and Hacker News, Lobsters, and
  Slashdot with their comments. Any other web page is read as an
  article.
- API docs from [DevDocs](https://devdocs.io).

A link to something tomes reads opens in tomes; other links open in your
browser. See [Supported
formats](https://tomes.jeroenjanssens.com/user-guide/formats.html).

## Reading

Code keeps its syntax colors. Terminal output made with
[quarto-term](https://quarto-term.jeroenjanssens.com) keeps its own
colors too. Images and math are drawn as images in Kitty, iTerm2, and
Sixel terminals, and otherwise as Unicode or colored blocks. Wide tables
and code scroll sideways.

The outline (`Space e`) shows the chapters and sections you’re in, and
can also list figures, tables, code blocks, callouts, and equations.
`Ctrl-p` searches the book; `Space /` searches all your books. Links,
cross-references, and footnotes work: `Enter` follows a link, `f` labels
every link on screen, `K` shows a footnote in a popup.

Zen mode (`Space z`) shows only the text, with the paragraph you’re
reading in focus.

See [Moving
around](https://tomes.jeroenjanssens.com/user-guide/moving-around.html),
[Searching](https://tomes.jeroenjanssens.com/user-guide/searching.html),
and [The
outline](https://tomes.jeroenjanssens.com/user-guide/outline.html).

## Following along with code

`yc` copies the commands of the code block at the cursor, without
prompts. `s` sends them to a tmux pane or to a terminal inside tomes
(`Space t`), and `S` runs them too. `⧉ copy` and `▶ send` do the same
with the mouse. See [Copying
code](https://tomes.jeroenjanssens.com/user-guide/copying.html).

## Your library

`Space o` opens the library: the books you’re reading, with how far you
are; your feeds, reference (man pages, API docs), and web pages; and
free books and ebook catalogs to discover. `●` marks what you can read
offline; `O` downloads a book to keep. Every book remembers where you
were.

## Notes and highlights

`v` selects lines, `h` highlights them, `n` adds a note. `tomes notes`
writes them as Markdown (also for Obsidian or Readwise). `tomes review`
brings a few back to read again.

## Make it yours

The keys are Vim’s; `?` lists every command. Any key can be changed in
`[keys]`. Change what any element looks like, or start from a preset
(`Space S`). `tomes config --init` writes an example to
`~/.config/tomes/config.toml`, and `tomes config --check` checks it. See
[Configuration](https://tomes.jeroenjanssens.com/user-guide/configuration.html)
and [Styling](https://tomes.jeroenjanssens.com/user-guide/styling.html).

## Install

``` bash
uv tool install tomes      # or: pipx install tomes, cargo install tomes
```

Or download a binary from the
[releases](https://github.com/jeroenjanssens/tomes/releases). See
[Installation](https://tomes.jeroenjanssens.com/user-guide/installation.html).

## On the command line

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

See [the command
line](https://tomes.jeroenjanssens.com/user-guide/command-line.html).

## One book, built in

tomes is also a Rust library: build a book into a program of its own,
which opens it at once, also offline.
[dsatcl](https://pypi.org/project/dsatcl/) does that for *Data Science
at the Command Line*:

``` bash
uvx dsatcl
```

Give `tomes::main` a `Profile` with a `Companion`: the files of the
rendered book (from `rust-embed`, for example) and where the book is on
the web. See the documentation of the `tomes` crate, and
[dsatcl](https://github.com/jeroenjanssens/data-science-at-the-command-line/tree/main/dsatcl)
for a complete example.

## Contributing

Bug reports, ideas, books for the library, and pull requests are welcome
on [GitHub](https://github.com/jeroenjanssens/tomes). How to build and
test tomes, and how to add a book, is in
[CONTRIBUTING.md](https://github.com/jeroenjanssens/tomes/blob/main/CONTRIBUTING.md).
The code is MIT licensed.
