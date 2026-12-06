# Plan: Zen mode, the cursor, tabs, sticky headings, a richer outline, package docs

Status: **agreed** (2026-12-06), with every recommendation in section 9.
The previous plan (the library, downloads, the welcome page) is in
[notes/plan-0.6-library.md](notes/plan-0.6-library.md); its last step,
the website, is part of step 15 here.

Decisions (section 9):

- The third tab is the book's title, with `●`; one Reading tab (the last
  book), not a tab per open book.
- Explore is a tab of its own.
- Help's user guide is the website, as a book, downloaded (A.2) with the
  release's version.
- The default cursor stays `line`; in Zen mode `focus = "paragraph"` and
  `cursor = "none"`.
- The outline shows headings and comments by default; the other kinds
  are a choice.
- `:pkg` comes later, after P.1–P.3.

## 0. What this plan covers

| | What | Why |
|---|---|---|
| Z | **Zen mode**: only the text; optionally the rest dimmed except where you are | Reading without anything around it |
| R | **How you see where you are**: the cursor as a line, a block, a sentence, a mark in the margin, or none (the page scrolls, like a web page) | A full-width background bar is one way; it isn't the best one for everyone |
| T | **Tabs at the top**: Start, Library, Reading, Explore, Help | The places tomes has are hidden behind keys; tabs show them and can be clicked |
| S | **Sticky headings** (and a long table's header, a long code block's label) | You always see which section you're in |
| O | **More in the outline**: figures, tables, code blocks, callouts, equations, comments, each with an icon; which ones is up to you | Find "that figure" or "that code" without scrolling |
| P | **Package documentation**: pkgdown, Quarto websites, Great Docs, MkDocs (Material), Sphinx; the function reference as its own part | R and Python packages are documented this way, and they're read like books |

## 1. Steps

Each step ends as usual: `cargo test` (all, incl. tests/e2e), `cargo fmt`,
`cargo clippy --all-targets` without warnings, snapshots identical unless
the step changes what pages look like (then only that, said in the
commit), CHANGELOG, the user guide, a commit. Startup stays instant.

1. **R.1** The cursor's model: what "where you are" is (a line, a block,
   a sentence), apart from how it's drawn. Refactor; snapshots identical.
2. **R.2** The cursor's looks: `line` (now), `block`, `sentence`, `text`,
   `margin`, `none`; `cursor = "…"` and `:set cursor …`.
3. **R.3** Sentences: finding them, `(` and `)` to move by one.
4. **Z.1** Zen mode: `Space z`, `:zen`, `zen = true`; what it hides.
5. **Z.2** Focus: dim everything but the paragraph / sentence / line.
6. **S** Sticky headings, table headers, code labels.
7. **O.1** The outline's entries as kinds (heading, comment, figure,
   table, code, callout, equation) from the model; icons.
8. **O.2** Showing and hiding kinds: in the outline and in the config.
9. **T.1** The tab bar: drawing, keys, clicks; `tabs = "auto"`.
10. **T.2** Explore and Help as pages of their own.
11. **P.1** pkgdown.
12. **P.2** Quarto websites and Great Docs (not books).
13. **P.3** MkDocs Material and Sphinx, checked against real sites;
    the reference (functions) as its own part of the outline and search.
14. **P.4** Package docs in the library (Reference) and in Discover.
15. The website: the library's pages from the previous plan (two columns,
    downloads, the welcome page) and a page per part here (Zen mode and the
    cursor, the tabs, the outline, package docs), with captures.

In parallel: R/Z/S (the text column) with O (the outline) with P (formats)
with T (the frame). R.1 comes before Z.2 and S; O.1 before T.2 (the Help
page's outline).

---

## R. How you see where you are

### What's there now

The cursor is a line (`App::cursor`, an index into the laid-out lines). Its
line gets `style.cursor_line`'s background (`mix:10`), across the text's
width; `scrolloff` lines stay above and below it. `j`/`k` move it, and
the page scrolls when it reaches the edge.

### R.1 The model

- The cursor stays a line (everything that uses it keeps working), and
  gets two things it can tell: **the block** it's in (the paragraph, list
  item, code block, table, …: the laid-out lines' block ids, which the
  folding code has) and **the sentence** it's in (R.3).
- `fn cursor_span(&self, unit) -> Range<usize>` (lines) and, for a
  sentence, the columns on its first and last line. Drawing (R.2), focus
  (Z.2), and copying use it: new `y p` copies the paragraph, `y s` the
  sentence (both free; `y y`, `y b`, `y c`, `y o` exist).

### R.2 The looks

`cursor = "line"` (default, as now), and:

| | What you see |
|---|---|
| `line` | the line's background, as now |
| `block` | the background of the whole paragraph (list item, code block, …) |
| `sentence` | the sentence's background, only behind its text |
| `text` | no background; the paragraph's text brighter (or bold), the rest as is |
| `margin` | a mark `▎` in the left margin, as tall as the paragraph |
| `none` | no cursor: `j`/`k` scroll the page a line, as in a web page or `less`; links and `f` hints work on what's on screen |

- `:set cursor block` tries one; `Space u c` cycles it. `Space u` is a new
  which-key group of toggles (free; `Space t` is the terminal), and
  `:settings` saves what you chose, as it does for styles.
- Styles: `style.cursor_line` (exists), `style.cursor_block`,
  `style.cursor_sentence`, `style.cursor_margin` (its color and glyph).
- `none`: where "the cursor" is used (copy, notes, `▶ send`, search
  from here), the top line of the screen counts. `scrolloff` doesn't
  apply. The status line's position is the screen's.

### R.3 Sentences

- Split a paragraph's text into sentences: ends at `.`, `!`, `?`, `…`
  (and a closing quote or bracket after it) followed by a space and a
  capital, a digit, or an opening quote; not after the usual
  abbreviations (e.g., i.e., etc., Dr., Fig., vs., a list), initials
  ("J. Janssens"), numbers ("3.14"), or inside inline code and math.
  Per language later; English rules for now.
- `(` and `)` go to the previous and next sentence (as in vim); in the
  `sentence` look the page follows.
- Tests: a set of hard sentences (abbreviations, quotes, code, math,
  numbered lists, a sentence across lines).

---

## Z. Zen mode

### Z.1 Only the text

- `Space z` (free; `z` alone is folding and scrolling), `:zen`, and
  `zen = true` in the configuration (start in it). Esc doesn't leave it
  (Esc is too common); `Space z` again does.
- Hides: the outline, the tab bar (T), the status line, the scrollbar.
  The text keeps its width (`width`) and is centered; in a narrow
  terminal it's the whole width.
- What still shows up: the which-key panel, pickers, the command line,
  messages (as a short toast at the bottom, then gone), search's matches.
- When something needs the status line (a search, `:`), it comes for as
  long as it's needed.
- `[zen]` settings: `outline = false`, `status = false`, `tabs = false`,
  `scrollbar = false`, so you can keep one (e.g. the status line). And
  the focus (Z.2) and cursor (R.2) to use in Zen mode, which may differ
  from outside it:

```toml
[zen]
focus = "paragraph"     # none, paragraph, sentence, line
cursor = "none"         # as `cursor`; "none" reads like a web page
status = false
```

### Z.2 Focus

- `focus = "paragraph"`: everything but the cursor's paragraph (R.1's
  block) is dimmed (`style.unfocused`: `dim = true`, or a color mixed
  toward the background, e.g. `color = "mix:40"`, so it works in every
  color scheme). `"sentence"`, `"line"` likewise.
- Code blocks, tables, and figures are a block each: one is in focus as
  a whole.
- Works outside Zen mode too (`focus = …` at the top level); `Space u f`
  cycles none → paragraph → sentence → line.
- With `cursor = "none"`, the focus is the block at the middle of the
  screen (the reading line), and it moves as you scroll.
- Images (kitty/sixel) can't be dimmed; they stay as they are.

### Tests (R and Z)

Unit: block and sentence spans for paragraphs, lists, code, tables; each
cursor look's cells (background where, mark where); `none` scrolls a line
per `j`; focus dims the right lines; Zen hides what `[zen]` says.
E2e: `Space z` and back; `cursor = "none"` and `j` scrolls; `(`/`)`.

---

## S. Sticky headings

**Changed** (2026-12-06): the breadcrumb over the text is gone (Jeroen
didn't want it); what "sticky" meant is the outline: it keeps the chapter
and sections its top rows are in at its top while you scroll it
(`[outline] sticky`, `style.sidebar.pinned`). The rest of this section is
how the breadcrumb was planned.

- When a section's heading has scrolled off the top, it stays on the
  first line of the text (dim, with its number), and its parents before it
  if there's room: `3 Data transformation › 3.2 Rows › 3.2.1 filter()`,
  one line, cut in the middle when too long. The next heading pushes it
  away as it comes up (as in a browser).
- A click on it goes to the heading; it has its own style
  (`style.sticky`).
- Inside a long table: its header row sticks under the heading line. Inside
  a long code block: its label (`r`, `bash`) and buttons (⧉ ▶) stick.
- `sticky = true` (default) / `false`; in Zen mode on as well, unless
  `[zen] sticky = false`.
- Scrolling counts the sticky line: the cursor is never under it.
- Tests: which heading sticks at a given scroll; the breadcrumb's cut;
  the push; a table's header; clicking.

---

## O. More in the outline

### What's there now

The outline is a tree of `SidebarItem`s: a book's chapters and the current
page's headings, and on discussion pages the comments. Closed groups show
their count at the right.

### O.1 Kinds and icons

- `SidebarItem` gets `kind: OutlineKind`: `Chapter`, `Heading`, `Comment`,
  `Figure`, `Table`, `Code`, `Callout`, `Equation` (and `Part` as now).
- From the model, for the current page: a `Block::Figure` with its caption
  (or alt text, or "Figure 3"), a `Block::Table` with its caption, a
  `Block::Code` with its label/caption (Quarto's `lst-` captions, else
  the language and the first line), a `Block::Callout` with its title, a
  `Block::Math` (display) with its number (`(3.2)`) or the first 30
  characters of its TeX. Each under the heading it's in.
- Icons, one column wide, in `style.outline.icon.*` (glyph and color),
  and none for headings by default:

  | heading | figure | table | code | callout | equation | comment |
  |---|---|---|---|---|---|---|
  | (none) | `▣` | `▦` | `‹›` → `❮` | `ⓘ` | `∑` | `✎` |

  (Final glyphs after trying them in the 29 color schemes and a few
  terminal fonts; Nerd Font icons as an option, `icons = "nerd"`.)
- Enter or a click goes there (as headings do); the outline's current
  entry follows the cursor among them too.

### O.2 Which ones

- `[outline] show = ["headings", "comments"]` (default: as now); add
  `"figures"`, `"tables"`, `"code"`, `"callouts"`, `"equations"`;
  `icons = true`.
- In the outline: a line at the top with the kinds as chips
  (`§ ▣ ▦ ❮ ⓘ ∑`), clickable; `t` in the outline opens a small menu
  (which-key style) to toggle each; `:settings` saves what you chose. The
  same toggles are in `Space u o`.
- A filter by kind: `T` in the outline shows only one kind (all figures of
  the page, or of the whole book when it's loaded: "every figure in R4DS"),
  Esc back. (The whole book: the pages that are already laid out, plus the
  rest in the background, as search does.)
- Tests: entries per kind from the fixture pages (DSatCL has figures, code,
  callouts; quarto-book has equations and tables); labels; toggling;
  `show` from the config; the whole-book list.

---

## T. Tabs at the top

### What it is

One line at the top of the screen:

```
 ⌂ Start   ▤ Library   ● R for Data Science   ✦ Explore   ? Help                     g1–g5
```

- **Start**: the welcome page (`tomes:welcome`).
- **Library**: the library page.
- **Reading**: the book you're reading, by its title; with several open
  books (see section 9, Q3) a tab each, up to a limit, `×` to close.
- **Explore**: things to read that you haven't (T.2).
- **Help**: the keys and the user guide, as a page with an outline (T.2).
- Keys: `g 1` … `g 5` (and `Alt-1` … `Alt-5`, where the terminal sends
  them); `g w` (Start) and `Space o` (Library) as now. (`g t`/`g T` are
  next/previous chapter, so tabs don't cycle with them.) A click goes there.
- Each tab keeps where you were (the library's section and selection,
  the reading position, Help's page), so going back and forth costs
  nothing. History (Backspace) stays per tab.
- `tabs = "auto"` (shown when the terminal has ≥ 24 lines), `"always"`,
  `"never"`. Hidden in Zen mode.
- The book's title line (now at the top of the outline) stays; the tab
  bar is above everything.

### T.2 Explore and Help

- **Explore**: a page (like the welcome page, built as the model) with
  what's there to read: a few free books from the list you haven't opened,
  today's top stories (HN/Lobsters, when online and on), a random
  Wikipedia article and the featured one, API docs and package docs
  you might want (P.4), new items in your feeds. Each a link. It refreshes
  when you open it (in the background; the page first, then what comes).
  The library's Discover sections stay; Explore is the short version.
- **Help**: every key, by group (the which-key groups), and the commands,
  as a page: its outline lists the groups ("Moving", "The outline",
  "Search", "Copy and send", …), so you jump to one; search works on it.
  Made from the keymap (so your own keys show), like `?` now, but as a
  page. Below it, the user guide's pages (from the website, as a book,
  cached; or built in?) — see section 9, Q4.

### Tests

The bar's cells and clicks; `g 1`–`g 5`; each tab keeps its place;
`tabs = "never"`; Zen hides it; Help's outline has the groups; Explore
with sources off; e2e: start → `g 2` library → `g 3` back to the book,
same place.

---

## P. Package documentation

### What's there now

Formats: Quarto (books), bookdown, Jupyter Book, mdBook, Sphinx, MkDocs,
man, texinfo, Markdown, Wikipedia, arXiv, feeds, and the generic one. API
docs come from DevDocs. A pkgdown site, a Quarto *website* (not a book),
or a Great Docs site opens with the generic format or the Quarto one,
with a poor outline (no chapters) and the navbar's links as text.

### P.1 pkgdown

- Detect: `pkgdown.yml` next to the site's root (it lists the articles),
  or `<script src="…pkgdown.js">`; `<main id="main">` is the content.
- The book: Home (the README), **Get started** (the vignette named like
  the package), **Reference** (`reference/index.html`: the functions in
  their sections, as in the site's index), **Articles** (from
  `pkgdown.yml`'s `articles`, in their order and groups), **News**
  (`news/index.html`, a section per version).
- A reference page (`reference/filter.html`): usage as a code block,
  Arguments as a definition list, Value, Details, Examples (code with its
  output), See also (links). The outline shows these.
- Search: the function names first (`:fn filter` or the `f:` scope?), then
  the text.
- Fixture: a small pkgdown site, rendered by `render.sh` (R with pkgdown).
  Real ones to try: dplyr, ggplot2, tidyr, usethis.

### P.2 Quarto websites and Great Docs

- A Quarto website: `quarto-` classes without a book's chapter list; the
  sidebar (`#quarto-sidebar`) or the navbar gives the order; sections from
  the sidebar's groups.
- Great Docs (as this project's own site): a Quarto website with `gd-`
  assets; its reference (`reference/`), user guide, changelog. Detect it
  ahead of the plain Quarto website. Fixture: a small one (or a copy of a
  few pages of `docs/_site`).
- quartodoc (Python packages on Quarto): its `reference/index.html` table.

### P.3 MkDocs Material, Sphinx

- Check the existing MkDocs and Sphinx formats against real sites:
  Material for MkDocs (FastAPI, Pydantic, Typer), mkdocstrings' API pages;
  Read the Docs' theme, Furo, pydata-sphinx-theme (pandas, NumPy),
  autodoc's API pages (signatures, parameters). Fix what's wrong.
- The reference as its own part: for every format here, an API page's
  functions/classes are entries in the outline (kind `Function`, icon
  `ƒ`), and a search scope finds them by name.

### P.4 In the library

- A package's docs you've opened are under Yours → **Reference**, beside
  man pages and DevDocs, with a kind label (`pkgdown`, `Great Docs`, …).
- Discover → API docs: DevDocs as now, plus a short list of package
  sites (in the curated list, `books.toml`-like: tidyverse, Posit's
  packages, popular Python packages) with their format.
- Later (not in this plan): `:pkg dplyr` (R: `https://dplyr.tidyverse.org` via CRAN's URL field;
  Python: PyPI's "Documentation" link) opens a package's site. Needs the
  network; asks nothing when it's in your library already.

### Tests

Detection per format (and not of the others); the book's parts and
order; a reference page's blocks; the function entries; `:pkg` URL
lookup against a fixture CRAN/PyPI JSON; e2e: open the pkgdown fixture,
the outline has Reference and Articles, Enter on a function.

---

## 9. Questions

1. **Tabs, the name of the third one**: "Reading" or the book's title
   (recommended: the title, with `●`)?
2. **Explore**: its own tab (recommended), or the library's Discover
   sections are enough (then four tabs)?
3. **Several books open at once**, a tab each (like a browser)? It's a
   big change (App holds one book now; each tab would hold its own book,
   page, history). Recommended: not now; one Reading tab, the last book;
   later if wanted.
4. **Help's user guide**: built in (the docs' Markdown in the binary,
   ~200 KB, works offline) or the website as a cached book (smaller binary,
   needs the web once)? Recommended: the website as a book, downloaded
   with the release's version (A.2's downloads).
5. **The default cursor**: stay `line` (recommended), or `margin`?
6. **Zen's defaults**: `focus = "paragraph"` and `cursor = "none"` in
   Zen mode (recommended), or as outside it?
7. **Outline kinds on by default**: only headings and comments as now
   (recommended), or also figures and tables?
8. **`:pkg`**: worth it now, or later (recommended: later, after P.1–P.3)?
