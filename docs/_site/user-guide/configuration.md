# Configuration

tomes works without configuration. To change its defaults, write them to `~/.config/tomes/config.toml`; `tomes config --init` writes an example with every setting, and `tomes config --check` says what's wrong with your configuration, if anything. How the text looks (`[style]`) is on [Styling](styling.md).

``` toml
start = "last"              # without a book: "last", "library", or "welcome"
tabs = "auto"               # tab bar: "auto" (≥ 24 lines), "always", or "never"
colors = "book"             # "terminal": yours; "scheme": a color scheme
dark_scheme = "nord"        # the schemes for dark and light (tomes schemes)
light_scheme = "github-light"
dark = true                 # light or dark (default: what your terminal uses)
width = 82                  # maximum width of the text
code_blocks = "border"      # or "fill", or "rounded"
code_header = true          # a code block's language and ⧉ copy / ▶ send (Space u h)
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
cursor = "line"             # "line", "block", "sentence", "text", "margin", or "none" (Space u c cycles)
line_numbers = "off"        # "off", "absolute", "relative", or "both" (Space u n cycles)
address_bar = false         # where you are, at the top (Space u a)
focus = "none"              # dim everything outside the cursor's block: "none", "paragraph", "sentence", or "line"
smooth_scroll = false
keys_preset = "vim"         # or "less"
cache_size = "500 MB"       # maximum cache size; oldest files go first ("0": no cap)
library_url = "https://tomes.jeroenjanssens.com/library.toml"  # the list of books ("": don't fetch it)
cover_width = 20            # covers in the library's grid, in columns

[zen]
# enabled = true            # start in Zen mode on every launch
cursor = "none"             # cursor look in Zen (default: "none")
focus  = "paragraph"        # focus in Zen (default: "paragraph")
# tabs = false              # keep these visible in Zen (all off by default)
# status = false
# outline = false
# scrollbar = false

[outline]
show = ["headings", "comments", "functions"]  # add "figures", "tables", "code", "callouts", "equations"
icons = true
guides = "rounded"   # or "square", "none"
sticky = true

[keys]
next-chapter = ["ctrl-n", "] C"]
prev-chapter = ["ctrl-b", "[ C"]
```

## Keys

`[keys]` gives actions their keys: an action's name, then one key or a list of them. These replace the action's own keys, so list the ones you want to keep too; `[]` leaves an action without a key. The names are in the command palette (`Ctrl-p`, then `>`), like `next-chapter`, `find`, `send`, `toggle-colors`.

``` toml
[keys]
next-chapter = ["ctrl-n", "] C", ">"]
refresh = "g R"
toggle-outline-wrap = "<leader> u w"
half-down = []                       # d and Ctrl-d do nothing
```

A key is a character (`j`, `G`, `?`) or a name (`enter`, `tab`, `space`, `up`, `pagedown`, `f1`), with `ctrl-` or `alt-` in front; a sequence has spaces between its keys (`"g g"`, `"z a"`). `<leader>` is `Space` by default (`,` with the `less` preset, or set it in `[keys]` with `leader = ","` or any other single key token). A key you give an action does nothing else anymore.

`tomes keys` lists every action with its keys, as they are after your `[keys]`. `tomes config --check` also says when a key of yours keeps others from working (`g` alone would make `gg` impossible), and when an action lost all its keys to other actions.

`[keys]` written the way 0.2.0 had it, a key and its action (`"ctrl-n" = "next-chapter"`), still works and adds that key; `tomes config --check` shows how to write it the new way.

## Which-key hints

After pressing a prefix key (`Space`, `g`, `z`, …), tomes waits a moment and then shows a panel listing the keys that can follow. Two settings control this:

``` toml
which_key = true        # set to false to turn off the panel
which_key_delay = 300   # milliseconds to wait before the panel opens
```

## Search scope

`Ctrl-p` opens the search at the Book scope by default. `search_scope` in `config.toml` changes where it starts:

| Value       | Starts at                                 |
|-------------|-------------------------------------------|
| `"book"`    | Book (default)                            |
| `"section"` | Section (the heading you are in)          |
| `"page"`    | Page (the current chapter)                |
| `"library"` | Library (all your books)                  |
| `"last"`    | The scope you used last, kept across runs |

``` toml
search_scope = "last"
```

## The command palette

`Ctrl-p` searches the book; type `>` first and it lists every command instead (or press `?`). Each one shows its name, its keys, and, for a setting, whether it's on. Type a few words to narrow it down (`>outline`, `>dark`, `>man`), and `Enter` runs the one you picked. The commands you used last come first. A command that needs something more (`:man NAME`, `:width N`) opens the command line with the start typed for you.

The settings that are only in `config.toml` are in it too, with what they are now: `:set hyperlinks=off`, `:set terminal=right` (or `bottom`, `auto`), `:set clipboard=osc52`, `:set keys=less`, `:set scrolloff=4`, `:set fold=30`, `:set smooth=on`.

## Saving settings

What you switch in the reader (the mouse, the outline, light or dark, code blocks) is kept for next time, unless `config.toml` says otherwise: the file wins when tomes starts. `:settings` (also in the palette) writes the settings you changed into `config.toml`, so the file agrees: it changes only those lines and leaves the rest of the file as it is.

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
| `:save`, `:save FILE`, `:w` | Save the current page as Markdown |
| `:subscribe`, `:subscribe URL` | Add the feed on this page (or any URL) to your feeds |
| `:settings` | Write the style settings you changed to `config.toml` |
| `:fold`, `:unfold`, `:bookmarks`, `:web`, `:q` | And more |

## Zen mode

`Space z` toggles Zen mode. The `[zen]` section controls what stays visible and the cursor and focus to use inside Zen. See [Zen mode](zen.md).

``` toml
[zen]
enabled = true       # start in Zen mode on every launch (default: false)
cursor = "none"      # cursor look in Zen (default: "none")
focus  = "paragraph" # focus in Zen (default: "paragraph")
tabs      = false    # keep the tab bar visible in Zen (default: false)
status    = false    # keep the status line visible (default: false)
outline   = false    # keep the outline visible (default: false)
scrollbar = false    # keep the scrollbar visible (default: false)
```

## The outline's kinds

`[outline] show` lists which kinds of entries appear in the outline. See [Kinds and icons](navigating.md#kinds-and-icons).

``` toml
[outline]
show = ["headings", "comments", "functions"]  # default
# add "figures", "tables", "code", "callouts", "equations"
icons = true    # show icons before block entries (default: true)
guides = "rounded"  # the tree's lines: "rounded", "square", or "none"
sticky = true       # keep the chapter and sections you're in at the top
```

## What tomes remembers

`~/.local/state/tomes/state.json` keeps, for every book, where you were, your marks and bookmarks, the chapters you've read, and how far you are; and your choices (colors, light or dark, the color schemes, the style preset, the mouse, the outline, and the library as a list or a grid). Your settings in `config.toml` win over these when tomes starts. `tomes config` shows where both files are. `TOMES_HOME` puts them, and the cache, in another directory.

## Which sources to use

By default every source is on. Add a `[sources]` section to turn some off.

``` toml
[sources]
# Only these (sources added in a later version stay off until you add them):
include = ["books", "wikipedia", "man", "tldr", "devdocs", "github"]

# Or everything but these (new sources come on automatically):
# exclude = ["hacker-news", "slashdot", "lobsters"]
```

Both forms may appear together: a source must be in `include` and not in `exclude` to be on.

The names (run `tomes sources` to see the full list with descriptions):

| Name | What |
|----|----|
| `books` | Curated list of free books (Discover) |
| `gutenberg`, `standard-ebooks` | Ebook catalogs searched from Discover |
| `feeds` | Your feeds (the Feeds tab) |
| `hacker-news`, `lobsters`, `slashdot` | News sites with discussions |
| `wikipedia` | Wikipedia |
| `arxiv` | arXiv papers |
| `github` | GitHub repositories |
| `devdocs` | API docs (the Docs tab, `gK`, `:doc`) |
| `man`, `info`, `tldr` | Collections on this computer |
| `help` | A command's `--help` as a page (`:help rg`) |

A wrong name is an error that `tomes config --check` reports.

What off means: a source that's off isn't offered anywhere and tomes doesn't contact it. Its library tab, entries, commands, and keys go. Its addresses (links you follow or type) open as plain web pages instead of the source's book. Books you read from an off source stay in your state and come back when you turn it on again.

## The cache

A book from the web is downloaded once and kept in your cache folder (`~/Library/Caches/tomes` on macOS, `~/.cache/tomes` on Linux). For a week after that, tomes reads it from there: it opens at once, and also without the internet. After a week, tomes checks the web again, and uses the cache when it can't reach it.

- `cache_days = 30` in the configuration changes the week; `cache_days = 0` always checks the web.
- `cache_size = "500 MB"` sets the maximum size of the cache; when the cache is over it, the oldest files go first at start-up. Use `"1 GB"`, `"200 MB"`, or a number of bytes; `"0"` removes the cap.
- `:refresh` in the reader, or `--refresh` on the command line, downloads the book again now.
- `tomes cache` shows the cache size, the downloads size, and the biggest entries in each; `tomes cache --clear` removes the cache.

## Downloads

API docs (from DevDocs), EPUBs from catalogs, and feed archives are downloads you chose to keep. They go in your data folder (`~/Library/Application Support/tomes` on macOS, `~/.local/share/tomes` on Linux), not the cache. The OS won't clear them when the disk is full. `tomes cache --clear` leaves them alone.

**Saving a web book for offline use**: type `:download` in the reader to fetch every page of the current web book and its images into the data directory. The status line shows progress: "Downloading R for Data Science · 12 of 38 pages". When it finishes, the book opens from the data directory; no network connection is needed. If pages were missed on a previous run, `:download` fetches only those. When you open a book whose download is older than `cache_days`, tomes refreshes it in the background.

## Environment variables

| Variable | What |
|----|----|
| `TOMES_HOME` | Directory for the configuration, state, cache, and downloads |
| `TOMES_NO_QUERY=1` | Ask the terminal nothing at startup (for terminals that don't answer) |
| `TOMES_TIMING=1` | Print how long the first frame took, and when the book was open |
| `NO_COLOR` | `cat` prints without colors |
