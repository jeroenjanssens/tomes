# Moving around

tomes uses Vim's keys. Counts work too: `5j` goes down five lines, `50%` goes to the middle.

## Scrolling

| Key               | What                                                    |
|-------------------|---------------------------------------------------------|
| `j` `k`           | Down, up a line                                         |
| `Ctrl-e` `Ctrl-y` | Scroll the page a line without moving the cursor        |
| `Ctrl-d` `Ctrl-u` | Half a screen                                           |
| `Ctrl-f` `Ctrl-b` | A screen                                                |
| `gg` `G`          | Top, bottom                                             |
| `H` `M` `L`       | Cursor to the top, middle, bottom of the screen         |
| `zz` `zt` `zb`    | Scroll so the cursor line is in the middle, top, bottom |
| `{` `}`           | Previous, next paragraph                                |
| `(` `)`           | Previous, next sentence                                 |
| `[[` `]]`         | Previous, next section                                  |
| `[c` `]c`         | Previous, next code block                               |
| `[f` `]f`         | Previous, next figure or table                          |
| `<` `>`           | Previous, next chapter                                  |
| `zh` `zl`         | Scroll a wide table or code block left, right           |

The outline ([The outline](outline.md)) also lets you jump to any chapter or section.

## Folding

`za` folds the section the cursor is in (or a callout, table, or long output), `zM` folds every section, and `zR` unfolds everything.

Long terminal output is folded from the start; a line says how much is hidden. `za` on it, or a click, shows it.

`za` on a table folds it to one line showing the caption and the row and column count; `za` again opens it.

On a discussion page (Hacker News, Lobsters, Slashdot), `za` folds a comment and all its replies. `]n` goes to the next top-level comment, `[n` to the previous, `[p` to the parent, and `]r` to the root.

## Going back

Following a link, searching, and jumping to a section remember where you were. `Ctrl-o` (or `Backspace`) goes back; `Ctrl-i` goes forward again.

Marks work as in Vim: `ma` sets mark *a*, `'a` goes back to it, and `''` to where you were before the last jump. `B` bookmarks the place (with the section and the line), and `Space b` lists your bookmarks across all chapters.

## Reading aloud

`Space a` reads the page aloud from the cursor, skipping code blocks, using your computer's speech (`say` on macOS, `espeak-ng` or `spd-say` on Linux). `Space a` again stops it.

## Reading time

The status line shows how long the rest of the chapter takes to read and how long the rest of the book takes (`8 min · 3.4 h left`), at 230 words a minute, from where you are. `Space u u` → "Reading time in the status line" turns it off, or set `reading_time = false` in your configuration.

## Address bar

`Space u a` shows an address bar at the top: the address of where you are. For a book on the web, that's the page's URL with the section you're in; for others, the address tomes uses to open it (`man:ls.1`, `tldr:tar`, a file path). `yu` copies the address without opening the bar. `Ctrl-l` or a click on the bar opens `:open …` on the command line, to change it.

Set `address_bar = true` to show it always.

## Line numbers

`Space u n` cycles line numbers: `off` → `absolute` (1, 2, 3, …) → `relative` (distance from the cursor) → `both` (the cursor line's own number and the others' distance). Set one with `line_numbers = "relative"` in your configuration, or `:set line_numbers relative` while you read.

## The mouse

Scroll with the wheel, click links, sections in the outline, headings to fold, figures, and the `⧉ copy` and `▶ send` buttons. Drag to select lines and copy them. The outline's edge is draggable to resize it. The text and outline have scrollbars.

`Space u m` turns the mouse off, so your terminal selects text as usual. With the mouse on, hold Shift to select text with the mouse instead.
