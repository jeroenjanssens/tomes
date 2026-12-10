# How tomes' documentation is written

For the website (docs/), the README (made from docs/index.qmd), help texts,
and messages. Write as an experienced engineer explains a tool to a
colleague: what it does, how to use it, what to watch out for. Plain,
exact, and pleasant to read.

## The reader

Someone who knows the terminal and has just installed tomes, or is looking
up one thing. They want to know what to type, and what will happen. They
don't want to be sold anything.

## Rules

- **Say what it does, then how.** Start a page with one or two sentences:
  what it covers and when you need it. Then the common case. Details,
  options, and edge cases come after, or on a reference page.
- **Only what's true.** Every key, setting, command, default, path, and
  behavior is checked against the code (src/keys.rs for keys, src/config.rs
  and notes/default-config.toml for settings, src/cli.rs for the command
  line). If you can't check it, leave it out. No claims about other
  programs that you haven't verified.
- **No fluff.** None of: "simply", "just", "easily", "seamlessly",
  "powerful", "blazingly", "effortless", "beautiful", "rich", "robust",
  "out of the box", "under the hood", "a wide range of", "whether you're X
  or Y", "not just X but Y", "it's worth noting", "Note that" at the start
  of every other paragraph. No exclamation marks, rhetorical questions,
  emoji, or "Let's".
- **No rhythm tricks.** No lists of three for the sound of it, no bold
  lead-in on every bullet (`- **Thing.** …`), no closing summaries that
  repeat the section. Bold is for the rare word the reader must not miss.
- **One home per topic.** Each thing is explained in one place; other pages
  link to it. A reference page (keys, configuration, command line) lists
  everything briefly and links to where it's explained.
- **Concrete.** An example beats a description: the key, the command, what
  appears on the screen. Use real books and real addresses
  (`tomes https://r4ds.hadley.nz/`, `man jq`).
- **Short sentences, active voice, second person.** "Press `za` to fold a
  section", not "Sections can be folded by pressing `za`".
- **Tables for lists of keys and settings; prose for ideas.** A table has a
  short header row and one line per row.
- **Words, the same every time.** *The text* (what you read), *the
  outline* (the panel on the left), *the library*, *the cursor*, *the
  leader* (Space by default), *a book* (anything tomes opens: also a man
  page, an article, a feed), *the configuration* (`config.toml`).
- **Links into the site from the homepage are full URLs**: the homepage is
  also the README, on GitHub and PyPI.

## Captures

The `{term}` blocks run tomes and show the screen (quarto-term). Keep one
where seeing helps more than reading; don't add one where a sentence does.
They must run offline: use the fixtures in tests/fixtures/
(`$TOMES_DOCS_ROOT/tests/fixtures/...`), not the web.
