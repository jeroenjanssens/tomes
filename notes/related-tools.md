# Related tools, and how tomes differs

Notes for a page on the website (2026-12-03).

| Tool | What it reads | How it differs from tomes |
|---|---|---|
| epy, bk, baca | EPUB (epy also MOBI, FB2) | Ebook readers for prose: chapters, bookmarks, progress. No code colors, no copying or running code, no books on the web. epy opens images in an external viewer. |
| glow, mdcat, frogmouth | Markdown files | Render one document well (mdcat shows images; frogmouth has history and bookmarks). No notion of a book: no outline across chapters, cross-references, or library. |
| w3m, lynx, browsh, carbonyl | Any website | Read everything, understand nothing about books: code loses its colors, footnotes and cross-references are plain links, nothing helps you run code. carbonyl renders Chromium in the terminal (impressive, heavy). |
| GNU info, man | Texinfo manuals, man pages | The original book in the terminal: nodes, an outline, links. Only for documents written in Texinfo or roff. |
| dasht, Zeal/Dash | API docsets | Look-up, not reading. |
| presenterm | Slides in Markdown | Not a reader, but renders LaTeX and Typst math as images in the terminal. |

Where tomes fits:

- It reads what publishing tools make (Quarto, bookdown, Jupyter Book,
  mdBook, EPUB), so it knows a book's structure: outline, numbered
  sections, cross-references, footnotes, callouts.
- It's made for books about code: colors (also ANSI output) are kept, and
  `yc`, `s`, `S` copy code, send it to tmux, or run it in a terminal inside
  the reader. No other tool does this part.
- A library: a curated list of free books, the cache, and search across
  books.
- Closest combination elsewhere: epy + glow + a terminal browser, and none of
  them lets you follow along with a book about the command line.
