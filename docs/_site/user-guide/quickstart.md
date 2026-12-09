# Quick start

Give `tomes` the address of a book made with Quarto, bookdown, Jupyter Book, or mdBook. Here it's *R for Data Science*:

tomes

``` term-output
tomes https://r4ds.hadley.nz/
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● R for Data Science (2e)   ✦ Explore   ? Help                                        
 R for Data Science (2e)         │                                                                           █
  Welcome                        █ R for Data Science (2e)                                                   █
  Preface to the second edition  █ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  █
  Introduction                   █                                                                           █
  Whole game                     █ Welcome                                                                   █
  1  Data visualization          █ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  █
  2  Workflow: basics            █                                                                           █
  3  Data transformation         █                 ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▀▄▄▄▄▄▄ ▄▄▄                  █
  4  Workflow: code style        █                   ▀▀▀▀▀▀▀▀▄                 ▄▄▀▀▀▀▀▀▀▄▀▀                  █
  5  Data tidying                █                   ▄▄▄▄▄▄▄▄                    ▄▄▀▄▄▀▄▀▀▄                  █
  6  Workflow: scripts and proj… █                   ▀▀▀▀▀ ▀▀▀▀▀▀▀▀ ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▄▄▄▄▄▄▄                   │
  7  Data import                 █                    ▀▀▀▄▄▄▄▀▄▄▀▀▄▄▄▄▄▄▀▀▄▄▀▄▄▀▄▄▀  ▄▄ ▀▀                   │
  8  Workflow: getting help      █                   ▄▄▄▄▀ ▄▄▄ ▄▄▄▄ ▄▄▀▄▄▄▀▄▄▄▄▄▀▄▄▄   ▄▄ ▀                  │
  Visualize                      █                   ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀             ▄▄                  │
  9  Layers                      █                   ▄▄▀▀▀▄▄▄▀▀▄▀▀▄▄▀▀▄▄▀▀▄▀▀                                │
  10  Exploratory data analysis  █                   ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄                                │
  11  Communication              █                   ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀                              │
  Transform                      █                   ▀▀▀▀▀▀▀▀▀▀▀▀▀▄▄▄▄▀▀▀▀▀▀▀▀▀▀▀▀                           │
  12  Logical vectors            █                   ▄▄▄▄▄▄▄▄▄▄▄▄▄▀▀▀▀▀▀▀▀▀▀▀▄▄▀▀▀▀▀▀                        │
  13  Numbers                    █                              ▀▀▀▄▄▄▄▄▄▄▄▄▄▄▄▄▄▀▀▀▀▀                       │
  14  Strings                    │                            ▀▀▀▄▄▄▄▀▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄                       │
  15  Regular expressions        │                           ▀▀▄▄▄▄▄▄▄▀▀▄▄▄▄▄▄▀▀▄▄▄▄▄                        │
  16  Factors                    │                         ▀▀▀▄▄▀▀▀▀▀▀▄▄▄▄▀▀▀▀▄▄▄▄▄▄▄                        │
  17  Dates and times            │                        ▀▀▀▀▀▀▀▀▀▄▄▀▄▄▄▄▄▄▄▄▄                              │
  18  Missing values             │                       ▄▄▄▄▄▄▄▄▄▄▀▀▀▄▀▄▄▄▄▄  ▀▀▀                           │
  19  Joins                      │                        ▀▀▀▀▄▄▄▄▄▄▄▄▀▄▄▄    ▀▀▀▄▄                          │
  Import                         │                       ▀▀▀▀▄▄▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀                          │
  20  Spreadsheets               │                 ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▄▄▄▄▄▀▀▄▀▀▀▀▀▀▄▄▄                           │
 Welcome                                                       ▶ terminal  term  2 min · 10 h left  1/38  Top 
```

On the left is the outline: the chapters, and the sections of the chapter you're in. The status line shows where you are, where commands go (`▶`), the colors, and how far you are in the chapter.

Scroll with `j` and `k` (or the arrow keys, or the mouse), and with `Ctrl-d` and `Ctrl-u` half a screen at a time. `>` goes to the next chapter:

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● R for Data Science (2e)   ✦ Explore   ? Help                                        
 R for Data Science (2e)         │ • The first part of the book has been renamed to "Whole game". The goal   │
  Welcome ✓                      █   of this section is to give you the rough details of the "whole game"    │
  Preface to the second edition  █   of data science before we dive into the details.                        │
  Introduction                   █ • The second part of the book is "Visualize". This part gives data        │
  Whole game                     █   visualization tools and best practices a more thorough coverage         │
  1  Data visualization          █   compared to the first edition. The best place to get all the details    │
  2  Workflow: basics            █   is still the ggplot2 book, but now R4DS covers more of the most         │
  3  Data transformation         █   important techniques.                                                   │
  4  Workflow: code style        █ • The third part of the book is now called "Transform" and gains new      │
  5  Data tidying                █   chapters on numbers, logical vectors, and missing values. These were    █
  6  Workflow: scripts and proj… █   previously parts of the data transformation chapter, but needed much    █
  7  Data import                 █   more room to cover all the details.                                     █
  8  Workflow: getting help      █ • The fourth part of the book is called "Import". It's a new set of       █
  Visualize                      █   chapters that goes beyond reading flat text files to working with       █
  9  Layers                      █   spreadsheets, getting data out of databases, working with big data,     █
  10  Exploratory data analysis  █   rectangling hierarchical data, and scraping data from web sites.        █
  11  Communication              █ • The "Program" part remains, but has been rewritten from top-to-bottom   █
  Transform                      █   to focus on the most important parts of function writing and            █
  12  Logical vectors            █   iteration. Function writing now includes details on how to wrap         █
  13  Numbers                    █   tidyverse functions (dealing with the challenges of tidy evaluation),   █
  14  Strings                    │   since this has become much easier and more important over the last few  █
  15  Regular expressions        │   years. We've added a new chapter on important base R functions that     █
  16  Factors                    │   you're likely to see in wild-caught R code.                             █
  17  Dates and times            │ • The modeling part has been removed. We never had enough room to fully   █
  18  Missing values             │   do modelling justice, and there are now much better resources           █
  19  Joins                      │   available. We generally recommend using the tidymodels packages and     █
  Import                         │   reading Tidy Modeling with R by Max Kuhn and Julia Silge.               │
  20  Spreadsheets               │ • The "Communicate" part remains, but has been thoroughly updated to      │
 Preface to the second edition                                 ▶ terminal  term  2 min · 10 h left  2/38  93% 
```

Press `?` for every command, with its keys; type a few words to find one, and `Enter` runs it (`F1` shows all keys on one page):

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● R for Data Science (2e)   ✦ Explore   ? Help                                        
 R╭ Commands ──────────────────────────────────────────────────────────────────────────────────────────────╮ │
  │ Section · Page · Book · Library · Wikipedia · arXiv · DevDocs · HN · Ebooks · Functions                │ │
  │ › >▏                                                                                      179 commands │ │
  │────────────────────────────────────────────────────────────────────────────────────────────────────────│ │
  │ › Down a line                                                                                          │ │
  │   Moving · down · j  ↓                                                                                 │ │
  │ › Up a line                                                                                            │ │
  │   Moving · up · k  ↑                                                                                   │ │
  │ › Down half a screen                                                                                   │ │
  │   Moving · half-down · Ctrl-d                                                                          │ █
  │ › Up half a screen                                                                                     │ █
  │   Moving · half-up · Ctrl-u                                                                            │ █
  │ › Down a screen                                                                                        │ █
  │   Moving · page-down · Ctrl-f  PageDown                                                                │ █
  │ › Up a screen                                                                                          │ █
  │   Moving · page-up · Ctrl-b  PageUp                                                                    │ █
  │ › Scroll the text down a line                                                                          │ █
  │   Moving · scroll-down · Ctrl-e                                                                        │ █
  │ › Scroll the text up a line                                                                            │ █
  │   Moving · scroll-up · Ctrl-y                                                                          │ █
  │ › Go to the top (with a count: line N)                                                                 │ █
  │   Moving · top · gg  Home                                                                              │ █
  │ › Go to the bottom                                                                                     │ █
  │   Moving · bottom · G  End                                                                             │ █
  │                                                                                                        │ █
  ╰───────────────────────────────────────────── ↑↓ choose · Enter run · without > it searches · Esc close ╯ █
  Import                         │   reading Tidy Modeling with R by Max Kuhn and Julia Silge.               │
  20  Spreadsheets               │ • The "Communicate" part remains, but has been thoroughly updated to      │
 Preface to the second edition                                 ▶ terminal  term  2 min · 10 h left  2/38  93% 
```

`Esc` closes it, `q` quits. Next time, `tomes` without arguments opens the book where you left off. Without any book, it shows a list of free books to pick from (see [Other books](other-books.md)).

The essential keys:

| Key | What |
|----|----|
| `j` `k` `Ctrl-d` `Ctrl-u` `gg` `G` | Scroll |
| `>` `<` | Next and previous chapter (or entry of the outline) |
| `Space e` | Show or hide the outline |
| `/` `Ctrl-p` `Space /` | Search the page, the whole book, all your books |
| `Ctrl-p` then `>`, or `?` | Every command, by name |
| `Enter` `f` `Ctrl-o` | Follow a link, label the links to follow one, go back |
| `F` `y f` | Label the links to open one in the browser, to copy its address |
| `yc` `s` | Copy the commands of a code block, send them to a terminal |
| `Space o` | The library: your books and free books |
| `Space u C` `Space C` `Space S` | Colors, a color scheme, a style preset |
| `gm` `Space M` | The man page of a command on the line, every man page |
| `ge` | The tldr page of a command on the line: its common uses |
| `gK` | Look up a word on the line in the API docs |
| `gf` `gr` | A feed item's full article; fetch the feed again |
| `v` then `h` or `n` `Space h` | Highlight lines or add a note, list them |
| `Space u` | Toggles: mouse, images, colors, light/dark, and more |
| `?` `F1` `q` | Every command, all keys, quit |
