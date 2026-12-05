# Plan: a library, EPUB, man pages, color schemes, styles, and math

Status: **done** (2026-12-03), apart from the releases. Done: steps 1–20 (10, and the releases in 16 and 20, are up to Jeroen). How it turned out is in
"3. What turned out differently" at the end. Released as 0.2.0 (2026-12-04).
Sections 5 (collections, feeds, reader mode, GitHub repos, ebook catalogs,
highlights) and 6 (the palette rounded off, Lobsters, Reddit, Wikipedia,
arXiv, Sphinx, MkDocs, reading time, read aloud): **done** (2026-12-04),
released as 0.3.0. The previous plan (the
formats: bookdown, Jupyter Book, mdBook) is in
[notes/plan-0.2-formats.md](notes/plan-0.2-formats.md).

## 0. What this plan covers

| | What | Why |
|---|---|---|
| A | **`books.toml`**: the curated list of free books, in a file people can edit, fetched from the website | New books without a release; authors can add theirs |
| B | **The library page**: your books and the curated list, as a list or as a grid of covers | Browse and pick books instead of looking up URLs |
| C | **EPUB** | Free ebooks (Project Gutenberg, Standard Ebooks), DRM-free books people bought, and the EPUBs that Quarto and bookdown make |
| D | **Search across the library** | Find something in any book you've read |
| E | **Color schemes**: the 29 from quarto-term | The same look as quarto-term's pages, in any terminal |
| F | **Styles and presets**: what every element looks like (colors, bold, alignment, rules, borders, numbers), in `config.toml`, starting from a preset | Make tomes look the way you like, without starting from scratch |
| G | **Man pages** | The manuals of the tools that books about the command line are about |
| H | **Texinfo manuals** (as HTML) | The GNU manuals: Bash, coreutils, gawk, Make, sed, … |
| I | **Math as images** (Typst + MiTeX), and inline math as Unicode | Statistics and machine learning books are full of equations |
| J | **The website**: a gallery of the books, a page about related tools, a page of schemes, a reference of style keys | Show it, and let authors add their books |

### Decisions (2026-12-03)

- The curated list has **only free books**. Books people bought (EPUBs)
  live in their own `books.toml`.
- The list is **fetched from the website** (cached like a book), so it
  doesn't need a release; a copy is built in for offline use.
- **Topics** come from a fixed list.
- **Covers are linked**, never committed to the repo.
- **dsatcl** uses the same library, with its own book at the top.
- **Math:** Typst as a library with MiTeX first; measure the binary size,
  and fall back to an external `typst` if it's too big.
- **Styles** are as configurable as possible, in `config.toml`, with
  presets as starting points.
- **One page on the website** explains styling, color schemes, and presets,
  from an overview down to a complete reference of every element and value.

### Not in this plan

- **API docsets** (Dash, Zeal, devdocs): look-up, not reading; a different
  product. If ever, devdocs.io's JSON is the easier source.
- **Local `.info` files**: the Texinfo manuals as HTML come first.
- **Plain Markdown files**, **PDF**, **Jupyter Book 2**: later, if people ask.

## A. `books.toml`: the curated list

### A.1 The format

One `[[book]]` per book. Required: `title`, `authors`, `url`. Everything else
is optional.

```toml
[[book]]
title = "R for Data Science"
edition = "2e"
authors = ["Hadley Wickham", "Mine Çetinkaya-Rundel", "Garrett Grolemund"]
publisher = "O'Reilly"            # of the printed edition
year = 2023
url = "https://r4ds.hadley.nz/"
format = "quarto"                 # quarto, bookdown, jupyter-book, mdbook, epub, texinfo
topics = ["r", "data-science"]
language = "en"
license = "CC BY-NC-ND 3.0"
cover = "https://r4ds.hadley.nz/cover.jpg"
description = "Import, tidy, transform, visualize, and model data with R."
```

- **`format`** lets the library filter and show the format without
  downloading the book. tomes still detects the format when it opens the
  book; a mismatch is a warning in the weekly check (A.4), not an error.
- **`topics`** must come from the fixed list in `books.toml` itself:

  ```toml
  topics = ["r", "python", "julia", "rust", "command-line", "data-science",
            "statistics", "machine-learning", "visualization", "programming",
            "databases", "geospatial", "text", "web", "tools"]
  ```

- **`language`**: an ISO 639-1 code; default `"en"`.
- **`url`** can also be a path or a `file://` URL in a personal list.

### A.2 Where the list comes from

Three sources, merged in this order (a later entry with the same `url`
replaces an earlier one):

1. **Built in**: `books.toml` in the tomes repo, compiled in with
   `include_str!`, so the list works offline and on the first run.
2. **From the website**: `https://tomes.jeroenjanssens.com/books.toml`,
   fetched like a book (cached for `cache_days`, so at most once a week),
   in the background, so the library opens at once. When it can't be fetched,
   the cached copy or the built-in one is used. A `version = 1` field at the
   top lets the format change later; tomes ignores a list with a version it
   doesn't know.
3. **Yours**: `~/.config/tomes/books.toml` (and `$TOMES_HOME/books.toml`):
   private books, local paths, EPUBs you bought. The same format; `topics`
   may also be your own there.

`library_url = "…"` in the configuration points at another list (or `""`
to never fetch one).

### A.3 Code

- `src/library.rs` becomes a loader: `serde` structs `BookList { version,
  topics, book: Vec<Entry> }`, `Entry` with the fields above, and
  `library::books() -> Vec<Entry>` that merges the three sources. The 39
  entries move from Rust to `books.toml`.
- `Entry::format` is an enum with `#[serde(rename_all = "kebab-case")]`;
  `Format::name()` maps to it for `:info`.
- Errors in a personal list are shown (in `tomes config --check` and as a
  toast), never fatal.

### A.4 Checks

- **A unit test**: `books.toml` parses, every entry has the required fields,
  formats and topics are known, URLs are unique and `https`.
- **A weekly workflow** (`.github/workflows/books.yml`, also run on changes
  to `books.toml`): for every entry, `tomes -b URL toc` must print an
  outline, the detected format must match `format`, and the cover must
  load. It opens an issue (or updates one) with what's broken, so books that
  moved are noticed.
- **`CONTRIBUTING.md`**, "Adding a book": what makes a good entry (free to
  read online, reads well in tomes, a cover if there is one), the fields, and
  how to check it locally (`tomes -b URL toc`, and a look in the reader).

### A.5 dsatcl

The built-in book is the first entry of the library and is marked "in this
program". The list is the same as tomes'.

## B. The library page

### B.1 What it is

One screen that replaces both the welcome page and the `Space o` picker.
tomes without arguments, with no book read yet, opens it; `Space o` opens it
from anywhere; `tomes library` opens it from the command line.

Two sections, `Tab` switches:

- **Your books**: read recently, cached, local, and the ones in your own
  `books.toml`, newest first, with progress (`ch. 5 of 29`, from the saved
  state) and `✓` for books you finished.
- **Discover**: the curated list, with filters.

### B.2 Views

`v` switches between them; the choice is saved in the state.

- **List**: one book per line: title, authors, format, and (in Discover) the
  topics. As `Space o` today.
- **Grid**: covers with the title (and authors, dimmed) under each.
  - A cover cell is `cover_width` columns wide (default 20) and
    `round(cover_width * 1.5 / cell_aspect)` rows tall (2:3 covers), plus two
    lines for the title. The number of columns is
    `(width + gap) / (cover_width + gap)`: 3 at 80 columns, 7 at 160.
  - The selected book has a border in the accent color (`style.library.selected`).

### B.3 Keys

- `h` `j` `k` `l` and the arrows move; `gg` `G`; `Ctrl-d` `Ctrl-u`.
- `Enter` opens the book, `o` opens it in the browser.
- `/` filters by title, author, publisher, and topic as you type;
  `t` picks a topic, `F` picks a format, `L` a language; `Esc` clears filters.
- `Ctrl-p` searches inside your books (D).
- `d` removes a book from "Your books" (its saved state; `D` also its cache).
- The mouse: click to select, double-click to open, scroll.
- Typing a URL or a path and `Enter` opens it, as `Space o` does today.

### B.4 Covers

In this order:

1. the `cover` field;
2. what the book says: `og:image` (Quarto's and bookdown's `cover-image`
   usually end up there), the first image in Quarto's sidebar, an EPUB's
   cover (C), a Jupyter Book's logo;
3. a generated cover: a filled box in a color from a hash of the title, with
   the title and authors in it, wrapped and centered. Books without a cover
   look intentional instead of missing.

Covers are fetched only when the grid is shown and only for the books on the
screen (plus one screen ahead), on a background thread, and cached in
`cache/covers/` (by URL), with the same `cache_days`. Book pages aren't
downloaded for this: only the start page when there's no `cover` field (and
that page is cached anyway).

They're drawn with the image code that figures use (Kitty, iTerm2, Sixel,
half blocks), scaled to the cover cell. With `images = "none"` the grid shows
generated covers.

### B.5 Code

- `src/libpage.rs`: the state (section, view, filters, selection, scroll),
  key handling, and drawing; `app.rs` gets a `Mode::Library`.
- `images.rs`: cover slots in the grid, with their own cache key, so covers
  and figures don't evict each other.
- The welcome page (`WelcomeSource`) goes; a fresh start shows the library.

## C. EPUB

### C.1 Reading the file

- `EpubSource` (in `source.rs`): opens the ZIP (the `zip` crate, pure Rust,
  only the deflate feature), reads `META-INF/container.xml` to find the OPF
  file, and serves files by their path in the ZIP. `key()` is the absolute
  path; `local_path` extracts images to `cache/epub/<hash>/` for the image
  code.
- **The OPF** (`roxmltree`, small): the metadata (title, authors, language,
  publisher), the manifest, the spine (reading order), the cover
  (`properties="cover-image"` in EPUB 3, `<meta name="cover">` in EPUB 2), and
  the table of contents (`properties="nav"`, or the NCX in EPUB 2).
- **DRM**: `META-INF/encryption.xml` with encrypted content files means
  "This EPUB is protected with DRM; tomes can't read it", not a broken page.
- `tomes book.epub` and `tomes ./dir/` (with one EPUB in it) open it; an
  EPUB in your `books.toml` appears in the library with its cover.

### C.2 The format (`src/formats/epub.rs`)

- **Detection**: by the source (an `EpubSource` always uses this format),
  not by the HTML. Pandoc's EPUBs (Quarto, bookdown) get Pandoc's code
  colors (`Highlighting::Pandoc`); others get none, and code with a language
  class is colored with syntect, as for mdBook.
- **The outline** from `nav.xhtml` (`nav[epub:type=toc] > ol`, nested, with
  `span` for parts) or `toc.ncx` (`navPoint`, nested). Pages that are in the
  spine but not in the outline (title page, copyright) stay in the reading
  order, without an outline entry.
- **Footnotes**: `a[epub:type=noteref]` and `aside[epub:type=footnote]` (also
  `endnote`, `rearnote`), besides Pandoc's `section.footnotes`. Endnotes on a
  page of their own still open in the `K` popup, since the link target is
  resolved through the book, not the page.
- **Content**: `body`, without `epub:type=pagebreak` markers.

### C.3 Outline entries inside a page

Many EPUBs put several chapters in one file, or link sections as
`chapter.xhtml#sec-2`. Today an outline entry is a page.

- `Chapter` gets `anchor: Option<String>`. Entries with the same page and
  different anchors are separate entries; `>` and `<` go to the next entry,
  which may be on the same page; the sidebar marks the entry the cursor is
  in (by the anchor's line, as for sections).
- `Book::order` stays a list of pages (for loading and search); a new
  `Book::entries()` is the outline in reading order.
- This also helps the other formats: mdBook and GitBook outlines with
  anchors work without changes.

### C.4 Tests

- A fixture: the Quarto fixture rendered to EPUB (`quarto render --to
  epub`), and the bookdown fixture with `bookdown::epub_book()`, both added
  to `tests/fixtures/render.sh`. Plus a small EPUB 2 with an NCX, written by
  hand (a few files), for the old format.
- Outline (also anchors inside a page), spine order, cover, footnotes
  (Pandoc's and `epub:type`), code colors, images (also SVG), links between
  files.
- By hand: a Standard Ebooks book and a Project Gutenberg book (both EPUB 3),
  and one with DRM (the error message).

## D. Search across the library

- **Which books**: the books in "Your books" that can be read without
  downloading: cached web books, local books, EPUBs, the built-in book.
  Nothing is downloaded for a search.
- **Where**: `Ctrl-p` on the library page; `Space /` while reading (the
  current book's `Ctrl-p` stays as it is); `tomes search --all QUERY` on the
  command line.
- **How**: an `Index` per book, built on a background thread, book by book,
  with progress in the picker's title (`Searching 7 of 12 books …`). Results
  show the book: `R4DS › 26.2 Compare with pivot_longer()`. `Enter` opens the
  book at that line. The prefixes (`#` headings, `$` commands, …) work as
  in a book.
- **Speed**: indexes stay in memory while tomes runs. If building them takes
  more than a few seconds for a typical library, cache them on disk
  (`cache/index/<book>.bin`, keyed by the book's `.fetched` time or the
  files' modification times): a later step, measured first.

## E. Color schemes

### E.1 The schemes

- The 29 schemes of quarto-term (22 dark, 7 light), as the CSS files in
  quarto-term's `_extensions/term/themes/` (`--term-fg`, `--term-bg`,
  `--term-0` … `--term-15`). They're copied into `assets/schemes/` by
  `scripts/sync-schemes.sh` (from a quarto-term checkout or its release) and
  compiled in. `formats::quarto::parse_palettes` already reads that format.
- Dark: ayu-dark, campbell, catppuccin-frappe, catppuccin-macchiato,
  catppuccin-mocha, dracula, everforest-dark, github-dark, gruvbox-dark,
  iterm2, kanagawa, material-ocean, material-palenight, monokai, night-owl,
  nightfox, nord, one-dark, rose-pine, solarized-dark, tokyo-night, ubuntu.
  Light: ayu-light, catppuccin-latte, everforest-light, github-light,
  gruvbox-light, rose-pine-dawn, solarized-light.
- Your own: `~/.config/tomes/schemes/<name>.css` (the same format) or
  `<name>.toml` (`fg`, `bg`, `colors = [16 colors]`). Whether a scheme is
  dark or light comes from its background's luminance.

### E.2 Configuration and keys

```toml
colors = "terminal"           # "terminal", "book", or "scheme"
dark_scheme = "github-dark"
light_scheme = "github-light"
```

- `ColorMode` gets a third value, `Scheme`: the palette is the scheme's,
  for the text and for terminal output (quarto-term's blocks then look as
  on a quarto-term page with that scheme). `Space l` switches between
  `dark_scheme` and `light_scheme`.
- `Space c` cycles terminal → book → scheme (book is skipped for books
  without palettes).
- `:scheme NAME` (with `Tab` completion) sets the scheme for the current
  mode (dark or light) and switches to scheme colors; saved in the state,
  like the other color choices.
- `Space C`: a picker of schemes, each line drawn in its own colors, that
  previews the scheme on the page as you move; `Enter` keeps it, `Esc` goes
  back.
- `tomes schemes` lists them (each name in its colors, dark and light
  separately); `tomes cat --scheme nord` prints in a scheme.

### E.3 Tests

- All 29 parse into 18 colors; dark ones are dark, light ones light.
- `cat --scheme nord --color always` uses Nord's RGB values.
- A user scheme (CSS and TOML) overrides a built-in one of the same name.

## F. Styles

### F.1 What a style is

A scheme says what the colors are (color 4 is `#81a1c1`); a style says
which element gets which color and how it looks (headings are color 4,
bold, with a line under them). There's one built-in style, exactly what
tomes looks like today; `[style]` in `config.toml` changes any part of it.

### F.2 Properties

Any element:

| Key | Values |
|---|---|
| `color`, `background` | a palette color: `"blue"`, `"bright-blue"`, `4`; `"#88c0d0"`; an xterm color `236`; `"mix:6"` (6% from the background to the text color); `"blend:4:35"` (35% from the background to palette color 4); `"dim"`; `"default"` |
| `bold`, `italic`, `dim`, `reverse`, `strikethrough` | `true` / `false` |
| `underline` | `false`, `true`, `"double"`, `"curly"`, `"dotted"`, `"dashed"` |
| `underline_color` | a color |

Elements with lines of their own (headings, paragraphs, captions, figures,
tables, display math, callouts, quotes, code blocks, footnotes):

| Key | Values |
|---|---|
| `align` | `"left"`, `"center"`, `"right"` (of the box, and of the text in it) |
| `text_align` | the text inside a box, when it differs from `align` |
| `margin_top`, `margin_bottom` | blank lines |
| `indent` | columns |
| `case` | `"upper"`, `"lower"`, `"title"`, `"as-is"` |
| `prefix`, `suffix` | text, e.g. `"§ "` |
| `rule`, `rule_width` | the line under a heading: a character or `""`; `"full"`, `"text"`, or columns |
| `border` | `"none"`, `"rounded"`, `"square"`, `"heavy"`, `"double"`, `"ascii"` (tables also `"minimal"`) |
| `border_color` | a color |
| `padding` | columns, or `[lines, columns]` |
| `box_width` | `"text"` (fits the content) or `"full"` |
| `bar` | the character on the left (callouts, quotes): `"▌"`, `"│"`, `"┃"`, `""` |
| `icon` | callouts: e.g. `"ℹ"`, `""` |
| `bullets` | lists: one per level, e.g. `["•", "◦", "▪", "‣"]` |
| `mark` | sidebar: `"▸"`, `"✓"` |

Numbers (`[style.heading.number]`, per level as
`[style.heading.h1.number]`, and `[style.sidebar.number]`):

| Key | Values |
|---|---|
| `show` | `true`, `false`, `"chapters"` |
| `format` | `"{n} "`; placeholders `{n}` (`5.1`), `{last}` (`1`), `{chapter}` (`5`) |
| + the text properties | the number's own color and style |

### F.3 Elements, and inheritance

`[style.heading]` applies to all levels, `[style.heading.h1]` overrides it;
the same for callouts (`[style.callout]`, `[style.callout.warning]`), syntax
(`[style.syntax]`, `[style.syntax.comment]`), and so on. `[style.light.…]`,
`[style.dark.…]`, and `[style.book.…]` / `[style.scheme.…]` /
`[style.terminal.…]` override for a mode (needed for today's defaults: links
are bright blue in a dark terminal, blue in a light one; inline code is cyan
with the terminal's colors, magenta with the book's).

The elements:

- **Text**: `text`, `emphasis`, `strong`, `strikethrough`, `code`, `kbd`,
  `link`, `link_visited`, `footnote_ref` (+ `superscript = true`), `math`
- **Headings**: `heading`, `heading.h1` … `heading.h6`, `heading.number`
- **Blocks**: `paragraph`, `quote`, `list.bullet`, `list.number`
  (`format = "{n}."`), `definition.term`, `definition.body`, `rule`,
  `tabset.title`, `callout` (+ `.title`, `.body`, `.note`, `.tip`,
  `.warning`, `.important`, `.caution`, `.details`)
- **Code**: `code_block` (+ `.label`, `.button`, `.hidden`),
  `terminal_block` (+ `.prompt`, `.command`, `.output`, `.callout_marker`),
  `syntax.keyword`, `.string`, `.number`, `.constant`, `.comment`,
  `.function`, `.type`, `.variable`, `.builtin`, `.operator`, `.error`
- **Figures and tables**: `figure` (+ `.caption`, `.placeholder`),
  `math_display`, `table` (+ `header_rule`, `stripes`, `.header`, `.caption`)
- **Footnotes**: `footnotes` (+ `rule`, `rule_width`, `title`), `.label`,
  `.text`
- **The outline**: `sidebar.title`, `.part`, `.chapter`, `.chapter_current`,
  `.chapter_read`, `.section`, `.section_current`, `.current_marker`,
  `.selected`, `.number`
- **Around the text**: `cursor_line`, `selection`, `search.match`,
  `search.current`, `hint`, `status` (+ `.target`), `command_line`, `toast`,
  `popup` (+ `.selected`, `.match`, `.detail`), `terminal_pane` (+
  `.focused`), `library.cover`, `library.title`, `library.selected`

The complete default, as worked out on 2026-12-03, is in
[notes/default-config.toml](notes/default-config.toml); its `[style]` becomes
`assets/style.toml` (F.4).

### F.4 Configuration

- `[style]` in `config.toml`, or `style = "~/my-style.toml"` (a file with
  a `[style]` table; `[style]` in `config.toml` still overrides it).
- **The default is TOML too**: `assets/style.toml`, compiled in, parsed at
  start. Today's look is that file; there's no second source of defaults
  in the code. `tomes config --style` prints it: the reference of every key,
  and a starting point.
- **Checks**: unknown elements and keys, and values of the wrong type, are
  warnings with the line (`tomes config --check`, and a toast at start),
  never errors; the rest of the style still applies.
- **`:reload`** reads `config.toml` (and the style file) again, so you can
  edit and look.

### F.5 Code

In three steps, each with no visible change until the last:

1. **The model**:
   - `src/style.rs`: `Element` (an enum of every element, with its parent for
     inheritance), `Props` (every property, all `Option`s), `StyleSheet`
     (`Element` → `Props`, per mode), loading and merging (default file,
     style file, `[style]`), and resolving (`sheet.get(Element, mode) ->
     Resolved`, cached).
   - `ColorSpec` → `ratatui::Color` with the theme's palette (moves out of
     `theme.rs`).
   - **Syntax colors become tokens**: `model::Style` gets `token:
     Option<Token>` (keyword, string, …); `highlight.rs` sets the token
     instead of `fg`. Colors from terminal output (`fg`/`bg`) stay as they
     are.
2. **Colors and text attributes from the style**: `Theme::style(role, …)` looks
   up the element instead of the `match` in `theme.rs`; `ui.rs` (sidebar,
   status line, popups, terminal pane) too. The snapshot (below) must
   not change.
3. **The layout from the style**: `layout.rs` gets the `StyleSheet` in
   `Options` and reads alignment, margins, indent, case, prefix/suffix,
   rules, bars, bullets, number formats, borders, padding, and box widths,
   instead of its built-in characters and spacing. A box is a new kind of
   line decoration (`Edge` grows to `BoxTop`/`BoxSide`/`BoxBottom`), drawn like the
   rounded code block borders are now. The snapshot must not change, again.
   A style change makes the layout dirty, as a width change does.

### F.6 Tests

- **No change**: the snapshot of every fixture page (`cat`, with and without
  colors, at width 80) is the same before and after each step (as for the
  formats refactor), with the default style.
- **Each property** on a small page: a centered heading, a boxed heading
  (rounded, `box_width = "text"` and `"full"`, padding), `case = "upper"`,
  prefixes, number formats (`"{n}) "`, `"Chapter {n}: "`, `show = false`),
  bullets, bars, table borders, stripes, captions centered.
- **Inheritance and modes**: `heading` → `h1`, `[style.light…]`.
- **Errors**: an unknown key gives a warning with its line, and the rest
  applies.
- `tomes config --style` parses back into the same style.

### F.7 Presets

Most people pick a starting point and change two or three things.

```toml
style = "minimal"             # a preset (default: "default"), or a path to a file

[style.heading.h1]            # your changes on top of it
underline = true
```

- **Layers**, each only listing what it changes: the built-in default →
  the preset (and what it `extends`) → `[style]` in `config.toml`.
- **Built-in presets** are TOML files in `assets/styles/`, compiled in.
  **Your own** go in `~/.config/tomes/styles/<name>.toml`; `extends =
  "minimal"` builds on another preset (loops are an error with a message);
  sharing a style is sharing one file. `style = "~/path.toml"` still works.
- **Presets don't choose colors**, only which element gets which (palette)
  color, so every preset works with every scheme.
- `:style NAME` switches (with `Tab` completion); `Space S`: a picker that
  previews each preset on the page as you move (like `Space C` for
  schemes); `tomes styles` lists them; `tomes config --style NAME` prints a
  preset with everything filled in; `tomes cat --style NAME` prints in it.

| Preset | For | What it changes |
|---|---|---|
| `default` | Most people | Nothing: what tomes looks like today |
| `minimal` | A calm page | No rules under headings; headings bold, not colored; thin `│` bars; tables `"minimal"`; no icons; links underlined in the text color |
| `high-contrast` | Low vision, bright rooms, projectors | No dim text; stronger backgrounds (`mix:20`) for code and the cursor line; links bold and underlined; selection and search in reverse video; thick bars and rules (`┃`, `━`) |
| `classic` | Like a printed book | Chapter titles centered, uppercase, with a double rule; numbers `Chapter {n}` and `{n}.`; captions centered and italic; quotes indented without a bar; few colors |
| `boxed` | A bit of decoration | Chapter titles in a centered rounded box; callouts with icons (ℹ 💡 ⚠ ❗ 🛑) and rounded borders; code blocks and tables rounded |
| `compact` | Small terminals, splits, tmux panes | No blank line between a heading and its text, no rules, less padding, a narrower outline |
| `markdown` | People who think in Markdown | `#`, `##` before headings, `` ` `` around inline code, `>` for quotes, `-` bullets |
| `no-color` | `NO_COLOR`, monochrome terminals, screen readers | Bold, italic, and underline only; chosen automatically when `NO_COLOR` is set (unless `style` is set) |
| `ascii` | Fonts and terminals without box-drawing characters | `+-|` for borders and rules, `*` `-` bullets, `>` for the current item |

Tests: every preset lays out every fixture page; `no-color` writes no color
codes; `ascii` writes nothing outside ASCII except the book's own text; a
user preset with `extends` gets its base's keys; an `extends` loop gives a
warning, not a hang.

### F.8 One source for the reference

So that the website's reference (J) can't drift from the code:

- **Every element** is registered in `src/style.rs` with its name, its
  parent, a one-line description, and where it appears ("the line under an
  h1"); **every property** with its type, its allowed values (each with a
  description), its default, and which elements it applies to.
- `tomes config --reference` prints that registry as JSON (and
  `--reference=markdown` as tables); the website is generated from it, and
  so is the help of `tomes config --check`.
- **Tests**: every `Element` and property is in the registry, has a
  description, and has a default in `assets/style.toml`; every key in
  `assets/style.toml` and in every preset is in the registry; every
  allowed value is described. A new element without documentation fails
  the build.

## G. Man pages

### G.1 How

- **All man pages are one book**, `ManSource`: page `grep.1.html` is
  rendered when it's read, with `mandoc -T html -O man=%N.%S.html` (macOS,
  BSD, some Linux), so "SEE ALSO" links (`<a class="Xr" href="grep.1.html">`)
  are links within the book: they open, and `Ctrl-o` goes back. On Linux
  without mandoc, `groff -man -Thtml` (when installed, `groff` not just
  `groff-base`).
- **Without either**: read `man`'s formatted output (`MANWIDTH`, with
  bold/underline as overstrike or SGR) and build the page from it: section
  headings are unindented bold lines, options are bold terms with an
  indented body, and `name(N)` in SEE ALSO becomes a link. Works wherever
  `man` works (Docker images included, if they have man pages at all).
- **Finding a page**: `man -w [section] name` gives the file; `.gz` is
  decompressed (`flate2`). `man.1.html` with no section asks `man -w` for
  the first.
- **The format** (`src/formats/man.rs`): for mandoc's HTML, `section.Sh`
  with `h1.Sh` → level-2 headings (the page's outline), `section.Ss` →
  level 3, `dl.Bl-tag` → definition lists (options), `div.Bd` / `pre` → code
  blocks (so `yc` copies examples), `a.Xr` → links. groff's HTML: `h2` and
  `dl` likewise.

### G.2 Using it

- `tomes man jq` (also `tomes man 1 printf`) opens the page; `:man jq` and
  `Space M` (a picker of man pages: `apropos`/`man -k`, filtered as you type)
  while reading. A man page opened from a book is a book switch, so `Ctrl-o`
  returns to the book.
- **dsatcl**: `dsatcl tool jq` and the tool's entry in the book get "man
  page" (`gm` on a tool name, or a link under its entry) when one is
  installed, which it is in the Docker image.
- `tomes -b man:jq cat` prints it; search inside a man page as in a book.

### G.3 Tests

- Fixtures: mandoc's HTML of two pages (one linking the other), groff's HTML
  of one, and `man`'s formatted text of one (all committed, so tests need
  no man pages).
- Outline (sections), options as a definition list, examples as code, SEE
  ALSO links resolve within the book, the fallback parser finds sections and
  options.
- By hand: macOS (mandoc), Debian with and without groff, and the dsatcl
  Docker image.

## H. Texinfo manuals

- **The format** (`src/formats/texinfo.rs`): HTML made by `makeinfo`
  (`<meta name="Generator" content="makeinfo">`), split by node (the GNU
  manuals on gnu.org, e.g. `…/manual/html_node/`). The outline from the
  contents (`div.contents` / `ul.toc-numbered-mark`, with chapter numbers);
  skip the navigation panels (`div.nav-panel`, "Next:", "Up:") and the
  index; `div.example` / `pre.example` are code blocks; `div.display`
  quotes; Texinfo's own footnotes.
- Also as one page (`html_mono`), where outline entries are anchors (C.3).
- **Fixture**: a small `.texi` (two chapters, an example, a footnote, a
  cross-reference) rendered with `makeinfo --html` (Homebrew's `texinfo`),
  committed.
- **Books**: the Bash Reference Manual, GNU Coreutils, Gawk (*Effective AWK
  Programming*), GNU Make, sed, grep, GNU Emacs, under the topic
  `command-line` (and `tools`).

## I. Math

### I.1 Display math as images

- **When**: the terminal shows images (Kitty, iTerm2, Sixel); not with half
  blocks or `images = "none"`, which show the TeX (or the Unicode version,
  I.2).
- **How**: TeX → Typst with **MiTeX** (`mitex` crate) → compiled with
  **Typst** as a library (`typst`, `typst-svg`, a math font such as New
  Computer Modern Math from `typst-assets`) → SVG → pixels with resvg (as
  for SVG figures).
  - The glyphs in the text color; the background transparent for Kitty and
    iTerm2, the actual background for Sixel (no transparency).
  - The size from the terminal's cell height (the image picker knows the
    font size), so the math matches the text: one cell row per line of
    math, centered like figures (`style.math_display`).
- **Cache**: by TeX, colors, and cell size, in memory (and `cache/math/`); a
  color or scheme change renders again.
- **Errors**: MiTeX or Typst can't handle every LaTeX macro; on an error
  show the TeX, and note it once in the status line.
- `yc` on an equation copies its TeX; `Enter` shows it larger; search
  matches the TeX.

### I.2 Inline math as Unicode

Inline math stays text (an image can't wrap with a sentence). A converter
turns what it can into Unicode and leaves the rest as TeX: Greek letters,
operators and relations (`\leq` ≤, `\sum` ∑, `\infty` ∞, `\to` →, …),
super- and subscripts that exist in Unicode (`x^2` x², `x_i` xᵢ),
`\frac{a}{b}` a/b, `\sqrt{x}` √x, `\mathbb{R}` ℝ, `\hat{x}` x̂. Also used
for display math when there are no images.

### I.3 Size first

Step one is a branch that adds Typst and MiTeX and renders one formula, to
measure the release binary (today 9.3 MB) and the time of the first
formula. Then:

- **Up to ~10 MB more**: built in, behind a `math` Cargo feature that the
  release builds enable.
- **More than that**: use an external `typst` when it's installed (`typst
  compile` on a generated file, with MiTeX's output as input), and Unicode
  otherwise.

### I.4 Tests

- The Unicode converter: a table of TeX → expected text.
- Rendering: a few formulas from the fixtures (`\sum_{i=1}^n x_i`, a
  fraction, a matrix) give an image of the expected height; an unknown
  macro falls back to TeX.
- By hand: *Introduction to Modern Statistics*, *Bayes Rules!*,
  *Forecasting*, *Dive into Deep Learning* in Kitty, iTerm2, and a Sixel
  terminal.

## J. The website

- **Books** (a new top-level page): a gallery generated from `books.toml`
  by `docs/gd_prerender.py`: covers (linked, not copied), title, authors,
  format, topics, and the command to open it (`tomes URL`); filters by
  topic and format (a little JavaScript). `books.toml` itself is published
  at the site's root, where tomes fetches it.
- **Adding your book**: the "Adding a book" part of CONTRIBUTING, on the
  website.
- **Related tools**: from `notes/related-tools.md`.
- **Styling** (`user_guide/styling.qmd`, one page, also in the outline of
  the user guide; the old "Colors" page becomes its first section or
  links to it). From the overview down to every key, so that nothing has to
  be guessed:
  1. **Overview**: the three concepts and how they combine: *where colors
     come from* (your terminal, the book, or a scheme), *a style* (which
     element gets which color and how it looks), and *presets* (ready-made
     styles to start from). One picture: the same page in two schemes and
     two presets.
  2. **Quick start**: the keys (`Space c`, `Space l`, `Space C`, `Space S`,
     `Space k`), the commands (`:scheme`, `:style`, `:reload`), and the
     three lines of configuration most people need (`colors`,
     `dark_scheme`/`light_scheme`, `style`).
  3. **Color schemes**: how they work (16 colors plus text and background,
     dark and light); **every scheme** with its name, its 18 colors as
     swatches, and a capture of the same page; how to add your own (CSS
     and TOML, with a complete example).
  4. **Presets**: **every preset**, what it's for, the TOML it consists of,
     and a capture; how to make your own with `extends`, and share it.
  5. **Changing a style**: the layers (default → preset → yours),
     inheritance (`heading` → `h1`), modes (`[style.light…]`,
     `[style.book…]`), and worked examples (a boxed centered heading,
     numbers as `1)`, centered italic captions, underlined headings only
     at the top level, gray comments), each with the TOML and a capture.
  6. **Values**: every kind of value (palette colors by name and number,
     hex, xterm, `mix:N`, `blend:C:N`, `dim`, `default`; alignment; border
     kinds, drawn; underline kinds; number placeholders), with what each
     does.
  7. **Reference: properties**: every property: type, allowed values,
     default, which elements it applies to.
  8. **Reference: elements**: every element, grouped (text, headings,
     blocks, code, syntax, figures and tables, footnotes, the outline,
     around the text): its name as written in TOML, its parent, what it is
     on screen, the properties that apply, and its default (from
     `assets/style.toml`).
  9. **The complete default**: `tomes config --style` as one TOML block,
     to copy from.
  10. **Checking and troubleshooting**: `tomes config --check`, warnings,
      `:reload`, `NO_COLOR`, what terminals don't support (underline kinds,
      and so on).

  Sections 3, 4, 7, 8, and 9 are generated by `docs/gd_prerender.py` from
  `tomes config --reference` (F.8), `tomes schemes --json`, and `tomes
  styles --json`, so the page lists exactly what the binary supports.
  Captures: one page of a fixture book (headings, code, a callout, a table,
  a figure, a footnote) with `tomes … --scheme NAME` and `--style NAME`.
- **Supported formats**: EPUB, man pages, Texinfo added to the table.
- Rebuild with `docs/build.sh`, commit `docs/_site`.

## 1. Steps

Each step ends with tests passing and a commit; a release after each group.

**0.3.0: the library and the looks**

1. **`books.toml`** (A): the file with today's 39 books (formats, topics,
   covers where there are any), the loader, merging, fetching, the unit test,
   CONTRIBUTING. `Space o` keeps its picker for now, fed by the loader.
2. **The weekly check** (A.4): the workflow, run once by hand.
3. **The library page, list view** (B), replacing the welcome page and the
   `Space o` picker.
4. **Covers and the grid** (B.2, B.4).
5. **Color schemes** (E).
6. **Styles, step 1 and 2** (F.5): the model, tokens, colors and attributes
   from the style. Snapshot unchanged.
7. **Styles, step 3** (F.5): the layout from the style, boxes, number
   formats. Snapshot unchanged; the property tests.
8. **Presets** (F.7) and **the reference** (F.8): `tomes styles`,
   `tomes config --reference`, the presets tuned by looking at them.
9. **The website for 0.3.0** (J: books, the styling page, related tools).
10. **Release 0.3.0**; dsatcl follows.

**0.4.0: more to read**

11. **Outline entries inside a page** (C.3).
12. **EPUB** (C).
13. **Search across the library** (D).
14. **Man pages** (G), then dsatcl's `tool` + man page.
15. **Texinfo manuals** (H), and the GNU manuals in `books.toml`.
16. **The website for 0.4.0**; **release 0.4.0**.

**0.5.0: math**

17. **Measure** Typst + MiTeX (I.3), decide built in or external.
18. **Display math as images** (I.1).
19. **Inline math as Unicode** (I.2).
20. **The website** (math in the formats table, a capture); **release 0.5.0**.

## 2. Risks and open questions

- **The weekly check opens issues**: it needs `issues: write` and must not
  open a new issue every week for the same broken book (update one
  issue instead).
- **Fetching `books.toml`** is a request to tomes.jeroenjanssens.com at most
  once a week per user, with a generic User-Agent (`tomes/VERSION`), no
  personal data. Say so in the docs; `library_url = ""` turns it off.
- **Covers from other sites** can disappear or be large: a size limit (say
  2 MB) and a timeout; the generated cover as fallback.
- **The grid with half blocks** draws many images at once: make sure
  scrolling stays fast (render covers once per size, reuse).
- **EPUB's variety**: old EPUB 2 books, fixed-layout EPUBs (drawn as
  pages: show what text there is and say it's fixed-layout), and odd
  outlines. The fixtures cover the common cases; the books checked by hand
  cover more.
- **Styles make the layout configurable**: a style can make lines too wide
  (big padding, prefixes). The layout must clamp, never panic: a property
  test that random styles lay out every fixture page without panicking.
- **Underline styles** (`curly`, `dotted`) need terminal support and
  ratatui/crossterm support (SGR 4:3 and 58 for the color); where it's
  missing they fall back to a plain underline.
- **Man pages on Linux** differ (man-db vs mandoc, groff present or not);
  the fallback parser has to be good enough for the dsatcl image.
- **Typst's size and start-up time** (I.3), and LaTeX that MiTeX can't
  convert (macros defined by the book: Quarto books sometimes define
  `\newcommand`s in a hidden block; collect and apply them).

## 3. What turned out differently

- **Step 1** (`books.toml`): an entry with an error in a list (a missing
  field, an unknown format) is left out with a warning, and the rest of the
  list is kept, instead of the whole file failing. Your own list is
  `books.toml` next to `config.toml` (so `$TOMES_HOME/books.toml` with
  `TOMES_HOME`). The list from the website is cached as
  `cache/books.toml`, and fetched only by the reader (not by `cat`, `toc`,
  …). Covers are from the books' sites (29 of 39 have one); years only
  where the printed edition's year is clear. `tomes config --check` is new
  (it also checks the configuration and the keys) and exits with 1 when
  something's wrong.
- **Step 2** (the weekly check): the check is a hidden command, `tomes
  check-books [FILE] [--markdown]`, so it uses the same parser and the same
  code that opens books (no shell script parsing TOML). An outline means at
  least two chapters. It exits with 1 for errors (a book or its cover
  doesn't load) and 2 for warnings only (a format mismatch, a cover over 8
  MB): both open or update the issue, only errors fail the run. The issue is
  found by its title, so no label is needed.
- **Step 3** (the library page, list view): the page is a mode over the
  book you're reading (`Mode::Library`); with no book read yet, an empty
  book (`NoBook`, replacing `WelcomeSource`) is behind it, and closing the
  page quits. A book opens in the background and the page stays until it
  has. "Your books" are the books in the saved state, the built-in book,
  your own list, and books from the list that are in the cache (books
  cached with `-b URL` but not in the list or the state don't appear: the
  cache doesn't know their URL). Progress is the position of the page in
  the reading order (`BookState` gets `chapter`, `chapters`, `finished`;
  `✓` once you've been in the last chapter). Typing a URL or a path goes
  after `/`, since plain letters are keys. `Space o` pressed again on the
  page does nothing (instead of `o` opening the browser). `Ctrl-p` comes
  with step 13.
- **Step 4** (covers and the grid): a cell is `cover_width` columns plus a
  column on each side for the border of the selected book, so the "gap" is
  those two columns: 3 cells at 80 columns, 7 at 160, as planned. A cover
  keeps its shape (fitted into the cell, at the bottom) instead of being
  stretched to 2:3. From the start page, an explicit cover
  (`img.quarto-cover-image`, `img.cover`) comes before `og:image`, since
  `og:image` is sometimes a wide social card. Covers are fetched by 4
  threads and scaled to at most 900 pixels high; the size limit is 8 MB
  instead of 2 MB, because real covers in the list are up to 4.3 MB
  (`library::COVER_LIMIT`, also used by the weekly check).
- **Step 5** (color schemes): `--scheme NAME` (and `:scheme NAME`) sets
  the scheme for dark or light, whichever it is, and switches to it (a
  light scheme switches to light). The configuration's `dark_scheme` and
  `light_scheme` override the saved choice, as `colors` does. Before, `Space
  c` on a book without a palette went to a default palette (Catppuccin);
  now it goes to the scheme, so book mode only exists for books with their
  own palette. `tomes schemes --json` is there now for the website (J).
  The list of built-in schemes is in `src/schemes.rs`; a test checks that
  it matches `assets/schemes/`.
- **Step 6** (styles, steps 1 and 2): `assets/style.toml` describes what
  the code drew, which differs from `notes/default-config.toml` in places:
  pickers have a rounded border in the accent color (not square and dim),
  a selected item is `mix:18` and bold (not reversed), the selected line of
  the outline is reversed in terminal colors and `mix:20` otherwise, the
  status line needs `color = "text"`. Elements the plan didn't list, needed
  to keep today's look: `cursor_line.code` (the cursor line in code is
  `mix:16`), and a parent for every group (`list`, `definition`, `tabset`,
  `search`, `sidebar`, `library`, `syntax`). Layers apply in this order:
  everything, `light`/`dark`, `terminal`/`book`/`scheme`, and both
  (`[style.book.dark.hint]`); within a layer from the parent to the child.
  Hint labels in light book colors use palette color 0 (before: the dark
  palette's background); everything else is exactly as before. Tokens:
  operators were tagged in a commit of their own (`syntax.operator`),
  because tagging them splits runs of code, which changes the bytes of the
  snapshot (four pages) but not the look: every character has the same
  text and attributes. Bold terminal output uses
  `strong`, as bold text in a paragraph does. Checked: the snapshot, and
  `cat` in book colors and two schemes, light and dark, on every fixture
  page, and the reader's screens (text, outline, picker, hints) in all
  three modes, byte for byte against the previous build.
- **Step 7** (styles, step 3): the layout reads the style through the
  theme (`Options::theme`), so a property can differ per mode; switching
  colors lays the page out again. Margins: between two blocks, the larger
  of the first's `margin_bottom` and the second's `margin_top` (default 1
  each), so `0` on both makes a heading stick to its text. Boxes (headings,
  callouts) are drawn as text in the layout, not as a new kind of line
  decoration, so `cat` shows them too; a callout's box closes at the right
  edge of the text column. A heading's number gets a segment of its own
  only when `heading.number` has text properties (otherwise the bytes of
  the snapshot would change). Code blocks: `code_block.border` sets the
  default of `Space k` (the saved choice and `code_blocks` still win); the
  code's padding stays fixed. Not done yet, and left out of the registry
  until they are: `superscript` (footnote marks are always ¹), drawing
  `link_visited` differently. **`style = "…"` and `[style]` can't both be
  in `config.toml`** (TOML doesn't allow a key to be text and a table), so
  the preset goes inside the table: `[style]` with `preset = "minimal"`.
  Snapshot identical; so are `cat` in book colors (light and dark) and two
  schemes, and the reader's screens in all three modes.
- **Step 8** (presets and the reference): the preset is `preset = "…"` in
  `[style]` (see step 7), or a path to a file. A later source wins over an
  earlier one, whatever the element: the default, then the preset (and what
  it extends), then `[style]`; within a source, the layers and then the
  inheritance. (Before, the default's `[style.light.link]` beat a preset's
  `[style.link]`.) The chosen preset is saved (`:style`, `Space S`), below
  the configuration's. New: `monochrome = true` at the top of a style
  (the `no-color` preset): no colors at all, also not from terminal output.
  `superscript` and `mark` (for `figure.placeholder` and
  `code_block.hidden`) came back, since `ascii` needs every symbol tomes
  adds to be in the style; the cursor line can have attributes (`reverse`
  for `no-color`). A property for an element is also for what inherits
  from it. `tomes config --style NAME` writes the resolved style (what's the
  same in every mode, then per mode, then per mode and shade), so it reads
  back as the same style. The scheme and style pickers sit small at the
  bottom right, so the page they preview shows. Not done: a narrower
  outline in `compact` (the outline's width isn't part of the style).
  Snapshot identical.
- **Step 9** (the website for 0.3.0): "Books" is a section of its own
  (`docs/books/`, in the navbar after the user guide). The gallery and the
  generated parts of the styling page are filled in by `gd_prerender.py`
  from `books.toml` and from the binary (`tomes config --reference`,
  `tomes schemes --json`, `tomes styles --json`), at placeholders like
  `<!-- tomes:schemes -->`. `docs/build.sh` copies `books.toml` to the
  site's root. The "Colors" page stays (code blocks, width, light and
  dark) and links to "Styling" for schemes and styles. The captures use
  the Quarto fixture's `code.html` (headings, code, a tabset, callouts, a
  figure); no fixture page has all of a table, a figure, and a footnote.
  Worked examples are captures of `tomes cat`, with the style written to
  the capture's config first. The capture cache depends on `Cargo.toml`
  only, so it was cleared to make every capture again with the new binary.
- **Step 10** (release 0.3.0): not done; releases are up to Jeroen. dsatcl
  builds against the current tomes (checked with a path patch on a copy).
- **Step 11** (outline entries inside a page): the existing formats still
  give one entry per page (their outlines, and so the snapshot, don't
  change); only EPUB makes entries with anchors so far. A page with
  several entries doesn't list its own sections in the outline or in
  `toc`: the entries are its sections.
- **Step 12** (EPUB): the whole ZIP is read into memory when it's opened
  (simple, and EPUBs are small). Paths stay encoded as in links
  (`end%20notes.xhtml`); reading decodes. Pandoc's EPUBs are recognized by
  their class names (Quarto's OPF doesn't name Pandoc), and keep Quarto's
  callouts and tabsets (Quarto's EPUB HTML differs from its website's:
  `callout-title`, `ul.panel-tabset-tabby`) and bookdown's callouts. MathML
  is shown as its TeX annotation. Links to `.xhtml` pages are links within
  the book (before, only `.html` was). Fixed-layout EPUBs aren't treated
  differently yet. Checked by hand: Standard Ebooks' and Project
  Gutenberg's *Frankenstein* (Gutenberg was down; its mirror
  gutenberg.pglaf.org worked); DRM is tested with a generated file.
- **Step 13** (search across the library): building the indexes is fast
  (9 books, among them two copies of *Frankenstein* and DSatCL, in 0.7
  seconds), so there's no index on disk. A book from the web is searched
  from its cache only (`UrlSource::cached_only`, which doesn't use up a
  `--refresh`). `Space /` was a second key for searching the book; now it
  searches all your books, as planned (`Ctrl-p` is still the book).
- **Step 14** (man pages): mandoc writes `h2.Sh` (not `h1.Sh`), a table
  per form of the command in SYNOPSIS (`table.Nm`, made into lines), and
  one-line examples as `div.Bd > code.Li` (made into code blocks, so `yc`
  copies them). A man page's key is `man:` and its page (`man:grep.1`), so
  each page remembers where you were; following `SEE ALSO` stays in the
  book. groff and `man`'s text don't make links: tomes turns `<b>name</b>(N)`
  (and, in SEE ALSO, any `name(N)`) into links. `gm` takes the first word
  on the line that has a man page. `Ctrl-o` after a switch to a man page
  goes back to the book (a stack of books you came from). The groff
  fixture is written by hand in groff's shape (groff isn't installed
  here). Not checked by hand: Linux with and without groff, and the dsatcl
  Docker image (that needs a Linux build); the text parser is tested on
  macOS's `man` output.
- **Step 15** (Texinfo): makeinfo 7 writes chapters as `h2.chapter` and
  sections as `h3.section`, with the number in the text; tomes makes them
  levels 1 and 2 with the number apart, so they look like chapters in
  other books. The title is the manual's name from `<title>Top (…)</title>`.
  Consecutive `dt`s in a `@table` are one term (`-n, --quiet, --silent`).
  Links to the tables of contents (`#SEC_…`) and the index aren't in the
  outline. makeinfo isn't installed here, so the fixture's HTML is written
  by hand in makeinfo 7's shape (compared with gnu.org's); `render.sh
  texinfo` makes it with makeinfo. The weekly check found all seven GNU
  manuals in the list fine.
- **Step 16** (the website for 0.4.0): EPUB and Texinfo are columns of the
  formats table, with sections of their own and one for man pages; the
  home page and the related-tools page mention them. The gallery has the
  GNU manuals (with generated covers). The release is up to Jeroen.
- **Step 17, the decision** (Jeroen, 2026-12-03): MathJax in QuickJS,
  built in (+5.4 MB), loaded in the background only when a page has math.
- **Step 18** (display math as images): MathJax instead of Typst + MiTeX
  (I.1). A `math` feature, on by default, so every release has it. One
  thread owns QuickJS and MathJax, started by the first formula that isn't
  in the cache (`cache/math/`, keyed by TeX, color, background, and cell
  size); the layout shows the TeX and lists the formulas it wants, and
  lays the page out again when one arrives. An ex is 0.38 of a cell's
  height, so a line of math is about one row. Each image is padded to
  whole cells, so it isn't stretched. Colors: the text color (with the
  terminal's colors a guess from light or dark: tomes doesn't know the
  terminal's RGB); Sixel gets the background, Kitty and iTerm2
  transparency. An unknown command (drawn red by MathJax) counts as an
  error: the TeX stays, and the status line says so once. Not done yet:
  a book's own `\newcommand`s. `scripts/build-mathjax.sh` builds the
  bundle (MathJax 3.2.2, Apache-2.0).
- **Step 19** (inline math as Unicode): all of a formula converts, or it
  stays TeX (no half-converted formulas). Superscripts without a Unicode
  character become `^(…)` (`e^(iπ)`). `equation`, `split`, `aligned`, and
  the like give a line per `\\`, without `&`, and `\tag{2.1}` as `(2.1)`.
  The search index keeps the TeX (`Options::unicode_math` is off for it).
  In *Bayes Rules!* chapter 2, lines with TeX left went from 83 to 21 (the
  rest is mostly binomial coefficients as arrays). The snapshot changed
  only in the math lines of the fixtures, as it should.
- **Step 20** (the website): a Math row in the formats table, and on the
  Images page a section about math with a capture of *Bayes Rules!* in a
  terminal without images (the captures' terminal has no image protocol,
  so the capture shows the Unicode version). The release is up to Jeroen.

## 4. After the plan (2026-12-04)

- One release with everything (0.2.0), at the end of this round.
- `Space T`: a list of settings to switch (images, the mouse, the outline,
  wrapping long outline titles, the ✓ marks, code borders, smooth
  scrolling); `sidebar_wrap` and `sidebar_marks` are new. `Space 0` sets
  the width back.
- Scrolling sideways is per block (code, output, a table wider than the
  text), with a scroll bar on its bottom line; the top line stays.
- Leftovers done: a page's TeX macros for MathJax and Unicode;
  fixed-layout EPUBs say so; `link_visited` (by default like any link);
  `sidebar.width` in a style (`compact`: 26), below a width you dragged.
- The groff and Texinfo fixtures are now made with the real tools
  (Homebrew's groff 1.25 and texinfo 7.3; `render.sh man texinfo`), which
  showed what the hand-written ones got wrong: groff writes an mdoc page
  (BSD's, like macOS's) with no headings or lists, so tomes now tidies
  groff's HTML (`man::tidy_groff`: bold capitals become headings, a bold
  paragraph and the indented ones after it a definition list, groff's
  `man:name(N)` links links within the book), and renders with
  `groff -mandoc` (which reads mdoc and man pages; `-man` read only man
  pages). makeinfo writes a table of contents only with `@contents`;
  without one, the outline is the top page's list of chapters.
- Local info files (`tomes info NAME`, `.info`, `.info.gz`, split ones)
  and plain Markdown files (one, or a directory as a book) read as books.
- tldr pages (`tomes tldr NAME`, `:tldr`, `ge`): from tealdeer's cache and
  custom pages (its `config.toml` says where), the C and Node clients'
  caches, or else fetched from tldr-pages on GitHub (`common`, then this
  platform, then the others) into tomes' cache. A page is Markdown with
  each command as a `bash` code block; `{{ }}` go, and `{{[-C|--dir]}}`
  becomes the long option, so `yc` copies a command you only have to fill
  in. `ge` was free, and "e" for examples.

## 5. Collections, feeds, and more (2026-12-04, after 0.2.0)

Jeroen's choices: man pages, tldr pages, and info manuals are one book
each, in a section "On this computer" of the library (not an entry per
page); feeds are listed in your `books.toml` (`format = "feed"`, and
`tomes feeds --import FILE.opml`), with the feed's text and the full
article on request (`full_text = true` for always); and then any web
article in reader mode, the docs of a GitHub repo, the free ebook
catalogs, and highlights and notes.

Steps, each with tests, docs, the changelog (`## Unreleased`), and a
commit:

1. **A page asked for.** `Source::wanted()`: the page a location asks for
   (`tldr:tar`), which wins over where you left off; the key is the
   collection's (`tldr:`), so the state and the library have one book.
2. **tldr as one book.** `tomes tldr`: every page, the outline by platform
   (`common` first, then this computer's, then the others), `Ctrl-p`
   searches them all. `tomes tldr tar` opens it at tar.
3. **man as one book.** `tomes man`: the outline is every page (`man -k`),
   by section, with a page per section listing its pages; `tomes man jq`
   opens it at jq. Only sections 1, 5, 7, and 8 load in the background (so
   `Ctrl-p` searches their text; the others are 20,000 library functions,
   found by name); rendered pages are cached by path and modification
   time.
4. **Info manuals as one book**, `tomes info`: the manuals at depth 0,
   their nodes below.
5. **The library's "On this computer"**: Man pages, tldr pages, Info
   manuals, one entry each (when there are any), with where you were.
   Old per-page entries (`man:jq.1`) are left out.
6. **Reader mode** for any web page that isn't a book: the main text
   (the element with the most paragraph text, without nav, aside,
   header, footer, forms), its title, author, and date.
7. **Feeds**: RSS 2.0, Atom, and JSON Feed. A feed is a book: the items,
   newest first, a page each; unread ones without ✓; a key for the full
   article (reader mode, cached); refreshed when older than an hour. In
   the library: a section "Feeds" with unread counts. `tomes feeds
   --import` reads OPML.
8. **A GitHub repo's docs**: `tomes github.com/user/repo` reads its README
   and `docs/` Markdown (raw files, cached), as a Markdown book.
9. **Free ebook catalogs**: Project Gutenberg (its OPDS search) and
   Standard Ebooks (its OPDS/HTML listing) in the library's Discover
   section; Enter downloads the EPUB into the cache and opens it.
10. **Highlights and notes**: `v` selects lines, `m h` highlights, `m n`
    adds a note; `Space h` lists them for the book; `tomes notes BOOK`
    prints them as Markdown. Kept in the state, by page and text (so they
    survive a changed width).

What turned out differently in this round:

- Steps 1–2 were one commit: `Source::wanted` had no use without the tldr
  book. Without a tldr client, tomes downloads tldr-pages' archive (3.5
  MB) once.
- Step 3: building the outline was quadratic (4 s for 29,000 man pages);
  fixed. `man -k` takes 3 s, so the outline comes from walking the man
  path, and `man -k` only gives the descriptions on a section's page.
  The render cache is compressed (a page is 26 KB of HTML, 5 KB packed).
- Step 5's "On this computer" is a third tab of the library; step 7 added
  Feeds as a fourth.
- Step 6: articles needed two more things: following a redirect to another
  address (the Rust blog's is a meta refresh inside `<noscript>`), and
  reading `…/a-story` (no `.html`) as the page itself.
- Step 7: images on other sites weren't shown at all; now they're fetched
  and cached (for articles and feeds).
- Step 9: Standard Ebooks' OPDS feed needs a login, so its search page is
  read; its download link is a page that refreshes to the file. Project
  Gutenberg was down for maintenance (503) while this was written: its
  OPDS parser follows the documented format and has a fixture, but hasn't
  met the real site yet. Check `tomes library`, `/frankenstein`, `S`.
  Results show in Discover: `Enter` when nothing in the list matches, `S`
  when something does.

## 6. More to read, and the palette rounded off (2026-12-04)

Jeroen: "Do all the things", and Wikipedia, Reddit, arXiv. Steps, each
with tests, docs, the changelog, and a commit:

1. **Settings in the palette**: commands (with `:set`) for what was only
   in `config.toml`: hyperlinks, where the terminal goes, the clipboard,
   folding long output, scrolloff, the key preset.
2. **Recent commands first** in the palette.
3. **Save a setting for good**: `:save` (and in the palette, "Save the
   settings") writes what you switched to `config.toml`, changing only
   those lines.
4. **Keys**: `tomes keys` prints the keymap by action; `config --check`
   warns about a key that hides a sequence (`g` and `g g`), and about an
   action without a key that had one.
5. **Help in the palette**: `?` opens the palette with every command, by
   group (the help screen's groups).
6. **Lobste.rs and Reddit**, like Hacker News: `tomes lobsters`, `tomes
   reddit r/rust`, with their comments.
7. **Wikipedia**: `tomes wikipedia Rust` (or a Wikipedia URL): the
   article in reader mode, its sections in the outline, links to other
   articles opening in tomes; any language (`fr.wikipedia.org`).
8. **arXiv**: `tomes arxiv 2401.12345` (or an arxiv.org URL): the paper's
   HTML version (with math), else its abstract.
9. **Sphinx and MkDocs** sites as books (docs.python.org, many libraries'
   docs), and `tomes help CMD`: a command's `--help` as a page.
10. **Reading time**: how long the chapter and the rest of the book take,
    in the status line.
11. **Highlights out**: `tomes notes --format obsidian|readwise` (Markdown
    with front matter, Readwise's CSV), and `tomes review`: a few
    highlights to look at again, the ones seen least lately first.
12. **Read aloud**: `Space a` reads the page from the cursor with the
    system's speech (`say`, `espeak-ng`, `spd-say`); again stops it.
13. Website, Gutenberg's search checked, and a release (0.3.0), then
    dsatcl.

What turned out differently in section 6:

- Steps 1 and 3 were one commit (the settings, and `:save` for them).
- Step 6: Reddit refuses programs without an API key (its JSON says 403,
  its RSS 404 or 429, old.reddit asks for a login), so `[reddit]
  client_id`/`client_secret` in config.toml; tested with fixtures only.
- Step 7: Wikipedia's math is MathML with its TeX in `data-mw`, so the
  converter now reads MathML (also arXiv's `alttext`), for every format.
- Step 9: MkDocs' own theme has no generator tag; its menu bar and search
  script tell it. Links to folders (`guide/`) are their `index.html` now,
  for every format (the snapshot didn't change).
- Step 13: Project Gutenberg was back, and its search and downloads work
  as the parser expected.

- After 0.3.0: Reddit is out again (Jeroen: "forget about Reddit"), since
  it needs an API key of your own.

## 7. API docs (2026-12-04)

Jeroen: API docs as in Dash; DevDocs as the source, a Docs tab in the
library, `gK` and `:doc` to look things up.

1. **A DevDocs doc is a book** (`devdocs.rs`): `tomes docs python~3.14`
   downloads its `index.json` and `db.json` once (into the cache; again
   when DevDocs has a newer one), pages are `db.json`'s HTML (links made
   pages of the book), the outline its types with their pages; `Ctrl-p`
   searches it. The catalog (`docs.json`, 853 docs) is cached for a week.
2. **Look-up**: `tomes docs python~3.14 open`, `:doc open` (in the doc you
   read, or the one that fits), `gK` on a line (its words, the first that
   is an entry); several matches: a picker.
3. **The library's Docs tab**: the downloaded docs, then all of DevDocs
   (type to filter; Enter downloads and opens one).
