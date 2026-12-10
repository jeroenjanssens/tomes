# Styling

How a book looks in tomes comes from three things: where the colors come from, what each element looks like (a style), and which style you start from (a preset).

By default, tomes uses your terminal's own palette -- the book looks like everything else in your terminal. `Space u C` cycles through terminal colors, the book's own palette (when it has one), and a color scheme. `Space u l` switches between light and dark. `Space C` picks a scheme; `Space S` picks a style preset.

The same page with the default style in your terminal's colors, with the `nord` scheme, with `classic` in `solarized-light`, and with `boxed` in `dracula`:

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
 Fixture Book · Space o opens the library                              ▶ terminal  nord  1 min left  3/3  Top 
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book                    │                                                                           █
  Preface ✓                      │                            CHAPTER 1 · TABLES                             █
▾ Part One                       │                            ══════════════════                             █
├─▾ 1  Tables                    │                                                                           █
│ ├─  1.1 Math                   │                          Table 1.1: Some tools                            █
│ ╰─  1.2 Wide                   │ ┌────────┬───────────────────────────────────────────────────┬─────────┐  █
╰─  2  Code                      │ │ Tool   │ Description                                       │ Version │  █
                                 │ ╞════════╪═══════════════════════════════════════════════════╪═════════╡  █
                                 │ │ jq     │ Command-line JSON processor                       │   1.8.1 │  █
                                 │ ├────────┼───────────────────────────────────────────────────┼─────────┤  █
                                 │ │ csvkit │ A suite of utilities for converting to and        │   2.0.1 │  █
                                 │ │        │ working with CSV, the king of tabular file        │         │  █
                                 │ │        │ formats                                           │         │  █
                                 │ ├────────┼───────────────────────────────────────────────────┼─────────┤  █
                                 │ │ xsv    │ Fast CSV toolkit                                  │  0.13.0 │  █
                                 │ └────────┴───────────────────────────────────────────────────┴─────────┘  █
                                 │                                                                           █
                                 │ See Table 1.1.                                                            │
                                 │                                                                           │
                                 │ ┌────────────┬───────────┐                                                │
                                 │ │ Grid       │ Table     │                                                │
                                 │ ╞════════════╪═══════════╡                                                │
                                 │ │ Multi line │ a list    │                                                │
                                 │ │            │ in a cell │                                                │
                                 │ └────────────┴───────────┘                                                │
                                 │                                                                           │
                                 │ ┌───────┬───┐                                                             │
                                 │ │ Span  │ C │                                                             │
 Fixture Book · Space o opens the library           ▶ terminal  solarized-light  1 min · 2 min left  2/3  Top 
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book                    │                                                                           █
  Preface ✓                      │                              ╭───────────╮                                █
▾ Part One                       │                              │  2  Code  │                                █
├─  1  Tables                    │                              ╰───────────╯                                █
╰─  2  Code                      │                                                                           █
                                 │╭─python──────────────────────────────────────────────────────── ⧉ copy ─╮ █
                                 ││ def hello(name: str) -> str:                                           │ █
                                 ││     # Say hello                                                        │ █
                                 ││     return f"Hello, {name}!"  # trailing                               │ █
                                 │╰────────────────────────────────────────────────────────────────────────╯ █
                                 │                                                                           █
                                 │ ▍ R                                                                       █
                                 │                                                                           █
                                 │╭─r───────────────────────────────────────────────────────────── ⧉ copy ─╮ █
                                 ││ x <- c(1, 2, 3)                                                        │ █
                                 │╰────────────────────────────────────────────────────────────────────────╯ │
                                 │                                                                           │
                                 │ ▍ Python                                                                  │
                                 │                                                                           │
                                 │╭─python──────────────────────────────────────────────────────── ⧉ copy ─╮ │
                                 ││ x = [1, 2, 3]                                                          │ │
                                 │╰────────────────────────────────────────────────────────────────────────╯ │
                                 │                                                                           │
                                 │ ╭──────────────────────────────────────────────────────────────────────╮  │
                                 │ │ ▸ ⚠ Collapsed warning                                                │  │
                                 │ ╰──────────────────────────────────────────────────────────────────────╯  │
                                 │                                                                           │
                                 │ ╭──────────────────────────────────────────────────────────────────────╮  │
 Fixture Book · Space o opens the library                           ▶ terminal  dracula  1 min left  3/3  Top 
```

## Colors

tomes reads the HTML that Quarto made, so code keeps its syntax colors, and the output of terminal sessions made with [quarto-term](https://quarto-term.jeroenjanssens.com) keeps the colors it had in the terminal.

| Key         | What                                                     |
|-------------|----------------------------------------------------------|
| `Space u C` | Cycle: terminal colors → the book's colors → a scheme    |
| `Space u l` | Light or dark                                            |
| `Space C`   | Pick a color scheme (shown on the page as you move)      |
| `Space S`   | Pick a style preset (shown on the page as you move)      |
| `Space u k` | Code blocks: background only, border, or rounded corners |
| `Space u h` | Code blocks' language and ⧉ copy / ▶ send buttons        |

To set a color mode from the command line: `--colors terminal`, `--colors book`, `--colors scheme`, `--light`, `--dark`. These override the saved choice for that run.

In `config.toml`:

``` toml
colors = "scheme"           # "terminal" (saved choice by default), "book", or "scheme"
dark_scheme = "nord"        # used when colors = "scheme" and in dark mode
light_scheme = "github-light"
```

tomes remembers what you pick with `Space C` and `Space S`; the configuration wins over that when tomes starts.

`:scheme nord` picks a scheme in the reader (`Tab` completes); `:style minimal` picks a preset; `:reload` reads the style from `config.toml` again after you change it.

## Code blocks

`code_blocks = "rounded"` gives code blocks rounded corners (using Unicode 16 characters). Not every terminal or font has these characters yet -- kitty draws them itself, but elsewhere you may see boxes or question marks. To check yours:

``` bash
printf '\e[38;5;111m\U1FBEE\e[48;5;111m          \e[49m\U1FBED\e[0m\n\e[38;5;111m\U1FBEC\e[48;5;111m          \e[49m\U1FBEF\e[0m\n'
```

If those render wrong, use `"fill"` or `"border"` instead.

## The width of the text

The text is at most 82 columns wide (set `width` in the configuration, or `Space +` / `Space -` / `Space 0`). Code and tables wider than the text scroll sideways: `zh` and `zl` scroll the one at the cursor, the mouse the one under it.

## Color schemes

A scheme has 16 colors (8 normal and 8 bright), a text color, and a background. Whether it's dark or light comes from its background. `Space u l` switches between your `dark_scheme` (default: `github-dark`) and `light_scheme` (default: `github-light`). The schemes are the 29 from [quarto-term](https://quarto-term.jeroenjanssens.com), so a book made with quarto-term looks the same as on its website when you use the same scheme. `tomes schemes` lists them, each in its own colors.

### Dark schemes (22)

#### ayu-dark

ayu-dark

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
 Fixture Book · Space o opens the library                          ▶ terminal  ayu-dark  1 min left  3/3  Top 
```

#### campbell

campbell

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
 Fixture Book · Space o opens the library                          ▶ terminal  campbell  1 min left  3/3  Top 
```

#### catppuccin-frappe

catppuccin-frappe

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
 Fixture Book · Space o opens the library                 ▶ terminal  catppuccin-frappe  1 min left  3/3  Top 
```

#### catppuccin-macchiato

catppuccin-macchiato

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
 Fixture Book · Space o opens the library              ▶ terminal  catppuccin-macchiato  1 min left  3/3  Top 
```

#### catppuccin-mocha

catppuccin-mocha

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
 Fixture Book · Space o opens the library                  ▶ terminal  catppuccin-mocha  1 min left  3/3  Top 
```

#### dracula

dracula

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
 Fixture Book · Space o opens the library                           ▶ terminal  dracula  1 min left  3/3  Top 
```

#### everforest-dark

everforest-dark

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
 Fixture Book · Space o opens the library                   ▶ terminal  everforest-dark  1 min left  3/3  Top 
```

#### github-dark

github-dark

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
 Fixture Book · Space o opens the library                       ▶ terminal  github-dark  1 min left  3/3  Top 
```

#### gruvbox-dark

gruvbox-dark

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
 Fixture Book · Space o opens the library                      ▶ terminal  gruvbox-dark  1 min left  3/3  Top 
```

#### iterm2

iterm2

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
 Fixture Book · Space o opens the library                            ▶ terminal  iterm2  1 min left  3/3  Top 
```

#### kanagawa

kanagawa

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
 Fixture Book · Space o opens the library                          ▶ terminal  kanagawa  1 min left  3/3  Top 
```

#### material-ocean

material-ocean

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
 Fixture Book · Space o opens the library                    ▶ terminal  material-ocean  1 min left  3/3  Top 
```

#### material-palenight

material-palenight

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
 Fixture Book · Space o opens the library                ▶ terminal  material-palenight  1 min left  3/3  Top 
```

#### monokai

monokai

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
 Fixture Book · Space o opens the library                           ▶ terminal  monokai  1 min left  3/3  Top 
```

#### night-owl

night-owl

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
 Fixture Book · Space o opens the library                         ▶ terminal  night-owl  1 min left  3/3  Top 
```

#### nightfox

nightfox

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
 Fixture Book · Space o opens the library                          ▶ terminal  nightfox  1 min left  3/3  Top 
```

#### nord

nord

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
 Fixture Book · Space o opens the library                              ▶ terminal  nord  1 min left  3/3  Top 
```

#### one-dark

one-dark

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
 Fixture Book · Space o opens the library                          ▶ terminal  one-dark  1 min left  3/3  Top 
```

#### rose-pine

rose-pine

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
 Fixture Book · Space o opens the library                         ▶ terminal  rose-pine  1 min left  3/3  Top 
```

#### solarized-dark

solarized-dark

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
 Fixture Book · Space o opens the library                    ▶ terminal  solarized-dark  1 min left  3/3  Top 
```

#### tokyo-night

tokyo-night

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
 Fixture Book · Space o opens the library                       ▶ terminal  tokyo-night  1 min left  3/3  Top 
```

#### ubuntu

ubuntu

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
 Fixture Book · Space o opens the library                            ▶ terminal  ubuntu  1 min left  3/3  Top 
```

### Light schemes (7)

#### ayu-light

ayu-light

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
 Fixture Book · Space o opens the library                         ▶ terminal  ayu-light  1 min left  3/3  Top 
```

#### catppuccin-latte

catppuccin-latte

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
 Fixture Book · Space o opens the library                  ▶ terminal  catppuccin-latte  1 min left  3/3  Top 
```

#### everforest-light

everforest-light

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
 Fixture Book · Space o opens the library                  ▶ terminal  everforest-light  1 min left  3/3  Top 
```

#### github-light

github-light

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
 Fixture Book · Space o opens the library                      ▶ terminal  github-light  1 min left  3/3  Top 
```

#### gruvbox-light

gruvbox-light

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
 Fixture Book · Space o opens the library                     ▶ terminal  gruvbox-light  1 min left  3/3  Top 
```

#### rose-pine-dawn

rose-pine-dawn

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
 Fixture Book · Space o opens the library                    ▶ terminal  rose-pine-dawn  1 min left  3/3  Top 
```

#### solarized-light

solarized-light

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
 Fixture Book · Space o opens the library                   ▶ terminal  solarized-light  1 min left  3/3  Top 
```

### Your own schemes

Put a scheme in `schemes/` next to your `config.toml`. The file name is its name (`:scheme mine`); one with the name of a built-in scheme replaces it. As TOML:

``` toml
# ~/.config/tomes/schemes/mine.toml
fg = "#d8dee9"
bg = "#2e3440"
colors = ["#3b4252", "#bf616a", "#a3be8c", "#ebcb8b", "#81a1c1", "#b48ead", "#88c0d0", "#e5e9f0",
          "#4c566a", "#bf616a", "#a3be8c", "#ebcb8b", "#81a1c1", "#b48ead", "#8fbcbb", "#eceff4"]
```

Or as CSS, like quarto-term's (`mine.css`):

``` css
:root {
  --term-fg: #d8dee9;
  --term-bg: #2e3440;
  --term-0: #3b4252;
  /* … --term-1 to --term-15 */
}
```

## Presets

Each preset changes only what it changes from the default. `tomes styles` lists them. `tomes config --style NAME` prints one with everything filled in.

### default

What tomes looks like out of the box.

What tomes looks like when you change nothing.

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

### minimal

A calm page: few colors, no rules, thin bars, light tables.

``` toml
description = "A calm page: few colors, no rules, thin bars, light tables"

[style.heading.h1]
color = "default"
rule = ""

[style.heading.h2]
color = "default"
rule = ""

[style.link]
color = "default"
underline = true

[style.light.link]
color = "default"

[style.book.link]
color = "default"

[style.scheme.link]
color = "default"

[style.callout]
bar = "│"
icon = ""

[style.callout.title]
bold = true

[style.table]
border = "minimal"
header_rule = "square"

[style.list.bullet]
color = "default"

[style.list.number]
color = "default"

[style.tabset.title]
marker_color = "default"
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book                    │                                                                           █
  Preface ✓                      │ 2  Code                                                                   █
▾ Part One                       │                                                                           █
├─  1  Tables                    │  python                                                         ⧉ copy    █
╰─  2  Code                      │  def hello(name: str) -> str:                                             █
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
                                 │                                                                           █
                                 │  python                                                         ⧉ copy    │
                                 │  x = [1, 2, 3]                                                            │
                                 │                                                                           │
                                 │                                                                           │
                                 │ │ ▸ Collapsed warning                                                     │
                                 │                                                                           │
                                 │ │ A tip                                                                   │
                                 │ │                                                                         │
                                 │ │ Shown body.                                                             │
                                 │                                                                           │
                                 │                                  ▀▀▀▀▀▀                                   │
 Fixture Book · Space o opens the library                              ▶ terminal  term  1 min left  3/3  Top 
```

### high-contrast

Low vision, bright rooms, projectors: no dim text, strong backgrounds, thick lines.

``` toml
description = "Low vision, bright rooms, projectors: no dim text, strong backgrounds, thick lines"

[style.quote]
dim = false

[style.rule]
dim = false
rule = "━"

[style.code_block]
background = "mix:20"

[style.code_block.label]
dim = false
bold = true

[style.code_block.button]
dim = false

[style.code_block.hidden]
dim = false
italic = true

[style.terminal_block]
background = "mix:20"

[style.terminal_block.prompt]
dim = false
bold = true

[style.figure.placeholder]
dim = false

[style.table]
dim = false
border = "heavy"
header_rule = "heavy"

[style.footnotes]
dim = false
rule = "━"

[style.heading.h2]
rule = "━"

[style.link]
bold = true
underline = true

[style.footnote_ref]
bold = true

[style.callout]
bar = "┃"

[style.sidebar.part]
dim = false

[style.sidebar.section]
dim = false

[style.sidebar.chapter_read]
dim = false

[style.popup.detail]
dim = false

[style.cursor_line]
background = "mix:20"

[style.cursor_line.code]
background = "mix:30"

[style.selection]
reverse = true
background = "default"

[style.search.match]
reverse = true
background = "default"
color = "default"

[style.status]
background = "mix:25"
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
                                 │ ┃ ▸ Collapsed warning                                                     │
                                 │                                                                           │
                                 │ ┃ A tip                                                                   │
                                 │ ┃                                                                         │
                                 │ ┃ Shown body.                                                             │
                                 │                                                                           │
 Fixture Book · Space o opens the library                              ▶ terminal  term  1 min left  3/3  Top 
```

### classic

Like a printed book: centered chapter titles, numbered chapters, few colors.

``` toml
description = "Like a printed book: centered chapter titles, numbered chapters, few colors"

[style.heading.h1]
align = "center"
case = "upper"
color = "default"
rule = "═"
rule_width = "text"
margin_top = 2

[style.heading.h1.number]
format = "CHAPTER {n} · "

[style.heading.h2]
color = "default"
rule = ""

[style.heading.h2.number]
format = "{n}. "

[style.heading.h3.number]
format = "{n}. "

[style.figure.caption]
align = "center"
italic = true

[style.table.caption]
align = "center"

[style.quote]
bar = ""
indent = 4
dim = false

[style.list.bullet]
color = "default"

[style.list.number]
color = "default"

[style.tabset.title]
marker_color = "default"
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book                    │                                                                           █
  Preface ✓                      │                             CHAPTER 2 · CODE                              █
▾ Part One                       │                             ════════════════                              █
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

### boxed

A bit of decoration: chapter titles in a box, callouts with icons and borders.

``` toml
description = "A bit of decoration: chapter titles in a box, callouts with icons and borders"

[style.heading.h1]
align = "center"
border = "rounded"
padding = [0, 2]
rule = ""

[style.callout]
border = "rounded"

[style.callout.note]
icon = "ℹ"

[style.callout.tip]
icon = "💡"

[style.callout.warning]
icon = "⚠"

[style.callout.important]
icon = "❗"

[style.callout.caution]
icon = "🛑"

[style.code_block]
border = "rounded"

[style.table]
border = "rounded"
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book                    │                                                                           █
  Preface ✓                      │                              ╭───────────╮                                █
▾ Part One                       │                              │  2  Code  │                                █
├─  1  Tables                    │                              ╰───────────╯                                █
╰─  2  Code                      │                                                                           █
                                 │╭─python──────────────────────────────────────────────────────── ⧉ copy ─╮ █
                                 ││ def hello(name: str) -> str:                                           │ █
                                 ││     # Say hello                                                        │ █
                                 ││     return f"Hello, {name}!"  # trailing                               │ █
                                 │╰────────────────────────────────────────────────────────────────────────╯ █
                                 │                                                                           █
                                 │ ▍ R                                                                       █
                                 │                                                                           █
                                 │╭─r───────────────────────────────────────────────────────────── ⧉ copy ─╮ █
                                 ││ x <- c(1, 2, 3)                                                        │ █
                                 │╰────────────────────────────────────────────────────────────────────────╯ │
                                 │                                                                           │
                                 │ ▍ Python                                                                  │
                                 │                                                                           │
                                 │╭─python──────────────────────────────────────────────────────── ⧉ copy ─╮ │
                                 ││ x = [1, 2, 3]                                                          │ │
                                 │╰────────────────────────────────────────────────────────────────────────╯ │
                                 │                                                                           │
                                 │ ╭──────────────────────────────────────────────────────────────────────╮  │
                                 │ │ ▸ ⚠ Collapsed warning                                                │  │
                                 │ ╰──────────────────────────────────────────────────────────────────────╯  │
                                 │                                                                           │
                                 │ ╭──────────────────────────────────────────────────────────────────────╮  │
 Fixture Book · Space o opens the library                              ▶ terminal  term  1 min left  3/3  Top 
```

### compact

Small terminals, splits, tmux panes: fewer blank lines and no rules.

``` toml
description = "Small terminals, splits, tmux panes: fewer blank lines and no rules"

[style.heading]
margin_bottom = 0

[style.heading.h1]
rule = ""

[style.heading.h2]
rule = ""

[style.paragraph]
margin_top = 0

[style.list.bullet]
margin_top = 0

[style.list.number]
margin_top = 0

[style.heading.h1.number]
format = "{n} "

[style.sidebar]
width = 26

[style.sidebar.number]
format = "{n} "

[style.footnotes]
rule_width = 10
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book            │                                                                                   █
  Preface ✓              │ 2 Code                                                                            █
▾ Part One               │                                                                                   █
├─  1 Tables             │  python                                                                 ⧉ copy    █
╰─  2 Code               │  def hello(name: str) -> str:                                                     █
                         │      # Say hello                                                                  █
                         │      return f"Hello, {name}!"  # trailing                                         █
                         │                                                                                   █
                         │                                                                                   █
                         │ ▍ R                                                                               █
                         │                                                                                   █
                         │  r                                                                      ⧉ copy    █
                         │  x <- c(1, 2, 3)                                                                  █
                         │                                                                                   █
                         │                                                                                   █
                         │ ▍ Python                                                                          █
                         │                                                                                   █
                         │  python                                                                 ⧉ copy    │
                         │  x = [1, 2, 3]                                                                    │
                         │                                                                                   │
                         │                                                                                   │
                         │ ▌ ▸ Collapsed warning                                                             │
                         │                                                                                   │
                         │ ▌ A tip                                                                           │
                         │ ▌                                                                                 │
                         │ ▌ Shown body.                                                                     │
                         │                                                                                   │
                         │                                      ▀▀▀▀▀▀                                       │
 Fixture Book · Space o opens the library                              ▶ terminal  term  1 min left  3/3  Top 
```

### markdown

For people who think in Markdown: \# before headings, `code`, \> quotes, - bullets.

``` toml
description = "For people who think in Markdown: # before headings, `code`, > quotes, - bullets"

[style.heading.h1]
prefix = "# "
rule = ""

[style.heading.h2]
prefix = "## "
rule = ""

[style.heading.h3]
prefix = "### "

[style.heading.h4]
prefix = "#### "

[style.heading.h5]
prefix = "##### "

[style.heading.h6]
prefix = "###### "

[style.code]
prefix = "`"
suffix = "`"

[style.emphasis]
prefix = "*"
suffix = "*"

[style.strong]
prefix = "**"
suffix = "**"

[style.quote]
bar = ">"

[style.list.bullet]
bullets = ["-", "-", "-", "-"]

[style.rule]
rule = "-"
rule_width = 3

[style.callout]
bar = ">"

[style.footnote_ref]
superscript = false
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book                    │                                                                           █
  Preface ✓                      │ # 2  Code                                                                 █
▾ Part One                       │                                                                           █
├─  1  Tables                    │  python                                                         ⧉ copy    █
╰─  2  Code                      │  def hello(name: str) -> str:                                             █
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
                                 │                                                                           █
                                 │  python                                                         ⧉ copy    │
                                 │  x = [1, 2, 3]                                                            │
                                 │                                                                           │
                                 │                                                                           │
                                 │ > ▸ Collapsed warning                                                     │
                                 │                                                                           │
                                 │ > A tip                                                                   │
                                 │ >                                                                         │
                                 │ > Shown body.                                                             │
                                 │                                                                           │
                                 │                                  ▀▀▀▀▀▀                                   │
 Fixture Book · Space o opens the library                              ▶ terminal  term  1 min left  3/3  Top 
```

### no-color

NO_COLOR, monochrome terminals, screen readers: bold, italic, and underline only.

``` toml
description = "NO_COLOR, monochrome terminals, screen readers: bold, italic, and underline only"
monochrome = true

[style.cursor_line]
reverse = true

[style.cursor_line.code]
reverse = true

[style.search.match]
reverse = true
underline = true

[style.hint]
reverse = true

[style.status]
reverse = true

[style.popup.selected]
reverse = true

[style.sidebar.chapter_current]
underline = true

[style.sidebar.section_current]
underline = true

[style.link]
underline = true

[style.highlight]               # no background without colors: underlined
underline = true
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

### ascii

Fonts and terminals without box-drawing characters: +, -, \|, and \*.

``` toml
description = "Fonts and terminals without box-drawing characters: +, -, |, and *"

[style.heading.h1]
rule = "="

[style.heading.h2]
rule = "-"

[style.quote]
bar = "|"

[style.list.bullet]
bullets = ["*", "-", "+", "*"]

[style.rule]
rule = "-"

[style.tabset.title]
marker = ">"

[style.callout]
bar = "|"
collapsed_marker = ">"

[style.code_block]
border = "none"

[style.table]
border = "ascii"
header_rule = "ascii"

[style.footnotes]
rule = "-"

[style.footnote_ref]
superscript = false

[style.figure.placeholder]
mark = "#"

[style.code_block.hidden]
mark = "..."

[style.sidebar]
border = "ascii"

[style.sidebar.chapter_read]
mark = "*"

[style.sidebar.current_marker]
mark = ">"

[style.popup]
border = "ascii"

[style.terminal_pane]
border = "ascii"

[style.library.selected]
border = "ascii"
```

tomes

``` term-screen
  ⌂ Start   ▤ Library   ● Fixture Book   ✦ Explore   ? Help                                                   
 Fixture Book                    |                                                                           █
  Preface *                      | 2  Code                                                                   █
▾ Part One                       | ========================================================================  █
├─  1  Tables                    |                                                                           █
╰─  2  Code                      |  python                                                         ⧉ copy    █
                                 |  def hello(name: str) -> str:                                             █
                                 |      # Say hello                                                          █
                                 |      return f"Hello, {name}!"  # trailing                                 █
                                 |                                                                           █
                                 |                                                                           █
                                 | > R                                                                       █
                                 |                                                                           █
                                 |  r                                                              ⧉ copy    █
                                 |  x <- c(1, 2, 3)                                                          █
                                 |                                                                           █
                                 |                                                                           █
                                 | > Python                                                                  █
                                 |                                                                           │
                                 |  python                                                         ⧉ copy    │
                                 |  x = [1, 2, 3]                                                            │
                                 |                                                                           │
                                 |                                                                           │
                                 | | > Collapsed warning                                                     │
                                 |                                                                           │
                                 | | A tip                                                                   │
                                 | |                                                                         │
                                 | | Shown body.                                                             │
                                 |                                                                           │
 Fixture Book · Space o opens the library                              ▶ terminal  term  1 min left  3/3  Top 
```

### Your own presets

A preset is a TOML file in `styles/` next to your `config.toml`, with `[style.…]` tables like the ones above. `extends` builds on another preset, so yours only says what's different:

``` toml
# ~/.config/tomes/styles/mine.toml
description = "Minimal, with boxed chapter titles"
extends = "minimal"

[style.heading.h1]
border = "rounded"
align = "center"
```

Use it with `preset = "mine"`, `:style mine`, or `--style mine`. To share a style, share the file; `preset` can also be a path, like `preset = "~/Downloads/their-style.toml"`.

## Changing a style

`[style]` in `config.toml` changes any element, on top of the preset (or the default). There are three layers, each saying only what it changes: the default, then the preset (and what it extends), then your `[style]`.

`[style.heading]` applies to every heading; `[style.heading.h1]` to chapter titles only. What `h1` doesn't set comes from `heading`. The same pattern holds for callouts (`[style.callout]`, `[style.callout.warning]`), code (`[style.syntax]`, `[style.syntax.comment]`), the outline (`[style.sidebar]`), and discussion comments (`[style.comment]` and its sub-elements).

`[style.light.…]` and `[style.dark.…]` apply in light or dark mode only. `[style.terminal.…]`, `[style.book.…]`, and `[style.scheme.…]` apply with your terminal's colors, the book's, or a scheme. `[style.book.light.…]` applies with both. The default uses these for links.

A few examples, each on the same page.

A chapter title in a rounded box, centered:

``` toml
[style.heading.h1]
border = "rounded"
align = "center"
rule = ""                      # no line under it
```

tomes

``` term-output
tomes -b "$TOMES_DOCS_ROOT/tests/fixtures/quarto-book/_book" cat tables.html --width 70 --color always | hea
d -n 14

                            ╭───────────╮
                            │ 1  Tables │
                            ╰───────────╯

Table 1.1: Some tools
┌────────┬─────────────────────────────────────────────────┬─────────┐
│ Tool   │ Description                                     │ Version │
╞════════╪═════════════════════════════════════════════════╪═════════╡
│ jq     │ Command-line JSON processor                     │   1.8.1 │
├────────┼─────────────────────────────────────────────────┼─────────┤
│ csvkit │ A suite of utilities for converting to and      │   2.0.1 │
│        │ working with CSV, the king of tabular file      │         │
│        │ formats                                         │         │
```

Section numbers as `1)`, and chapters as `Chapter 1:`:

``` toml
[style.heading.h1.number]
format = "Chapter {n}: "

[style.heading.h2.number]
format = "{last}) "            # {n} is 1.1, {last} 1, {chapter} 1
```

tomes

``` term-output
tomes -b "$TOMES_DOCS_ROOT/tests/fixtures/quarto-book/_book" cat tables.html --width 70 --color always | hea
d -n 4; tomes -b "$TOMES_DOCS_ROOT/tests/fixtures/quarto-book/_book" cat tables.html --width 70 --color always
 | grep -A 1 'Math'

Chapter 1: Tables
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

1) Math
───────
```

Captions centered and italic, and comments in code gray and not italic:

``` toml
[style.figure.caption]
align = "center"
italic = true

[style.syntax.comment]
color = "bright-black"
italic = false
```

tomes

``` term-output
tomes -b "$TOMES_DOCS_ROOT/tests/fixtures/quarto-book/_book" cat code.html --width 70 --color always | head
-n 8; tomes -b "$TOMES_DOCS_ROOT/tests/fixtures/quarto-book/_book" cat code.html --width 70 --color always | g
rep -B 1 'Figure 2.1:'

2  Code
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

                                                                      
 def hello(name: str) -> str:                                         
     # Say hello                                                      
     return f"Hello, {name}!"  # trailing                             
▣ Image: circle.svg  (Enter to view)
                         Figure 2.1: A circle
```

Only chapter titles underlined, without the line under them, and no colors for headings:

``` toml
[style.heading]
color = "default"

[style.heading.h1]
underline = true
rule = ""

[style.heading.h2]
rule = ""
```

tomes

``` term-output
tomes -b "$TOMES_DOCS_ROOT/tests/fixtures/quarto-book/_book" cat tables.html --width 70 --color always | hea
d -n 22

1  Tables

Table 1.1: Some tools
┌────────┬─────────────────────────────────────────────────┬─────────┐
│ Tool   │ Description                                     │ Version │
╞════════╪═════════════════════════════════════════════════╪═════════╡
│ jq     │ Command-line JSON processor                     │   1.8.1 │
├────────┼─────────────────────────────────────────────────┼─────────┤
│ csvkit │ A suite of utilities for converting to and      │   2.0.1 │
│        │ working with CSV, the king of tabular file      │         │
│        │ formats                                         │         │
├────────┼─────────────────────────────────────────────────┼─────────┤
│ xsv    │ Fast CSV toolkit                                │  0.13.0 │
└────────┴─────────────────────────────────────────────────┴─────────┘

See Table 1.1.

┌────────────┬───────────┐
│ Grid       │ Table     │
╞════════════╪═══════════╡
│ Multi line │ a list    │
```

## Values

Every property takes one kind of value.

**Color**

| Value | What |
|----|----|
| `"black"` | Palette color 0 (also `0`) |
| `"red"` | Palette color 1 (also `1`) |
| `"green"` | Palette color 2 (also `2`) |
| `"yellow"` | Palette color 3 (also `3`) |
| `"blue"` | Palette color 4 (also `4`) |
| `"magenta"` | Palette color 5 (also `5`) |
| `"cyan"` | Palette color 6 (also `6`) |
| `"white"` | Palette color 7 (also `7`) |
| `"bright-black"` | Palette color 8 (also `8`) |
| `"bright-red"` | Palette color 9 (also `9`) |
| `"bright-green"` | Palette color 10 (also `10`) |
| `"bright-yellow"` | Palette color 11 (also `11`) |
| `"bright-blue"` | Palette color 12 (also `12`) |
| `"bright-magenta"` | Palette color 13 (also `13`) |
| `"bright-cyan"` | Palette color 14 (also `14`) |
| `"bright-white"` | Palette color 15 (also `15`) |
| `"#88c0d0"` | An exact color (with your terminal's colors: the nearest xterm color) |
| `16-255` | An xterm color, like `236` |
| `"mix:6"` | 6% of the way from the background to the text color: subtle backgrounds |
| `"blend:4:35"` | 35% of the way from the background to palette color 4 (or `blend:blue:35`) |
| `"dim"` | Dimmed text |
| `"text"` | The text color |
| `"background"` | The background color |
| `"default"` | Your terminal's own text color or background |

**True or false**

| Value   | What                                                     |
|---------|----------------------------------------------------------|
| `true`  | On                                                       |
| `false` | Off (also to turn off what a parent or preset turned on) |

**Underline**

| Value    | What          |
|----------|---------------|
| `false`  | No underline  |
| `true`   | A single line |
| `double` | Two lines     |
| `curly`  | A wavy line   |
| `dotted` | Dots          |
| `dashed` | Dashes        |

**Columns**

| Value        | What    |
|--------------|---------|
| `0, 1, 2, …` | Columns |

**Alignment**

| Value    | What          |
|----------|---------------|
| `left`   | At the left   |
| `center` | In the middle |
| `right`  | At the right  |

**Lines**

| Value        | What        |
|--------------|-------------|
| `0, 1, 2, …` | Blank lines |

**Case**

| Value   | What               |
|---------|--------------------|
| `upper` | UPPER CASE         |
| `lower` | lower case         |
| `title` | Title Case         |
| `as-is` | As the book has it |

**Text**

| Value | What                  |
|-------|-----------------------|
| `"…"` | Any text; "" for none |

**Rule width**

| Value    | What                   |
|----------|------------------------|
| `"full"` | The whole text column  |
| `"text"` | As wide as the heading |
| `20`     | A number of columns    |

**Border**

| Value     | What                                 |
|-----------|--------------------------------------|
| `none`    | No border                            |
| `rounded` | ╭─╮ rounded corners                  |
| `square`  | ┌─┐ square corners                   |
| `heavy`   | ┏━┓ thick lines                      |
| `double`  | ╔═╗ double lines                     |
| `ascii`   | +-+ ASCII only                       |
| `minimal` | Tables: only a line under the header |

**Padding**

| Value    | What                                             |
|----------|--------------------------------------------------|
| `1`      | Columns on both sides                            |
| `[1, 2]` | Lines above and below, and columns on both sides |

**Box width**

| Value  | What                       |
|--------|----------------------------|
| `text` | As wide as what's in it    |
| `full` | As wide as the text column |

**List of bullets**

| Value        | What                                      |
|--------------|-------------------------------------------|
| `["•", "◦"]` | One per level of a list; the last repeats |

**True, false, or "chapters"**

| Value        | What                 |
|--------------|----------------------|
| `true`       | Show numbers         |
| `false`      | Hide them            |
| `"chapters"` | Only chapter numbers |

**Number format**

| Value                   | What                                |
|-------------------------|-------------------------------------|
| `"{n} "`                | `{n}` is the whole number (`5.1`)   |
| `"{last}) "`            | `{last}` is its last part (`1`)     |
| `"Chapter {chapter}: "` | `{chapter}` is its first part (`5`) |

**False or a color**

| Value     | What                                        |
|-----------|---------------------------------------------|
| `false`   | No stripes                                  |
| `"mix:4"` | A background (any color) on every other row |

## Reference: properties

Every property, the values it takes, and which elements it's for. "Elements with lines of their own" are the blocks (headings, paragraphs, quotes, callouts, code, figures, tables, …) and the parts around the text (the outline, popups, the terminal pane), not the text inside a paragraph.

| Property | Kind | What | For |
|----|----|----|----|
| `color` | color | The text color | every element |
| `background` | color | The background | every element |
| `bold` | true or false | Bold text | every element |
| `italic` | true or false | Italic text | every element |
| `dim` | true or false | Dimmed text | every element |
| `reverse` | true or false | Text and background swapped | every element |
| `strikethrough` | true or false | A line through the text | every element |
| `underline` | underline | A line under the text | every element |
| `underline_color` | color | The color of the underline | every element |
| `superscript` | true or false | Footnote marks as ¹ (false: \[1\]) | footnote_ref |
| `width` | columns | How wide the outline is (dragging its edge changes it too) | sidebar |
| `align` | alignment | Where the block goes, and its text | elements with lines of their own |
| `text_align` | alignment | The text inside a box, when it differs from `align` | elements with lines of their own |
| `margin_top` | lines | Blank lines above | elements with lines of their own |
| `margin_bottom` | lines | Blank lines below | elements with lines of their own |
| `indent` | columns | Columns of space on the left | elements with lines of their own |
| `case` | case | Upper case, lower case, or title case | elements with lines of their own |
| `prefix` | text | Text before it, like "§" | elements with lines of their own, and code, emphasis, strong, strikethrough |
| `suffix` | text | Text after it | elements with lines of their own, and code, emphasis, strong, strikethrough |
| `rule` | text | The character of the line under it ("": none) | heading, heading.h1, heading.h2, heading.h3, heading.h4, heading.h5, heading.h6, rule, footnotes |
| `rule_width` | rule width | How wide that line is | heading, heading.h1, heading.h2, heading.h3, heading.h4, heading.h5, heading.h6, rule, footnotes |
| `rule_color` | color | The color of that line (default: the text color) | heading, heading.h1, heading.h2, heading.h3, heading.h4, heading.h5, heading.h6 |
| `border` | border | A border around it | elements with lines of their own |
| `border_color` | color | The color of the border | elements with lines of their own |
| `padding` | padding | Space inside the border: columns, or \[lines, columns\] | elements with lines of their own |
| `box_width` | box width | How wide the box is | elements with lines of their own |
| `bar` | text | The character on the left | quote, callout |
| `icon` | text | A symbol before the title, like "ℹ" | callout, callout.note, callout.tip, callout.warning, callout.important, callout.caution, callout.details |
| `marker` | text | The character before a tab's title | tabset.title |
| `marker_color` | color | The color of that character | tabset.title |
| `collapsed_marker` | text | The mark before the title of a callout that unfolds | callout |
| `bullets` | list of bullets | One bullet per level | list.bullet |
| `mark` | text | A symbol in the outline | sidebar.chapter_read, sidebar.current_marker, sidebar.icon_figure, sidebar.icon_table, sidebar.icon_code, sidebar.icon_callout, sidebar.icon_equation, sidebar.icon_comment, sidebar.icon_function, figure.placeholder, code_block.hidden |
| `show` | true, false, or "chapters" | Whether numbers are shown | heading.number, heading.h1.number, heading.h2.number, heading.h3.number, heading.h4.number, heading.h5.number, heading.h6.number, sidebar.number, list.number |
| `format` | number format | How a number is written | heading.number, heading.h1.number, heading.h2.number, heading.h3.number, heading.h4.number, heading.h5.number, heading.h6.number, sidebar.number, list.number |
| `title` | text | The title above the footnotes | footnotes |
| `header_rule` | border | The line under a table's header | table |
| `stripes` | false or a color | A background on every other row | table |

## Reference: elements

Every element, as written in TOML, what it inherits from, what it is on the screen, and its default. With the book's colors, a scheme, or in light mode, a few elements have other defaults; they're in the complete default below.

### Text

[TABLE]

### Headings

[TABLE]

### Blocks

[TABLE]

### Code

[TABLE]

### Syntax

[TABLE]

### Figures and tables

[TABLE]

### Footnotes

[TABLE]

### The outline

[TABLE]

### Around the text

[TABLE]

## The complete default

`tomes config --style` prints it; copy from it what you want to change.

``` toml
# The default style of tomes: what every element looks like.
#
# `tomes config --style` prints this file. Copy what you want to change into
# [style] in your config.toml; everything else stays as it is here.
#
# Colors are palette colors ("blue" is color 4, "bright-blue" 12, or the
# numbers 0-15), so they follow your terminal, the book, or the scheme. Also:
# "#88c0d0", an xterm color (16-255), "mix:6" (6% from the background to the
# text color), "blend:4:35" (35% from the background to color 4), "dim",
# "text", "background", and "default".
#
# [style.light.…] and [style.dark.…] apply in light or dark mode only;
# [style.terminal.…], [style.book.…], and [style.scheme.…] with your
# terminal's colors, the book's, or a scheme; [style.book.light.…] both.

# ── Text ────────────────────────────────────────────────────────────────

[style.text]
# color, background          # any color (see above)
# bold, italic, dim, reverse, strikethrough = true or false
# underline = true           # or "double", "curly", "dotted", "dashed" (where the terminal can)
# underline_color = "red"    # the color of the underline (default: the text's)

[style.emphasis]
italic = true

[style.strong]
bold = true

[style.strikethrough]
strikethrough = true

[style.code]
color = "cyan"

[style.link]
color = "bright-blue"
underline = true

[style.link_visited]          # a link to a page you've read (like any link)

[style.footnote_ref]
color = "bright-blue"
superscript = true            # ¹; false: [1]

[style.math]
color = "magenta"

# ── Headings ────────────────────────────────────────────────────────────

[style.heading]
bold = true
margin_top = 1                # blank lines above
margin_bottom = 1
align = "left"                # "center", "right"
indent = 0
case = "as-is"                # "upper", "lower", "title"
prefix = ""                   # e.g. "§ "
suffix = ""
border = "none"               # "rounded", "square", "heavy", "double", "ascii"
box_width = "text"            # with a border: "text" fits the title, "full" the column
# text_align = "left"         # the text inside the box, when it differs from align
padding = 1                   # inside the border: columns, or [lines, columns]
rule = ""                     # the line under it: a character, or "" for none

[style.heading.h1]
color = "blue"
rule = "━"
rule_width = "full"           # "full", "text", or columns
# rule_color = "blue"         # default: the heading's color

[style.heading.h2]
color = "blue"
rule = "─"
rule_width = "text"

[style.heading.h3]

[style.heading.h4]
italic = true

[style.heading.h5]
italic = true

[style.heading.h6]
italic = true

[style.heading.number]
show = true                   # false, or "chapters" (only chapter numbers)
format = "{n} "               # {n} is 5.1, {last} 1, {chapter} 5

[style.heading.h1.number]
format = "{n}\u00a0 "         # a space that doesn't break, and a space

[style.heading.h2.number]
[style.heading.h3.number]
[style.heading.h4.number]
[style.heading.h5.number]
[style.heading.h6.number]

# ── Blocks ──────────────────────────────────────────────────────────────

[style.paragraph]
margin_bottom = 1

[style.quote]
dim = true
italic = true
bar = "│"

[style.list]

[style.list.bullet]
color = "blue"
bullets = ["•", "◦", "▪", "‣"]   # per level

[style.list.number]
color = "blue"
format = "{n}."

[style.definition]

[style.definition.term]
bold = true

[style.definition.body]
indent = 4

[style.rule]
dim = true
rule = "─"
rule_width = "full"

# ── Discussion comments ─────────────────────────────────────────────────

[style.comment]

[style.comment.author]
bold = true

[style.comment.op]
bold = true
color = "yellow"

[style.comment.meta]
dim = true

[style.comment.guide]
# bar = "│"           # the guide-line character
# color = "dim"       # override per-level palette cycling with one color

[style.comment.fold]
dim = true

[style.tabset]

[style.tabset.title]
bold = true
italic = true
marker = "▍"
marker_color = "blue"

[style.callout]
bar = "▌"
icon = ""                     # e.g. "ℹ"
collapsed_marker = "▸"

[style.callout.title]
bold = true

[style.callout.body]

[style.callout.note]
color = "blue"

[style.callout.tip]
color = "green"

[style.callout.warning]
color = "yellow"

[style.callout.important]
color = "red"

[style.callout.caution]
color = "magenta"

[style.callout.details]
color = "bright-black"

# ── Code ────────────────────────────────────────────────────────────────

[style.code_block]
background = "mix:6"
border = "none"               # "rounded": also a border (Space k, code_blocks = "border")

[style.code_block.label]
dim = true

[style.code_block.button]
dim = true

[style.code_block.hidden]
dim = true
mark = "…"                    # before "12 more lines (za to show)"

[style.terminal_block]
background = "mix:6"

[style.terminal_block.prompt]
dim = true

[style.terminal_block.command]

[style.terminal_block.output]

[style.terminal_block.callout_marker]
color = "yellow"
bold = true

[style.syntax]

[style.syntax.keyword]
color = "blue"
bold = true

[style.syntax.string]
color = "green"

[style.syntax.number]
color = "yellow"

[style.syntax.constant]
color = "yellow"

[style.syntax.comment]
color = "bright-black"
italic = true

[style.syntax.function]
color = "magenta"

[style.syntax.type]
color = "cyan"

[style.syntax.variable]
color = "cyan"

[style.syntax.builtin]
color = "cyan"

[style.syntax.operator]

[style.syntax.error]
color = "red"
bold = true

# ── Figures and tables ──────────────────────────────────────────────────

[style.figure]
align = "center"

[style.figure.caption]
italic = true

[style.figure.placeholder]
dim = true

[style.math_display]
color = "magenta"
indent = 4

[style.table]
dim = true                    # the border
border = "square"             # "rounded", "heavy", "double", "ascii", "minimal", "none"
header_rule = "double"        # the line under the header: also "square", "heavy", "none"
stripes = false               # or a color for every other row, like "mix:4"

[style.table.header]
bold = true

[style.table.caption]
italic = true

# ── Footnotes ───────────────────────────────────────────────────────────

[style.footnotes]
dim = true                    # the rule
rule = "─"
rule_width = 20
title = "Footnotes"

[style.footnotes.label]
color = "blue"

[style.footnotes.text]

# ── The outline ─────────────────────────────────────────────────────────

[style.sidebar]
border_color = "dim"
width = 34                    # columns (dragging its edge changes it too)

[style.sidebar.title]
bold = true

[style.sidebar.part]
bold = true

[style.sidebar.chapter]

[style.sidebar.chapter_current]
color = "blue"
bold = true

[style.sidebar.chapter_read]
mark = "✓"

[style.sidebar.section]

[style.sidebar.section_current]
color = "blue"
dim = false

[style.sidebar.current_marker]
mark = "▸"

[style.sidebar.selected]
reverse = true

[style.sidebar.number]
show = true
format = "{n}  "

[style.sidebar.guide]
dim = true

[style.sidebar.pinned]           # the entries pinned at the top while you scroll
background = "mix:6"

[style.sidebar.icon_figure]
mark = "▣"

[style.sidebar.icon_table]
mark = "▦"

[style.sidebar.icon_code]
mark = "❮"

[style.sidebar.icon_callout]
mark = "ⓘ"

[style.sidebar.icon_equation]
mark = "∑"

[style.sidebar.icon_comment]
mark = "✎"

[style.sidebar.icon_function]
mark = "ƒ"

# ── Around the text ─────────────────────────────────────────────────────

[style.unfocused]
color = "mix:40"              # lines outside the focus (focus = "paragraph" / "sentence" / "line")

[style.cursor_line]
background = "mix:10"

[style.cursor_line.code]
background = "mix:16"

[style.cursor_block]
background = "mix:6"

[style.cursor_sentence]
background = "mix:8"

[style.cursor_text]
bold = true

[style.cursor_margin]
color = "blue"

[style.address_bar]           # address_bar = true
dim = true

[style.line_number]           # line_numbers = "absolute", "relative", or "both"
dim = true

[style.line_number.current]
dim = false
bold = true

[style.selection]
reverse = true

[style.highlight]
background = "blend:3:25"

[style.highlight.note]
color = "yellow"

[style.search]

[style.search.match]
background = "yellow"
color = "black"

[style.search.current]

[style.hint]
background = "yellow"
color = "black"
bold = true

[style.status]
color = "text"
background = "mix:14"

[style.status.target]

[style.command_line]

[style.toast]

[style.popup]
border = "rounded"
border_color = "blue"

[style.popup.selected]
background = "mix:18"
bold = true

[style.popup.match]
color = "blue"
bold = true

[style.popup.detail]
dim = true

[style.terminal_pane]
border = "rounded"
border_color = "dim"

[style.terminal_pane.focused]
border_color = "blue"

[style.library]

[style.library.cover]

[style.library.title]
bold = true

[style.library.selected]
border = "rounded"
border_color = "blue"

[style.library.offline_yes]
color = "green"

[style.library.offline_partly]
color = "yellow"

[style.library.offline_no]

[style.tabs]
color = "text"
background = "mix:14"

[style.tabs.current]
bold = true
background = "mix:22"


[style.which_key]
border = "rounded"
border_color = "blue"

[style.which_key.key]
color = "blue"
bold = true

[style.which_key.group]
color = "magenta"
bold = true

# ── With the book's colors or a scheme ──────────────────────────────────

[style.light.link]
color = "blue"

[style.light.footnote_ref]
color = "blue"

[style.book.code]
color = "magenta"

[style.book.link]
color = "blue"

[style.book.footnote_ref]
color = "blue"

[style.book.selection]
reverse = false
background = "blend:4:35"

[style.book.sidebar.selected]
reverse = false
background = "mix:20"

[style.book.search.match]
color = "background"

[style.book.popup.selected]
bold = false

[style.scheme.code]
color = "magenta"

[style.scheme.link]
color = "blue"

[style.scheme.footnote_ref]
color = "blue"

[style.scheme.selection]
reverse = false
background = "blend:4:35"

[style.scheme.sidebar.selected]
reverse = false
background = "mix:20"

[style.scheme.search.match]
color = "background"

[style.scheme.popup.selected]
bold = false

[style.book.dark.hint]
color = "background"

[style.scheme.dark.hint]
color = "background"
```

## Checking and troubleshooting

`tomes config --check` lists what's wrong with your configuration: an element or property that doesn't exist, a property that isn't for that element, or a value of the wrong kind, each with its line. The rest of your style still applies. The first problem is also shown when tomes starts. After you change `config.toml`, `:reload` reads the style again.

When `NO_COLOR` is set, tomes uses the `no-color` preset unless you chose one yourself. Bold, italic, and underline still work.

Underline kinds (`"curly"`, `"dotted"`, …) and `underline_color` need a terminal that supports them (Kitty, WezTerm, iTerm2, foot, …); elsewhere they're a plain underline.

The `ascii` preset uses `+`, `-`, and `|` for box-drawing instead of Unicode characters, for fonts that don't have them.

`tomes config --reference` prints every element and property as JSON; `--reference markdown` as tables. That's what this page is made from.
