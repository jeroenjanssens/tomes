# Quick start

Give `tomes` the address of a book. For a book on the web, that's its URL:

``` bash
tomes https://r4ds.hadley.nz/
```

For a book on disk, it's the path to the directory. `tomes` without arguments re-opens the book you read last.

tomes

``` term-output
tomes "$TOMES_DOCS_ROOT/tests/fixtures/dsatcl"
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Data Science at the Com…   ✦ Explore   ? Help                                       
 Data Science at the Command Li… │                                                                           █
▾ Welcome                        │ Data Science at the Command Line, 2e                                      █
├─  Description                  │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  █
├─  Praise                       │                                                                           █
├─  Dedication                   │ Obtain, Scrub, Explore, and Model Data with Unix Power Tools              │
├─  About the Author             │                                                                           │
╰─  Colophon                     │ Author: Jeroen Janssens                                                   │
  Foreword                       │                                                                           │
  Preface                        │ Published: October 2021                                                   │
  1  Introduction                │                                                                           │
  2  Getting Started             │ Welcome                                                                   │
  3  Obtaining Data              │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  │
  4  Creating Command-line Tools │                                                                           │
  5  Scrubbing Data              │ ▣ Image: cover-small.png  (Enter to view)                                 │
  6  Project Management with Ma… │                                                                           │
  7  Exploring Data              │ Welcome to the website of the second edition of Data Science at the       │
  8  Parallel Pipelines          │ Command Line by Jeroen Janssens, published by O'Reilly Media in October   │
  9  Modeling Data               │ 2021. This website is free to use. The contents is licensed under the     │
  10  Polyglot Data Science      │ Creative Commons Attribution-NonCommercial-NoDerivatives 4.0              │
  11  Conclusion                 │ International License. You can order a physical copy at Amazon.           │
  List of Command-Line Tools     │                                                                           │
  References                     │ This website is edition 2.5 and was last updated on November 30, 2026.    │
                                 │ The text is that of the second edition, with small updates where tools    │
                                 │ or websites have changed since 2021. All the code has been run again      │
                                 │ with the current version of the Docker image, so the output you see here  │
                                 │ is the output you get when you follow along today. The website is now     │
                                 │ made with Quarto and quarto-term instead of bookdown. The printed book    │
                                 │ shows the output of the original Docker image, which is still available   │
 Welcome                                                      ▶ terminal  term  7 min · 4.7 h left  1/16  Top 
```

On the left is the outline: the chapters, and the sections of the chapter you're in. The status line shows where you are, the colors, and how far you are in the chapter. Press `?` to see every command with its keys; `F1` shows all keys on one page.

## Moving around

Scroll with `j` and `k` (or the arrow keys, or the mouse), and `Ctrl-d` and `Ctrl-u` half a screen at a time. `>` goes to the next chapter, `<` to the previous.

See [Moving around](moving-around.md) for the full key table.

## The outline

`Space e` shows or hides the outline. `Space E` moves into it; `Enter` goes to the selected chapter and returns focus to the text.

See [The outline](outline.md).

## Searching

`/` searches the page as you type. `Ctrl-p` opens a picker that searches the whole book; `Space /` searches all your books.

See [Searching](searching.md).

## Links

`Enter` follows the link on the cursor line. When there are several links on a line, `f` labels them so you can pick one. `Ctrl-o` goes back.

See [Links](links.md).

## Copying code

`yc` copies the commands of the code block at the cursor. `s` sends them to a terminal or tmux pane.

See [Copying code](copying.md) and [Running code](running-code.md).

## The library

`Space o` opens the library: your books, feeds, and free books to browse.

See [The library](library.md).

## Getting help

`?` opens the command palette: every command, by name. Type a few words to filter; `Enter` runs the one you're on. `F1` lists all keys on one page.

## Quitting

`q` quits. `Esc` closes a panel; it does not quit.

## Keys at a glance

| Key | What |
|----|----|
| `j` `k` `Ctrl-d` `Ctrl-u` `gg` `G` | Scroll |
| `>` `<` | Next and previous chapter |
| `Space e` | Show or hide the outline |
| `/` `Ctrl-p` `Space /` | Search the page, the book, all your books |
| `Enter` `f` `Ctrl-o` | Follow a link, label links to pick one, go back |
| `F` `yf` | Open a link in the browser, copy its address |
| `yc` `s` | Copy the commands of a code block, send them |
| `Space o` | The library |
| `Space C` `Space S` | Pick a color scheme, pick a style preset |
| `gm` `Space M` | The man page of a command on the line, all man pages |
| `ge` | The tldr page of a command on the line |
| `gK` | Look up a word in the API docs |
| `v` then `h` or `n` `Space h` | Highlight lines or add a note, list them |
| `?` `F1` `q` | Every command, all keys, quit |
