# Highlights and notes

`v` selects lines; `j` and `k` extend the selection. Then:

- `h` highlights them: the paragraphs they're in get a background of their own, which stays when you change the width.
- `n` asks for a note (type it, then `Enter`). A `✎` at the end of the first line marks a note.
- `h` on a highlight takes it off.

`:note TEXT` puts a note on the paragraph at the cursor without selecting first.

`Space h` lists the highlights and notes of the book in reading order. `Enter` goes to one; `d` deletes it.

## Exporting

`tomes notes` prints highlights and notes as Markdown:

``` bash
tomes notes                          # every book with highlights
tomes notes https://r4ds.hadley.nz/  # one book
```

To export in other formats:

``` bash
tomes notes --format obsidian --out ~/Vault/Books   # a file per book, with front matter
tomes notes --format readwise > highlights.csv       # Readwise CSV
```

## Review

`tomes review` shows a few highlights to look at again (`tomes review 10` for more). One you've seen comes back after a day, then two, four, and so on (spaced repetition).

## Appearance

The colors are the style elements `highlight` and `highlight.note`. See [Styling](styling.md).
