---
name: tomes
description: >-
  A terminal reader for books, articles, and docs: Quarto, bookdown, Jupyter
  Book, mdBook, Sphinx, MkDocs, pkgdown, EPUB, man pages, Wikipedia, arXiv, and
  feeds.
license: MIT
compatibility: Requires Python >=3.8.
---

# tomes

A terminal reader for books, articles, and docs: Quarto, bookdown, Jupyter Book, mdBook, Sphinx, MkDocs, pkgdown, EPUB, man pages, Wikipedia, arXiv, and feeds

## Installation

```bash
pip install tomes
```

## Gotchas

1. tomes reads books made with Quarto, bookdown (GitBook and bs4_book), Jupyter Book 1, mdBook, Sphinx, and MkDocs, EPUB files, Texinfo manuals as HTML (the GNU manuals), man pages (`tomes man`), info files (`tomes info`), tldr pages (`tomes tldr`), a command's --help (`tomes help CMD`), Markdown files, GitHub repos' docs, Wikipedia (`tomes wikipedia`), arXiv (`tomes arxiv`), feeds, and Hacker News, Lobsters, and Slashdot (`tomes hn`, …); other web pages are read in reader mode.
2. Math is drawn as images only with the Kitty, iTerm2, or Sixel protocol; elsewhere it's Unicode or TeX.
3. Inside tmux, real images need `set -g allow-passthrough on`; otherwise tomes draws them with half blocks.
4. Press `?` in the reader for all keys; `:images` shows which image protocol was detected.
5. Set `TOMES_NO_QUERY=1` when the terminal doesn't answer questions (scripts, recordings).

## Best practices

- Use `tomes -b BOOK cat N`, `toc`, `search`, and `commands` to read a book without the interactive reader.
- Point tomes at a book's output directory (`_book`, `_site`, `_build/html`, `book`), or at the website itself.

## Resources

- [Full documentation](https://tomes.jeroenjanssens.com/)
- [Source code](https://github.com/jeroenjanssens/tomes)
