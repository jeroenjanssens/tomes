# Troubleshooting

## Images are colored blocks

Your terminal has no image protocol, or tomes runs in tmux without passthrough. See [Images](images-math-tables.md); `:images` shows what tomes found.

## Images don't show, or tomes hangs at startup

Some terminals don't answer when tomes asks what they support. Start with `--images halfblocks` (or `--no-images`), or set `TOMES_NO_QUERY=1`.

## Math is shown as text

Math is drawn as an image only where real images can be shown (Kitty, iTerm2, Sixel; inside tmux with `set -g allow-passthrough on`). Elsewhere, and inside a sentence, it's shown as Unicode, or as its TeX when part of it can't be written that way.

## Colors look wrong

Your terminal's palette may be hard to read with some books: `Space u C` cycles through terminal colors, the book's colors, and a scheme. `Space u l` switches light and dark. In a terminal without 24-bit color, tomes uses the nearest of 256 colors; set `COLORTERM=truecolor` if your terminal does have 24-bit color.

## I can't select text

tomes uses the mouse, so your terminal doesn't select text. Hold Shift (Option in iTerm2) while you drag, or press `Space u m` to turn the mouse off. You can also use `v` or `V` in tomes to select lines.

## Copying does nothing

Over SSH and in containers, tomes copies with OSC 52. Your terminal must allow it (in iTerm2: *Applications in terminal may access clipboard*), and in tmux: `set -g set-clipboard on`.

## A book doesn't open

Point tomes at a book's rendered output (`_book`, `_site`, `docs`, `_build/html`, `book`), not at the source files. `:info` shows which format tomes found and how many pages are loaded.

tomes reads Quarto books, bookdown (GitBook and bs4_book), Jupyter Book 1, and mdBook. Books in an unsupported format are read as a single page.

## An EPUB doesn't open

An EPUB with DRM (from most stores) can't be read: tomes says so. Books without DRM -- from Project Gutenberg, Standard Ebooks, or publishers that sell them DRM- free -- open with `tomes book.epub`.

## A book opens but looks wrong

`:info` shows the format tomes detected. If it's wrong (tomes read a Quarto site as a generic page, for example), check that you're pointing at the rendered output directory and that the format is in the [supported list](formats.md).

## The terminal inside the reader doesn't start

`send = "tmux"` or `send = "terminal"` in `config.toml` controls where `s` sends commands. If the terminal pane doesn't start, check that `shell` is set to a shell that exists on your computer.

## Something else

[Open an issue](https://github.com/jeroenjanssens/tomes/issues), with `tomes --version`, your terminal, and the book.
