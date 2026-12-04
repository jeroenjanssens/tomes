# tomes notes

Print your highlights and notes as Markdown: of one book (a URL or a path), or of all your books

``` bash
tomes notes [OPTIONS] [BOOK]
```

Full `--help` output

    Print your highlights and notes as Markdown: of one book (a URL or a path), or of all your books

    Usage: tomes notes [OPTIONS] [BOOK]

    Arguments:
      [BOOK]  

    Options:
          --format <FORMAT>    markdown, obsidian (front matter, a file per book with --out), or readwise (its CSV) [default: markdown]
          --out <DIR>          A directory for the files (with --format obsidian): your vault
      -c, --chapter <CHAPTER>  Open this chapter (a number, a file name, or part of the title)
          --colors <COLORS>    Colors: `terminal` (your palette), `book` (the book's palette), or `scheme` [possible values: terminal, book, scheme]
          --scheme <NAME>      Use a color scheme, e.g. `nord` (`schemes` lists them)
          --style [<NAME>]     Use a style preset, e.g. `minimal` (`styles` lists them); with `config`, print it
          --light              Use the book's light colors
          --dark               Use the book's dark colors
          --images <IMAGES>    Images: auto, kitty, iterm2, sixel, halfblocks, or none
          --no-images          Don't show images
          --no-mouse           Don't use the mouse (the terminal selects text as usual)
          --width <WIDTH>      Maximum width of the text
          --refresh            Download a book from the web again instead of reading it from the cache
      -h, --help               Print help

## Arguments

`BOOK`  
Optional.

## Options

`--format <FORMAT>: format = markdown`  
markdown, obsidian (front matter, a file per book with `--out`), or readwise (its CSV)

`--out <DIR>: dir`  
A directory for the files (with `--format` obsidian): your vault

`-c, --chapter <CHAPTER>: chapter`  
Open this chapter (a number, a file name, or part of the title)

`--colors <COLORS>: colors`  
Colors: `terminal` (your palette), `book` (the book's palette), or `scheme`

`--scheme <NAME>: name`  
Use a color scheme, e.g. `nord` (`schemes` lists them)

`--light`  
Use the book's light colors

`--dark`  
Use the book's dark colors

`--images <IMAGES>: images`  
Images: auto, kitty, iterm2, sixel, halfblocks, or none

`--no-images`  
Don't show images

`--no-mouse`  
Don't use the mouse (the terminal selects text as usual)

`--width <WIDTH>: width`  
Maximum width of the text

`--refresh`  
Download a book from the web again instead of reading it from the cache

`-h, --help`  
Print help
