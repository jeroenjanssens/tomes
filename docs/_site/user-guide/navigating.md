# Navigating

tomes uses Vim's keys, and counts work too (`5j`, `50%`).

## The tab bar

A one-line bar at the top shows five tabs:

| Tab         | What                                  |
|-------------|---------------------------------------|
| `⌂ Start`   | The welcome page                      |
| `▤ Library` | Your books, feeds, and reference docs |
| `● <title>` | The book you are reading              |
| `✦ Explore` | Free books and ebook catalogs         |
| `? Help`    | Key bindings and commands             |

Click a tab to switch, or press `g 1`-`g 5` or `Alt-1`-`Alt-5`. Each tab remembers where you were: Library remembers its section and selection; the reading tab remembers your page and position; Start remembers your scroll position on the welcome page.

The bar shows when the terminal has at least 24 lines (`tabs = "auto"`, the default). Set `tabs = "always"` or `tabs = "never"` to override.

### The welcome page

The Start tab opens the welcome page: the keys to know, links to try, and where your config file is. `:welcome` or `g w` opens it any time. `start = "welcome"` in your config opens it on every launch (the default is `"last"`, which opens the book you read last).

### Explore

The Explore tab shows things to read that you haven't opened yet: a few free books from the curated list, today's top stories from Hacker News and Lobsters (fetched in the background), Wikipedia's random and featured article, and your feeds with unread items. Each is a link. Only sections for sources that are on appear; the tab opens at once and fills in as content arrives.

### Help

The Help tab shows every key binding, by group. The outline lists the groups (Moving, Searching, Links and references, …) so you can jump to one; search works on it. At the bottom is a link to the user guide at tomes.jeroenjanssens.com.

tomes

``` term-output
tomes "$TOMES_DOCS_ROOT/tests/fixtures/quarto-book/_book"
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book                    │                                                                         
  Preface                        │ Fixture Book
▸ Part One                     2 │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
                                 │
                                 │ Preface
                                 │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
                                 │
                                 │ This is a fixture with a footnote¹ and a link to 1  Tables.
                                 │
                                 │ ────────────────────
                                 │ Footnotes
                                 │
                                 │ 1. The footnote text, with code.
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
 Welcome! Press ? for every command, Space E for the outline,… ▶ terminal  term  1 min · 2 min left  1/3  All 
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 tomes                           │                                                                           █
▾ tomes                          │ tomes · a terminal reader for books, articles, and docs                   █
├─  Continue                     │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  █
├─  Keys to know                 │                                                                           █
╰─  Try                          │ Continue                                                                  █
                                 │ ────────                                                                  █
                                 │                                                                           █
                                 │ • Fixture Book                                                            █
                                 │                                                                           █
                                 │ Keys to know                                                              █
                                 │ ────────────                                                              █
                                 │                                                                           █
                                 │ ┌──────────────┬───────────────────────────────────────────┐              █
                                 │ │ Space (wait) │ every key that follows it, as you type    │              █
                                 │ │ Space E      │ the outline                               │              █
                                 │ │ Space o      │ the library: your books, free books       │              █
                                 │ │ Ctrl-p       │ search the book, your library, or the web │              █
                                 │ │ ?            │ every key on one page                     │              █
                                 │ │ Backspace    │ back                                      │              █
                                 │ └──────────────┴───────────────────────────────────────────┘              █
                                 │                                                                           █
                                 │ Try                                                                       │
                                 │ ───                                                                       │
                                 │                                                                           │
                                 │ • Hacker News -- stories and discussions                                   │
                                 │ • man ls -- man page for ls                                                │
                                 │ • tldr tar -- common uses of tar                                           │
                                 │ • Wikipedia: Unix -- Wikipedia article                                     │
 tomes · Space o opens the library                                     ▶ terminal  term  1 min left  1/1  Top 
```

## Where you are

`Space u a` shows an address bar at the top, as in a browser: the address of where you are. For a book on the web, that's the page's address with the section you're in (`https://r4ds.hadley.nz/data-visualize.html#introduction`), to share; for others, the one tomes opens again (`man:ls.1`, `tldr:tar`, a file's path). `address_bar = true` in your configuration shows it always.

`y u` copies the address, also without the bar. `Ctrl-l`, or a click on the bar, opens it on the command line (`:open …`), to change it and go somewhere else.

## Line numbers

`Space u n` shows line numbers beside the text, as in Vim: `absolute` (1, 2, 3, …), `relative` (how far each line is from the cursor's, so you see that `7j` goes to that one), `both` (the cursor line's own number, and the others' distance), or `off`. They count the lines on the screen, as the cursor moves. Set one with `line_numbers = "relative"` in your configuration, or `:set line_numbers relative` while you read.

## Scrolling

| Key | What |
|----|----|
| `j` `k` | Down, up a line (the cursor line moves; the page follows) |
| `Ctrl-e` `Ctrl-y` | Scroll the page a line |
| `Ctrl-d` `Ctrl-u` | Half a screen |
| `Ctrl-f` `Ctrl-b` | A screen |
| `gg` `G` | Top, bottom |
| `H` `M` `L` | Cursor to the top, middle, bottom of the screen |
| `zz` `zt` `zb` | Scroll so the cursor line is in the middle, top, bottom |
| `{` `}` | Previous, next paragraph |
| `[[` `]]` | Previous, next section |
| `[c` `]c` | Previous, next code block |
| `[f` `]f` | Previous, next figure or table |
| `<` `>` | Previous, next chapter |

## Which-key hints

Many keys start a sequence: `Space`, `g`, `z`, `[`, `]`, `Ctrl-w`, and any first key of a two-key binding you set yourself. After pressing one of them, wait a moment -- a panel opens at the bottom of the screen listing the keys that can follow. Each entry shows the key and what it does; entries that are themselves prefixes are shown in a different color with a `+name`. Press the next key to run the action, `Backspace` to close the panel and go back up a level, or `Esc` to cancel. The panel only opens if you pause; typing the full sequence without pausing runs the action with no panel.

The panel shows what `Ctrl-w` does in the current context. In the outline (`Ctrl-w` after `Space E`), it shows how to get to the text or the terminal. In the terminal, it shows how to send `Ctrl-w` to the program, close the terminal, or move focus.

`which_key = false` turns the hints off; `which_key_delay = 300` sets how long to wait (in milliseconds) before the panel opens.

## The outline

The outline shows the chapter and section hierarchy as a tree with guide lines (`├─`, `└─`, `│`). The chapter you're reading is highlighted; the one you're in is marked with `▸`. Chapters you've read get a `✓`. Parts and chapters with sub-chapters show `▸` (closed) or `▾` (open); a closed group also shows how many items are inside it.

`Space e` shows or hides the outline. `Space E` moves into it (or back to the text), as does `Ctrl-w h`. A click on an item goes there, as Enter does; a click on its `▸` or `▾` opens or closes it.

In the outline, `j`/`k` move up and down through visible items. `l`/`→` opens a closed group or, when it is already open, moves into its first child. `h`/`←` closes an open group or moves to its parent. `Enter` navigates to the selected item and returns focus to the text. `/` filters items as you type (Esc clears and exits); when filtering, matching items and all their ancestors are shown regardless of fold state. `zM`/`zR` close or open every group; `za` toggles the selected one. `Space` is the leader as in the text (wait, and which-key shows its keys). `Esc`, `Tab`, or `q` go back to the text. Only the branch to the current page is open by default; the choices you make stay while the book is open.

Long titles are cut off with `…`; to see them in full, let them wrap (`sidebar_wrap = true`, or `Space u w`). The `✓` marks can go too (`sidebar_marks = false`, or `Space u r`).

Lines show how the outline's entries hang together, with rounded corners (`╰─`). For square ones (`└─`), or none at all (only the indent), set `guides` in `[outline]`:

``` toml
[outline]
guides = "square"   # "rounded" (the default), "square", or "none"
```

`:set guides none` tries one while you read; `:settings` keeps it.

When you scroll down the outline, the chapter and the sections its top rows are in stay at its top, on a background of their own, so you see where you are in the tree; click one to go there. `sticky = false` in `[outline]` turns this off.

### Kinds and icons

Besides chapters and headings, the outline can show block elements from the current page -- figures, tables, code blocks, callouts, and equations -- each under the heading it's in. Each kind has an icon:

| Kind     | Icon |
|----------|------|
| Figure   | `▣`  |
| Table    | `▦`  |
| Code     | `❮`  |
| Callout  | `ⓘ`  |
| Equation | `∑`  |
| Comment  | `✎`  |
| Function | `ƒ`  |

The row of chips just below the outline title shows which kinds are on the current page. Click a chip to open the toggle picker.

`t` in the outline opens a picker to toggle each kind on or off. `Space u o` does the same from anywhere.

`T` in the outline filters to one kind: press `T`, then pick a kind, to show only those entries for the current page. `Esc` clears the filter.

Control which kinds appear with `[outline] show` in your config:

``` toml
[outline]
show = ["headings", "comments", "functions"]  # default
# add "figures", "tables", "code", "callouts", "equations"
icons = true
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Data Science at the Com…   ✦ Explore   ? Help                                       
 Data Science at the Command Li… │                                                                           █
 ▣                               █ 1  Introduction                                                           │
  Welcome ✓                      █ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  │
  Foreword                       █                                                                           │
  Preface                        █ This book is about doing data science at the command line. My aim is to   │
▾ 1  Introduction                █ make you a more efficient and productive data scientist by teaching you   │
├─▾ 1.1 Data Science is OSEMN    █ how to leverage the power of the command line.                            │
│ ├─▣  Figure 1.1: Doing data s… █                                                                           │
│ ├─  1.1.1 Obtaining Data       █ Having both the terms data science and command line in the title          │
│ ├─  1.1.2 Scrubbing Data       █ requires an explanation. How can a technology that is over 50 years old¹  │
│ ├─  1.1.3 Exploring Data       █ be of any use to a field that is only a few years young?                  │
│ ├─  1.1.4 Modeling Data        █                                                                           │
│ ╰─  1.1.5 Interpreting Data    █ Today, data scientists can choose from an overwhelming collection of      │
├─  1.2 Intermezzo Chapters      █ exciting technologies and programming languages. Python, R, Julia, and    │
├─▾ 1.3 What is the Command Lin… █ Apache Spark are but a few examples. You may already have experience in   │
│ ├─▣  Figure 1.2: Command line… █ one or more of these. If so, then why should you still care about the     │
│ ╰─▣  Figure 1.3: Command line… █ command line for doing data science? What does the command line have to   │
├─▾ 1.4 Why Data Science at the… █ offer that these other technologies and programming languages do not?     │
│ ├─  1.4.1 The Command Line is… █                                                                           │
│ ├─  1.4.2 The Command Line is… █ These are all valid questions. In this first chapter I will answer these  │
│ ├─  1.4.3 The Command Line is… █ questions as follows. First, I provide a practical definition of data     │
│ ├─  1.4.4 The Command Line is… │ science that will act as the backbone of this book. Second, I'll list     │
│ ╰─  1.4.5 The Command Line is… │ five important advantages of the command line. By the end of this         │
├─  1.5 Summary                  │ chapter I hope to have convinced you that the command line is indeed      │
╰─  1.6 For Further Exploration  │ worth learning for doing data science.                                    │
  2  Getting Started             │                                                                           │
  3  Obtaining Data              │ 1.1 Data Science is OSEMN                                                 │
  4  Creating Command-line Tools │ ─────────────────────────                                                 │
 Welcome! Press ? for every command, Space E for the outlin… ▶ terminal  term  13 min · 4.4 h left  4/16  Top 
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Data Science at the Com…   ✦ Explore   ? Help                                       
                                                                                                             █
             1  Introduction                                                                                 █
             ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━              │
                                                                                                             │
             This book is about doing data science at the command line. My aim is to make you a              │
             more efficient and productive data scientist by teaching you how to leverage the                │
             power of the command line.                                                                      │
                                                                                                             │
             Having both the terms data science and command line in the title requires an                    │
             explanation. How can a technology that is over 50 years old¹ be of any use to a                 │
             field that is only a few years young?                                                           │
                                                                                                             │
             Today, data scientists can choose from an overwhelming collection of exciting                   │
             technologies and programming languages. Python, R, Julia, and Apache Spark are but              │
             a few examples. You may already have experience in one or more of these. If so,                 │
             then why should you still care about the command line for doing data science? What              │
             does the command line have to offer that these other technologies and programming               │
             languages do not?                                                                               │
                                                                                                             │
             These are all valid questions. In this first chapter I will answer these questions              │
             as follows. First, I provide a practical definition of data science that will act               │
             as the backbone of this book. Second, I'll list five important advantages of the                │
             command line. By the end of this chapter I hope to have convinced you that the                  │
             command line is indeed worth learning for doing data science.                                   │
                                                                                                             │
             1.1 Data Science is OSEMN                                                                       │
             ─────────────────────────                                                                       │
                                                                                                             │
 1  Introduction                                             ▶ terminal  term  13 min · 4.4 h left  4/16  Top 
```

## Reading aloud

`Space a` reads the page aloud from the cursor, without its code blocks, with your computer's speech: `say` on macOS, `espeak-ng` (or `spd-say`) on Linux. `Space a` again stops it.

## Reading time

The status line says how long the rest of the chapter takes to read, and the rest of the book (`8 min · 3.4 h left`), at 230 words a minute, from where you are. `Space u u` → "toggle reading time", or `reading_time = false`, turns it off.

## Toggles

`Space u` is the toggles group: `m` mouse, `i` images, `k` code-block style, `C` colors (book or terminal), `l` light/dark, `w` wrap long titles in the outline, `r` reading marks, `c` cursor look, `o` outline kinds, `f` focus, `O` book-kind outline. `Space u u` lists them all and lets you switch several at once: `Enter` switches the one you're on, and the list stays open; `Esc` closes it. tomes remembers what you chose.

tomes

``` term-output
tomes https://r4ds.hadley.nz/ -c 'Data transformation'
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● R for Data Science (2e)   ✦ Explore   ? Help                                        
                                                                                                             █
             3  Data transformation                                                                          │
             ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━              │
                                                                                                             │
             3.1 Introduction                                                                                │
             ────────────────                                                                                │
                                                                                                             │
             Visualization is an important tool for generating insight, but it's rare that you               │
             get the data in exactly the right form you need to make the graph you want. Often               │
             you'll need to create some new variables or summaries to answer your questions                  │
             with your data, or maybe you just want to rename the variables or reorder the                   │
             observations to make the data a little easier to work with. You'll learn how to do              │
             all that (and more!) in this chapter, which will introduce you to data                          │
             transformation using the dplyr package and a new dataset on flights that departed               │
             from New York City in 2013.                                                                     │
                                                                                                             │
             The goal of this chapter is to give you an overview of all the key tools for                    │
             transforming a data frame. We'll start with functions that operate on rows and                  │
             then columns of a data frame, then circle back to talk more about the pipe, an                  │
             important tool that you use to combine verbs. We will then introduce the ability                │
             to work with groups. We will end the chapter with a case study that showcases                   │
             these functions in action. In later chapters, we'll return to the functions in                  │
             more detail as we start to dig into specific types of data (e.g., numbers,                      │
             strings, dates).                                                                                │
                                                                                                             │
             3.1.1 Prerequisites                                                                             │
                                                                                                             │
             In this chapter, we'll focus on the dplyr package, another core member of the                   │
 3  Data transformation                                       ▶ terminal  term  35 min · 10 h left  7/38  Top 
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● R for Data Science (2e)   ✦ Explore   ? Help                                        
 R for Data Science (2e)         │                                                                           █
 ▣ ❮                             █ 3  Data transformation                                                    │
  Welcome ✓                      █ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  │
  Preface to the second edition  █                                                                           │
  Introduction                   █ 3.1 Introduction                                                          │
  Whole game                     █ ────────────────                                                          │
  1  Data visualization          │                                                                           │
  2  Workflow: basics            │ Visualization is an important tool for generating insight, but it's rare  │
▾ 3  Data transformation         │ that you get the data in exactly the right form you need to make the      │
├─▾ 3.1 Introduction             │ graph you want. Often you'll need to create some new variables or         │
│ ├─▾ 3.1.1 Prerequisites        │ summaries to answer your questions with your data, or maybe you just      │
│ │ ╰─❮  library(nycflights13)   │ want to rename the variables or reorder the observations to make the      │
│ ├─▾ 3.1.2 nycflights13         │ data a little easier to work with. You'll learn how to do all that (and   │
│ │ ├─❮  flights                 │ more!) in this chapter, which will introduce you to data transformation   │
│ │ ╰─❮  glimpse(flights)        │ using the dplyr package and a new dataset on flights that departed from   │
│ ╰─▾ 3.1.3 dplyr basics         │ New York City in 2013.                                                    │
│   ╰─❮  flights |>              │                                                                           │
├─▾ 3.2 Rows                     │ The goal of this chapter is to give you an overview of all the key tools  │
│ ├─▾ 3.2.1 filter()             │ for transforming a data frame. We'll start with functions that operate    │
│ │ ├─❮  flights |>              │ on rows and then columns of a data frame, then circle back to talk more   │
│ │ ├─❮  # Flights that departe… │ about the pipe, an important tool that you use to combine verbs. We will  │
│ │ ├─❮  # A shorter way to sel… │ then introduce the ability to work with groups. We will end the chapter   │
│ │ ╰─❮  jan1 <- flights |>      │ with a case study that showcases these functions in action. In later      │
│ ├─▾ 3.2.2 Common mistakes      │ chapters, we'll return to the functions in more detail as we start to     │
│ │ ├─❮  flights |>              │ dig into specific types of data (e.g., numbers, strings, dates).          │
│ │ ╰─❮  flights |>              │                                                                           │
│ ├─▾ 3.2.3 arrange()            │ 3.1.1 Prerequisites                                                       │
│ │ ├─❮  flights |>              │                                                                           │
 Outline · j k move · Enter open · / filter · Esc back to the text                                            
```

## Folding

`za` folds the section the cursor is in (or a callout, a table, or long output), `zM` folds every section, and `zR` unfolds everything:

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● R for Data Science (2e)   ✦ Explore   ? Help                                        
 R for Data Science (2e)         │                                                                         
  Welcome ✓                      █ 3  Data transformation
  Preface to the second edition  █ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
  Introduction                   █
  Whole game                     █ ▸ 3.1 Introduction …
  1  Data visualization          █
  2  Workflow: basics            █ ▸ 3.2 Rows …
▾ 3  Data transformation         █
├─  3.1 Introduction ▸           █ ▸ 3.3 Columns …
├─  3.2 Rows ▸                   █
├─  3.3 Columns ▸                █ ▸ 3.4 The pipe …
├─  3.4 The pipe ▸               █
├─  3.5 Groups ▸                 █ ▸ 3.5 Groups …
├─  3.6 Case study: aggregates … █
╰─  3.7 Summary ▸                █ ▸ 3.6 Case study: aggregates and sample size …
  4  Workflow: code style        █
  5  Data tidying                █ ▸ 3.7 Summary …
  6  Workflow: scripts and proj… │
  7  Data import                 │ ────────────────────
  8  Workflow: getting help      │ Footnotes
  Visualize                      │
  9  Layers                      │ 1. Later, you'll learn about the slice_*() family, which allows you to
  10  Exploratory data analysis  │    choose rows based on their positions.
  11  Communication              │ 2. Remember that in RStudio, the easiest way to see a dataset with many
  Transform                      │    columns is View().
  12  Logical vectors            │ 3. Or summarise(), if you prefer British English.
  13  Numbers                    │ 4. *cough* the law of large numbers *cough*.
  14  Strings                    │
 3  Data transformation                                       ▶ terminal  term  1 min · 9.4 h left  7/38  All 
```

Long output of terminal sessions is folded from the start, with a line that says how much is hidden; `za` on it (or a click) shows it.

`za` on a table folds it to one line showing the caption or first header cells and the row and column count; click it or press `za` again to open it.

On a discussion page (Hacker News, Lobsters, Slashdot), `za` folds a comment and all its replies. `]n` goes to the next top-level comment, `[n` to the previous, `[p` to the parent comment, and `]r` back to the root.

## Going back

Following a link, searching, and jumping to a section remember where you were. `Ctrl-o` (or `Backspace`) goes back, `Ctrl-i` forward again.

Marks work as in Vim: `ma` sets mark *a*, `'a` goes back to it, and `''` to where you were before. `B` bookmarks the place (with the section and the line), and `Space b` lists your bookmarks, in every chapter.

## Highlights and notes

`v` selects lines (`j` and `k` make it longer). Then `h` highlights them: the paragraphs and blocks they're in get a background of their own, which stays when you change the width. `n` instead asks for a note (type it, then `Enter`), and a `✎` at the end of the first line shows there is one; `:note TEXT` puts a note on the paragraph at the cursor. `h` on a highlight takes it off.

`Space h` lists the highlights and notes of the book, in reading order; `Enter` goes to one, `d` deletes it. `tomes notes` prints them as Markdown, for all your books or one:

``` bash
tomes notes                          # every book with highlights
tomes notes https://r4ds.hadley.nz/  # one book
```

To keep them elsewhere:

``` bash
tomes notes --format obsidian --out ~/Vault/Books   # a file per book, with front matter
tomes notes --format readwise > highlights.csv      # Readwise's CSV, to import
```

`tomes review` shows a few highlights to look at again (`tomes review 10` for more): the ones that are due first. One you've seen comes back after a day, then two, four, and so on.

The colors are the style elements `highlight` and `highlight.note` (see [Styling](styling.md)).

## The mouse

Everything works with the keyboard, but the mouse works too: scroll with the wheel, click links, sections in the outline, headings (to fold), figures, and the `⧉ copy` and `▶ send` buttons. Drag to select lines and copy them. The text and the outline have scrollbars (a `█` thumb on a `│` track): drag them, or click the text's to jump. A click one column to the left of the text's scrollbar counts too. Drag the outline's edge to make it wider or narrower; on the scrollbar thumb, hold Shift to drag and resize rather than scroll. (Some terminals intercept Shift-drag for text selection; in those, the outline won't see it.) `Space u m` turns the mouse off, so your terminal selects text as usual (with the mouse on, hold Shift).

## Right-to-left books

tomes reads Arabic, Hebrew, Persian, and other right-to-left books. The direction comes from the page's `<html dir="rtl">` or `lang` attribute (`ar`, `he`, `fa`, `ur`, and others). When a page is RTL:

- Arabic letters are shaped into their contextual joining forms (initial, medial, final, isolated) and lam-alef ligatures, so the text looks correctly connected in the terminal.
- Each line is reordered to visual order using the Unicode Bidirectional Algorithm, so LTR runs (English words, numbers, `ggplot2()`) appear in the right position inside RTL text.
- Paragraphs are right-aligned. Code blocks, math, and terminal output stay left-to-right.

Copying (`yy`, `y p`, or a drag selection) gives the original logical text, not the shaped or reordered version on screen.

The `bidi` setting controls how tomes handles RTL text:

| Value        | What it does                                              |
|--------------|-----------------------------------------------------------|
| `"tomes"`    | tomes reorders and shapes (default)                       |
| `"terminal"` | logical order; use with terminals that do bidi themselves |
| `"off"`      | no reordering or shaping                                  |

``` toml
# config.toml
bidi = "tomes"       # default
# bidi = "terminal"  # for GNOME Terminal, Konsole, mlterm, iTerm2 (bidi option on)
# bidi = "off"       # disable
```

Terminals that handle bidi themselves: GNOME Terminal and other VTE-based terminals, Konsole, mlterm, and iTerm2 with Unicode bidirectional text turned on (Preferences → Text). With `bidi = "terminal"` tomes sends logical-order shaped text and lets the terminal reorder it.
