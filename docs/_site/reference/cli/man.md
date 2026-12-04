# tomes man

Read the man pages: all of them (`tomes man`), or one (`tomes man jq`, `tomes man 1 printf`)

``` bash
tomes man [OPTIONS] [PAGE]
```

Full `--help` output

    Read the man pages: all of them (`tomes man`), or one (`tomes man jq`, `tomes man 1 printf`)

    Usage: tomes man [OPTIONS] [PAGE]...

    Arguments:
      [PAGE]...  The page, after its section if you like; without one, all of them

    Options:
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

`PAGE`  
Optional. The page, after its section if you like; without one, all of them

## Options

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
