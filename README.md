# tomes: read books in your terminal

<!-- Made from docs/index.qmd by docs/build.sh: change that, not this. -->

**tomes reads books made with [Quarto](https://quarto.org),
[bookdown](https://bookdown.org), [Jupyter
Book](https://jupyterbook.org),
[mdBook](https://rust-lang.github.io/mdBook/), Sphinx, MkDocs, and
pkgdown, EPUBs, man pages and the GNU manuals, Wikipedia, arXiv, feeds,
and Hacker News in your terminal.** Code and terminal output keep their
colors. Search the whole book, follow links and footnotes, copy code,
and run it in a terminal next to the book.

``` bash
uvx tomes https://r4ds.hadley.nz/
```

The [website](https://tomes.jeroenjanssens.com) shows it at work.

## Why read a book in the terminal?

When a book is about code, the terminal is where the code runs. With
tomes the book is right there: copy a command with `yc`, or send it to a
tmux pane or to a terminal inside the reader with `s`. Everything is one
key away, and Vim users feel at home. It starts in milliseconds, works
offline once it has read a book, and also works over SSH.

## What it does

- **Colors as on the website.** Code keeps its syntax colors, and the
  output of terminal sessions made with
  [quarto-term](https://quarto-term.jeroenjanssens.com) keeps its
  colors. Use your terminal’s palette (the default), the book’s
  (`Space c`), or one of 29 color schemes (`Space C`), in light or dark
  (`Space l`). Code blocks have a background, or also a rounded border
  (`Space k`).
- **Your style.** Change what any element looks like (`[style]` in
  `config.toml`), or start from a preset like `minimal`, `classic`,
  `boxed`, or `ascii` (`Space S`). See
  [Styling](https://tomes.jeroenjanssens.com/user-guide/styling.html).
- **A library.** `Space o` or `g 2` opens the library: your books with
  how far you are, and [free
  books](https://tomes.jeroenjanssens.com/books/) like *R for Data
  Science*, *Mastering Shiny*, *Think Python*, *The Rust Programming
  Language*, and the Bash manual. A sidebar lists sections (Continue
  reading; Yours: Books, Feeds, Reference, Web; Discover: Free books,
  Ebook catalogs, API docs) with counts. `●`/`◐`/`○` marks show offline
  availability; `o` filters to what’s offline; `s` sorts. `O` downloads
  a web book for offline use; `D` removes a download. Every book
  remembers where you were. `g 1` opens the welcome page; `g 4` the
  Explore tab (new books and today’s stories); `g 5` the Help tab.
- **More to read.** EPUBs (`tomes book.epub`), also from Project
  Gutenberg and Standard Ebooks, searched from the library. Package
  documentation made with pkgdown, Quarto websites, Great Docs, Sphinx,
  and MkDocs (Python’s, and most libraries’); a repo’s docs
  (`tomes github.com/user/repo`). The man pages, tldr pages, and info
  manuals on your computer, each as one book (`tomes man`, `gm` on a
  command), and a command’s `--help` (`tomes help rg`). API docs from
  DevDocs (`tomes docs python open`, or `gK` on a word). Wikipedia
  (`tomes wikipedia Rust`) and arXiv papers with their math
  (`tomes arxiv 2401.04088`). Feeds, and Hacker News, Lobsters, and
  Slashdot with their comments (`tomes hn`). Any other web article, in
  reader mode.
- **Getting around.** A tab bar at the top shows where you are. The
  outline (`Space e`) follows you as you read; it can also show figures,
  tables, code blocks, callouts, equations, and functions
  (`[outline] show`), each with an icon. When a heading scrolls off, it
  stays as a dim breadcrumb at the top. Fold sections, callouts, and
  long output with `za`; jump back with `Ctrl-o`; set marks and
  bookmarks. The status line says how long the rest takes to read, and
  `Space a` reads it aloud.
- **Focus and Zen mode.** `Space z` hides the tab bar, status line,
  outline, and scrollbar and centers the text. Focus
  (`focus = "paragraph"`) dims everything outside the cursor’s block so
  the text you are reading stands out. Six cursor looks (`cursor = …`,
  `Space u c`): a line, a whole block, a sentence, bold text, a margin
  mark, or none. `(` and `)` move by sentence; `y p` and `y s` copy the
  paragraph or sentence.
- **Highlights and notes.** `v` selects lines, `h` highlights them, `n`
  adds a note; `tomes notes` gives them as Markdown, for Obsidian, or
  for Readwise, and `tomes review` brings a few back to read again.
- **Search.** `/` on the page, `Ctrl-p` in the whole book, `Space /` in
  all your books, straight to the line. Prefixes narrow it down: `#`
  headings, `$` code, `!` figures, `^` footnotes; `>` finds a command
  instead.
- **Links, cross-references, and footnotes** work: `Enter` follows a
  link, `f` shows labels for every link on screen, and `K` shows a
  footnote or a reference in a popup.
- **Copy code and follow along.** `yc` copies the commands of the block
  at the cursor (without prompts and ➊ markers), `Y` shows labels for
  every block on screen, and so does `⧉ copy` with the mouse. `s` sends
  the commands to another tmux pane, or to a terminal inside the reader
  (`Space t`); `S` also runs them. mdBook’s hidden lines stay hidden
  until `za`, and `yc` copies them too, so the code runs.
- **Images** with the Kitty, iTerm2, or Sixel protocol, and colored
  blocks everywhere else; `Enter` on a figure shows it full screen.
  **Tables** fit the width or scroll sideways.
- **Math** drawn as images where the terminal shows them, and as Unicode
  everywhere else (∑ᵢ₌₁ⁿ xᵢ, α ≤ β).
- **Vim keys**, and the mouse when you want it (`Space m` turns it off).
  Press `?` for every command (type to find one); change any key in
  `config.toml`.

## Install

``` bash
uv tool install tomes      # or: pipx install tomes, cargo install tomes
```

Or download a binary from the
[releases](https://github.com/jeroenjanssens/tomes/releases). See
[Installation](https://tomes.jeroenjanssens.com/user-guide/installation.html).

## On the command line

``` bash
tomes                            # read where you left off, or open the library
tomes https://r4ds.hadley.nz/    # a book on the web
tomes ./_book                    # a book on your computer
tomes book.epub                  # an EPUB
tomes man jq                     # a man page
tomes tldr tar                   # a tldr page: the common uses of tar
tomes https://jvns.ca/atom.xml   # a feed
tomes github.com/BurntSushi/ripgrep   # a repo's README and docs
tomes -b ./_book toc             # the outline
tomes -b ./_book cat 3 | less -R # print chapter 3
tomes -b ./_book commands 3      # every command of chapter 3
tomes -b ./_book search join     # search the book
tomes search --all 'left join'   # search all your books
```

tomes finds out how a book is made: Quarto, bookdown (GitBook and
`bs4_book`), Jupyter Book 1, mdBook, Sphinx, MkDocs, or Texinfo. Any
other web page, like a blog post, is read in reader mode: just the
article. See [the command
line](https://tomes.jeroenjanssens.com/user-guide/command-line.html) and
[Supported
formats](https://tomes.jeroenjanssens.com/user-guide/formats.html).

## Configuration

`tomes config --init` writes an example to
`~/.config/tomes/config.toml`, and `tomes config --check` says what’s
wrong with it. Where you were, your bookmarks, and your choices (colors,
schemes, the style, light or dark, the mouse) are saved in
`~/.local/state/tomes/state.json`. See
[Configuration](https://tomes.jeroenjanssens.com/user-guide/configuration.html).

## One book, built in

tomes is also a Rust library: build a book into a program of its own,
which opens it right away, also offline.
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
