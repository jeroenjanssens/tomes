# Plan: more book formats (bookdown, Jupyter Book, mdBook)

Status: **done** (2026-12-02), except the release (step 9). What turned out
differently from the plan:

- **No `Block::Cell`.** A notebook cell is its input as a code block followed
  by its outputs (code blocks, tables, figures), as Quarto and bookdown cells
  already were. `yc`, `s`, and search work on them as they are, so a new
  block type wasn't worth it.
- **syntect costs 0.7 MB** (8.7 → 9.3 MB), not 2 MB, so mdBook code has
  colors.
- **Nested chapters.** mdBook's sub-chapters, and GitBook books split by
  section (*R Graphics Cookbook*), are pages inside chapters:
  `Chapter.depth`, indented in the outline.
- **Start pages that redirect** (Jupyter Book's `index.html`) and copies of
  the first chapter (mdBook's) start at the first chapter.
- `formats::all()` has the formats in one list; QuantEcon's own Sphinx theme
  isn't Jupyter Book's, so it's read as plain HTML.

Goal: tomes reads books made with **bookdown** (both HTML themes: GitBook and
bs4_book), **Jupyter Book** (version 1, which is built on Sphinx), and
**mdBook**, besides Quarto. Each format is one small module; what they share
(HTML to the document model, highlighting) is in one place.

There is no `bs5_book`. bookdown's HTML book formats are `gitbook()`,
`bs4_book()`, `html_book()` (plain, rare) and `tufte_html_book()` (rare).
`html_book()` falls under the generic fallback (§2.6).

## 1. What the HTML looks like (checked 2026-12-02)

| | Quarto (today) | bookdown GitBook | bookdown bs4_book | Jupyter Book 1 | mdBook |
|---|---|---|---|---|---|
| Example | R for Data Science | Tidy Modeling with R | Mastering Shiny | Think Python | The Rust Programming Language |
| Recognized by | `<meta name="generator" content="quarto-…">` | generator `bookdown … and GitBook …` | generator `bookdown … with bs4_book()` | `pydata-sphinx-theme` / `sphinx-book-theme` in the HTML (no generator meta) | the comment `<!-- Book generated using mdBook -->` |
| Outline | `#quarto-sidebar` | `nav` → `li.chapter[data-path] > a` (numbers in `data-level`) | `ul.book-toc` → `li > a`, parts as `li.book-part` | `nav.bd-docs-nav` → `li.toctree-l1 > a.reference.internal` (and `l2`) | `toc.html` (newer; loaded by `toc.js`) or the inline `#sidebar`: `ol.chapter` → `li.chapter-item a`, numbers in `strong`, parts as `li.part-title` |
| Text | `main#quarto-document-content` | `div.page-inner > section.normal` | `main#content` | `article.bd-article` | `main` |
| Sections | `section.levelN` | `div.section.levelN` | `div.section.levelN` | `section[id]` | headings only |
| Heading extras | `span.header-section-number` | the same, plus `a.anchor-section` | the same, plus `a.anchor` | `a.headerlink` (`¶`) | heading text inside `a.header` |
| Code | Pandoc classes (`kw`, `st`, …) | Pandoc | Pandoc (+ `downlit`) | Pygments classes (`k`, `n`, `mi`, `s1`, `c1`, `o`, …) in `div.highlight-<lang> pre` | **not highlighted**: `pre code.language-rust` (the browser colors it), hidden lines in `span.boring` |
| Notebook cells | (`div.cell`, Quarto's) | — | — | `div.cell > div.cell_input` + `div.cell_output > div.output.text_plain pre` (also `text_html`, images) | — |
| Footnotes | `section.footnotes` | `div.footnotes` with `li#fnN` | **no list**: the footnote's HTML is in `a.footnote-ref[data-content]` (a popover) | `aside.footnote` or `dl.footnote` | `div.footnote-definition` + `sup.footnote-reference` |
| Callouts | `div.callout-*` | per book: `div.rmdnote`, `rmdtip`, `rmdwarning`, `rmdimportant`, `rmdcaution`, or `div.callout-*` | the same | `div.admonition.note` (`tip`, `warning`, …) with `p.admonition-title` | none (`mdbook-admonish`: `div.admonition`) |
| Figures | `figure` | `div.figure` + `p.caption` (old) or `figure` | `figure` | `figure` / `div.figure` + `p.caption` | plain `img` |
| Links | relative | often root-relative (`/recipes#fn17`) | relative | relative | relative |
| Math | `span.math` | `span.math` | `span.math` | `span.math` / `div.math` | (none) |

## 2. Architecture: one module per format

Today `src/quarto.rs` mixes two things:
- the conversion from HTML to the document model, much of which is just
  Pandoc's HTML;
- what is specific to Quarto: the sidebar, the title block, callouts,
  tabsets, quarto-term's blocks and palettes.

Split it:

```
src/
  formats/
    mod.rs          Format trait, detection, the registry
    html.rs         The converter (from quarto.rs): HTML → model, with hooks
    highlight.rs    Code colors: Pandoc and Pygments classes, and syntect for
                    code without colors (mdBook)
    quarto.rs       Quarto (+ quarto-term)
    bookdown.rs     bookdown: GitBook and bs4_book
    jupyterbook.rs  Jupyter Book 1 (Sphinx with pydata/sphinx-book-theme)
    mdbook.rs       mdBook
    generic.rs      Any other HTML: the main content and its headings
```

### 2.1 The `Format` trait

```rust
pub trait Format: Send + Sync {
    fn name(&self) -> &'static str;                 // "Quarto", "bookdown (GitBook)", …
    /// How sure we are that this page is in this format (0: not at all)
    fn detect(&self, page: &Html) -> u8;
    /// Title, outline, palettes, site URL. `source` for formats whose
    /// outline is a separate page (mdBook's toc.html)
    fn book_info(&self, page: &Html, href: &str, source: &dyn Source) -> BookInfo;
    /// Where the text of a page is
    fn content<'a>(&self, page: &'a Html) -> Option<ElementRef<'a>>;
    /// Format-specific elements, before the generic conversion
    fn block(&self, conv: &mut Conv, node: NodeRef<Node>, el: &Element, out: &mut Vec<Block>) -> Handled;
    fn inline(&self, conv: &mut Conv, node: NodeRef<Node>, el: &Element, out: &mut Vec<Run>) -> Handled;
    /// Elements to leave out (anchor links, buttons, …)
    fn skip(&self, el: &Element) -> bool;
    /// The colors of code: Pandoc's classes, Pygments', or none (highlight it ourselves)
    fn highlighting(&self) -> Highlighting;
}
```

- **Detection:** `formats::detect(&Html)` asks every format and takes the
  highest score; the generic format gets 1. It runs once per book, on the
  start page, and the result is kept in `Book`, so `parse_page` doesn't
  detect again.
- **Overriding:** `Conv` calls `format.block`/`inline` first, and only falls
  back to its own handling when they return `Handled::No`. So a format can
  take over any element without knowing about the others.
- **`Highlighting`** is `Pandoc | Pygments | Syntect(lang_from_class)`.

### 2.2 `html.rs`: what all formats share

Moved from `quarto.rs`, unchanged except that the Quarto-only parts move out:
- paragraphs, lists, definition lists, quotes, tables (with spans), figures
  (`figure`, and also `div.figure` + `p.caption`), math, details,
  whitespace, links, footnote references
- the footnote list as `section.footnotes`, `div.footnotes`,
  `aside.footnote` and `dl.footnote`, and footnote references `a.footnote-ref`
  and `a.footnote-reference`
- root-relative links (`/recipes#fn17`), resolved against the book's root
  (today these resolve as absolute paths, which only works when the book is at
  the root of its site)

### 2.3 `highlight.rs`

- **Pandoc:** today's map (`kw` → blue and bold, `st` → green, …).
- **Pygments:** `k*` keywords, `n`/`nb`/`nf`/`nc` names, builtins and
  functions, `s*` strings, `m*` numbers, `c*` comments, `o`/`ow` operators,
  `err`. Mapped to the same 16 terminal colors as Pandoc's, so all books look
  alike.
- **syntect** (pure Rust, `regex-fancy`, default syntaxes, no themes):
  for code that has no colors in the HTML (mdBook). Map scopes (`keyword`,
  `string`, `comment`, `constant.numeric`, `entity.name.function`,
  `storage.type`, …) to the same 16 colors. Only when the book needs it, and
  with a cache per code block.
  - **Size:** about +2 MB in the binary. I'll measure it; it's acceptable for
    mdBook's audience.
  - **The alternative:** show mdBook code without colors, and add syntect
    later. Decide after measuring the size.

### 2.4 The formats

**`quarto.rs`** keeps:
- the sidebar, the title block (`quarto-title-meta`)
- callouts, tabsets, `panel-tabset`
- quarto-term's blocks (`term-output`, `term-callout-list`) and palettes

**`bookdown.rs`**, with two variants (`GitBook`, `Bs4Book`) in one module,
because the content is the same:
- **Outline, GitBook:** `li.chapter[data-path]`. Parts are `li.part` or
  entries without `data-path`. Skip the "Published with bookdown" and
  appendix links that aren't chapters.
- **Outline, bs4_book:** `ul.book-toc > li`, with `book-part` entries as parts,
  and the numbers from `span.header-section-number`.
- **Content:** `section.normal` (GitBook) and `main#content` (bs4_book).
- **Skip:**
  - `a.anchor-section` and `a.anchor` (the `#` links after headings)
  - GitBook's `.book-header` and navigation arrows
  - bs4_book's "On this page" sidebar
- **Footnotes, bs4_book:** parse each `a.footnote-ref`'s `data-content` (HTML)
  into a footnote with a generated id. The reference gets a label (1, 2, …)
  and the footnotes are listed at the end of the page, as elsewhere.
- **Callouts:**
  - `div.rmdnote|rmdtip|rmdwarning|rmdimportant|rmdcaution` and `div.callout-*`
  - common spellings like `div.note`, `div.tip`, `div.warning`, `div.important`
- **Book title:** from `.book-summary .title` / `h1 a` in the header.

**`jupyterbook.rs`:**
- **Outline:** `nav.bd-docs-nav li.toctree-l1 > a`, with `toctree-l2` as
  sections. The caption (`p.caption`) becomes the part.
- **Content:** `article.bd-article`, falling back to `div[role=main]`.
- **Skip:** `a.headerlink` (the `¶`), and the buttons for downloading, Binder
  and launching.
- **Notebook cells:** `div.cell` becomes a new `Block::Cell` (§2.5). The input
  comes from `cell_input` with Pygments highlighting; the outputs from
  `cell_output`:
  - `text_plain`: a `pre` (with ANSI color classes when there are any)
  - `text_html`: converted like HTML, often a table
  - images: figures
- **Callouts:** `div.admonition.<kind>`, with the title from
  `p.admonition-title`.
- **Footnotes:** `aside.footnote` / `dl.footnote`, and references
  `a.footnote-reference`.
- **Math:** `span.math` and `div.math`, shown as TeX.

**`mdbook.rs`:**
- **Outline:** read `toc.html` from the source if the page loads `toc.js`;
  otherwise use the inline `#sidebar`. Chapter numbers come from `strong`;
  parts from `li.part-title`; leave out drafts (`li.chapter-item` without a
  link).
- **Content:** `main`.
- **Headings:** take the text out of `a.header`.
- **Code:**
  - `pre code.language-X`, highlighted with syntect.
  - Lines in `span.boring` are hidden; `za` shows them, like mdBook's eye
    button.
  - `yc` copies all lines, hidden ones too, so the code runs, as with
    mdBook's copy button.
  - The `playground`/`ignore`/`edition2024` classes aren't languages.
- **Footnotes:** `div.footnote-definition` + `sup.footnote-reference`.
- **Callouts:** `div.admonition` (mdbook-admonish) and `blockquote` with
  `[!NOTE]`-style markers.

**`generic.rs`:** for any other HTML:
- the content is `main`, `article`, `[role=main]` or `body`
- the outline is the page itself
- a book is then a single page, as today for HTML that isn't from Quarto

### 2.5 Model changes

- **`Block::Code`** gets `hidden: Vec<bool>` per line (mdBook's hidden lines).
  The layout leaves those lines out unless the block is unfolded, and copying
  includes them.
- **`Block::Cell { input: Code, outputs: Vec<Output> }`** for notebook cells,
  where `Output` is `Text(lines with runs)`, `Blocks(Vec<Block>)`, or
  `Image`. The layout draws the input as a code block and its outputs right
  under it, in the same box. `yc` copies the input, `yo` the output, and
  `s`/`S` sends the input.
- **`TargetKind::Code`** gets the hidden lines for copying.
- **`BookInfo`** gets `format: &'static str` for `:info`, `tomes --version`
  and the website.

### 2.6 What else changes

- **`Book::open`** detects the format once (`formats::detect`), keeps it, and
  passes it to `parse_page`. It passes the source to `book_info` (for
  mdBook's `toc.html`).
- **`DirSource`** also finds `_book/` (bookdown, GitBook), `docs/`,
  `_build/html/` (Jupyter Book) and `book/` (mdBook) in a project directory.
- **`:info`** (new) shows the book's title, format, address and how many
  pages are loaded. The welcome page and the list of books say which format
  each book is.
- **Search:** cells and hidden lines are indexed too (hidden lines count as
  code).

## 3. Steps

Each step ends with tests passing and a commit.

1. **Refactor, with no change in behavior:**
   - Create `src/formats/` with the `Format` trait, `html.rs` (the converter
     from `quarto.rs`) and `formats/quarto.rs`.
   - `Book` and `parse_page` use the format.
   - All 20 tests stay green. Compare the output before and after (`cat` of
     every page of the DSatCL fixture and the Quarto fixture): it must be the
     same.
2. **`generic.rs` and `highlight.rs`:** move Pandoc's map out of the
   converter, and add Pygments' (with unit tests for the mapping).
3. **Fixture books** (`tests/fixtures/<format>/src` + rendered output, as for
   Quarto, with `tests/fixtures/render.sh`). One small book per format with:
   - two chapters and a part
   - numbered sections, a footnote and a cross-reference
   - code in R or Python (Rust for mdBook), a table, a figure, a callout
   - notebook cells with output (Jupyter Book)
   - a hidden line (mdBook)

   Rendered with:
   - **bookdown:** R with bookdown installed into a temporary library
     (`Rscript -e 'install.packages("bookdown", lib=…)'`), as `gitbook()` and as
     `bs4_book()`
   - **Jupyter Book:** `uvx --from 'jupyter-book<2' jupyter-book build`.
     Version 2 is a different system (MyST); see §5.
   - **mdBook:** `cargo install mdbook` (0.5), or its release binary

   The rendered HTML is committed, so tests don't need these tools.
4. **`bookdown.rs`:**
   - Tests for both variants: outline, parts, numbers, footnotes (the popovers
     too), callouts, figures with captions, root-relative links, no `#` anchor
     links.
   - Then try it on *Mastering Shiny* and *Tidy Modeling with R*.
5. **`jupyterbook.rs` + `Block::Cell`:**
   - Tests: outline, cells with outputs (text, an HTML table, an image),
     admonitions, footnotes, math.
   - Then try it on *Think Python* and *Think Stats*.
6. **`mdbook.rs`:**
   - Outline from `toc.html` and from the inline sidebar.
   - Hidden lines, and syntect (measure the binary size first; decide about
     colors).
   - Footnotes.
   - Then try it on *The Rust Programming Language* and *Rust by Example*.
7. **The list of free books:** add the ones that read well, each checked
   with `tomes -b URL toc` and a look in the reader.
   - **bookdown, O'Reilly:** *Mastering Shiny*, *Tidy Modeling with R*,
     *Text Mining with R*, *R Graphics Cookbook*, *Fundamentals of Data
     Visualization*, *Efficient R Programming*, *Hands-On Programming with R*.
   - **bookdown, others:** *Advanced R*, *R Markdown: The Definitive Guide*,
     *Geocomputation with R*, *Supervised Machine Learning for Text Analysis in
     R*, *Bayes Rules!*, *ModernDive*, *Data Science: A First Introduction*,
     *Happy Git with R*.
   - **Jupyter Book:** *Think Python* (3e), *Think Stats* (3e), *Think Bayes*
     (2e), the QuantEcon lectures.
   - **mdBook:** *The Rust Programming Language*, *Rust by Example*.

   `library.rs` gets a `format` per entry, shown in `Space o`.
8. **The website:**
   - "For authors" becomes "Supported formats", with a table of what works
     per format.
   - "Other books" gets the longer list, and the Troubleshooting page loses
     its note about bookdown.
   - Captures: a bookdown book and a Jupyter Book book in the Quick start or
     the gallery.
   - Rebuild with `docs/build.sh` and commit `docs/_site`.
9. **Release tomes 0.2.0:** CHANGELOG; then dsatcl depends on 0.2.0 (it gets
   the new formats for `Space o` too).

## 4. Tests

- **Per format** (against the fixtures):
  - outline: titles, numbers, parts, order
  - the page's blocks: headings with numbers, a code block with its language
    and colors, a table, a figure with its caption, a callout of the right
    kind, a footnote that resolves
  - every internal link resolves (like `dsatcl_links_resolve`)
  - `cat` doesn't print anchor characters (`¶`, `#`)
- **Detection:** each fixture is detected as its own format; Quarto pages
  aren't mistaken for Jupyter Book (both use Bootstrap); a random HTML page
  gets the generic format.
- **No change for Quarto:** `cat` of all fixture pages is the same before
  and after step 1.
- **Real books** (manual, in step 7): `toc`, `search`, and a look in the
  reader for each book added to the list.

## 5. Risks and open questions

- **Jupyter Book 2** (MyST, released 2025) builds its pages in the browser
  from JSON. Books will move to it over time, so support it later, possibly
  by reading its JSON (`*.json` per page), which might be easier than HTML.
  Not in this round.
- **Themes and versions:** older bookdown (GitBook 2.6.x) and Sphinx themes
  differ in details. The fixtures cover the current versions; the real books
  in the list cover older ones.
- **syntect's size** (§2.3), measured in step 6.
- **mdBook's `toc.html`** is new (0.4.40+); older books have the outline
  inline. Both are covered.
- **bs4_book's popover footnotes** have HTML inside an attribute; parse it as
  a fragment with scraper.
