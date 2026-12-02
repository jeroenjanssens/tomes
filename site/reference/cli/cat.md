# tomes cat


Print a chapter (with colors when the output is a terminal)


``` bash
tomes cat [OPTIONS] [CHAPTER]
```


<span class="gd-details-chevron" aria-hidden="true"></span>Full --help output


    Print a chapter (with colors when the output is a terminal)

    Usage: tomes cat [OPTIONS] [CHAPTER]

    Arguments:
      [CHAPTER]  

    Options:
          --color <COLOR>    Colors: auto, always, or never [default: auto]
          --colors <COLORS>  Colors: `terminal` (your palette) or `book` (the book's palette) [possible values: terminal, book]
          --light            Use the book's light colors
          --dark             Use the book's dark colors
          --images <IMAGES>  Images: auto, kitty, iterm2, sixel, halfblocks, or none
          --no-images        Don't show images
          --no-mouse         Don't use the mouse (the terminal selects text as usual)
          --width <WIDTH>    Maximum width of the text
      -b, --book <LOCATION>  Another Quarto book or website (a directory, an HTML file, or a URL) for any command, e.g. `--book ./_book toc`
      -h, --help             Print help


# Arguments


`CHAPTER`  
Optional.


# Options


`--color : color = auto`  
Colors: auto, always, or never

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
