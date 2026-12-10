# Running code

`s` sends the commands of the block at the cursor to a terminal, so you can try them without copying and pasting. `S` does the same and also presses Enter. On a line outside a code block, both show labels to pick a block.

Where the commands go depends on where you are:

- **In tmux**, the commands go to another pane in the window: the one you used last. When there is none, tomes opens one next to the book. The commands are pasted as a whole, so you can check or change them before you press Enter.
- **Otherwise**, tomes opens a terminal inside the reader, at the bottom (or on the right in a wide terminal). `Space t` shows and hides it; `Ctrl-w w` moves between the book and the terminal.

tomes

``` term-output
tomes https://dsatcl.jeroenjanssens.com/ -c 5
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Data Science at the Com…   ✦ Explore   ? Help                                       
 Data Science at the Command Li… │                                                                           █
  Welcome ✓                      █ 5  Scrubbing Data                                                         │
  Foreword                       █ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  │
  Preface                        █                                                                           │
  1  Introduction                █ Two chapters ago, in the first step of the OSEMN model for data science,  │
  2  Getting Started             █ we looked at obtaining data from a variety of sources. This chapter is    │
  3  Obtaining Data              █ all about the second step: scrubbing data. You see, it's quite rare that  │
  4  Creating Command-line Tools █ you can immediately continue with exploring or even modeling the data.    │
▾ 5  Scrubbing Data              █ There's a plethora of reasons why your data first needs some cleaning,    │
├─  5.1 Overview                 █ or scrubbing.                                                             │
├─  5.2 Transformations, Transf… █                                                                           │
├─▾ 5.3 Plain Text               █ For starters, the data might not be in the desired format. For example,   │
│ ├─  5.3.1 Filtering Lines      █ you may have obtained some JSON data from an API, but you need it to be   │
│ ├─  5.3.2 Extracting Values    █ in CSV format to create a visualization. Other common formats include     │
│ ╰─  5.3.3 Replacing and Delet… █ plain text, HTML, and XML. Most command-line tools only work with one or  │
├─▾ 5.4 CSV                      █ two formats, so it's important that you're able to convert data from one  │
│ ├─  5.4.1 Bodies and Headers … █ format to another.                                                        │
│ ├─  5.4.2 Performing SQL Quer… █                                                                           │
│ ├─  5.4.3 Extracting and Reor… █ Once the data is in the desired format, there could still be issues like  │
│ ├─  5.4.4 Filtering Rows       █ missing values, inconsistencies, weird characters, or unnecessary parts.  │
│ ├─  5.4.5 Merging Columns      █ You can fix these by applying filters, replacing values, and combining    │
│ ╰─  5.4.6 Combining Multiple … █ multiple files. The command line is especially well-suited for these      │
├─  5.5 Working with XML/HTML a… █ kind of transformations, because there are many specialized tools         │
├─  5.6 Summary                  │ available, most of which can handle large amounts of data. In this        │
╰─  5.7 For Further Exploration  │ chapter I'll discuss classic tools such as grep¹ and awk², and newer      │
  6  Project Management with Ma… │ tools such as jq³ and pup⁴.                                               │
  7  Exploring Data              │                                                                           │
  8  Parallel Pipelines          │ Sometimes you can use the same command-line tool to perform several       │
 5  Scrubbing Data                                           ▶ terminal  term  38 min · 3.1 h left  8/17  Top 
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Data Science at the Com…   ✦ Explore   ? Help                                       
 Data Science at the Command Li… │                                                                           █
  Welcome ✓                      █ This chapter starts with the following files:                             │
  Foreword                       █                                                                           │
  Preface                        █                                                         ⧉ copy  ▶ send    │
  1  Introduction                █  $ cd /data/ch05                                                          │
  2  Getting Started             █                                                                           │
  3  Obtaining Data              █  $ l                                                                      │
  4  Creating Command-line Tools █  total 200K                                                               │
▾ 5  Scrubbing Data              █  -rw-r--r-- 1 dst dst 164K Dec  2 15:41 alice.txt                         │
├─  5.1 Overview                 █  -rw-r--r-- 1 dst dst 4.5K Dec  2 15:41 iris.csv                          │
├─  5.2 Transformations, Transf… █  -rw-r--r-- 1 dst dst  179 Dec  2 15:41 irismeta.csv                      │
├─▾ 5.3 Plain Text               █  -rw-r--r-- 1 dst dst  160 Dec  2 15:41 names-comma.csv                   │
│ ├─  5.3.1 Filtering Lines      █  -rw-r--r-- 1 dst dst  129 Dec  2 15:41 names.csv                         │
│ ├─  5.3.2 Extracting Values    █  -rw-r--r-- 1 dst dst 7.8K Dec  2 15:41 tips.csv                          │
│ ╰─  5.3.3 Replacing and Delet… █  -rw-r--r-- 1 dst dst 5.1K Dec  2 15:41 users.json                        │
├─▾ 5.4 CSV                      █                                                                           │
│ ├─  5.4.1 Bodies and Headers … █                                                                           │
│ ├─  5.4.2 Performing SQL Quer… █╭ /opt/homebrew/bin/bash · Ctrl-w w: type here ────────────────────────────╮
│ ├─  5.4.3 Extracting and Reor… █│$                                                                         │
│ ├─  5.4.4 Filtering Rows       █│                                                                          │
│ ├─  5.4.5 Merging Columns      █│                                                                          │
│ ╰─  5.4.6 Combining Multiple … █│                                                                          │
├─  5.5 Working with XML/HTML a… █│                                                                          │
├─  5.6 Summary                  ││                                                                          │
╰─  5.7 For Further Exploration  ││                                                                          │
  6  Project Management with Ma… ││                                                                          │
  7  Exploring Data              ││                                                                          │
  8  Parallel Pipelines          │╰──────────────────────────────────────────────────────────────────────────╯
 Terminal opened (Ctrl-w w switches to it)                    ▶ terminal  term  37 min · 3.1 h left  8/17  3% 
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Data Science at the Com…   ✦ Explore   ? Help                                       
 Data Science at the Command Li… │                                                                           █
  Welcome ✓                      █ This chapter starts with the following files:                             │
  Foreword                       █                                                                           │
  Preface                        █                                                         ⧉ copy  ▶ send    │
  1  Introduction                █  $ cd /data/ch05                                                          │
  2  Getting Started             █                                                                           │
  3  Obtaining Data              █  $ l                                                                      │
  4  Creating Command-line Tools █  total 200K                                                               │
▾ 5  Scrubbing Data              █  -rw-r--r-- 1 dst dst 164K Dec  2 15:41 alice.txt                         │
├─  5.1 Overview                 █  -rw-r--r-- 1 dst dst 4.5K Dec  2 15:41 iris.csv                          │
├─  5.2 Transformations, Transf… █  -rw-r--r-- 1 dst dst  179 Dec  2 15:41 irismeta.csv                      │
├─▾ 5.3 Plain Text               █  -rw-r--r-- 1 dst dst  160 Dec  2 15:41 names-comma.csv                   │
│ ├─  5.3.1 Filtering Lines      █  -rw-r--r-- 1 dst dst  129 Dec  2 15:41 names.csv                         │
│ ├─  5.3.2 Extracting Values    █  -rw-r--r-- 1 dst dst 7.8K Dec  2 15:41 tips.csv                          │
│ ╰─  5.3.3 Replacing and Delet… █  -rw-r--r-- 1 dst dst 5.1K Dec  2 15:41 users.json                        │
├─▾ 5.4 CSV                      █                                                                           │
│ ├─  5.4.1 Bodies and Headers … █                                                                           │
│ ├─  5.4.2 Performing SQL Quer… █╭ /opt/homebrew/bin/bash · Ctrl-w w: type here ────────────────────────────╮
│ ├─  5.4.3 Extracting and Reor… █│$ cd /data/ch05                                                           │
│ ├─  5.4.4 Filtering Rows       █│l                                                                         │
│ ├─  5.4.5 Merging Columns      █│                                                                          │
│ ╰─  5.4.6 Combining Multiple … █│                                                                          │
├─  5.5 Working with XML/HTML a… █│                                                                          │
├─  5.6 Summary                  ││                                                                          │
╰─  5.7 For Further Exploration  ││                                                                          │
  6  Project Management with Ma… ││                                                                          │
  7  Exploring Data              ││                                                                          │
  8  Parallel Pipelines          │╰──────────────────────────────────────────────────────────────────────────╯
 Typed it in the terminal (press Enter there to run it)       ▶ terminal  term  37 min · 3.1 h left  8/17  3% 
```

`Space s` chooses where commands go: the last tmux pane, a particular one, the terminal in the reader, or the clipboard. `:target tmux` (or `terminal`, `clipboard`) does the same from the command line.

## In the book's own environment

Some books come with a Docker image that has all their tools, like *Data Science at the Command Line*. When you read such a book with [dsatcl](https://pypi.org/project/dsatcl/) and Docker is installed, the terminal in the reader can run in that image; tomes asks once. Inside the image itself, commands run right there.

## The terminal in the reader

| Key            | What                              |
|----------------|-----------------------------------|
| `Space t`      | Show or hide the terminal         |
| `Ctrl-w w`     | Between the book and the terminal |
| `Ctrl-w .`     | Send `Ctrl-w` to the terminal     |
| `Ctrl-w c`     | Close the terminal                |
| `Shift-PageUp` | Scroll back                       |
