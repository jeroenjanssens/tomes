#!/usr/bin/env bash
# Build the website with the current tomes, into docs/_site (commit it).
# Terminal captures that changed run tomes again; the rest come from
# docs/demos/term-cache.
#   docs/build.sh            # build
#   docs/build.sh preview    # build and serve
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --locked
export TOMES_DOCS_BIN="$PWD/target/release"
# Where the repository is (pages read the fixture books)
export TOMES_DOCS_ROOT="$PWD"
# The development version: 0.17.0 has no docs/ layout (switch to the next release)
GREAT_DOCS="great-docs @ git+https://github.com/posit-dev/great-docs@c2521aeea3141dbbc9b7d47fe02da5b566a17618"
# Great Docs only builds into a site it made: library.toml goes in after,
# and so does books.toml, the old list that 0.3.0 fetches (as it was)
old_list=$(mktemp)
if [[ -f docs/_site/books.toml ]]; then cp docs/_site/books.toml "$old_list"; fi
rm -f docs/_site/library.toml docs/_site/books.toml
uvx --python 3.13 --from "$GREAT_DOCS" great-docs build
# The list of books, where tomes fetches it (library_url)
cp library.toml docs/_site/library.toml
if [[ -s "$old_list" ]]; then cp "$old_list" docs/_site/books.toml; fi
rm -f "$old_list"
# README.md is the homepage as Markdown (as quarto-term does it): rendered
# in Great Docs' build directory, which has the extensions and the project,
# from the homepage as written (Great Docs adds a hero and links to its copy)
cp docs/index.qmd docs/_quarto/default/readme-source.qmd
(cd docs/_quarto/default && quarto render readme-source.qmd --to gfm --output README.md --quiet)
rm -f docs/_quarto/default/readme-source.qmd
{
  echo "# tomes: a terminal reader for books, articles, and docs"
  echo
  echo "<!-- Made from docs/index.qmd by docs/build.sh: change that, not this. -->"
  echo
  # Without the tags Great Docs puts in every page's head, and the
  # homepage's comment about this
  python3 -I -c '
import re, sys
s = open(sys.argv[1]).read()
s = re.sub(r"^<(link|meta) [^\n]*\n+", "", s, flags=re.M)
s = re.sub(r"<!-- This page is also the README.*?-->\n+", "", s, flags=re.S)
sys.stdout.write(s.lstrip())
' docs/_quarto/default/_site/README.md
} > README.md
rm -f docs/_quarto/default/_site/README.md
# Keep quarto-term's new cache entries (see docs/gd_prerender.py)
find docs/_quarto/default -path '*/.quarto-term-cache/*.json' -exec cp -n {} docs/demos/term-cache/ \;
# The site (docs/_site) is committed and published as is by
# .github/workflows/docs.yml: the terminal captures need tomes and
# quarto-term, which CI doesn't run
if [[ "${1:-}" == preview ]]; then
  uvx --python 3.13 --from "$GREAT_DOCS" great-docs preview
fi
