# Related tools

There are good tools for reading in the terminal. They read other things, or read the same things differently.

| Tool | What it reads | How it differs from tomes |
|----|----|----|
| [epy](https://github.com/wustho/epy), [bk](https://github.com/aeosynth/bk), [baca](https://github.com/wustho/baca) | EPUB (epy also MOBI and FB2) | Ebook readers for prose: chapters, bookmarks, progress. No code colors, no copying or running code, no books on the web. epy opens images in another program. |
| [glow](https://github.com/charmbracelet/glow), [mdcat](https://github.com/swsnr/mdcat), [frogmouth](https://github.com/Textualize/frogmouth) | Markdown files | Show one document well (mdcat shows images; frogmouth has history and bookmarks). No book: no outline across chapters, no cross-references, no library. |
| [w3m](https://w3m.sourceforge.net), [lynx](https://lynx.invisible-island.net), [browsh](https://www.brow.sh), [carbonyl](https://github.com/fathyb/carbonyl) | Any website | Read everything, but know nothing about books: code loses its colors, footnotes and cross-references are plain links, and nothing helps you run code. carbonyl runs Chromium in the terminal. |
| GNU info, man | Texinfo manuals, man pages | The original book in the terminal: nodes, an outline, links. Only for documents written in Texinfo or roff. |
| [dasht](https://github.com/sunaku/dasht), [Zeal](https://zealdocs.org), [Dash](https://kapeli.com/dash) | API documentation | For looking things up, not for reading. |
| [presenterm](https://github.com/mfontanini/presenterm) | Slides in Markdown | Not a reader, but it shows LaTeX and Typst math as images in the terminal. |

## Where tomes fits

- **It reads what publishing tools make**: Quarto, bookdown, Jupyter Book, mdBook, EPUB, and Texinfo (the GNU manuals), and man pages too. So it knows a book's structure: the outline, numbered sections, cross-references, footnotes, and callouts.
- **It's made for books about code.** Code keeps its colors, and so does the output of terminal sessions. `yc` copies code, `s` sends it to a tmux pane or to a terminal inside the reader, and you follow along without leaving the book.
- **It has a library**: a list of free books, a cache, so books you've read open offline, your own list, and a search across all your books.

The closest you can get elsewhere is an ebook reader, a Markdown viewer, and a terminal browser together, and none of them helps you follow along with a book about the command line.
