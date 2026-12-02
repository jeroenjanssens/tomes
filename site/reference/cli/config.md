# tomes config


Show where the configuration lives, or create it


``` bash
tomes config [OPTIONS]
```


<span class="gd-details-chevron" aria-hidden="true"></span>Full --help output


    Show where the configuration lives, or create it

    Usage: tomes config [OPTIONS]

    Options:
          --init               Write an example configuration file if there is none
      -c, --chapter <CHAPTER>  Open this chapter (a number, a file name, or part of the title)
          --colors <COLORS>    Colors: `terminal` (your palette) or `book` (the book's palette) [possible values: terminal, book]
          --light              Use the book's light colors
          --dark               Use the book's dark colors
          --images <IMAGES>    Images: auto, kitty, iterm2, sixel, halfblocks, or none
          --no-images          Don't show images
          --no-mouse           Don't use the mouse (the terminal selects text as usual)
          --width <WIDTH>      Maximum width of the text
      -b, --book <LOCATION>    Another Quarto book or website (a directory, an HTML file, or a URL) for any command, e.g. `--book ./_book toc`
      -h, --help               Print help


# Options


`--init`  
Write an example configuration file if there is none

`-c, --chapter : chapter`  
Open this chapter (a number, a file name, or part of the title)

`--colors : colors`  
Colors: `terminal` (your palette) or `book` (the book's palette)

`--light`  
Use the book's light colors

`--dark`  
Use the book's dark colors

`--images : images`  
Images: auto, kitty, iterm2, sixel, halfblocks, or none

`--no-images`  
Don't show images

`--no-mouse`  
Don't use the mouse (the terminal selects text as usual)

`--width : width`  
Maximum width of the text

`-b, --book : location`  
Another Quarto book or website (a directory, an HTML file, or a URL) for any command, e.g. `-`-b`ook ./_book toc`

`-h, --help`  
Print help
