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
▾ tomes                          │ tomes · read books in your terminal                                       █
├─  Continue                     │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  █
├─  Keys to know                 │                                                                           █
└─  Try                          │ Continue                                                                  █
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

## Sticky headings

When a section heading scrolls off the top of the text column, it stays on the first line as a dim breadcrumb:

    3 Data transformation › 3.2 Rows › 3.2.1 filter()

Each part is clickable: click anywhere in a part to jump to that heading. The breadcrumb is cut from the left when it's too long, keeping the last (deepest) heading whole. It disappears once the heading comes back into view as a new section begins.

Set `sticky = false` in your config to turn it off. Style it with `[style.sticky]` (default: `dim = true`).

tomes

``` term-output
tomes "$TOMES_DOCS_ROOT/tests/fixtures/dsatcl" -c chapter-1-introduction.html
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Data Science at the Com…   ✦ Explore   ? Help                                       
 Data Science at the Command Li… │                                                                           █
  Welcome ✓                      █ 1  Introduction                                                           │
  Foreword                       █ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  │
  Preface                        █                                                                           │
▾ 1  Introduction                █ This book is about doing data science at the command line. My aim is to   │
├─▾ 1.1 Data Science is OSEMN    █ make you a more efficient and productive data scientist by teaching you   │
│ ├─  1.1.1 Obtaining Data       █ how to leverage the power of the command line.                            │
│ ├─  1.1.2 Scrubbing Data       █                                                                           │
│ ├─  1.1.3 Exploring Data       █ Having both the terms data science and command line in the title          │
│ ├─  1.1.4 Modeling Data        █ requires an explanation. How can a technology that is over 50 years old¹  │
│ └─  1.1.5 Interpreting Data    █ be of any use to a field that is only a few years young?                  │
├─  1.2 Intermezzo Chapters      █                                                                           │
├─  1.3 What is the Command Lin… █ Today, data scientists can choose from an overwhelming collection of      │
├─▾ 1.4 Why Data Science at the… █ exciting technologies and programming languages. Python, R, Julia, and    │
│ ├─  1.4.1 The Command Line is… █ Apache Spark are but a few examples. You may already have experience in   │
│ ├─  1.4.2 The Command Line is… █ one or more of these. If so, then why should you still care about the     │
│ ├─  1.4.3 The Command Line is… █ command line for doing data science? What does the command line have to   │
│ ├─  1.4.4 The Command Line is… █ offer that these other technologies and programming languages do not?     │
│ └─  1.4.5 The Command Line is… █                                                                           │
├─  1.5 Summary                  █ These are all valid questions. In this first chapter I will answer these  │
└─  1.6 For Further Exploration  █ questions as follows. First, I provide a practical definition of data     │
  2  Getting Started             █ science that will act as the backbone of this book. Second, I'll list     │
  3  Obtaining Data              █ five important advantages of the command line. By the end of this         │
  4  Creating Command-line Tools │ chapter I hope to have convinced you that the command line is indeed      │
  5  Scrubbing Data              │ worth learning for doing data science.                                    │
  6  Project Management with Ma… │                                                                           │
  7  Exploring Data              │ 1.1 Data Science is OSEMN                                                 │
  8  Parallel Pipelines          │ ─────────────────────────                                                 │
 Welcome! Press ? for every command, Space E for the outlin… ▶ terminal  term  13 min · 4.4 h left  4/16  Top 
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Data Science at the Com…   ✦ Explore   ? Help                                       
 Data Science at the Command Li… │ 1 Introduction                                                            │
  Welcome ✓                      █ one or more of these. If so, then why should you still care about the     █
  Foreword                       █ command line for doing data science? What does the command line have to   │
  Preface                        █ offer that these other technologies and programming languages do not?     │
▾ 1  Introduction                █                                                                           │
├─▾ 1.1 Data Science is OSEMN    █ These are all valid questions. In this first chapter I will answer these  │
│ ├─  1.1.1 Obtaining Data       █ questions as follows. First, I provide a practical definition of data     │
│ ├─  1.1.2 Scrubbing Data       █ science that will act as the backbone of this book. Second, I'll list     │
│ ├─  1.1.3 Exploring Data       █ five important advantages of the command line. By the end of this         │
│ ├─  1.1.4 Modeling Data        █ chapter I hope to have convinced you that the command line is indeed      │
│ └─  1.1.5 Interpreting Data    █ worth learning for doing data science.                                    │
├─  1.2 Intermezzo Chapters      █                                                                           │
├─  1.3 What is the Command Lin… █ 1.1 Data Science is OSEMN                                                 │
├─▾ 1.4 Why Data Science at the… █ ─────────────────────────                                                 │
│ ├─  1.4.1 The Command Line is… █                                                                           │
│ ├─  1.4.2 The Command Line is… █ The field of data science is still in its infancy, and as such, there     │
│ ├─  1.4.3 The Command Line is… █ exist various definitions of what it encompasses. Throughout this book I  │
│ ├─  1.4.4 The Command Line is… █ employ a very practical definition by Hilary Mason and Chris H.           │
│ └─  1.4.5 The Command Line is… █ Wiggins². They define data science according to the following five        │
├─  1.5 Summary                  █ steps: (1) obtaining data, (2) scrubbing data, (3) exploring data, (4)    │
└─  1.6 For Further Exploration  █ modeling data, and (5) interpreting data. Together, these steps form the  │
  2  Getting Started             █ OSEMN model (which is pronounced as awesome). This definition serves as   │
  3  Obtaining Data              █ the backbone of this book because each step, (except step 5,              │
  4  Creating Command-line Tools │ interpreting data, which I explain below) has its own chapter.            │
  5  Scrubbing Data              │                                                                           │
  6  Project Management with Ma… │ Although the five steps are discussed in a linear and incremental         │
  7  Exploring Data              │ fashion, in practice it is very common to move back and forth between     │
  8  Parallel Pipelines          │ them or to perform multiple steps at the same time. Figure 1.1            │
 1  Introduction › 1.1 Data Science is OSEMN                 ▶ terminal  term  13 min · 4.4 h left  4/16  10% 
```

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

Long titles are cut off with `…`; to see them in full, let them wrap (`sidebar_wrap = true`, or in `Space T`). The `✓` marks can go too (`sidebar_marks = false`).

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
│ └─  1.1.5 Interpreting Data    █ Today, data scientists can choose from an overwhelming collection of      │
├─  1.2 Intermezzo Chapters      █ exciting technologies and programming languages. Python, R, Julia, and    │
├─▾ 1.3 What is the Command Lin… █ Apache Spark are but a few examples. You may already have experience in   │
│ ├─▣  Figure 1.2: Command line… █ one or more of these. If so, then why should you still care about the     │
│ └─▣  Figure 1.3: Command line… █ command line for doing data science? What does the command line have to   │
├─▾ 1.4 Why Data Science at the… █ offer that these other technologies and programming languages do not?     │
│ ├─  1.4.1 The Command Line is… █                                                                           │
│ ├─  1.4.2 The Command Line is… █ These are all valid questions. In this first chapter I will answer these  │
│ ├─  1.4.3 The Command Line is… █ questions as follows. First, I provide a practical definition of data     │
│ ├─  1.4.4 The Command Line is… │ science that will act as the backbone of this book. Second, I'll list     │
│ └─  1.4.5 The Command Line is… │ five important advantages of the command line. By the end of this         │
├─  1.5 Summary                  │ chapter I hope to have convinced you that the command line is indeed      │
└─  1.6 For Further Exploration  │ worth learning for doing data science.                                    │
  2  Getting Started             │                                                                           │
  3  Obtaining Data              │ 1.1 Data Science is OSEMN                                                 │
  4  Creating Command-line Tools │ ─────────────────────────                                                 │
 Data Science at the Command Line, 2e · Space o opens the l… ▶ terminal  term  13 min · 4.4 h left  4/16  Top 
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

The status line says how long the rest of the chapter takes to read, and the rest of the book (`8 min · 3.4 h left`), at 230 words a minute, from where you are. `Space T` (or `reading_time = false`) turns it off.

## Settings to switch

`Space T` lists the settings you can switch on and off while you read: images, the mouse, the outline, wrapping long titles in it, its `✓` marks, the reading time, code blocks with a border, smooth scrolling, and light or dark. `Enter` switches the one you're on, and the list stays open, so you can switch several; `Esc` closes it. tomes remembers what you chose.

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
│ │ └─❮  library(nycflights13)   │ want to rename the variables or reorder the observations to make the      │
│ ├─▾ 3.1.2 nycflights13         │ data a little easier to work with. You'll learn how to do all that (and   │
│ │ ├─❮  flights                 │ more!) in this chapter, which will introduce you to data transformation   │
│ │ └─❮  glimpse(flights)        │ using the dplyr package and a new dataset on flights that departed from   │
│ └─▾ 3.1.3 dplyr basics         │ New York City in 2013.                                                    │
│   └─❮  flights |>              │                                                                           │
├─▾ 3.2 Rows                     │ The goal of this chapter is to give you an overview of all the key tools  │
│ ├─▾ 3.2.1 filter()             │ for transforming a data frame. We'll start with functions that operate    │
│ │ ├─❮  flights |>              │ on rows and then columns of a data frame, then circle back to talk more   │
│ │ ├─❮  # Flights that departe… │ about the pipe, an important tool that you use to combine verbs. We will  │
│ │ ├─❮  # A shorter way to sel… │ then introduce the ability to work with groups. We will end the chapter   │
│ │ └─❮  jan1 <- flights |>      │ with a case study that showcases these functions in action. In later      │
│ ├─▾ 3.2.2 Common mistakes      │ chapters, we'll return to the functions in more detail as we start to     │
│ │ ├─❮  flights |>              │ dig into specific types of data (e.g., numbers, strings, dates).          │
│ │ └─❮  flights |>              │                                                                           │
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
└─  3.7 Summary ▸                █ ▸ 3.6 Case study: aggregates and sample size …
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

Everything works with the keyboard, but the mouse works too: scroll with the wheel, click links, sections in the outline, headings (to fold), figures, and the `⧉ copy` and `▶ send` buttons. Drag to select lines and copy them. The text and the outline have scrollbars (a `█` thumb on a `│` track): drag them, or click the text's to jump. A click one column to the left of the text's scrollbar counts too. Drag the outline's edge to make it wider or narrower; on the scrollbar thumb, hold Shift to drag and resize rather than scroll. (Some terminals intercept Shift-drag for text selection; in those, the outline won't see it.) `Space m` turns the mouse off, so your terminal selects text as usual (with the mouse on, hold Shift).
