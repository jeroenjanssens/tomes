# Focus and Zen mode

## Zen mode

Zen mode hides the tab bar, status line, outline, and scrollbar. The text stays at its configured width and is centered in the terminal.

`Space z` enters and leaves Zen mode. `Esc` does not exit it.

tomes

``` term-output
tomes "$TOMES_DOCS_ROOT/tests/fixtures/quarto-book/_book" -c code.html
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book                    │                                                                           █
  Preface ✓                      │ 2  Code                                                                   █
▾ Part One                       │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  █
├─  1  Tables                    │                                                                           █
╰─  2  Code                      │  python                                                         ⧉ copy    █
                                 │  def hello(name: str) -> str:                                             █
                                 │      # Say hello                                                          █
                                 │      return f"Hello, {name}!"  # trailing                                 █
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

While in Zen, the status line reappears when you search, type a command, or get a toast message. The `:zen` command toggles Zen from the command line.

To start in Zen mode on every launch:

``` toml
[zen]
enabled = true
```

Each element has its own flag in `[zen]`. Set one to `true` to keep it visible in Zen:

``` toml
[zen]
tabs      = false    # tab bar
status    = false    # status line
outline   = false    # outline
scrollbar = false    # scrollbar
```

## Focus

Focus dims the lines outside the block you're reading so the current paragraph, sentence, or line stands out. `Space u f` cycles the values:

| Value         | Dims                                                   |
|---------------|--------------------------------------------------------|
| `"none"`      | Nothing                                                |
| `"paragraph"` | Everything outside the cursor's paragraph or list item |
| `"sentence"`  | Everything outside the cursor's sentence               |
| `"line"`      | Everything except the cursor line                      |

Set at the top level for use outside Zen:

``` toml
focus = "paragraph"
```

Inside Zen, the default is `focus = "paragraph"`.

When the cursor is off (`cursor = "none"`), focus anchors to the middle of the visible text -- the reading line. As you scroll, the focused block follows.

The `[style.unfocused]` key controls how dimmed lines look:

``` toml
[style.unfocused]
color = "mix:40"   # 40% toward the background (default)
```

A lower number is lighter; a higher number is heavier.

Images cannot be dimmed and are left as-is when focus is on.

## The cursor's look

Six cursor looks control how tomes shows where you are. `Space u c` cycles them; set `cursor` in your configuration:

| Value        | What you see                                       |
|--------------|----------------------------------------------------|
| `"line"`     | The cursor line's background (default)             |
| `"block"`    | The whole paragraph or list item shaded            |
| `"sentence"` | Only the words of the cursor's sentence shaded     |
| `"text"`     | The paragraph's text made bold; no background      |
| `"margin"`   | A `▎` mark in the left margin beside the paragraph |
| `"none"`     | No cursor; `j`/`k` scroll the page                 |

tomes

``` term-output
tomes "$TOMES_DOCS_ROOT/tests/fixtures/quarto-book/_book" -c code.html
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book                    │                                                                           █
  Preface ✓                      │ 2  Code                                                                   █
▾ Part One                       │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  █
├─  1  Tables                    │                                                                           █
╰─  2  Code                      │  python                                                         ⧉ copy    █
                                 │  def hello(name: str) -> str:                                             █
                                 │      # Say hello                                                          █
                                 │      return f"Hello, {name}!"  # trailing                                 █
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
  Preface ✓                      │ 2  Code                                                                   █
▾ Part One                       │ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  █
├─  1  Tables                    │                                                                           █
╰─  2  Code                      │  python                                                         ⧉ copy    █
                                 │  def hello(name: str) -> str:                                             █
                                 │      # Say hello                                                          █
                                 │      return f"Hello, {name}!"  # trailing                                 █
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

`:set cursor block` tries one; `:settings` saves the choice.

With `cursor = "none"`, links, `f` hints, and copy commands use the top of the screen as the cursor position.

## Sentences

tomes splits paragraphs into sentences (English rules: ends at `.`, `!`, or `?` followed by a space and an uppercase letter, skipping abbreviations, initials, numbers, and inline code).

| Key     | What                             |
|---------|----------------------------------|
| `(` `)` | Previous, next sentence          |
| `yp`    | Copy the paragraph at the cursor |
| `ys`    | Copy the sentence at the cursor  |
