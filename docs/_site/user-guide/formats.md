# Supported formats

tomes reads the HTML that these tools make for books, so books work as they are, on the web and on your computer:

|  | Quarto | bookdown | Jupyter Book | mdBook | EPUB | Texinfo |
|----|----|----|----|----|----|----|
| Themes | books and websites | GitBook and `bs4_book` | version 1 (Sphinx Book Theme) | all | EPUB 2 and 3 | split by node, or one page |
| Outline and parts | ✓ | ✓ | ✓ | ✓, nested chapters too | ✓, also within a file | ✓ |
| Section numbers | ✓ | ✓ | ✓ (when numbered) | in the outline | as the book has them | ✓ |
| Code colors | Pandoc's | Pandoc's | Pygments' | tomes colors it | Pandoc's, or tomes colors it |  |
| Notebook output | ✓ | ✓ | ✓, with ANSI colors |  |  |  |
| Callouts | ✓ | `rmdnote`, `callout-*`, … | admonitions | alerts, mdbook-admonish | Quarto's and bookdown's |  |
| Footnotes | ✓ | ✓, also `bs4_book`'s popovers | ✓ | ✓ | ✓, also endnotes | ✓ |
| Math | images and Unicode | images and Unicode | images and Unicode | images and Unicode | images and Unicode |  |
| Hidden lines |  |  |  | ✓ (`za` shows them, `yc` copies them) |  |  |
| Terminal sessions | quarto-term |  |  |  |  |  |

Man pages are read too, as one book of all of them (see [below](#man-pages)).

tomes finds out the format by itself; `:info` shows which one it found. A page made with something else is read as a single page.

## Quarto websites

Documentation sites built with Quarto's website project type (not books) read as books. The outline comes from the sidebar: each section header groups the pages below it. When a site uses [quartodoc](https://machow.github.io/quartodoc/) for Python API reference, the reference index appears as grouped entries, and function pages show their signature as a code block.

``` bash
tomes https://quarto.org/docs/guide/
tomes https://machow.github.io/quartodoc/
tomes https://shiny.posit.co/py/api/
```

In `library.toml`, the format is `quartowebsite`.

## Great Docs

[Great Docs](https://tomes.jeroenjanssens.com) is a Quarto-based documentation framework. tomes detects it ahead of plain Quarto websites and builds the outline from the site's structure: Home, User Guide (from the page sidebar), any additional navbar sections, Reference (quartodoc API docs when present), and Changelog.

``` bash
tomes https://tomes.jeroenjanssens.com
```

In `library.toml`, the format is `greatdocs`.

## pkgdown

R package documentation built with [pkgdown](https://pkgdown.r-lib.org/) reads as a book. The outline has:

- **Home**: the package's README.
- **Get started**: the vignette named after the package, when there is one.
- **Reference**: each function page, grouped as the reference index groups them.
- **Articles**: the other vignettes, in the order `pkgdown.yml` gives them.
- **News**: the changelog, with each release as a section.

Reference pages show the function's usage as a code block, its arguments as a list, and its examples with the R output.

``` bash
tomes https://dplyr.tidyverse.org
tomes https://ggplot2.tidyverse.org
tomes https://tidyr.tidyverse.org
```

In `library.toml`, the format is `pkgdown`.

The outline of a pkgdown site, using the small fixture included with tomes:

tomes

``` term-output
tomes "$TOMES_DOCS_ROOT/tests/fixtures/pkgdown/site"
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● tomespkg   ✦ Explore   ? Help                                                       
 tomespkg                        │                                                                           █
▾ Home                           │ tomespkg                                                                  █
├─  Installation                 │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  █
├─  Usage                        │                                                                           █
└─  Functions                    │ A minimal R package used to test tomes' pkgdown format support.           █
  Get started                    │                                                                           █
▸ Reference                    1 │ Installation                                                              █
▸ Articles                     1 │ ────────────                                                              █
  News                           │                                                                           █
                                 │  r                                                              ⧉ copy    █
                                 │  # Install the development version                                        █
                                 │  # remotes::install_github("example/tomespkg")                            █
                                 │                                                                           █
                                 │                                                                           █
                                 │ Usage                                                                     █
                                 │ ─────                                                                     █
                                 │                                                                           █
                                 │  r                                                              ⧉ copy    █
                                 │  library(tomespkg)                                                        █
                                 │                                                                           █
                                 │  add(1, 2)                                                                █
                                 │  #> [1] 3                                                                 █
                                 │                                                                           █
                                 │  multiply(3, 4)                                                           │
                                 │  #> [1] 12                                                                │
                                 │                                                                           │
                                 │                                                                           │
                                 │ Functions                                                                 │
 Welcome! Press ? for every command, Space E for the outline,… ▶ terminal  term  1 min · 2 min left  1/8  Top 
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● tomespkg   ✦ Explore   ? Help                                                       
                                                                                                             █
             tomespkg                                                                                        █
             ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━              █
                                                                                                             █
             A minimal R package used to test tomes' pkgdown format support.                                 █
                                                                                                             █
             Installation                                                                                    █
             ────────────                                                                                    █
                                                                                                             █
              r                                                                        ⧉ copy                █
              # Install the development version                                                              █
              # remotes::install_github("example/tomespkg")                                                  █
                                                                                                             █
                                                                                                             █
             Usage                                                                                           █
             ─────                                                                                           █
                                                                                                             █
              r                                                                        ⧉ copy                █
              library(tomespkg)                                                                              █
                                                                                                             █
              add(1, 2)                                                                                      █
              #> [1] 3                                                                                       █
                                                                                                             █
              multiply(3, 4)                                                                                 │
              #> [1] 12                                                                                      │
                                                                                                             │
                                                                                                             │
             Functions                                                                                       │
 Home                                                          ▶ terminal  term  1 min · 2 min left  1/8  Top 
```

Package docs you open land in **Yours → Reference** in the library, with their kind label (e.g. `pkgdown`). Discover → API docs has a curated list of R and Python package documentation sites. See [Other books](other-books.md#api-docs).

## Sphinx and MkDocs

Documentation sites made with Sphinx (Python's documentation, pytest, requests, and most Python libraries on Read the Docs) or MkDocs (with its own theme, Material, or Read the Docs') read as books: the outline is the site's table of contents, with Sphinx's numbers when it has them, and code keeps its colors.

``` bash
tomes https://docs.python.org/3/tutorial/
tomes https://typer.tiangolo.com/
```

In `library.toml`, their formats are `sphinx` and `mkdocs`.

### Functions and classes in the outline

Sphinx autodoc pages (pandas, NumPy, FastAPI, and similar) show each function, class, and method as a named outline entry (`ƒ` icon) under the heading it's in. The entry shows the short name: `run`, `Fixture`, `Fixture.execute`. Clicking or pressing Enter jumps to the definition.

Enabled by default (`"functions"` in `[outline] show`). It only appears on pages that have autodoc entries; other books are unaffected.

The search scope `ƒ:` finds function names across all parsed pages of the current book. Type `ƒ:merge` to find `DataFrame.merge` and similar.

## A command's help

`tomes help rg` runs `rg --help` (or `-h`) and reads what it prints as a page: the headings (`Options:`), the options and subcommands as a list, the examples as code. `:help rg` does it while you read. A command that waits for input gets 5 seconds.

## Web articles

A web page that isn't a book, like a blog post or a news article, is read in reader mode: only the article, with its title, who wrote it, and when, and without the menus, sidebars, share buttons, comments, and footers around it. tomes follows a page that redirects to another address.

``` bash
tomes https://jvns.ca/blog/2023/08/03/behind--hello-world/
```

## EPUB

`tomes book.epub` opens an EPUB: free ebooks (Project Gutenberg, Standard Ebooks), books you bought without DRM, and the EPUBs that Quarto and bookdown make. A directory with one EPUB in it works too.

- The outline comes from the book's table of contents (EPUB 3's `nav.xhtml`, or EPUB 2's `toc.ncx`), also when several chapters are in one file; `>` and `<` go from entry to entry.
- Pages that aren't in the table of contents (a title page, a copyright page) are still in the reading order.
- Footnotes and endnotes open with `K`, also endnotes on a page of their own.
- EPUBs made with Pandoc (Quarto, bookdown) keep Pandoc's code colors, callouts, and tabsets; in others, code with a language is colored by tomes.
- An EPUB protected with DRM can't be read: tomes says so.
- Add EPUBs to your own `library.toml` (`url = "~/Books/frankenstein.epub"`) and they're in the library with their covers.

## Markdown files

`tomes notes.md` reads a Markdown file, and `tomes ./notes` a directory of them (when it has no book's HTML in it): one page per file, `README.md` or `index.md` first, with each file's first heading in the outline. Tables, footnotes, task lists, math, images, code colors, and links between the files work; a link to `other.md#a-section` lands on that section.

## Texinfo manuals

The GNU manuals (Bash, Coreutils, Gawk, Make, sed, grep, Emacs, …) are made with Texinfo, and their HTML on gnu.org reads like a book:

``` bash
tomes https://www.gnu.org/software/bash/manual/html_node/
```

The outline is the manual's table of contents, with its numbers; the navigation panels and the index are left out. A manual as one page (`makeinfo --no-split`) works too. Several GNU manuals are in the library's list.

## Info files

The manuals that `info` and Emacs read are on your computer too, as `.info` files (also split in parts, or `.gz`). `tomes info` reads all of them as one book, from `INFOPATH` and the usual places (Homebrew's too): the outline lists the manuals with their chapters and sections, `Ctrl-p` searches all of them, and a reference to another manual is a link to it. `tomes info bash` opens the book at the Bash manual, and `tomes sed.info` reads a file on its own. Every node is a page, and menus and cross-references are links; `:info bash` opens one while you read.

## Man pages

`tomes man jq` reads a man page, and `tomes tldr tar` a tldr page; see [Other books](other-books.md#man-pages).

In a project directory, tomes looks for the output in `_book` (Quarto, bookdown), `_site`, `docs`, `_build/html` (Jupyter Book), and `book` (mdBook).

Jupyter Book 2 builds its pages in the browser, so it isn't supported yet.

## What tomes understands

- Headings with their numbers, callouts (also collapsed ones), block quotes, lists, definition lists, figures with captions, tables, tabsets
- Cross-references, footnotes, citations (as footnotes), links
- Code with syntax highlighting, mapped to the 16 terminal colors
- Terminal sessions made with [quarto-term](https://quarto-term.jeroenjanssens.com), with their colors, prompts, and callouts, and its palettes
- Images: PNG, JPEG, GIF, WebP, and SVG

Math on lines of its own is drawn as an image where the terminal shows images (see [Images](images.md#math)); otherwise, and inline, it's shown as Unicode where it can be (`\\alpha \\leq x^2` as α ≤ x²), and as its TeX where it can't. Interactive widgets, videos, and Mermaid diagrams that are drawn in the browser are replaced by a note.

## Tips for authors

- **Set the site's URL** (`site-url` in Quarto, `url` in bookdown): `gx` then opens the section on your website.
- **Give figures alt text and captions**: tomes shows the caption under the image, and the alt text when it can't show the image.
- **Keep code within 80 columns**: wider code scrolls sideways.
- **Use quarto-term for terminal sessions**: they keep their colors, and `yc` copies just the commands.

## Your book in a program of its own

tomes is also a Rust library. A program of a few lines builds your book in, opens it right away (also offline), and can bring the book's data and Docker image. [dsatcl](https://github.com/jeroenjanssens/data-science-at-the-command-line/tree/main/dsatcl) does that for *Data Science at the Command Line*:

``` rust
fn files(path: &str) -> Option<std::borrow::Cow<'static, [u8]>> {
    Book::get(path).map(|f| f.data) // rust-embed
}

fn main() {
    tomes::main(tomes::Profile {
        name: "mybook",
        version: env!("CARGO_PKG_VERSION"),
        about: "Read My Book in your terminal",
        examples: "",
        companion: Some(tomes::Companion {
            key: "mybook",
            url: "https://mybook.example.com/",
            files,
            data_url: None,
            docker_image: None,
            toolbox_env: None,
        }),
    });
}
```

Build it with maturin's `bindings = "bin"` to put it on PyPI, so readers can run `uvx mybook`.
