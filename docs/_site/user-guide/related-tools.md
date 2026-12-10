# Related tools

There are good tools for reading in the terminal. They read other things, or read the same things differently.

| Tool | What it reads | Notes |
|----|----|----|
| [epy](https://github.com/wustho/epy), [bk](https://github.com/aeosynth/bk), [baca](https://github.com/wustho/baca) | EPUB (epy also MOBI and FB2) | Ebook readers focused on prose: chapters, bookmarks, progress. epy opens images in an external program. |
| [glow](https://github.com/charmbracelet/glow), [mdcat](https://github.com/swsnr/mdcat), [frogmouth](https://github.com/Textualize/frogmouth) | Markdown files | Show one file at a time. mdcat renders images where the terminal supports it; frogmouth has history and bookmarks. |
| [w3m](https://w3m.sourceforge.net), [lynx](https://lynx.invisible-island.net) | Any website | General-purpose terminal browsers; no book structure. |
| [browsh](https://www.brow.sh), [carbonyl](https://github.com/fathyb/carbonyl) | Any website | Render web pages in the terminal, including images. carbonyl runs Chromium. |
| GNU info, man | Texinfo manuals, man pages | The original book in the terminal: nodes, an outline, links. Only for Texinfo and roff. |
| [dasht](https://github.com/sunaku/dasht), [Zeal](https://zealdocs.org), [Dash](https://kapeli.com/dash) | API documentation | For looking things up quickly, not for reading a book from start to finish. |
| [presenterm](https://github.com/mfontanini/presenterm) | Markdown slide presentations | Renders slides; not a book reader. |

## Where tomes fits

tomes reads the output of book-publishing tools -- Quarto, bookdown, Jupyter Book, mdBook -- and documentation sites, man pages, EPUBs, Wikipedia, arXiv, feeds, and discussions. It knows the book's structure: the chapter and section hierarchy, cross-references, footnotes, and callouts.

Code keeps its colors, and so does the output of terminal sessions made with quarto-term. `yc` copies the commands of a code block; `s` sends them to a tmux pane or to a terminal inside the reader. This is different from a Markdown viewer, which treats code as text.

tomes also has a library: a cache so books you've read open offline, your own list, and free books to discover.
