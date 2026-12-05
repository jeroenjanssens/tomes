# tomes feeds

List your feeds, with how many items you haven't read; `--import` adds the feeds of an OPML file (from another feed reader) to your list; `--refresh` fetches all of them now; `--export` writes an OPML file (use `-` for stdout)

``` bash
tomes feeds [OPTIONS]
```

Full `--help` output

    List your feeds, with how many items you haven't read; `--import` adds the feeds of an OPML file (from another feed reader) to your list; `--refresh` fetches all of them now; `--export` writes an OPML file (use `-` for stdout)

    Usage: tomes feeds [OPTIONS]

    Options:
          --import <FILE>      An OPML file to import
          --refresh            Fetch all feeds now, then list them
          --export <FILE>      Export feeds to an OPML file (`-` for stdout)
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
      -b, --book <LOCATION>    Another book or website (a directory, an HTML file, or a URL) for any command, e.g. `--book ./_book toc`
      -h, --help               Print help

## Options

`--import <FILE>: file`  
An OPML file to import

`--refresh`  
Fetch all feeds now, then list them

`--export <FILE>: file`  
Export feeds to an OPML file (`-` for stdout)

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

`-b, --book <LOCATION>: location`  
Another book or website (a directory, an HTML file, or a URL) for any command, e.g. `-`-b`ook ./_book toc`

`-h, --help`  
Print help
