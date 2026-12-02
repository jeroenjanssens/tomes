# Supported formats

tomes reads the HTML that these tools make for books, so books work as they are, on the web and on your computer:

|  | Quarto | bookdown | Jupyter Book | mdBook |
|----|----|----|----|----|
| Themes | books and websites | GitBook and `bs4_book` | version 1 (Sphinx Book Theme) | all |
| Outline and parts | ✓ | ✓ | ✓ | ✓, nested chapters too |
| Section numbers | ✓ | ✓ | ✓ (when numbered) | in the outline |
| Code colors | Pandoc's | Pandoc's | Pygments' | tomes colors it |
| Notebook output | ✓ | ✓ | ✓, with ANSI colors |  |
| Callouts | ✓ | `rmdnote`, `callout-*`, … | admonitions | alerts, mdbook-admonish |
| Footnotes | ✓ | ✓, also `bs4_book`'s popovers | ✓ | ✓ |
| Hidden lines |  |  |  | ✓ (`za` shows them, `yc` copies them) |
| Terminal sessions | quarto-term |  |  |  |

tomes finds out the format by itself; `:info` shows which one it found. A page made with something else is read as a single page.

In a project directory, tomes looks for the output in `_book` (Quarto, bookdown), `_site`, `docs`, `_build/html` (Jupyter Book), and `book` (mdBook).

Jupyter Book 2 builds its pages in the browser, so it isn't supported yet.

## What tomes understands

- Headings with their numbers, callouts (also collapsed ones), block quotes, lists, definition lists, figures with captions, tables, tabsets
- Cross-references, footnotes, citations (as footnotes), links
- Code with syntax highlighting, mapped to the 16 terminal colors
- Terminal sessions made with [quarto-term](https://quarto-term.jeroenjanssens.com), with their colors, prompts, and callouts, and its palettes
- Images: PNG, JPEG, GIF, WebP, and SVG

Math is shown as its TeX source. Interactive widgets, videos, and Mermaid diagrams that are drawn in the browser are replaced by a note.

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
