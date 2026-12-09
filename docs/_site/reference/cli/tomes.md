# tomes

A terminal reader for books, articles, and docs: Quarto, bookdown, Jupyter Book, mdBook, Sphinx, MkDocs, pkgdown, EPUB, man pages, info files, tldr pages, Markdown, Wikipedia, arXiv, and feeds, on the web or on your computer.

``` bash
tomes [OPTIONS] [LOCATION] COMMAND [ARGS]...
```

Full `--help` output

    A terminal reader for books, articles, and docs: Quarto, bookdown, Jupyter Book, mdBook, Sphinx, MkDocs, pkgdown, EPUB, man pages, info files, tldr pages, Markdown, Wikipedia, arXiv, and feeds, on the web or on your computer.

    Usage: tomes [OPTIONS] [LOCATION] [COMMAND]

    Commands:
      open       Read another book or website: a directory, an HTML file, or a URL
      cat        Print a chapter (with colors when the output is a terminal)
      library    Open the library: your books, and free books to read
      info       Read the info manuals: all of them (`tomes info`), or one (`tomes info sed`, or a file: `tomes info sed.info`)
      tldr       Read the tldr pages, the common uses of commands: all of them (`tomes tldr`), or one (`tomes tldr tar`); from tealdeer's cache, or the web
      man        Read the man pages: all of them (`tomes man`), or one (`tomes man jq`, `tomes man 1 printf`)
      keys       List every action with its keys (after `[keys]` in the configuration)
      hn         Read Hacker News, with the discussions: the front page, or `new`, `ask`, `show`
      slashdot   Read Slashdot, with the discussions
      docs       API docs from DevDocs: `tomes docs` lists the ones you have, `--all` every one; `tomes docs python open` reads the entry for `open` (and downloads the docs the first time)
      help       A command's --help as a page: `tomes help rg` (`tomes --help` is tomes')
      lobsters   Read Lobsters (lobste.rs), with the discussions
      arxiv      Read an arXiv paper: `tomes arxiv 2401.04088` (its HTML version, with the math, or its abstract)
      wikipedia  Read a Wikipedia article: `tomes wikipedia Rust`, `tomes wikipedia fr:Paris` (another language)
      notes      Print your highlights and notes as Markdown: of one book (a URL or a path), or of all your books
      review     A few highlights to look at again: the ones that are due (after 1, 2, 4, … days), then the ones you saw least lately
      feeds      List your feeds, with how many items you haven't read; `--import` adds the feeds of an OPML file (from another feed reader) to your list; `--refresh` fetches all of them now; `--export` writes an OPML file (use `-` for stdout)
      styles     List the style presets (for `--style`, `:style`, and `preset` in `[style]`)
      schemes    List the color schemes (for `--scheme`, `:scheme`, and `dark_scheme`)
      sources    List the sources: what each is and whether it's on (from `[sources]` in the configuration)
      toc        Print the outline
      search     Search the book and print the matches
      commands   Print every command of a chapter (as a script you can follow)
      cache      List the books from the web in the cache, or clear it
      config     Show where the configuration lives, or create it

    Arguments:
      [LOCATION]
              A book to read: a URL, a directory with a book's output, an HTML file, or an EPUB

    Options:
      -c, --chapter <CHAPTER>
              Open this chapter (a number, a file name, or part of the title)

          --colors <COLORS>
              Colors: `terminal` (your palette), `book` (the book's palette), or `scheme`
              
              [possible values: terminal, book, scheme]

          --scheme <NAME>
              Use a color scheme, e.g. `nord` (`schemes` lists them)

          --style [<NAME>]
              Use a style preset, e.g. `minimal` (`styles` lists them); with `config`, print it

          --light
              Use the book's light colors

          --dark
              Use the book's dark colors

          --images <IMAGES>
              Images: auto, kitty, iterm2, sixel, halfblocks, or none

          --no-images
              Don't show images

          --no-mouse
              Don't use the mouse (the terminal selects text as usual)

          --width <WIDTH>
              Maximum width of the text

          --refresh
              Download a book from the web again instead of reading it from the cache

      -b, --book <LOCATION>
              Another book or website (a directory, an HTML file, or a URL) for any command, e.g. `--book ./_book toc`

      -h, --help
              Print help (see a summary with '-h')

      -V, --version
              Print version

    Examples:
      tomes                          Read where you left off (or pick a book)
      tomes https://r4ds.hadley.nz/  Read R for Data Science
      tomes ./_book                  Read a book on your computer
      tomes -b ./_book toc           Print the outline
      tomes -b ./_book cat 3         Print chapter 3
      tomes -b ./_book search join   Search the book

    In the reader, press ? for all keys and Space o for the library.
    More at https://tomes.jeroenjanssens.com

## Arguments

`LOCATION`  
Optional.

## Options

`-c, --chapter <CHAPTER>: chapter`  
 

`--colors <COLORS>: colors`  
 

`--scheme <NAME>: name`  
 

`--light`  
 

`--dark`  
 

`--images <IMAGES>: images`  
 

`--no-images`  
 

`--no-mouse`  
 

`--width <WIDTH>: width`  
 

`--refresh`  
 

`-b, --book <LOCATION>: location`  
 

`-h, --help`  
 

`-V, --version`  
 

## Commands

`open`  
[Read another book or website: a directory, an HTML file, or a URL](open.md)

`cat`  
[Print a chapter (with colors when the output is a terminal)](cat.md)

`library`  
[Open the library: your books, and free books to read](library.md)

`info`  
[Read the info manuals: all of them (`tomes info`), or one (`tomes info sed`, or a file: `tomes info sed.info`)](info.md)

`tldr`  
[Read the tldr pages, the common uses of commands: all of them (`tomes tldr`), or one (`tomes tldr tar`); from tealdeer's cache, or the web](tldr.md)

`man`  
[Read the man pages: all of them (`tomes man`), or one (`tomes man jq`, `tomes man 1 printf`)](man.md)

`keys`  
[List every action with its keys (after `[keys]` in the configuration)](keys.md)

`hn`  
[Read Hacker News, with the discussions: the front page, or `new`, `ask`, `show`](hn.md)

`slashdot`  
[Read Slashdot, with the discussions](slashdot.md)

`docs`  
[API docs from DevDocs: `tomes docs` lists the ones you have, `--all` every one; `tomes docs python open` reads the entry for `open` (and downloads…](docs.md)

`lobsters`  
[Read Lobsters (lobste.rs), with the discussions](lobsters.md)

`arxiv`  
[Read an arXiv paper: `tomes arxiv 2401.04088` (its HTML version, with the math, or its abstract)](arxiv.md)

`wikipedia`  
[Read a Wikipedia article: `tomes wikipedia Rust`, `tomes wikipedia fr:Paris` (another language)](wikipedia.md)

`notes`  
[Print your highlights and notes as Markdown: of one book (a URL or a path), or of all your books](notes.md)

`review`  
[A few highlights to look at again: the ones that are due (after 1, 2, 4, … days), then the ones you saw least lately](review.md)

`feeds`  
[List your feeds, with how many items you haven't read; `--import` adds the feeds of an OPML file (from another feed reader) to your list; `--refresh`…](feeds.md)

`styles`  
[List the style presets (for `--style`, `:style`, and `preset` in `[style]`)](styles.md)

`schemes`  
[List the color schemes (for `--scheme`, `:scheme`, and `dark_scheme`)](schemes.md)

`sources`  
[List the sources: what each is and whether it's on (from `[sources]` in the configuration)](sources.md)

`toc`  
[Print the outline](toc.md)

`search`  
[Search the book and print the matches](search.md)

`commands`  
[Print every command of a chapter (as a script you can follow)](commands.md)

`cache`  
[List the books from the web in the cache, or clear it](cache.md)

`config`  
[Show where the configuration lives, or create it](config.md)
