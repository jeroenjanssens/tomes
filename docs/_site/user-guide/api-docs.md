# API docs

Discover → API docs in the library has two kinds of entries: a curated list of R and Python package documentation sites, and DevDocs, which has documentation for hundreds of languages and libraries.

## Package documentation sites

A built-in list of package docs -- dplyr, ggplot2, tidyr, purrr, readr, stringr, usethis, devtools, gt, great_tables, FastAPI, Typer, requests, Polars, pandas, NumPy, and Shiny for Python -- is in Discover → API docs. Each shows its kind label (`pkgdown`, `MkDocs`, etc.). Press `Enter` to open one, `O` to download it for offline use, and `D` to remove the download. Once you open one, it moves to Yours → Reference.

## DevDocs

[DevDocs](https://devdocs.io) collects documentation for languages and libraries: Python, Rust, Git, Bash, pandas, R, PostgreSQL, and many more. A doc is downloaded once and then works offline; tomes gets it again when DevDocs has a newer version.

It reads like a book: the outline has its kinds of entries (Built-in Functions, Modules, …) with their pages, and `Ctrl-p` searches it.

``` bash
tomes docs python              # download and read Python's documentation
tomes docs python open         # … at open()
tomes docs rust Vec::push
tomes docs                     # the docs you have
tomes docs --all               # every doc DevDocs has
```

To look something up while you read: `gK` takes the words on the cursor line (the ones before a `(` first) and opens the matching entry in the docs for the language of the code block, or the docs you used last. `:doc open` does the same for a name you type; `:doc rust push` looks in other docs.

The library's API docs section (`Space o`, then navigate to Discover → API docs) lists the docs you've downloaded, then all of DevDocs: type to filter, `Enter` downloads and opens one.
