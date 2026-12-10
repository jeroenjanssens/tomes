# Images, math, and tables

## Images

tomes shows images with the best protocol your terminal supports:

| Protocol | Terminals |
|----|----|
| Kitty graphics | Kitty, Ghostty, Konsole |
| iTerm2 inline images | iTerm2, WezTerm |
| Sixel | foot, Windows Terminal, xterm, mlterm |
| Half blocks (`▀`, two pixels per character) | Every other terminal |

tomes asks the terminal which protocol it supports when it starts. `:images` shows what it found. `--images kitty` (or `iterm2`, `sixel`, `halfblocks`, `none`) forces a choice.

`Enter` on a figure shows it full screen; there, `o` opens it in your image viewer. `Space u i` turns images off and on.

### Inside tmux

tmux passes images to your terminal only with passthrough on:

``` bash
# ~/.tmux.conf
set -g allow-passthrough on
```

Without it, tomes doesn't ask the terminal and uses half blocks.

## Math

In terminals with an image protocol (Kitty, iTerm2, WezTerm, and others), math on its own line is drawn as an image, in the text color and size, using MathJax built into tomes. The first formula of a session takes a moment (MathJax starts on a thread when a page has math); until a formula is drawn, its TeX shows. Formulas are cached after that.

- `yc` on a formula copies its TeX.
- `Enter` shows the formula larger.
- Search finds formulas by their TeX.
- A formula MathJax can't read stays as TeX; the status line says so once.

With half blocks or `images = "none"`, and in `tomes cat`, math is shown as text: Unicode where possible (∑ᵢ₌₁ⁿ xᵢ, √x, ℝ), and TeX where it isn't (matrices, for example). Math inside a sentence is always text, since an image can't wrap with it.

## Tables

Tables get borders and keep their alignment. When a table is wider than the text, tomes shrinks its widest columns and wraps their cells. When that's not enough, the table keeps its natural width and scrolls sideways, with a scroll bar at its bottom. `h` and `l` (or `zh` and `zl`, or the arrow keys) scroll it; an arrow shows there's more.

`Enter` on a table shows it full screen. `yb` copies it as tab-separated values.

tomes

``` term-output
tomes "$TOMES_DOCS_ROOT/tests/fixtures/quarto-book/_book" -c tables
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book                    │                                                                           █
  Preface ✓                      │ 1  Tables                                                                 █
▾ Part One                       │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  █
├─▾ 1  Tables                    │                                                                           █
│ ├─  1.1 Math                   │ Table 1.1: Some tools                                                     █
│ ╰─  1.2 Wide                   │ ┌────────┬───────────────────────────────────────────────────┬─────────┐  █
╰─  2  Code                      │ │ Tool   │ Description                                       │ Version │  █
                                 │ ╞════════╪═══════════════════════════════════════════════════╪═════════╡  █
                                 │ │ jq     │ Command-line JSON processor                       │   1.8.1 │  █
                                 │ ├────────┼───────────────────────────────────────────────────┼─────────┤  █
                                 │ │ csvkit │ A suite of utilities for converting to and        │   2.0.1 │  █
                                 │ │        │ working with CSV, the king of tabular file        │         │  █
                                 │ │        │ formats                                           │         │  █
                                 │ ├────────┼───────────────────────────────────────────────────┼─────────┤  █
                                 │ │ xsv    │ Fast CSV toolkit                                  │  0.13.0 │  █
                                 │ └────────┴───────────────────────────────────────────────────┴─────────┘  █
                                 │                                                                           │
                                 │ See Table 1.1.                                                            │
                                 │                                                                           │
                                 │ ┌────────────┬───────────┐                                                │
                                 │ │ Grid       │ Table     │                                                │
                                 │ ╞════════════╪═══════════╡                                                │
                                 │ │ Multi line │ a list    │                                                │
                                 │ │            │ in a cell │                                                │
                                 │ └────────────┴───────────┘                                                │
                                 │                                                                           │
                                 │ ┌───────┬───┐                                                             │
                                 │ │ Span  │ C │                                                             │
 1  Tables                                                     ▶ terminal  term  1 min · 2 min left  2/3  Top 
```

Captions, header rows, cells that span columns, and cells with lists or several paragraphs all work.
