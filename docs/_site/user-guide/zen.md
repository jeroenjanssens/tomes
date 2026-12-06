# Zen mode and focus

## Zen mode

Zen mode hides the tab bar, status line, outline, and scrollbar. The text stays at its configured width and is centered in the terminal.

Press `Space z` to enter. Press `Space z` again to leave. `Esc` does not exit Zen mode.

``` toml
[zen]
enabled = true       # start in Zen mode on every launch
```

While in Zen, the status line reappears when you search, type a command, or get a toast message.

The `:zen` command toggles Zen from the command line.

### What Zen shows and hides

Each element has its own flag in `[zen]`. Set one to `true` to keep it visible in Zen mode:

``` toml
[zen]
tabs      = false    # tab bar
status    = false    # status line
outline   = false    # sidebar / outline
scrollbar = false    # scrollbar
```

### Cursor and focus in Zen

Inside Zen, the cursor and focus can differ from outside:

``` toml
[zen]
cursor = "none"      # default: hides the cursor, j/k scroll
focus  = "paragraph" # default: dims everything outside the paragraph
```

These only take effect while Zen is on. When you leave with `Space z`, the cursor and focus return to what they were before.

tomes

``` term-output
tomes "$TOMES_DOCS_ROOT/tests/fixtures/quarto-book/_book" -c code.html
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book                    │                                                                           █
 ƒ                               │ 2  Code                                                                   █
  Preface ✓                      │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  █
▾ Part One                       │                                                                           █
├─  1  Tables                    │  python                                                         ⧉ copy    █
╰─▾ 2  Code                      │  def hello(name: str) -> str:                                             █
  ├─ƒ  cb1                       │      # Say hello                                                          █
  ╰─ƒ  cb3                       │      return f"Hello, {name}!"  # trailing                                 █
                                 │                                                                           █
                                 │                                                                           █
                                 │ ▍ R                                                                       █
                                 │                                                                           █
                                 │  r                                                              ⧉ copy    █
                                 │  x <- c(1, 2, 3)                                                          █
                                 │                                                                           █
                                 │                                                                           █
                                 │ ▍ Python                                                                  █
                                 │                                                                           │
                                 │  python                                                         ⧉ copy    │
                                 │  x = [1, 2, 3]                                                            │
                                 │                                                                           │
                                 │                                                                           │
                                 │ ▌ ▸ Collapsed warning                                                     │
                                 │                                                                           │
                                 │ ▌ A tip                                                                   │
                                 │ ▌                                                                         │
                                 │ ▌ Shown body.                                                             │
                                 │                                                                           │
 Welcome! Press ? for every command, Space E for the outline, Ctrl-p … ▶ terminal  term  1 min left  3/3  Top 
```

tomes

``` term-screen
                                                                                               
                                                                                               
             ▍ Python                                                                          
                                                                                               
              python                                                                   ⧉ copy  
              x = [1, 2, 3]                                                                    
                                                                                               
                                                                                               
             ▌ ▸ Collapsed warning                                                             
                                                                                               
             ▌ A tip                                                                           
             ▌                                                                                 
             ▌ Shown body.                                                                     
                                                                                               
                                                  ▀▀▀▀▀▀▀                 
                                               ▀▀▀▀▀▀▀▀▀▀▀▀▀              
                                             ▀▀▀▀         ▀▀▀▀            
                                             ▀▀             ▀▀            
                                            ▀▀               ▀▀           
                                            ▄▄               ▄▄           
                                             ▄▄             ▄▄            
                                             ▄▄▄▄         ▄▄▄▄            
                                               ▄▄▄▄▄▄▄▄▄▄▄▄▄              
                                                  ▄▄▄▄▄▄▄                 
             Figure 2.1: A circle
                                                                                               
             See Figure 2.1.                                                                   
                                                                                               
             A margin note.                                                                    
 Zen mode · Space z exits                                                          ▶ terminal  term  3/3  91% 
```

------------------------------------------------------------------------

## Focus

Focus dims the lines outside the block you're reading so the current paragraph, sentence, or line stands out.

| Value         | Dims                                                   |
|---------------|--------------------------------------------------------|
| `"none"`      | Nothing (no dimming)                                   |
| `"paragraph"` | Everything outside the cursor's paragraph or list item |
| `"sentence"`  | Everything outside the cursor's sentence               |
| `"line"`      | Everything except the cursor line                      |

Set at the top level for use outside Zen:

``` toml
focus = "paragraph"
```

Cycle through the values with `Space u f`. The status line shows a toast confirming the new setting.

### Focus with `cursor = "none"`

When the cursor is off (`cursor = "none"`), there is no cursor to anchor the focus. The anchor becomes the **reading line**: the middle of the visible text. As you scroll, the focus moves with the reading line.

This is the default inside Zen mode -- you scroll through the book and the focused paragraph follows you.

### Appearance

The `[style.unfocused]` key controls how dimmed lines look. The default is a color mixed 40% toward the background:

``` toml
[style.unfocused]
color = "mix:40"
```

A lower number is lighter dimming; a higher number is heavier. See [Styling](styling.md) for the full list of style keys.

### Images

Images cannot be dimmed. They are left as-is even when focus is on.

------------------------------------------------------------------------

## The cursor's look

Six cursor looks control how the reader shows where you are. Set `cursor` in your config, or cycle with `Space u c`:

| Value        | What you see                                       |
|--------------|----------------------------------------------------|
| `"line"`     | The cursor line's background (default)             |
| `"block"`    | The whole paragraph or list item shaded            |
| `"sentence"` | Only the words of the cursor's sentence shaded     |
| `"text"`     | The paragraph's text made bold; no background      |
| `"margin"`   | A `▎` mark in the left margin beside the paragraph |
| `"none"`     | No cursor; `j`/`k` scroll the page like a web page |

``` toml
cursor = "line"      # default
```

`:set cursor block` tries one; `:settings` saves the choice.

With `cursor = "none"`, the reader scrolls the view rather than moving a cursor line. Links, `f` hints, and copy commands use the top of the screen as the cursor position.

tomes

``` term-output
tomes "$TOMES_DOCS_ROOT/tests/fixtures/quarto-book/_book" -c code.html
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book                    │                                                                           █
 ƒ                               │ 2  Code                                                                   █
  Preface ✓                      │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  █
▾ Part One                       │                                                                           █
├─  1  Tables                    │  python                                                         ⧉ copy    █
╰─▾ 2  Code                      │  def hello(name: str) -> str:                                             █
  ├─ƒ  cb1                       │      # Say hello                                                          █
  ╰─ƒ  cb3                       │      return f"Hello, {name}!"  # trailing                                 █
                                 │                                                                           █
                                 │                                                                           █
                                 │ ▍ R                                                                       █
                                 │                                                                           █
                                 │  r                                                              ⧉ copy    █
                                 │  x <- c(1, 2, 3)                                                          █
                                 │                                                                           █
                                 │                                                                           █
                                 │ ▍ Python                                                                  █
                                 │                                                                           │
                                 │  python                                                         ⧉ copy    │
                                 │  x = [1, 2, 3]                                                            │
                                 │                                                                           │
                                 │                                                                           │
                                 │ ▌ ▸ Collapsed warning                                                     │
                                 │                                                                           │
                                 │ ▌ A tip                                                                   │
                                 │ ▌                                                                         │
                                 │ ▌ Shown body.                                                             │
                                 │                                                                           │
 Fixture Book · Space o opens the library                              ▶ terminal  term  1 min left  3/3  Top 
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book                    │                                                                           █
 ƒ                               │ 2  Code                                                                   █
  Preface ✓                      │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  █
▾ Part One                       │                                                                           █
├─  1  Tables                    │  python                                                         ⧉ copy    █
╰─▾ 2  Code                      │  def hello(name: str) -> str:                                             █
  ├─ƒ  cb1                       │      # Say hello                                                          █
  ╰─ƒ  cb3                       │      return f"Hello, {name}!"  # trailing                                 █
                                 │                                                                           █
                                 │                                                                           █
                                 │ ▍ R                                                                       █
                                 │                                                                           █
                                 │  r                                                              ⧉ copy    █
                                 │  x <- c(1, 2, 3)                                                          █
                                 │                                                                           █
                                 │                                                                           █
                                 │ ▍ Python                                                                  █
                                 │                                                                           │
                                 │  python                                                         ⧉ copy    │
                                 │  x = [1, 2, 3]                                                            │
                                 │                                                                           │
                                 │                                                                           │
                                 │ ▌ ▸ Collapsed warning                                                     │
                                 │                                                                           │
                                 │ ▌ A tip                                                                   │
                                 │ ▌                                                                         │
                                 │ ▌ Shown body.                                                             │
                                 │                                                                           │
 2  Code                                                               ▶ terminal  term  1 min left  3/3  Top 
```

tomes

``` term-output
tomes "$TOMES_DOCS_ROOT/tests/fixtures/quarto-book/_book" -c code.html
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book                    │                                                                           █
 ƒ                               │ 2  Code                                                                   █
  Preface ✓                      │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  █
▾ Part One                       │                                                                           █
├─  1  Tables                    │  python                                                         ⧉ copy    █
╰─▾ 2  Code                      │  def hello(name: str) -> str:                                             █
  ├─ƒ  cb1                       │      # Say hello                                                          █
  ╰─ƒ  cb3                       │      return f"Hello, {name}!"  # trailing                                 █
                                 │                                                                           █
                                 │                                                                           █
                                 │ ▍ R                                                                       █
                                 │                                                                           █
                                 │  r                                                              ⧉ copy    █
                                 │  x <- c(1, 2, 3)                                                          █
                                 │                                                                           █
                                 │                                                                           █
                                 │ ▍ Python                                                                  █
                                 │                                                                           │
                                 │  python                                                         ⧉ copy    │
                                 │  x = [1, 2, 3]                                                            │
                                 │                                                                           │
                                 │                                                                           │
                                 │ ▌ ▸ Collapsed warning                                                     │
                                 │                                                                           │
                                 │ ▌ A tip                                                                   │
                                 │ ▌                                                                         │
                                 │ ▌ Shown body.                                                             │
                                 │                                                                           │
 Fixture Book · Space o opens the library                              ▶ terminal  term  1 min left  3/3  Top 
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book                    │                                                                           █
 ƒ                               │ 2  Code                                                                   █
  Preface ✓                      │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  █
▾ Part One                       │                                                                           █
├─  1  Tables                    │  python                                                         ⧉ copy    █
╰─▾ 2  Code                      │  def hello(name: str) -> str:                                             █
  ├─ƒ  cb1                       │      # Say hello                                                          █
  ╰─ƒ  cb3                       │      return f"Hello, {name}!"  # trailing                                 █
                                 │                                                                           █
                                 │                                                                           █
                                 │ ▍ R                                                                       █
                                 │                                                                           █
                                 │  r                                                              ⧉ copy    █
                                 │  x <- c(1, 2, 3)                                                          █
                                 │                                                                           █
                                 │                                                                           █
                                 │ ▍ Python                                                                  █
                                 │                                                                           │
                                 │  python                                                         ⧉ copy    │
                                 │  x = [1, 2, 3]                                                            │
                                 │                                                                           │
                                 │                                                                           │
                                 │ ▌ ▸ Collapsed warning                                                     │
                                 │                                                                           │
                                 │ ▌ A tip                                                                   │
                                 │ ▌                                                                         │
                                 │ ▌ Shown body.                                                             │
                                 │                                                                           │
 2  Code                                                               ▶ terminal  term  1 min left  3/3  Top 
```

------------------------------------------------------------------------

## Sentences

tomes splits paragraphs into sentences (English rules: ends at `.`, `!`, or `?` followed by a space and an uppercase letter, skipping abbreviations, initials, numbers, and inline code).

| Key   | What                             |
|-------|----------------------------------|
| `(`   | Go to the previous sentence      |
| `)`   | Go to the next sentence          |
| `y p` | Copy the paragraph at the cursor |
| `y s` | Copy the sentence at the cursor  |

`(` and `)` work like in Vim: they cross paragraph boundaries.
