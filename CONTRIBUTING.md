# Contributing to tomes

Bug reports, ideas, and pull requests are welcome at
<https://github.com/jeroenjanssens/tomes>.

```bash
cargo build --release
cargo test                     # all tests, against the books in tests/fixtures
cargo fmt && cargo clippy --all-targets
```

## How the code is laid out

| File | What |
|---|---|
| `src/formats/` | One module per format (`quarto`, `bookdown`, `jupyterbook`, `mdbook`, `sphinx` (also MkDocs), `epub`, `texinfo`, `man`, `markdown`, `feed`, `wikipedia`, `arxiv`, `generic`: reader mode), the shared HTML converter (`html.rs`), and code colors (`highlight.rs`) |
| `model.rs` | The document model |
| `layout.rs` | A page laid out at a width: lines, links, folds, tables, boxes |
| `style.rs`, `assets/style.toml`, `assets/styles/` | Styles: every element and property, the default, and the presets |
| `theme.rs`, `schemes.rs` | Colors: the terminal's, the book's, and the color schemes |
| `app.rs`, `keys.rs` | State, keys, navigation, actions |
| `ui.rs` | Drawing |
| `libpage.rs`, `library.rs`, `library.toml` | The library page and the list of books |
| `search.rs`, `libsearch.rs` | Searching a book, and all your books |
| `images.rs`, `mathjax.rs`, `unimath.rs` | Images and covers; math as images (MathJax in QuickJS) and as Unicode |
| `termpane.rs` | The terminal inside the reader, and tmux |
| `book.rs`, `source.rs`, `man.rs` | Where a book comes from: built in, a directory, a URL, an EPUB, man pages |
| `cli.rs`, `config.rs` | The command line (and `Profile`/`Companion`), the configuration and state |

```bash
cargo run --release -- https://r4ds.hadley.nz/
uvx maturin build --release          # a wheel in target/wheels
scripts/snapshot.sh /tmp/before      # every fixture page, to compare before and after a change
```

`TOMES_NO_QUERY=1` makes tomes ask the terminal nothing at startup (for
terminals that don't answer); `TOMES_TIMING=1` prints how long the first
frame took, and when the book was open; `TOMES_HOME` keeps the
configuration, state, and cache in one directory.

The reader starts at once: it opens the book on a thread, with a popup
that says what's loading. Keep it that way: nothing slow (downloading,
running a program, reading a whole book) before the first frame.

## End-to-end tests

`tests/e2e/` starts the binary in a pty, sends key presses, and checks
what appears on the screen. Each module covers one flow:

| Module | What it covers |
|---|---|
| `opening` | First frame, ESC while loading, error messages, start-up modes |
| `navigation` | Back and Forward between books and through the library |
| `outline` | Sidebar: open, `j`/`k`, Enter, `/` filter |
| `search` | `Ctrl-p`, typing, `Ctrl-r` scope cycling, library scope |
| `feeds` | Feeds tab, "All unread", `gU`/`gu`, `:subscribe` |
| `discussions` | HN comment threads: fold, `[p`/`]n`, outline |
| `sources` | Sources disabled: tab gone, command message |
| `which_key` | Leader key → panel after the delay |
| `sentinel` | `#[should_panic]` tests that verify the harness catches failures |

The harness:

- Each test gets its own `TOMES_HOME` via `TestHome::new`.  It is deleted
  when the test drops.
- `TOMES_NO_QUERY=1` suppresses terminal capability queries.
- `TOMES_TIMING=1` lets `quit_in_time()` check the first-frame time.
- `FixtureServer` serves `tests/fixtures/` over HTTP.  Its "slow" mode
  holds the response until the test calls `release()`.  Pass
  `TOMES_NO_QUERY=1` for tests that must not hit the network.
- Fixed network addresses (HN, Wikipedia) are answered from a pre-written
  cache in the test's `TOMES_HOME`, not from the real network.

**Timing notes.**  ESC (`\x1b`) followed by another key within crossterm's
~50 ms escape-sequence timeout is parsed as Alt-key, not as a standalone
ESC.  After pressing ESC, wait at least 200 ms before the next keypress.
The pattern used in the tests is `r.press(ESC); std::thread::sleep(Duration::from_millis(200));`.

## The website

The website is in `docs/` (Great Docs, with quarto-term for the terminal
captures). `docs/build.sh` builds it into `docs/_site`, which is committed
and published by `.github/workflows/docs.yml`; `docs/record-demos.sh`
records the demo on its homepage.

**`README.md` is made from the homepage**, `docs/index.qmd`: `docs/build.sh`
renders it to Markdown. Change the homepage, not the README.

## Releases

Bump the version in `Cargo.toml`, add it to `CHANGELOG.md`, and push a tag
`vX.Y.Z`. `.github/workflows/release.yml` builds the wheels for every
platform, tests them, publishes them to PyPI and crates.io, and makes a
GitHub release with the binaries.

## Adding a book

The library in tomes (`Space o`) lists good books that are free to read
online. The list is [`library.toml`](library.toml); tomes fetches the latest
version from the website once a week, so a new book shows up without a new
release.

### What makes a good entry

- **Free to read online**, in full: not a preview, and no login.
- **Made with a tool that tomes reads**: Quarto, bookdown, Jupyter Book,
  or mdBook (and later EPUB and Texinfo).
- **Reads well in tomes**: the outline is complete, and the text, code,
  and tables look right. Some books use their own HTML, which tomes may not
  understand yet; open an issue for those instead.
- **A cover** if the book has one: an image on the book's own site.

### The fields

```toml
[[book]]
title = "R for Data Science"      # required
edition = "2e"
authors = ["Hadley Wickham", "Mine Çetinkaya-Rundel", "Garrett Grolemund"]  # required
publisher = "O'Reilly"            # of the printed edition, if there is one
year = 2023                       # of that edition
url = "https://r4ds.hadley.nz/"   # required: the start page
format = "quarto"                 # quarto, bookdown, jupyter-book, mdbook, sphinx, mkdocs, epub, texinfo
topics = ["r", "data-science"]    # from the list at the top of library.toml
language = "en"                   # ISO 639-1 (default "en")
license = "CC BY-NC-ND 3.0"
cover = "https://r4ds.hadley.nz/cover.jpg"
description = "Import, tidy, transform, visualize, and model data with R."
```

- Leave out what you don't know; only `title`, `authors`, and `url` are
  required.
- `topics` must come from the list at the top of `library.toml`. If none fits,
  say so in the pull request.
- The description is one sentence about what the book covers.

### Check it

```bash
tomes -b https://r4ds.hadley.nz/ toc      # the outline: complete?
tomes -b https://r4ds.hadley.nz/ cat 3    # a chapter: does it read well?
tomes https://r4ds.hadley.nz/             # and look at it in the reader
cargo test library                        # library.toml is valid
```

A weekly check opens every book in the list, and opens an issue when one
moved or broke.

## Your own list

Books that aren't for everyone (private ones, books on your computer, EPUBs
you bought) go in your own `library.toml`, next to `config.toml` (see `tomes
config`). It has the same format; `url` can also be a path, and `topics` can
be your own. Feeds go in `[[feed]]` sections. `tomes config --check` says
what's wrong with it.
