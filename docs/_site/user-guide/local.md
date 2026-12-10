# Local docs

tomes reads the documentation that's already on your computer: man pages, tldr pages, info manuals, and `--help` output.

## Man pages

tomes reads the man pages on your computer as one book: the outline lists them by section (commands, file formats, …), `SEE ALSO` links open the other page, and `Ctrl-o` goes back. `Ctrl-p` searches the text of sections 1, 5, 7, and 8 (commands, file formats, overviews, and administration pages), which load in the background; the first time takes a minute. The 20,000 or so library functions (sections 2, 3, …) are in the outline, but not searched.

``` bash
tomes man                    # all man pages
tomes man jq                 # the book, open at jq (or: tomes man 1 printf)
tomes -b man:jq cat          # print a page
```

In the reader, `:man jq` opens a page (`:man` all of them), `Space M` lists every man page (type to filter), and `gm` opens the man page of a command on the line you're on; `Ctrl-o` goes back to the book. tomes uses `mandoc` (macOS, BSD) or `groff` to render the page, and reads what `man` prints when neither is there.

## tldr pages

[tldr pages](https://tldr.sh) show a command's common uses in a few examples. tomes reads all of them as one book: the outline lists the commands by platform (the common ones first, then your computer's), and `Ctrl-p` searches every page.

``` bash
tomes tldr                   # all pages
tomes tldr tar               # the book, open at tar (or: tomes tldr git commit)
```

The pages come from the cache of [tealdeer](https://github.com/tealdeer-rs/tealdeer) (with your custom pages) or another tldr client. Without one, tomes downloads all pages once (3.5 MB) and fetches a newer page from tldr-pages when one exists; both stay in its cache for offline use.

Each example's command is a code block without the `{ }` around its placeholders, so `yc` copies it and `s` sends it to a terminal, where you fill in the paths. In the reader, `:tldr tar` opens a page, and `ge` opens the tldr page of a command on the line you're on; `Ctrl-o` goes back.

## Info files

The manuals that `info` and Emacs read are on your computer as `.info` files (also split in parts, or `.gz`). `tomes info` reads all of them as one book, from `INFOPATH` and the usual places (Homebrew's too): the outline lists the manuals with their chapters and sections, `Ctrl-p` searches all of them, and a reference to another manual is a link.

`tomes info bash` opens the book at the Bash manual, and `tomes sed.info` reads a file on its own. Every node is a page; menus and cross-references are links. `:info bash` opens one while you read.

## A command's help

`tomes help rg` runs `rg --help` (or `-h`) and reads what it prints as a page: the headings, the options and subcommands as a list, and the examples as code. `:help rg` does it while you read.
