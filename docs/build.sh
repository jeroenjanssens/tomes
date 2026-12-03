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
# Great Docs only builds into a site it made: books.toml goes in after
rm -f docs/_site/books.toml
uvx --python 3.13 --from "$GREAT_DOCS" great-docs build
# The list of books, where tomes fetches it (library_url)
cp books.toml docs/_site/books.toml
# Keep quarto-term's new cache entries (see docs/gd_prerender.py)
find docs/_quarto/default -path '*/.quarto-term-cache/*.json' -exec cp -n {} docs/demos/term-cache/ \;
# The site (docs/_site) is committed and published as is by
# .github/workflows/docs.yml: the terminal captures need tomes and
# quarto-term, which CI doesn't run
if [[ "${1:-}" == preview ]]; then
  uvx --python 3.13 --from "$GREAT_DOCS" great-docs preview
fi
