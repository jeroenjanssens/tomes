# tomes docs

API docs from DevDocs: `tomes docs` lists the ones you have, `--all` every one; `tomes docs python open` reads the entry for `open` (and downloads the docs the first time)

``` bash
tomes docs [OPTIONS] [WHAT]
```

Full `--help` output

    API docs from DevDocs: `tomes docs` lists the ones you have, `--all` every one; `tomes docs python open` reads the entry for `open` (and downloads the docs the first time)

    Usage: tomes docs [OPTIONS] [WHAT]...

    Arguments:
      [WHAT]...  The docs (`python`, `python~3.14`, `rust`), and what to look up

    Options:
          --all                List every doc DevDocs has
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
      -b, --book <LOCATION>    Another book or website (a directory, an HTML file, or a URL) for any command, e.g. `--book ./_book toc`
      -h, --help               Print help

## Arguments

`WHAT`  
Optional. The docs (`python`, `python~3.14`, `rust`), and what to look up

## Options

`--all`  
List every doc DevDocs has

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

`-b, --book <LOCATION>: location`  
Another book or website (a directory, an HTML file, or a URL) for any command, e.g. `-`-b`ook ./_book toc`

`-h, --help`  
Print help
