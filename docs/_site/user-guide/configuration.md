# Configuration

tomes works without configuration. To change its defaults, write them to `~/.config/tomes/config.toml`. `tomes config --init` writes an example with every setting, if you don't have a configuration yet. `tomes config --check` says what's wrong with your configuration, if anything, including key conflicts and style errors.

`tomes config` (no flags) prints where the configuration, state, and cache are.

## Settings

| Setting | Values | Default | What it does |
|----|----|----|----|
| `start` | `"last"`, `"library"`, `"welcome"` | `"last"` | What opens when you start without a book |
| `tabs` | `"auto"`, `"always"`, `"never"` | `"auto"` | The tab bar; `"auto"` shows it when the terminal has ≥ 24 lines |
| `colors` | `"terminal"`, `"book"`, `"scheme"` | `"terminal"` (then what you chose) | Where colors come from; see [Styling](styling.md) |
| `dark_scheme` | scheme name | `"github-dark"` | The scheme for dark mode (`Space u l`) |
| `light_scheme` | scheme name | `"github-light"` | The scheme for light mode |
| `dark` | `true`, `false` | (detected) | Light or dark; default: what your terminal uses |
| `width` | number | `82` | Maximum width of the text |
| `code_blocks` | `"fill"`, `"border"`, `"rounded"` | `"fill"` | Code block appearance; `Space u k` cycles |
| `code_header` | `true`, `false` | `true` | Language label and ⧉ copy / ▶ send on code blocks; `Space u h` |
| `images` | `"auto"`, `"kitty"`, `"iterm2"`, `"sixel"`, `"halfblocks"`, `"none"` | `"auto"` | Image protocol; see [Images](images-math-tables.md) |
| `max_image_rows` | number | `30` | Tallest an image may be, in rows |
| `mouse` | `true`, `false` | `true` | Mouse support; `Space u m` |
| `hyperlinks` | `true`, `false` | `true` | Clickable links (OSC 8) |
| `sidebar` | `true`, `false` | (saved) | Show the outline when there's room |
| `sidebar_wrap` | `true`, `false` | (saved) | Wrap long outline titles or cut them off; `Space u w` |
| `sidebar_marks` | `true`, `false` | (saved) | ✓ after chapters you've read; `Space u r` |
| `reading_time` | `true`, `false` | (saved) | Reading time in the status line; in the list of toggles (`Space u u`) |
| `fold_output_after` | number | `30` | Fold terminal output with more lines than this; `0` never folds |
| `clipboard` | `"auto"`, `"system"`, `"tmux"`, `"osc52"` | `"auto"` | Clipboard method; `osc52` works over SSH |
| `send` | `"auto"`, `"tmux"`, `"terminal"`, `"clipboard"` | `"auto"` | Where `s` sends commands |
| `terminal_position` | `"auto"`, `"bottom"`, `"right"` | `"auto"` | Where the in-reader terminal opens |
| `shell` | path | `$SHELL` | The shell for the in-reader terminal |
| `scrolloff` | number | `4` | Lines to keep above and below the cursor |
| `smooth_scroll` | `true`, `false` | `false` | Animate half-page and page scrolling |
| `cursor` | `"line"`, `"block"`, `"sentence"`, `"text"`, `"margin"`, `"none"` | `"line"` | Cursor look; `Space u c` cycles; see [Zen mode](zen.md) |
| `line_numbers` | `"off"`, `"absolute"`, `"relative"`, `"both"` | `"off"` | Line numbers; `Space u n` cycles |
| `address_bar` | `true`, `false` | `false` | Address bar at the top; `Space u a` |
| `focus` | `"none"`, `"paragraph"`, `"sentence"`, `"line"` | `"none"` | Dim everything outside the cursor's block; `Space u f` |
| `keys_preset` | `"vim"`, `"less"` | `"vim"` | Key layout; see [Keys](keys.md) |
| `which_key` | `true`, `false` | `true` | Which-key hints after a prefix |
| `which_key_delay` | number | `300` | Milliseconds before the which-key panel opens |
| `search_scope` | `"book"`, `"section"`, `"page"`, `"library"`, `"last"` | `"book"` | Where `Ctrl-p` starts |
| `bidi` | `"tomes"`, `"terminal"`, `"off"` | `"tomes"` | Right-to-left text handling; see [Right-to-left](right-to-left.md) |
| `cache_days` | number | `7` | Days a web book comes from the cache; `0` always checks the web |
| `cache_size` | `"500 MB"`, `"1 GB"`, bytes, `"0"` | `"500 MB"` | Maximum cache size; oldest files removed first; `"0"` removes the cap |
| `library_url` | URL | library URL | Where the list of free books comes from; `""` uses only your own list |
| `cover_width` | number | `20` | Width of book covers in the library grid, in columns |

Settings that control colors and style are in [Styling](styling.md).

## Where the files are

| What | macOS | Linux |
|----|----|----|
| Configuration | `~/.config/tomes/config.toml` | `~/.config/tomes/config.toml` |
| State (position, bookmarks, notes) | `~/.local/state/tomes/state.json` | `~/.local/state/tomes/state.json` |
| Cache (books from the web) | `~/Library/Caches/tomes` | `~/.cache/tomes` |
| Downloads (kept books, API docs) | `~/Library/Application Support/tomes` | `~/.local/share/tomes` |

`TOMES_HOME` overrides all of them and puts everything in one directory.

`XDG_CONFIG_HOME`, `XDG_STATE_HOME`, and `XDG_CACHE_HOME` are respected on Linux.

## Environment variables

| Variable | What |
|----|----|
| `TOMES_HOME` | Puts the configuration, state, cache, and downloads in one directory |
| `TOMES_NO_QUERY=1` | Don't ask the terminal anything at startup; use when the terminal doesn't answer |
| `TOMES_TIMING=1` | Print how long the first frame took and when the book was open |
| `NO_COLOR` | `cat` prints without colors |

## `[keys]`

`[keys]` gives actions their keys. The action's name, then one key or a list; the keys you give replace that action's defaults entirely.

``` toml
[keys]
leader = ","               # the leader key (default: "space"; "," with the less preset)
next-chapter = ["ctrl-n", "] C"]
half-down = []             # no key; d and Ctrl-d do nothing
```

Action names are in `?` or `Ctrl-p >`. `tomes keys` lists every action with its current keys. See [Keys](keys.md) for more.

## `[sources]`

By default every source is on. Add a `[sources]` section to control which ones are active.

``` toml
[sources]
# Only these (new sources added in a later version stay off until you add them):
include = ["books", "wikipedia", "man", "tldr", "devdocs", "github"]

# Or everything but these (new sources come on automatically):
# exclude = ["hacker-news", "slashdot", "lobsters"]
```

Both forms may appear together.

| Name              | What                                |
|-------------------|-------------------------------------|
| `books`           | Curated list of free books          |
| `gutenberg`       | Project Gutenberg catalog           |
| `standard-ebooks` | Standard Ebooks catalog             |
| `feeds`           | Your feeds                          |
| `hacker-news`     | Hacker News stories and discussions |
| `lobsters`        | Lobsters stories and discussions    |
| `slashdot`        | Slashdot news and discussions       |
| `wikipedia`       | Wikipedia articles                  |
| `arxiv`           | arXiv papers                        |
| `github`          | GitHub repositories                 |
| `devdocs`         | API docs from DevDocs               |
| `man`             | Man pages on this computer          |
| `info`            | Info manuals on this computer       |
| `tldr`            | tldr pages                          |
| `help`            | A command's `--help` as a page      |

A source that's off: its tab, entries, commands, and keys go. Its addresses open as plain web pages. Books you read from an off source stay in your state and come back when you turn it on. `tomes sources` lists them all.

## `[style]`

`[style]` changes what any element looks like. See [Styling](styling.md).

## `[zen]`

Controls what's visible in Zen mode and the cursor and focus to use inside it. `Space z` toggles Zen mode.

``` toml
[zen]
enabled = false      # start in Zen mode on every launch
cursor = "none"      # cursor look in Zen (default: "none")
focus = "paragraph"  # focus in Zen (default: "paragraph")
tabs = false         # keep the tab bar visible in Zen
status = false       # keep the status line visible
outline = false      # keep the outline visible
scrollbar = false    # keep the scrollbar visible
```

See [Zen mode](zen.md).

## `[outline]`

``` toml
[outline]
show = ["headings", "comments", "functions"]  # default; add "figures", "tables", "code", "callouts", "equations"
icons = true      # icons before block entries (▣ ▦ ❮ ⓘ ∑ ✎)
guides = "rounded"  # tree lines: "rounded" (╰─), "square" (└─), or "none"
sticky = true     # keep the section you're in at the top while you scroll
```

## `[feeds]`

``` toml
[feeds]
ignore = ["title:word", "author:name", "link:domain"]
```

Items matching any pattern are hidden in every feed.

## Saving settings from the reader

What you switch in the reader (the mouse, the outline, light or dark, the cursor look) is remembered across runs. Your `config.toml` wins over the saved choice when tomes starts. `:settings` writes the settings you changed into `config.toml` so the file agrees with what you have set, changing only those lines.
