# Changelog

## 0.2.0 (2026-12-02)

- **More formats.** tomes reads books made with bookdown (GitBook and
  `bs4_book`), Jupyter Book 1, and mdBook, besides Quarto. It finds out the
  format by itself, and `:info` shows which one it found.
  - bookdown: the outline with parts, `rmdnote`-style callouts, and
    `bs4_book`'s footnotes (popovers on the web).
  - Jupyter Book: Pygments' colors, notebook output (also with ANSI colors,
    HTML tables, and images), admonitions, and footnotes.
  - mdBook: code colored by tomes, hidden lines (`za` shows them, `yc`
    copies them), nested chapters, alerts, and both kinds of footnotes.
- Twenty more free books in the list, such as *Mastering Shiny*, *Tidy
  Modeling with R*, *Advanced R*, *Think Python*, and *The Rust Programming
  Language*. `Space o` shows how each is made.
- In a project directory, tomes also finds `_build/html` and `book`.
- Code blocks no longer show `downlit` (from R books) as their language.
- Three more free books in the list: *Forecasting: Principles and Practice*,
  *Feature Engineering and Selection*, and *Dive into Deep Learning*.

## 0.1.0 (2026-12-02)

First release.

- Read books and websites made with Quarto in the terminal: from the web, or
  from a directory with Quarto's output.
- Code and terminal output keep their colors; your terminal's palette or the
  book's, light or dark.
- The outline, search across the book, links, cross-references, footnotes,
  folding, marks and bookmarks, tables, images (Kitty, iTerm2, Sixel, or half
  blocks), Vim keys and the mouse.
- Copy code, or send it to a tmux pane or to a terminal inside the reader.
- A list of free books made with Quarto (`Space o`).
- `cat`, `toc`, `search`, and `commands` on the command line.
- A library API to build a book into your own program (`tomes::main` with a
  `Companion`), as dsatcl does for Data Science at the Command Line.
