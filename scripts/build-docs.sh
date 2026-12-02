#!/usr/bin/env bash
# Build the website with the current tomes, into site/ (commit it). Terminal
# captures that changed run tomes again; the rest come from demos/term-cache.
#   scripts/build-docs.sh            # build
#   scripts/build-docs.sh preview    # build and serve
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --locked
export TOMES_DOCS_BIN="$PWD/target/release"
# Where the repository is (pages read the fixture books)
export TOMES_DOCS_ROOT="$PWD"
GREAT_DOCS="great-docs==0.17.0"
uvx --python 3.13 --from "$GREAT_DOCS" great-docs build
# The site is committed (site/) and published as is by .github/workflows/docs.yml:
# the terminal captures need tomes and quarto-term, which CI doesn't run
rsync -a --delete great-docs/_site/ site/
touch site/.nojekyll
if [[ "${1:-}" == preview ]]; then
  uvx --python 3.13 --from "$GREAT_DOCS" great-docs preview
fi
