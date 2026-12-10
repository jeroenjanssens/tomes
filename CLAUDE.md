# tomes

A terminal reader, in Rust (ratatui), for books made with Quarto, bookdown,
Jupyter Book, and mdBook: on the web (cached) or on disk. Distributed on PyPI
(`uvx tomes`, maturin `bindings = "bin"`), crates.io, and GitHub releases.
Website: https://tomes.jeroenjanssens.com (Great Docs, in `docs/`).

## Current work

**[PLAN.md](PLAN.md)** is the current plan: Zen mode and the cursor, tabs
at the top, sticky headings, more in the outline, and package docs. Work through its steps
in order (section "1. Steps"). The plans before it are in `notes/`
(`plan-0.2-formats.md`, `plan-0.3-library.md`, `plan-0.4-reader.md`,
`plan-0.5-architecture.md`, `plan-0.6-library.md`); `notes/architecture.md` is how the crate is
organized, with two reviews.

- `notes/default-config.toml`: the complete default configuration with
  every planned style key; its `[style]` becomes `assets/style.toml`.
- `notes/related-tools.md`: how tomes differs from epy, glow, w3m, info,
  Dash, …; becomes a page on the website (notes/plan-0.3-library.md, J).
- quarto-term (whose 29 color schemes tomes will use) is at
  `~/repos/mine/quarto-term`; the schemes are
  `_extensions/term/themes/*.css`.
- dsatcl (tomes with *Data Science at the Command Line* built in) is in
  `~/repos/mine/data-science-at-the-command-line/dsatcl`; it depends on
  tomes by git tag. Changes to the library API (`tomes::main`,
  `Profile`, `Companion`) must keep it building.

## Layout

- `src/formats/`: one module per book format (`quarto`, `bookdown`,
  `jupyterbook`, `mdbook`, `generic`), the `Format` trait (`mod.rs`), the
  shared HTML converter (`html.rs`), code colors (`highlight.rs`: Pandoc,
  Pygments, syntect), CSS colors (`css.rs`).
- `model.rs` (the document model), `layout/` (model → lines; tables,
  code, comments), `ui.rs` (drawing), `app/` (state and keys, a file per
  area: books, navigation and history, keys, commands, pickers, search
  scopes, sidebar, feeds, mouse, …), `reader.rs` (the terminal and the
  event loop), `theme.rs` (colors), `book.rs`, `source.rs` (the sources),
  `address.rs` (what you type or click, as an `Address`: parsed once,
  opened, its key), `env.rs` (settings fixed at start-up), `tasks.rs`
  (background work that can be cancelled) and `net.rs` (the HTTP
  client), `model/build.rs` (pages tomes makes itself, as the model), `library.rs` (`library.toml`), `libpage/`
  (the library page; `docs.rs` its Docs tab), `feed/` (feeds, "All
  unread", "Starred"), `news.rs` (Hacker News, Lobsters, Slashdot),
  `scopes/` (the web's search scopes), `cli.rs`, `config.rs` (also
  `[sources]`), `search.rs`, `images.rs`, `termpane.rs` (the terminal
  inside the reader), `tests.rs`, `tests/e2e/` (the real reader in a pty:
  startup, opening, going back, the outline, search, feeds, discussions,
  sources, which-key).
- `tests/fixtures/`: a copy of DSatCL's HTML, and one small book per format
  (`src/` plus the rendered HTML, committed). `tests/fixtures/render.sh`
  renders them again (needs quarto; R with bookdown; `uvx --from
  'jupyter-book<2'`; mdbook; groff, mandoc, Homebrew's texinfo; `uvx` for
  Sphinx and MkDocs); the tests don't need those tools.

## Commands

```bash
cargo build --release
cargo test                     # all tests, against the fixtures
cargo fmt && cargo clippy --all-targets
scripts/snapshot.sh /tmp/before            # every fixture page, as tomes shows it
scripts/snapshot.sh /tmp/after && diff -r /tmp/before /tmp/after
scripts/snapshot.sh /tmp/before "$(scripts/build-at.sh REF)"   # as it was at a commit
docs/build.sh                  # the website, into docs/_site (commit it)
```

## Rules

- **Behavior that shouldn't change, doesn't**: for refactors (like the
  styles' steps in notes/plan-0.3-library.md, F.5), take a snapshot before
  and after; they must be identical. Say so in the commit message.
- **Test and commit early and often**: each step of the plan ends with
  `cargo test`, `cargo fmt`, clippy clean for new code, and a commit. Try new
  formats on real books too (`tomes -b URL toc`, `tomes -b URL cat N`).
- **tmux**: never touch the tmux server Jeroen works in. Use
  `scripts/tmux-test.sh` (its own server, `-L tomes-test`) to run the reader
  and capture its screen, and kill that server when done.
- **Keep your runs out of Jeroen's files**: run tomes with
  `TOMES_HOME=$(mktemp -d)` (configuration, state, and cache go there), and
  `TOMES_NO_QUERY=1` in tmux and in captures. When a test copies (`yc`, the
  docs captures), put `clipboard = "osc52"` in `$TOMES_HOME/config.toml`, so
  Jeroen's clipboard isn't overwritten.
- **Python**: only through `uv` / `uvx`, never `pip`.
- **Commits, PRs, issues**: Jeroen Janssens is the only author. No
  `Co-Authored-By` lines, and no mention of Claude or AI anywhere.
  Messages: a short plain-English subject ("Read mdBook books"), and a body
  that says what and why.
- **Pushing**: pushing `main` after a step is fine. Tags and releases (a
  `vX.Y.Z` tag runs `.github/workflows/release.yml`: PyPI, crates.io, GitHub)
  only when Jeroen asks. 0.3.0 is the latest release; put new changes in
  an `## Unreleased` section at the top of CHANGELOG.md.
- **The README is made from the homepage**: `docs/build.sh` renders
  `docs/index.qmd` to `README.md` (as quarto-term does). Edit the homepage,
  never the README; links into the site are full URLs.
- **The website**: `docs/build.sh` runs the `{term}` captures (quarto-term)
  with the release binary, and keeps their cache in `docs/demos/term-cache`
  (commit new entries). `docs/_site` is committed and published as is.
  Great Docs is pinned to a development commit in `docs/build.sh`.
- **Writing** (docs, help texts, messages): follow
  [notes/writing.md](notes/writing.md): plain, short sentences, concrete
  examples, the reader's point of view, only what's true (checked against
  the code), no fluff. No marketing language.
