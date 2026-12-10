# Right-to-left

tomes reads Arabic, Hebrew, Persian, and other right-to-left books. The direction comes from the page's `<html dir="rtl">` or `lang` attribute (`ar`, `he`, `fa`, `ur`, and others). When a page is RTL:

- Arabic letters are shaped into their contextual joining forms (initial, medial, final, isolated) and lam-alef ligatures, so the text looks correctly connected in the terminal.
- Each line is reordered to visual order using the Unicode Bidirectional Algorithm, so LTR runs (English words, numbers, `ggplot2()`) appear in the right position inside RTL text.
- Paragraphs are right-aligned. Code blocks, math, and terminal output stay left-to-right.

Copying (`yy`, `yp`, or a drag selection) gives the original logical text, not the shaped or reordered version on screen.

## Configuration

The `bidi` setting controls how tomes handles RTL text:

| Value        | What it does                                              |
|--------------|-----------------------------------------------------------|
| `"tomes"`    | tomes reorders and shapes (default)                       |
| `"terminal"` | logical order; use with terminals that do bidi themselves |
| `"off"`      | no reordering or shaping                                  |

``` toml
# config.toml
bidi = "tomes"       # default
# bidi = "terminal"  # for GNOME Terminal, Konsole, mlterm, iTerm2 (bidi option on)
# bidi = "off"       # disable
```

Terminals that do bidi themselves: GNOME Terminal and other VTE-based terminals, Konsole, mlterm, and iTerm2 with Unicode bidirectional text turned on (Preferences → Text). With `bidi = "terminal"`, tomes sends logical-order shaped text and lets the terminal reorder it.
