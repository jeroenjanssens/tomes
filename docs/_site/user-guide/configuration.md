# Configuration

tomes works without configuration. To change its defaults, write them to `~/.config/tomes/config.toml`; `tomes config --init` writes an example with every setting, and `tomes config --check` says what's wrong with your configuration, if anything. How the text looks (`[style]`) is on [Styling](styling.md).

``` toml
colors = "book"             # "terminal": yours; "scheme": a color scheme
dark_scheme = "nord"        # the schemes for dark and light (tomes schemes)
light_scheme = "github-light"
dark = true                 # light or dark (default: what your terminal uses)
width = 82                  # maximum width of the text
code_blocks = "border"      # or "fill"
images = "auto"             # kitty, iterm2, sixel, halfblocks, or none
max_image_rows = 30
mouse = true
hyperlinks = true           # clickable links (OSC 8)
sidebar = true
sidebar_wrap = false        # wrap long titles in the outline (true) or cut them off
sidebar_marks = true        # a ✓ after chapters you've read
fold_output_after = 30      # fold long output (0: never)
clipboard = "auto"          # system, tmux, or osc52
send = "auto"               # where s sends commands: tmux, terminal, clipboard
terminal_position = "auto"  # bottom or right
shell = "/bin/zsh"          # for the terminal in the reader
scrolloff = 4
smooth_scroll = false
keys_preset = "vim"         # or "less"
library_url = "https://tomes.jeroenjanssens.com/books.toml"  # the list of books ("": don't fetch it)
cover_width = 20            # covers in the library's grid, in columns

[keys]
"ctrl-n" = "next-chapter"
"ctrl-p" = "prev-chapter"
```

## Keys

`[keys]` binds keys to actions. A key is a character (`j`, `G`, `?`) or a name (`enter`, `tab`, `space`, `up`, `pagedown`, `f1`), with `ctrl-` or `alt-` in front; sequences are separated by spaces (`"g g"`, `"z a"`). `<leader>` is `Space` (or `,` with the `less` preset). The actions are the names in the help screen (`?`), like `next-chapter`, `find`, `send`, `toggle-colors`.

## The command line inside the reader

`:` opens a command line. `Tab` completes.

| Command | What |
|----|----|
| `:5`, `:chapter scrubbing` | Open a chapter |
| `:open URL`, `:open path` | Open another book |
| `:find text` | Search the whole book |
| `:colors book`, `:scheme nord`, `:light`, `:dark`, `:code border` | Colors |
| `:style minimal`, `:reload` | A style preset; read the style in `config.toml` again |
| `:man jq`, `:refresh` | A man page; download the book again |
| `:width 100`, `:set fold=20`, `:set mouse=off` | Settings for now |
| `:target tmux` | Where commands go |
| `:images` | Which image protocol tomes found |
| `:info` | The book: its title, format, address, and how many pages are loaded |
| `:fold`, `:unfold`, `:bookmarks`, `:web`, `:q` | And more |

## What tomes remembers

`~/.local/state/tomes/state.json` keeps, for every book, where you were, your marks and bookmarks, the chapters you've read, and how far you are; and your choices (colors, light or dark, the color schemes, the style preset, the mouse, the outline, and the library as a list or a grid). Your settings in `config.toml` win over these when tomes starts. `tomes config` shows where both files are. `TOMES_HOME` puts them, and the cache, in another directory.

## The cache

A book from the web is downloaded once and kept in your cache folder (`~/Library/Caches/tomes` on macOS, `~/.cache/tomes` on Linux). For a week after that, tomes reads it from there: it opens at once, and also without the internet. After a week, tomes checks the web again, and uses the cache when it can't reach it.

- `cache_days = 30` in the configuration changes the week; `cache_days = 0` always checks the web.
- `:refresh` in the reader, or `--refresh` on the command line, downloads the book again now.
- `tomes cache` lists the cached books with their size and when they were downloaded; `tomes cache --clear` removes them.

## Environment variables

| Variable | What |
|----|----|
| `TOMES_HOME` | Directory for the configuration and the state |
| `TOMES_NO_QUERY=1` | Ask the terminal nothing at startup (for terminals that don't answer) |
| `TOMES_TIMING=1` | Print how long the first frame took |
| `NO_COLOR` | `cat` prints without colors |
