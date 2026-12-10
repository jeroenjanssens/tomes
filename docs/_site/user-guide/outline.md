# The outline

The outline shows the chapter and section hierarchy as a tree. The chapter you are reading is highlighted; the section you are in is marked with `▸`. Chapters you have read get a `✓`.

`Space e` shows or hides the outline. `Space E` moves into it (or back to the text), as does `Ctrl-w h`.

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

## Navigating

In the outline:

| Key             | What                                                 |
|-----------------|------------------------------------------------------|
| `j` `k`         | Up and down through visible items                    |
| `l` `→`         | Open a closed group, or move to its first child      |
| `h` `←`         | Close an open group, or move to its parent           |
| `Enter`         | Go to the selected item and return focus to the text |
| `/`             | Filter items as you type (Esc clears and exits)      |
| `za`            | Toggle the selected group open or closed             |
| `zM` `zR`       | Close, open every group                              |
| `Esc` `Tab` `q` | Return to the text                                   |

A click on an item goes there; a click on its `▸` or `▾` opens or closes it. When filtering, matching items and all their ancestors show regardless of fold state.

The branch to the current page is open by default; your choices stay while the book is open.

When you scroll the outline, the chapter and sections that the top rows fall under stay pinned at the top so you can see where you are in the tree. Click one to go there. Set `sticky = false` in `[outline]` to turn this off.

## Kinds and icons

Besides chapters and headings, the outline can show what's on the current page, each under the heading it's in: figures, tables, code blocks, callouts, equations, the comments of a discussion, and the functions of an API page. Comments and functions are on by default:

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

`t` in the outline opens a picker to toggle each kind on or off; `Space u o` does the same from anywhere. `T` in the outline lists one kind for the whole book: press `T`, pick a kind, and the outline shows, say, every figure in the book, chapter by chapter. `Esc` goes back to the normal outline.

Control which kinds appear with `[outline] show` in your configuration:

``` toml
[outline]
show = ["headings", "comments", "functions"]  # default; add "figures", "tables", "code", "callouts", "equations"
icons = true
```

## Appearance

Long titles are cut off with `…`; `Space u w` (or `sidebar_wrap = true`) wraps them instead. The `✓` marks can be turned off with `Space u r` (or `sidebar_marks = false`).

Guide lines connect entries in the tree with rounded corners (`╰─`). To use square corners (`└─`) or none, set `guides` in `[outline]`:

``` toml
[outline]
guides = "square"   # "rounded" (the default), "square", or "none"
```

`:set guides none` tries one while you read; `:settings` saves the choice.
