# Searching

## On the page

`/` searches as you type and highlights every match. `Enter` keeps the highlight; `n` and `N` go to the next and previous match. `*` searches the word under the cursor. The search ignores case unless you type a capital letter.

## In the book

`Ctrl-p` opens a picker that searches the whole book and goes to the exact line. Book pages load in the background when tomes starts, so the search covers the full book after a moment.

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

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Data Science at the Com…   ✦ Explore   ? Help                                       
 D╭ Search the book (#headings $code @tools !figures ^footnotes) · > commands ─────────────────────────────╮ █
▾ │ Section · Page · Book · Library · Wikipedia · arXiv · DevDocs · HN · Ebooks · Functions                │ █
├─│ › pipeline▏                                                                                 51 results │ █
├─│────────────────────────────────────────────────────────────────────────────────────────────────────────│ █
├─│ # 8  Parallel Pipelines                                                                                │ │
├─│   8  Parallel Pipelines                                                                                │ │
╰─│ ! Figure 2.7: Unless you use sponge, you cannot read from and write to the same file in one pipeline   │ │
  │   2  Getting Started › 2.3.5 Redirecting Input and Output                                              │ │
  │ ¶ The following sequence of tools or pipeline should do the job:                                       │ │
  │   4  Creating Command-line Tools › 4.2 Converting One-liners into Shell Scripts                        │ │
  │ ¶ That's exactly what we need: our original pipeline with a shebang in front of it.                    │ │
  │   4  Creating Command-line Tools › 4.2.3 Step 3: Define Shebang                                        │ │
  │ ¶ … the words that start with an a and end with an e? Well, of course there's a pipeline for that too: │ │
  │   5  Scrubbing Data › 5.3.2 Extracting Values                                                          │ │
  │ ¶ … want to put side by side. We use tee²² to save the result of csvcut in the middle of the pipeline: │ │
  │   5  Scrubbing Data › 5.4.6.1 Concatenate Horizontally                                                 │ │
  │ ¶ …r example, because of this, the pipeline in the rule for target top10 now stops as soon as there i… │ │
  │   6  Project Management with Make › 6.5 Adding Dependencies                                            │ │
  │ ¶ …to reuse and adapt the previous pipeline. There's no shame in being pragmatic in order to get the … │ │
  │   5  Scrubbing Data › 5.3.2 Extracting Values                                                          │ │
  │ ¶ … can also leverage the power of remote machines, which really allows you to speed up your pipeline. │ │
  │   8  Parallel Pipelines › 8.4 Distributed Processing                                                   │ │
  │ ¶ …se you can only distribute your pipeline to running instances, you filter out the non-running inst… │ │
  │   8  Parallel Pipelines › 8.4.1 Get List of Running AWS EC2 Instances                                  │ │
  │                                                                                                        │ │
  ╰────────────────────────────────────────────────── ↑↓ choose · Enter go · Ctrl-r next scope · Esc close ╯ │
                                 │ made with Quarto and quarto-term instead of bookdown. The printed book    │
                                 │ shows the output of the original Docker image, which is still available   │
 Welcome                                                      ▶ terminal  term  7 min · 4.7 h left  1/16  Top 
```

Headings, commands, and figure captions come first. `↑` and `↓` choose; `Enter` goes there, and the words you searched stay highlighted so `n` continues on the page.

Start with a character to search one kind of thing:

| Start with | Searches          |
|------------|-------------------|
| `#`        | Headings          |
| `$`        | Commands and code |
| `!`        | Figure captions   |
| `^`        | Footnotes         |

`Space Space` lists the chapters to pick one.

Type `>` first to find a command instead (the command palette; see [Keys](keys.md)).

## Scopes

A row of scopes at the top of the picker shows where it looks:

    Section · Page · Book · Library

After those come the sources that are on, such as Wikipedia, arXiv, API docs, and Hacker News, so your row may be longer (see `[sources]` in [Configuration](configuration.md)).

`Ctrl-r` goes to the next scope; `Ctrl-e` to the previous. A prefix also picks a scope: `s:` section, `p:` page, `b:` book, `l:` library. Switching scope keeps the words you typed and searches again.

The scope you last used is kept for the next search.

## In all your books

`Space /` (or `Ctrl-p` in the library) searches every book you have that opens without downloading: web books in the cache, books on disk, EPUBs, and the book built into tomes. The title shows how far it got; results show the book they're in; `Enter` opens the book at that line. The kind prefixes (`#`, `$`, …) work here too.

On the command line:

``` bash
tomes search --all 'pipeline'
```

## On the command line

``` bash
tomes -b https://r4ds.hadley.nz/ search "left join" -n 5
```

In a pipe, matches are tab-separated: page, section, text.
