# Keys

tomes uses Vim's keys by default: `j`/`k` to move, `/` to search, `gg` to go to the top. If you're not a Vim user, the arrow keys, Page Up/Down, and the mouse all work too. `?` opens the help screen with every key.

## Presets

`keys_preset = "vim"` (the default) gives you Vim's movement keys. `keys_preset = "less"` gives you `less`'s:

| less key | Action             |
|----------|--------------------|
| `Space`  | Down a screen      |
| `b`      | Up a screen        |
| `d`      | Down half a screen |
| `u`      | Up half a screen   |
| `g`      | Top                |
| `e`      | Down a line        |
| `y`      | Up a line          |
| `h`      | Help               |

The less preset also changes the leader to `,` (see below) and removes the `g` and `y` prefix groups from Vim.

## The leader

Many keys start with the leader, `Space` by default (shown as `Space e`, `Space z`, …). With `keys_preset = "less"`, the leader is `,`.

To use a different key:

``` toml
[keys]
leader = ","
```

The leader must be a single key token (`"space"`, `","`, `"\\"`, `"alt-l"`).

## Counts

Most movement keys take a count: `5j` moves down five lines, `50%` goes to 50% of the page, `3>` goes forward three chapters. Type the number, then the key.

## Which-key hints

After pressing a prefix (`Space`, `g`, `z`, `[`, `]`, `y`, `Ctrl-w`), tomes waits a moment and then shows a panel listing the keys that can follow. Each entry shows the key and what it does. Press the next key to run the action, `Backspace` to close the panel, or `Esc` to cancel.

``` toml
which_key = true        # set false to turn it off
which_key_delay = 300   # milliseconds before the panel opens
```

## The command palette

`?` lists every command, in groups: press a letter to narrow it down, `Enter` to run it. `Ctrl-p` opens search; type `>` first (or press `?`) to list commands instead. The commands you used last come first.

## `Space u` toggles

`Space u` is the toggles group. `Space u u` lists all of them and lets you switch several at once.

| Key         | What                                              |
|-------------|---------------------------------------------------|
| `Space u m` | Mouse on or off                                   |
| `Space u i` | Images on or off                                  |
| `Space u k` | Code block style (background, border, or rounded) |
| `Space u C` | Colors: terminal, book, or scheme                 |
| `Space u l` | Light or dark                                     |
| `Space u w` | Wrap long outline titles or cut them off          |
| `Space u r` | ✓ after chapters you've read                      |
| `Space u c` | Cycle the cursor look                             |
| `Space u n` | Cycle line numbers                                |
| `Space u a` | Address bar at the top                            |
| `Space u h` | Code block language and copy/send buttons         |
| `Space u o` | Toggle outline entry kinds                        |
| `Space u O` | List all entries of one kind across the book      |
| `Space u f` | Cycle focus (none, paragraph, sentence, line)     |
| `Space u u` | List all toggles                                  |

## Customizing keys

`[keys]` in `config.toml` gives actions their keys. The action's name, then one key or a list:

``` toml
[keys]
next-chapter = ["ctrl-n", "] C"]  # these keys, no others
half-down = []                     # no key: action is unreachable
refresh = "g R"
toggle-outline-wrap = "<leader> u w"
```

The names are in the command palette (`?` or `Ctrl-p >`). `tomes keys` lists every action with its current keys. `tomes config --check` says when a key of yours prevents a sequence from working (binding `g` alone blocks `gg`), or when an action lost all its keys to other actions.

An older form (`"ctrl-n" = "next-chapter"`) still works and adds that key to the action's defaults. `tomes config --check` shows how to write it the new way.

A key is a character (`j`, `G`, `?`) or a name (`enter`, `tab`, `space`, `up`, `pagedown`, `f1`), optionally with `ctrl-` or `alt-` in front. A sequence has spaces between its parts (`"g g"`, `"z a"`). `<leader>` stands for the leader key.

## Default keys

Every key in the Vim preset, by group. After `[keys]`, run `tomes keys` to see what's current.

### Moving

| Keys                      | Action                                     |
|---------------------------|--------------------------------------------|
| `j` `↓`                   | Down a line                                |
| `k` `↑`                   | Up a line                                  |
| `Ctrl-d`                  | Down half a screen                         |
| `Ctrl-u`                  | Up half a screen                           |
| `Ctrl-f` `PageDown`       | Down a screen                              |
| `Ctrl-b` `PageUp`         | Up a screen                                |
| `Ctrl-e`                  | Scroll text down a line (cursor stays)     |
| `Ctrl-y`                  | Scroll text up a line                      |
| `gg` `Home`               | Top of the page (with count: line N)       |
| `G` `End`                 | Bottom of the page                         |
| `H`                       | Cursor to the top of the screen            |
| `M`                       | Cursor to the middle of the screen         |
| `L`                       | Cursor to the bottom of the screen         |
| `zz`                      | Scroll so the cursor line is in the middle |
| `zt`                      | Scroll so the cursor line is at the top    |
| `zb`                      | Scroll so the cursor line is at the bottom |
| `%`                       | Go to N% of the page                       |
| `}`                       | Next paragraph                             |
| `{`                       | Previous paragraph                         |
| `)`                       | Next sentence                              |
| `(`                       | Previous sentence                          |
| `]]`                      | Next section                               |
| `[[`                      | Previous section                           |
| `]c`                      | Next code block                            |
| `[c`                      | Previous code block                        |
| `]f`                      | Next figure or table                       |
| `[f`                      | Previous figure or table                   |
| `>` `]C`                  | Next chapter                               |
| `<` `[C`                  | Previous chapter                           |
| `zh` `zl` `←` `→` `h` `l` | Scroll code and tables left / right        |

### Searching

| Keys          | Action                                             |
|---------------|----------------------------------------------------|
| `/`           | Search this page                                   |
| `n`           | Next match                                         |
| `N`           | Previous match                                     |
| `*`           | Search the word under the cursor                   |
| `Ctrl-p`      | Search: the book; type `>` for the command palette |
| `Space Space` | Pick a chapter                                     |
| `Space /`     | Search your library                                |
| `Space w`     | Search Wikipedia                                   |
| `gm`          | Man page of a command on this line                 |
| `Space M`     | Pick a man page                                    |
| `ge`          | tldr page of a command on this line                |
| `gK`          | API docs lookup for a word on this line            |
| `gv`          | Another version of this API doc                    |

### Links and references

| Keys | Action |
|----|----|
| `Enter` | Follow the link, open the figure, or toggle the fold at the cursor |
| `f` | Follow a link (shows labels) |
| `F` | Open a link in the browser (shows labels) |
| `yf` | Copy a link's URL (shows labels) |
| `Tab` | Next link |
| `Backtab` | Previous link |
| `K` | Show the footnote or reference at the cursor |
| `Ctrl-o` `Backspace` `Alt-←` | Back |
| `Alt-→` (also `Ctrl-i` in terminals that tell it apart from Tab) | Forward |
| `g Backspace` | Where you have been (history) |
| `gx` | Open this section in the browser |

### Copying and running commands

| Keys | Action |
|----|----|
| `yc` | Copy the commands of the block at the cursor |
| `yo` | Copy the output of the block at the cursor |
| `yb` | Copy the block as it looks |
| `yy` | Copy the cursor line |
| `yp` | Copy the paragraph at the cursor |
| `ys` | Copy the sentence at the cursor |
| `yu` | Copy the address (the page's URL with the section) |
| `Y` | Copy a block's commands (shows labels) |
| `s` | Send commands to the target (tmux, terminal, or clipboard) |
| `S` | Send commands and run them |
| `Space s` | Choose where `s` sends |
| `v` `V` | Select lines (then `y` copies, `h` highlights, `n` adds a note) |
| `Space h` | Your highlights and notes in this book |
| `Space a` | Read the page aloud from the cursor (`Space a` again stops) |
| `Space t` | Show or hide the terminal |
| `Ctrl-w j` `Ctrl-w l` `Ctrl-w w` | Move to the terminal |

### Folding

| Keys | Action                                                             |
|------|--------------------------------------------------------------------|
| `za` | Fold or unfold the section, callout, table, or block at the cursor |
| `zo` | Unfold                                                             |
| `zc` | Fold                                                               |
| `zM` | Fold all sections                                                  |
| `zR` | Unfold everything                                                  |

### Discussion comments

| Keys | Action                             |
|------|------------------------------------|
| `]n` | Next comment at the same level     |
| `[n` | Previous comment at the same level |
| `[p` | Go to the parent comment           |
| `]r` | Go to the start of the thread      |

### Marks and bookmarks

| Keys | Action |
|----|----|
| `m` | Set a mark (then a letter: `ma`) |
| `'` `` ` `` | Go to a mark (then the letter: `'a`; `''` goes back to before) |
| `B` | Bookmark this place |
| `Space b` | List bookmarks |

### Looks

| Keys                 | Action                   |
|----------------------|--------------------------|
| `Space e`            | Show or hide the outline |
| `Space E` `Ctrl-w h` | Move to the outline      |
| `Space C`            | Pick a color scheme      |
| `Space S`            | Pick a style preset      |
| `Space +`            | Wider text               |
| `Space -`            | Narrower text            |
| `Space 0`            | Reset text width         |
| `Space z`            | Zen mode                 |
| `Space u *`          | Toggles (see above)      |

### Feeds

| Keys | Action                                          |
|------|-------------------------------------------------|
| `gr` | Fetch the current feed or book again            |
| `gR` | Fetch all feeds again                           |
| `gu` | Mark this feed item unread                      |
| `gU` | Mark the whole feed read (or unread if all are) |
| `ga` | Mark all feeds read                             |
| `gh` | Hide or show items you've read                  |
| `gs` | Star or unstar this item                        |
| `gf` | The feed item's full article, from the web      |

### Tabs and navigation

| Keys                      | Action                                |
|---------------------------|---------------------------------------|
| `g1`-`g5` `Alt-1`-`Alt-5` | Go to tab 1-5                         |
| `gt`                      | Next tab                              |
| `gT`                      | Previous tab                          |
| `gw`                      | The welcome page                      |
| `Space o`                 | The library                           |
| `O`                       | Download the book for offline reading |

### Other

| Keys | Action                           |
|------|----------------------------------|
| `:`  | Command line                     |
| `?`  | Every command, by name and group |
| `q`  | Quit                             |
