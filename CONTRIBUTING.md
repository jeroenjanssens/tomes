# Contributing to tomes

Bug reports, ideas, and pull requests are welcome at
<https://github.com/jeroenjanssens/tomes>.

```bash
cargo build --release
cargo test                     # all tests, against the books in tests/fixtures
cargo fmt && cargo clippy --all-targets
```

## Adding a book

The library in tomes (`Space o`) lists good books that are free to read
online. The list is [`books.toml`](books.toml); tomes fetches the latest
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
format = "quarto"                 # quarto, bookdown, jupyter-book, mdbook, epub, texinfo
topics = ["r", "data-science"]    # from the list at the top of books.toml
language = "en"                   # ISO 639-1 (default "en")
license = "CC BY-NC-ND 3.0"
cover = "https://r4ds.hadley.nz/cover.jpg"
description = "Import, tidy, transform, visualize, and model data with R."
```

- Leave out what you don't know; only `title`, `authors`, and `url` are
  required.
- `topics` must come from the list at the top of `books.toml`. If none fits,
  say so in the pull request.
- The description is one sentence about what the book covers.

### Check it

```bash
tomes -b https://r4ds.hadley.nz/ toc      # the outline: complete?
tomes -b https://r4ds.hadley.nz/ cat 3    # a chapter: does it read well?
tomes https://r4ds.hadley.nz/             # and look at it in the reader
cargo test library                        # books.toml is valid
```

A weekly check opens every book in the list, and opens an issue when one
moved or broke.

## Your own list

Books that aren't for everyone (private ones, books on your computer, EPUBs
you bought) go in your own `books.toml`, next to `config.toml` (see `tomes
config`). It has the same format; `url` can also be a path, and `topics` can
be your own. `tomes config --check` says what's wrong with it.
