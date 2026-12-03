# tomes: read online books in your terminal

```console
$ uvx tomes https://r4ds.hadley.nz/
```

`tomes` reads books made with [Quarto](https://quarto.org),
[bookdown](https://bookdown.org), [Jupyter Book](https://jupyterbook.org),
and [mdBook](https://rust-lang.github.io/mdBook/) in your terminal, from the
web or from a directory with their output; and EPUBs, the GNU manuals, and
man pages. Without a book, it opens the one you read last, or the library:
free books to pick from (R for Data Science, Python for Data Analysis,
Mastering Shiny, Think Python, The Rust Programming Language, the Bash
manual, …).
Install it with `uv tool install tomes` (or `pipx install tomes`,
`cargo install tomes`, or a binary from the
[releases](https://github.com/jeroenjanssens/tomes/releases)).

The website, https://tomes.jeroenjanssens.com, shows it at work.

For readers of *Data Science at the Command Line* there's
[`dsatcl`](https://pypi.org/project/dsatcl/): the same reader with that book
built in, so `uvx dsatcl` opens it right away, also offline.

## What it does

- **Colors as on the website.** Code keeps its syntax colors, and the output
  of terminal sessions (made with quarto-term) keeps its colors. By default it
  uses your terminal's palette; `Space c` switches to the book's palette, and
  `Space l` switches between its light and dark colors. Code blocks have a
  background, or also a rounded border (`Space k`).
- **Color schemes and styles.** The 29 color schemes of quarto-term
  (`Space C`), and a style for every element (`[style]` in `config.toml`),
  with presets like `minimal`, `classic`, `boxed`, and `ascii` (`Space S`).
- **More to read.** EPUBs (`tomes book.epub`): free ebooks, DRM-free books
  you bought, and the EPUBs that Quarto and bookdown make. The GNU manuals
  (Bash, Coreutils, Gawk, Make, …). Man pages (`tomes man jq`, `gm` on a
  command): `SEE ALSO` links open the other page.
- **A library.** `Space o` shows your books (with how far you are) and a
  list of free books, which you can filter by topic, format, and language;
  `/` and a URL or a path opens any other book. Every book remembers where
  you were.
- **Hidden lines.** mdBook's hidden lines stay hidden until `za`, and `yc`
  copies them too, so the code runs.
- **Copy code.** `yc` copies the commands of the block at the cursor (without
  prompts and ➊ markers), `Y` shows labels for every block on screen. Click
  `⧉ copy` with the mouse.
- **Follow along.** `s` sends the commands to another tmux pane, or to a
  terminal inside the reader (`Space t`). `S` also runs them.
- **Outline.** `Space e` shows the chapters and the sections of the current
  chapter, and follows you as you read.
- **Search.** `/` searches the page; `Ctrl-p` searches the whole book and
  jumps to the exact line; `Space /` searches all your books. Prefixes narrow
  it down: `#` headings, `$` commands, `!` figures, `^` footnotes.
- **Links, cross-references, and footnotes.** `Enter` follows a link, `f`
  shows labels for every link on screen, `K` shows a footnote or reference in a
  popup, `Ctrl-o` goes back.
- **Images** with the Kitty, iTerm2, or Sixel protocol, or with colored
  blocks in any other terminal. `Enter` on a figure shows it full screen.
- **Math**, drawn with MathJax in terminals that show images, and as Unicode
  everywhere else (∑ᵢ₌₁ⁿ xᵢ, α ≤ β).
- **Tables** that fit the width, and scroll sideways when they don't.
- **Folding.** `za` folds a section, a callout, or long output.
- **Vim keys**, and the mouse when you want it (`Space m` turns it off).
  Press `?` for all keys.

## On the command line

```console
$ tomes ./_book                     # read a book on your computer
$ tomes https://r4ds.hadley.nz/     # read one on the web
$ tomes -b ./_book toc              # the outline
$ tomes -b ./_book cat 3 | less -R  # print chapter 3
$ tomes -b ./_book commands 3       # every command of chapter 3
$ tomes -b ./_book search join      # search the book
```

tomes finds out how a book is made: Quarto, bookdown (GitBook and
`bs4_book`), Jupyter Book 1, or mdBook. Any other page is read as a single
page.

## Configuration

`tomes config --init` writes an example to `~/.config/tomes/config.toml`.
Where you were, your bookmarks, and your choices (colors, light or dark, the
mouse) are saved in `~/.local/state/tomes/state.json`. (`dsatcl` uses
`~/.config/dsatcl` and `~/.local/state/dsatcl`.)

## Your own book in a program

`tomes` is also a library: build your book into a program of its own, which
opens it right away and works offline. Give `tomes::main` a `Profile` with a
`Companion` (the files of the rendered book, e.g. from `rust-embed`, and
where the book is on the web). See the documentation of the `tomes` crate, and
[dsatcl](https://github.com/jeroenjanssens/data-science-at-the-command-line/tree/main/dsatcl)
for a complete example.

## Development

| File | What |
|---|---|
| `quarto.rs` | Quarto's HTML (and quarto-term's) → the document model |
| `model.rs` | The document model |
| `layout.rs` | Wraps a page to a width: lines, links, folds, tables |
| `theme.rs` | Terminal and book colors, light and dark |
| `app.rs` | State, keys, navigation, actions |
| `ui.rs` | Drawing |
| `search.rs` | Searching the whole book |
| `images.rs` | Image protocols (via ratatui-image) |
| `termpane.rs` | The embedded terminal and tmux |
| `book.rs`, `source.rs` | Where a book comes from: built in, a directory, a URL |
| `library.rs` | The list of free books |
| `cli.rs` | The command line, and `Profile`/`Companion` |

```console
$ cargo run --release -- https://r4ds.hadley.nz/
$ cargo test
$ uvx maturin build --release          # a wheel in target/wheels
```

The website is in `docs/` (Great Docs, with quarto-term for the terminal
captures): `docs/build.sh` builds it into `docs/_site`, which is committed and
published by `.github/workflows/docs.yml`, and `docs/record-demos.sh` records
the demo on its homepage.

`TOMES_NO_QUERY=1` makes tomes ask the terminal nothing at startup (for
terminals that don't answer); `TOMES_TIMING=1` prints how long the first frame
took.

Releases: bump the version in `Cargo.toml`, add it to `CHANGELOG.md`, and push
a tag `vX.Y.Z`. `.github/workflows/release.yml` builds the wheels for every
platform, tests them, publishes them to PyPI and crates.io, and makes a GitHub
release with the binaries.

The code is MIT licensed.
